//! Opus, the sound format that every WebRTC browser knows.

use super::{CHANNELS, RATE};
use bytes::Bytes;
use unsafe_libopus::{
    OPUS_APPLICATION_AUDIO, OPUS_SET_BITRATE_REQUEST, OpusDecoder, OpusEncoder, opus_decode_float,
    opus_decoder_create, opus_decoder_destroy, opus_encode_float, opus_encoder_create,
    opus_encoder_ctl, opus_encoder_destroy,
};

const BITS_PER_SECOND: i32 = 128_000;
/// More than a packet can need at this bit rate.
const MAX_PACKET: usize = 1500;

pub struct Encoder(*mut OpusEncoder);

impl Encoder {
    pub fn new() -> Result<Self, String> {
        let mut error = 0;
        // SAFETY: the arguments are plain numbers and a valid place for the error.
        let encoder = unsafe {
            opus_encoder_create(
                RATE as i32,
                CHANNELS as i32,
                OPUS_APPLICATION_AUDIO,
                &mut error,
            )
        };
        if encoder.is_null() || error != 0 {
            return Err(format!("Opus error {error}"));
        }
        // SAFETY: the encoder was just created.
        unsafe { opus_encoder_ctl!(encoder, OPUS_SET_BITRATE_REQUEST, BITS_PER_SECOND) };
        Ok(Self(encoder))
    }

    /// Encodes one packet; its length has to be one that Opus knows, such as 20 ms.
    pub fn encode(&mut self, samples: &[f32]) -> Result<Bytes, String> {
        let mut packet = [0u8; MAX_PACKET];
        // SAFETY: the pointers and lengths belong to the two slices.
        let length = unsafe {
            opus_encode_float(
                self.0,
                samples.as_ptr(),
                (samples.len() / CHANNELS) as i32,
                packet.as_mut_ptr(),
                MAX_PACKET as i32,
            )
        };
        let length = usize::try_from(length).map_err(|_| format!("Opus error {length}"))?;
        Ok(Bytes::copy_from_slice(&packet[..length]))
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        // SAFETY: created in `new`, and used nowhere else.
        unsafe { opus_encoder_destroy(self.0) };
    }
}

/// The longest packet there is: 120 ms.
const MAX_FRAMES: usize = RATE as usize * 120 / 1000;

pub struct Decoder(*mut OpusDecoder);

// SAFETY: the decoder has no ties to the thread that made it, and `&mut` keeps calls apart.
unsafe impl Send for Decoder {}

impl Decoder {
    pub fn new() -> Result<Self, String> {
        let mut error = 0;
        // SAFETY: the arguments are plain numbers and a valid place for the error.
        let decoder = unsafe { opus_decoder_create(RATE as i32, CHANNELS as i32, &mut error) };
        if decoder.is_null() || error != 0 {
            return Err(format!("Opus error {error}"));
        }
        Ok(Self(decoder))
    }

    /// Decodes one packet. `None` stands for a lost one of 20 ms: the gap is filled in.
    pub fn decode(&mut self, packet: Option<&[u8]>) -> Result<Vec<f32>, String> {
        let frames = match packet {
            Some(_) => MAX_FRAMES,
            None => RATE as usize / 50,
        };
        let mut samples = vec![0f32; frames * CHANNELS];
        // SAFETY: the pointers and lengths belong to the two slices; without data, null is right.
        let decoded = unsafe {
            opus_decode_float(
                self.0,
                packet.map_or(std::ptr::null(), <[u8]>::as_ptr),
                packet.map_or(0, <[u8]>::len) as i32,
                samples.as_mut_ptr(),
                frames as i32,
                0,
            )
        };
        let decoded = usize::try_from(decoded).map_err(|_| format!("Opus error {decoded}"))?;
        samples.truncate(decoded * CHANNELS);
        Ok(samples)
    }
}

impl Drop for Decoder {
    fn drop(&mut self) {
        // SAFETY: created in `new`, and used nowhere else.
        unsafe { opus_decoder_destroy(self.0) };
    }
}
