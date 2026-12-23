//! What a phone or tablet gets: the viewer page, and the WebSocket behind it.
//!
//! The WebSocket only carries approval, connection setup, stream state and, if allowed,
//! mouse input; the picture goes over WebRTC (see `peer`). Messages are JSON with a `type`; the
//! other end is `viewer.js`.

use crate::access::{Control, Decision, device_model};
use crate::input::{Input, Pointer};
use crate::peer;
use crate::server::{Notify, Registry, Shared, find, for_phone};
use axum::Extension;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{ConnectInfo, Path, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use serde::Deserialize;
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::LazyLock;
use std::time::Duration;
use tokio::sync::watch;
use tokio::time::{Instant, interval, sleep_until, timeout};

/// One file for the phone: the style and the script are put into the page.
static PAGE: LazyLock<String> = LazyLock::new(|| {
    include_str!("index.html")
        .replace("/* viewer.css */", include_str!("viewer.css"))
        .replace("/* viewer.js */", include_str!("viewer.js"))
});

/// A device that silently drops off the network must not stay listed as connected.
const PING_EVERY: Duration = Duration::from_secs(10);
const SILENCE_LIMIT: Duration = Duration::from_secs(30);
/// A device that holds a mouse button repeats itself every second. If it stops, the button is
/// let go, or a lost connection would leave it pressed.
const HOLD_LIMIT: Duration = Duration::from_secs(3);

/// Style of the control bar on the phone; changes are sent to connected devices too.
static BAR: LazyLock<watch::Sender<&str>> = LazyLock::new(|| watch::channel("a").0);

pub fn set_bar(style: &str) {
    let style = match style {
        "b" => "b",
        "c" => "c",
        _ => "a",
    };
    BAR.send_if_modified(|current| std::mem::replace(current, style) != style);
}

pub async fn page(
    headers: HeaderMap,
    Path(token): Path<String>,
    State(registry): State<Registry>,
) -> Response {
    match find(&registry, &token) {
        Some(_) => Html(PAGE.as_str()).into_response(),
        None => {
            let text = for_phone(&headers, "Bu oturum sona erdi.", "This session has ended.");
            (StatusCode::NOT_FOUND, text).into_response()
        }
    }
}

pub async fn upgrade(
    ws: WebSocketUpgrade,
    Path(token): Path<String>,
    ConnectInfo(address): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    State(registry): State<Registry>,
    Extension(notify): Extension<Notify>,
) -> Response {
    let Some(shared) = find(&registry, &token) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let user_agent = headers
        .get(header::USER_AGENT)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    ws.max_message_size(64 * 1024)
        .on_upgrade(move |mut socket| async move {
            // The first message is the device key.
            let hello = receive(&mut socket, "hello");
            let Ok(Some(hello)) = timeout(SILENCE_LIMIT, hello).await else {
                return;
            };
            let Some(key) = hello["device"].as_str() else {
                return;
            };
            let model = device_model(&user_agent, hello["touch"] == true);
            if key.len() < 16 || key.len() > 64 {
                return;
            }
            let address = address.ip().to_string();
            let Some((device, code)) = shared.access.join(key, model, address) else {
                let _ = send(&mut socket, json!({ "type": "rejected" })).await;
                return;
            };
            if shared.access.decision(device) == Decision::Pending {
                notify(shared.access.quiet());
            }
            let connection = Connection {
                shared: shared.clone(),
                registry,
                token,
                device,
                notify,
            };
            connection.run(socket, code).await;
            shared.access.leave(device);
        })
}

/// The next data message. Ping and pong only show that the device is still there.
async fn receive(socket: &mut WebSocket, kind: &str) -> Option<Value> {
    loop {
        match socket.recv().await? {
            Ok(Message::Ping(_) | Message::Pong(_)) => {}
            Ok(message) => return read_message(message, kind),
            Err(_) => return None,
        }
    }
}

fn read_message(message: Message, kind: &str) -> Option<Value> {
    read_json(message).filter(|message| message["type"] == kind)
}

fn read_json(message: Message) -> Option<Value> {
    let Message::Text(text) = message else {
        return None;
    };
    serde_json::from_str(&text).ok()
}

/// Pings the device. `false` if it has been silent too long or cannot be reached.
async fn ping(socket: &mut WebSocket, heard: Instant) -> bool {
    heard.elapsed() < SILENCE_LIMIT && socket.send(Message::Ping(Default::default())).await.is_ok()
}

async fn send(socket: &mut WebSocket, message: Value) -> Result<(), axum::Error> {
    socket.send(Message::Text(message.to_string().into())).await
}

/// One device's connection to one session.
struct Connection {
    shared: Shared,
    registry: Registry,
    token: String,
    device: u32,
    notify: Notify,
}

impl Connection {
    async fn run(&self, mut socket: WebSocket, code: String) {
        // Subscribe before the first look, or a change in between would be missed.
        let mut decisions = self.shared.access.subscribe();
        let mut live = self.shared.hub.live.subscribe();
        if self
            .wait_for_approval(&mut socket, &code, &mut decisions, &mut live)
            .await
        {
            let link = self.shared.access.open_link(self.device);
            self.stream(&mut socket, link, &mut decisions, &mut live)
                .await;
            self.shared.access.close_link(link);
        }
    }

    fn session_ended(&self) -> bool {
        find(&self.registry, &self.token).is_none()
    }

    /// Nothing but the pairing code is sent to the device until it is approved.
    /// `false` if it was denied or left, or the session ended.
    async fn wait_for_approval(
        &self,
        socket: &mut WebSocket,
        code: &str,
        decisions: &mut watch::Receiver<()>,
        live: &mut watch::Receiver<bool>,
    ) -> bool {
        let waiting = json!({ "type": "waiting", "code": code });
        if self.shared.access.decision(self.device) == Decision::Pending
            && send(socket, waiting).await.is_err()
        {
            return false;
        }
        let mut pings = interval(PING_EVERY);
        let mut heard = Instant::now();
        loop {
            match self.shared.access.decision(self.device) {
                Decision::Approved => {
                    return send(socket, json!({ "type": "approved" })).await.is_ok();
                }
                Decision::Denied => {
                    let _ = send(socket, json!({ "type": "rejected" })).await;
                    return false;
                }
                Decision::Gone => {
                    let _ = send(socket, json!({ "type": "disconnected" })).await;
                    return false;
                }
                Decision::Pending => {}
            }
            tokio::select! {
                changed = decisions.changed() => if changed.is_err() { return false },
                changed = live.changed() => {
                    if changed.is_err() || self.session_ended() {
                        let _ = send(socket, json!({ "type": "ended" })).await;
                        return false;
                    }
                }
                _ = pings.tick() => if !ping(socket, heard).await { return false },
                // No messages are expected while waiting for approval; stop if the device left.
                message = socket.recv() => match message {
                    Some(Ok(Message::Ping(_) | Message::Pong(_))) => heard = Instant::now(),
                    _ => return false,
                },
            }
        }
    }

    /// Serves an approved device until it leaves, is denied, or the session ends.
    async fn stream(
        &self,
        socket: &mut WebSocket,
        link: u64,
        decisions: &mut watch::Receiver<()>,
        live: &mut watch::Receiver<bool>,
    ) {
        // The device does not know these yet; send them right away.
        live.mark_changed();
        let mut bar = BAR.subscribe();
        bar.mark_changed();
        decisions.mark_changed();

        let access = &self.shared.access;
        let mut told: Option<Control> = None;
        let mut pointer = self.shared.screen.map(Pointer::new);
        let mut picture: Option<peer::Connection> = None;
        let mut pings = interval(PING_EVERY);
        let mut heard = Instant::now();
        loop {
            let reply = tokio::select! {
                changed = live.changed() => {
                    if changed.is_err() {
                        break;
                    }
                    let is_live = *live.borrow_and_update();
                    if self.session_ended() {
                        json!({ "type": "ended" })
                    } else {
                        json!({ "type": "state", "live": is_live })
                    }
                }
                // The sender lives as long as the program; no error is returned.
                _ = bar.changed() => json!({ "type": "bar", "style": *bar.borrow_and_update() }),
                changed = decisions.changed() => {
                    if changed.is_err() {
                        break;
                    }
                    match access.decision(self.device) {
                        Decision::Approved => {
                            let control = access.control(link);
                            if control != Control::On && let Some(pointer) = &mut pointer {
                                pointer.release();
                            }
                            if told.replace(control) == Some(control) {
                                continue;
                            }
                            json!({
                                "type": "control",
                                "state": control,
                                "possible": pointer.is_some(),
                            })
                        }
                        Decision::Gone => json!({ "type": "disconnected" }),
                        _ => json!({ "type": "rejected" }),
                    }
                }
                _ = pings.tick() => {
                    if !ping(socket, heard).await {
                        break;
                    }
                    continue;
                }
                message = socket.recv() => {
                    let Some(Ok(message)) = message else {
                        break;
                    };
                    heard = Instant::now();
                    if matches!(message, Message::Ping(_) | Message::Pong(_)) {
                        continue;
                    }
                    let Some(message) = read_json(message) else {
                        break;
                    };
                    match message["type"].as_str() {
                        Some("offer") => {
                            let Some(offer) = message["sdp"].as_str() else {
                                break;
                            };
                            match self.answer(offer.to_owned(), &mut picture).await {
                                Ok(reply) => reply,
                                Err(error) => {
                                    eprintln!("WebRTC connection failed: {error}");
                                    break;
                                }
                            }
                        }
                        Some("input") => {
                            // Asked again for every message: control can end at any moment.
                            if access.control(link) == Control::On
                                && *live.borrow()
                                && let Some(pointer) = &mut pointer
                                && let Ok(input) = Input::deserialize(message)
                            {
                                pointer.apply(input);
                            }
                            continue;
                        }
                        Some("control") => {
                            if message["wanted"] != true {
                                access.leave_control(link);
                            } else if pointer.is_some() && access.ask_control(link) {
                                (self.notify)(access.quiet());
                            }
                            continue;
                        }
                        _ => break,
                    }
                }
                _ = sleep_until(heard + HOLD_LIMIT),
                    if pointer.as_ref().is_some_and(Pointer::holding) =>
                {
                    if let Some(pointer) = &mut pointer {
                        pointer.release();
                    }
                    continue;
                }
            };
            let last = ["ended", "rejected", "disconnected"]
                .iter()
                .any(|t| reply["type"] == *t);
            if send(socket, reply).await.is_err() || last {
                break;
            }
        }

        if let Some(picture) = picture {
            picture.close().await;
        }
    }

    /// Starts sending the picture; replaces an earlier WebRTC connection.
    async fn answer(
        &self,
        offer: String,
        picture: &mut Option<peer::Connection>,
    ) -> webrtc::error::Result<Value> {
        let new = peer::connect(offer, self.shared.hub.clone()).await?;
        let reply = json!({ "type": "answer", "sdp": new.answer });
        if let Some(old) = picture.replace(new) {
            old.close().await;
        }
        self.shared.hub.request_keyframe();
        Ok(reply)
    }
}
