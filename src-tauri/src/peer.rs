//! WebRTC connection to one viewer. It works on the local network, so no
//! external STUN/TURN server is used.

use crate::audio::{self, Sound, Voice};
use crate::video::Hub;
use std::sync::{Arc, Mutex};
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;
use webrtc::api::APIBuilder;
use webrtc::api::interceptor_registry::register_default_interceptors;
use webrtc::api::media_engine::{MIME_TYPE_H264, MIME_TYPE_OPUS, MediaEngine};
use webrtc::interceptor::registry::Registry;
use webrtc::media::Sample;
use webrtc::peer_connection::RTCPeerConnection;
use webrtc::peer_connection::configuration::RTCConfiguration;
use webrtc::peer_connection::sdp::session_description::RTCSessionDescription;
use webrtc::rtcp::payload_feedbacks::picture_loss_indication::PictureLossIndication;
use webrtc::rtp_transceiver::rtp_codec::RTCRtpCodecCapability;
use webrtc::track::track_local::TrackLocal;
use webrtc::track::track_local::track_local_static_sample::TrackLocalStaticSample;

pub struct Connection {
    peer: RTCPeerConnection,
    sender: AbortHandle,
    sound: Arc<TrackLocalStaticSample>,
    /// Sends the sound while the device listens.
    player: Option<AbortHandle>,
    /// Plays what the device's microphone sends. Without one, it is thrown away.
    voice: Arc<Mutex<Option<Voice>>>,
    /// Answer to send to the browser.
    pub answer: String,
}

impl Connection {
    pub async fn close(self) {
        // No packets arrive while the stream is stopped; do not leave the task waiting.
        self.sender.abort();
        if let Some(player) = self.player {
            player.abort();
        }
        let _ = self.peer.close().await;
    }

    /// The device became the microphone, or no longer is.
    pub fn speak(&self, voice: Option<Voice>) {
        *self.voice.lock().unwrap() = voice;
    }

    /// The device turned the sound on or off.
    pub fn listen(&mut self, sound: Option<&Sound>) {
        if let Some(player) = self.player.take() {
            player.abort();
        }
        let Some(sound) = sound else {
            return;
        };
        let mut packets = sound.listen();
        let track = self.sound.clone();
        let player = tokio::spawn(async move {
            loop {
                match packets.recv().await {
                    Ok(data) => {
                        let sample = Sample {
                            data,
                            duration: audio::PACKET,
                            ..Default::default()
                        };
                        if track.write_sample(&sample).await.is_err() {
                            break;
                        }
                    }
                    Err(RecvError::Lagged(_)) => {}
                    Err(RecvError::Closed) => break,
                }
            }
        });
        self.player = Some(player.abort_handle());
    }
}

/// Takes the browser's offer and sets up the connection.
pub async fn connect(offer: String, hub: Hub) -> webrtc::error::Result<Connection> {
    let mut media = MediaEngine::default();
    media.register_default_codecs()?;
    let registry = register_default_interceptors(Registry::new(), &mut media)?;
    let api = APIBuilder::new()
        .with_media_engine(media)
        .with_interceptor_registry(registry)
        .build();
    let peer = api.new_peer_connection(RTCConfiguration::default()).await?;

    let track = Arc::new(TrackLocalStaticSample::new(
        RTCRtpCodecCapability {
            mime_type: MIME_TYPE_H264.to_owned(),
            clock_rate: 90_000,
            sdp_fmtp_line: "level-asymmetry-allowed=1;packetization-mode=1;profile-level-id=42e01f"
                .to_owned(),
            ..Default::default()
        },
        "video".to_owned(),
        "screenpier".to_owned(),
    ));
    let sender = peer
        .add_track(Arc::clone(&track) as Arc<dyn TrackLocal + Send + Sync>)
        .await?;

    // Always part of the connection, but silent until the device listens. A stream of its
    // own: the browser would hold back the picture to keep the two in step.
    let sound = Arc::new(TrackLocalStaticSample::new(
        RTCRtpCodecCapability {
            mime_type: MIME_TYPE_OPUS.to_owned(),
            clock_rate: audio::RATE,
            channels: audio::CHANNELS as u16,
            ..Default::default()
        },
        "audio".to_owned(),
        "screenpier-sound".to_owned(),
    ));
    peer.add_track(Arc::clone(&sound) as Arc<dyn TrackLocal + Send + Sync>)
        .await?;

    let voice: Arc<Mutex<Option<Voice>>> = Arc::default();
    let speaker = voice.clone();
    peer.on_track(Box::new(move |track, _, _| {
        let speaker = speaker.clone();
        Box::pin(async move {
            if track.codec().capability.mime_type != MIME_TYPE_OPUS {
                return;
            }
            tokio::spawn(async move {
                while let Ok((packet, _)) = track.read_rtp().await {
                    if let Some(voice) = &mut *speaker.lock().unwrap() {
                        voice.play(packet.header.sequence_number, &packet.payload);
                    }
                }
            });
        })
    }));

    // The viewer asks for a full frame when it loses the picture (PLI).
    let requests = hub.clone();
    tokio::spawn(async move {
        while let Ok((packets, _)) = sender.read_rtcp().await {
            if packets
                .iter()
                .any(|p| p.as_any().is::<PictureLossIndication>())
            {
                requests.request_keyframe();
            }
        }
    });

    // When the connection closes, `write_sample` fails and the loop ends.
    let mut packets = hub.subscribe();
    let writer = tokio::spawn(async move {
        loop {
            match packets.recv().await {
                Ok(packet) => {
                    let sample = Sample {
                        data: packet.data,
                        duration: packet.duration,
                        ..Default::default()
                    };
                    if track.write_sample(&sample).await.is_err() {
                        break;
                    }
                }
                Err(RecvError::Lagged(_)) => hub.request_keyframe(),
                Err(RecvError::Closed) => break,
            }
        }
    });

    let answer = match negotiate(&peer, offer).await {
        Ok(answer) => answer,
        Err(error) => {
            writer.abort();
            let _ = peer.close().await;
            return Err(error);
        }
    };
    Ok(Connection {
        peer,
        sender: writer.abort_handle(),
        sound,
        player: None,
        voice,
        answer,
    })
}

async fn negotiate(peer: &RTCPeerConnection, offer: String) -> Result<String, webrtc::Error> {
    peer.set_remote_description(RTCSessionDescription::offer(offer)?)
        .await?;
    let answer = peer.create_answer(None).await?;
    // Wait for gathering to finish so all addresses are sent at once.
    let mut gathered = peer.gathering_complete_promise().await;
    peer.set_local_description(answer).await?;
    let _ = gathered.recv().await;
    Ok(peer
        .local_description()
        .await
        .map(|d| d.sdp)
        .unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture::{self, Frames, Session, SourceKind};
    use crate::video::Encoder;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::Duration;
    use webrtc::rtp_transceiver::RTCRtpTransceiverInit;
    use webrtc::rtp_transceiver::rtp_codec::RTPCodecType;
    use webrtc::rtp_transceiver::rtp_transceiver_direction::RTCRtpTransceiverDirection;

    // Needs a screen and a hardware encoder: cargo test -- --ignored --nocapture
    #[tokio::test(flavor = "multi_thread")]
    #[ignore]
    async fn screen_reaches_a_webrtc_viewer() {
        stream_to_viewer(SourceKind::Monitor).await;
    }

    #[tokio::test(flavor = "multi_thread")]
    #[ignore]
    async fn window_reaches_a_webrtc_viewer() {
        stream_to_viewer(SourceKind::Window).await;
    }

    async fn stream_to_viewer(kind: SourceKind) {
        let hub = Hub::default();
        let waker = hub.clone();
        let captured = Arc::new(Frames::new(move || waker.frame_arrived()));
        let encoder = Encoder::new(hub.clone(), captured.clone());
        let source = capture::list_sources()
            .unwrap()
            .into_iter()
            .find(|s| s.kind == kind && !s.minimized)
            .unwrap();
        let session = Session::start(&source.id, captured.clone(), Box::new(|| {})).unwrap();

        let mut media = MediaEngine::default();
        media.register_default_codecs().unwrap();
        let viewer = APIBuilder::new()
            .with_media_engine(media)
            .build()
            .new_peer_connection(RTCConfiguration::default())
            .await
            .unwrap();
        viewer
            .add_transceiver_from_kind(
                RTPCodecType::Video,
                Some(RTCRtpTransceiverInit {
                    direction: RTCRtpTransceiverDirection::Recvonly,
                    send_encodings: vec![],
                }),
            )
            .await
            .unwrap();

        let frames = Arc::new(AtomicU32::new(0));
        let keyframes = Arc::new(AtomicU32::new(0));
        let bytes = Arc::new(AtomicU32::new(0));
        let (f, k, b) = (frames.clone(), keyframes.clone(), bytes.clone());
        viewer.on_track(Box::new(move |track, _, _| {
            let (f, k, b) = (f.clone(), k.clone(), b.clone());
            Box::pin(async move {
                while let Ok((packet, _)) = track.read_rtp().await {
                    let payload = &packet.payload;
                    b.fetch_add(payload.len() as u32, Ordering::Relaxed);
                    f.fetch_add(u32::from(packet.header.marker), Ordering::Relaxed);
                    // First FU-A fragment with NAL type 5: the start of a key frame.
                    let fragmented = payload.len() > 1
                        && payload[0] & 0x1F == 28
                        && payload[1] & 0x80 != 0
                        && payload[1] & 0x1F == 5;
                    if fragmented || (!payload.is_empty() && payload[0] & 0x1F == 5) {
                        k.fetch_add(1, Ordering::Relaxed);
                    }
                }
            })
        }));

        let offer = viewer.create_offer(None).await.unwrap();
        let mut gathered = viewer.gathering_complete_promise().await;
        viewer.set_local_description(offer).await.unwrap();
        let _ = gathered.recv().await;
        let offer = viewer.local_description().await.unwrap().sdp;
        let server = connect(offer, hub.clone()).await.unwrap();
        viewer
            .set_remote_description(RTCSessionDescription::answer(server.answer.clone()).unwrap())
            .await
            .unwrap();

        for _ in 0..5 {
            tokio::time::sleep(Duration::from_secs(1)).await;
            hub.request_keyframe();
        }
        session.stop();
        drop(encoder);
        println!(
            "captured={} received={} keyframes={} bytes={}",
            captured.take_count(),
            frames.load(Ordering::Relaxed),
            keyframes.load(Ordering::Relaxed),
            bytes.load(Ordering::Relaxed)
        );
        let _ = viewer.close().await;
        server.close().await;
        assert!(frames.load(Ordering::Relaxed) > 3);
        assert!(keyframes.load(Ordering::Relaxed) > 0);
    }
}
