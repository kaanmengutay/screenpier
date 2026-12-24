//! Share sessions. Each one has its own source (screen or window), encoder,
//! address and QR code.

use crate::access::{DeviceInfo, Entry, Permission, Right};
use crate::audio::{self, Output, Sound};
use crate::capture::{self, Frames, Source};
use crate::i18n::tr;
use crate::input::Screen;
use crate::preview;
use crate::server::{Registry, Server, Shared};
use crate::video::{Encoder, Hub};
use qrcode::QrCode;
use qrcode::render::svg;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::State;
use tauri::ipc::Response;

const THUMBNAIL_WIDTH: u32 = 320;
const PREVIEW_WIDTH: u32 = 1280;

struct Running {
    id: u32,
    source_id: String,
    title: String,
    token: String,
    url: String,
    qr_svg: String,
    capture: capture::Session,
    shared: Shared,
    frames: Arc<Frames>,
    _encoder: Encoder,
    /// Frame number and width of the last preview sent to the interface.
    previewed: Arc<Mutex<(u32, u32)>>,
}

pub struct Sessions {
    server: Server,
    registry: Registry,
    running: Mutex<Vec<Running>>,
    next_id: AtomicU32,
}

impl Sessions {
    pub fn new(server: Server, registry: Registry) -> Self {
        Self {
            server,
            registry,
            running: Mutex::default(),
            next_id: AtomicU32::new(1),
        }
    }
}

#[derive(Serialize)]
pub struct SessionInfo {
    id: u32,
    source_id: String,
    title: String,
    url: String,
    qr_svg: String,
    /// Connected devices and devices waiting for approval.
    devices: Vec<DeviceInfo>,
    blocked: Vec<DeviceInfo>,
    history: Vec<Entry>,
    /// Frames captured since the last query.
    frames: u32,
    /// `false` once the source is closed.
    live: bool,
    /// Devices can be allowed to control this source.
    controllable: bool,
    /// Where its sound comes out.
    sound: Output,
    /// `false` if a device asks to be the microphone and the driver for it is missing.
    microphone_ready: bool,
}

fn info(session: &Running) -> SessionInfo {
    let devices = session.shared.access.connected();
    let asked = devices.iter().any(|d| d.microphone == Permission::Asking);
    SessionInfo {
        id: session.id,
        source_id: session.source_id.clone(),
        title: session.title.clone(),
        url: session.url.clone(),
        qr_svg: session.qr_svg.clone(),
        devices,
        blocked: session.shared.access.blocked(),
        history: session.shared.access.history(),
        frames: session.frames.take_count(),
        live: *session.shared.hub.live.borrow(),
        controllable: session.shared.screen.is_some(),
        sound: session.shared.sound.output(),
        microphone_ready: !asked || audio::microphone_ready(),
    }
}

#[tauri::command]
pub fn list_sources() -> Result<Vec<Source>, String> {
    capture::list_sources()
}

/// The random part of the address: selects the session and makes it hard to guess.
fn random_token() -> Result<String, String> {
    let mut secret = [0u8; 12];
    getrandom::fill(&mut secret).map_err(|e| e.to_string())?;
    Ok(secret.iter().map(|b| format!("{b:02x}")).collect())
}

// `async` so that starting and stopping capture does not freeze the UI.
#[tauri::command]
pub async fn create_session(
    source_id: String,
    title: String,
    sessions: State<'_, Sessions>,
) -> Result<SessionInfo, String> {
    let token = random_token()?;
    let url = format!("{}/{token}", sessions.server.base_url()?);
    let qr_svg = QrCode::new(&url)
        .map_err(|e| e.to_string())?
        .render::<svg::Color>()
        .min_dimensions(240, 240)
        .build();

    let hub = Hub::default();
    let waker = hub.clone();
    let frames = Arc::new(Frames::new(move || waker.frame_arrived()));
    let encoder = Encoder::new(hub.clone(), frames.clone());
    let sound = Sound::of(&source_id);
    let closed = (hub.live.clone(), sound.clone());
    let on_closed = Box::new(move || {
        closed.0.send_replace(false);
        closed.1.set_output(Output::Computer);
    });

    hub.live.send_replace(true);
    let capture = capture::Session::start(&source_id, frames.clone(), on_closed)?;

    let shared = Shared {
        hub,
        access: Arc::default(),
        sound,
        screen: Screen::of(&source_id),
    };
    sessions
        .registry
        .write()
        .map_err(|e| e.to_string())?
        .insert(token.clone(), shared.clone());

    let session = Running {
        id: sessions.next_id.fetch_add(1, Ordering::Relaxed),
        source_id,
        title,
        token,
        url,
        qr_svg,
        capture,
        shared,
        frames,
        _encoder: encoder,
        previewed: Arc::default(),
    };
    let result = info(&session);
    sessions
        .running
        .lock()
        .map_err(|e| e.to_string())?
        .push(session);
    Ok(result)
}

/// Thumbnail in the source picker: captures a single frame and stops.
#[tauri::command]
pub async fn source_thumbnail(source_id: String) -> Result<Response, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (sender, receiver) = std::sync::mpsc::channel();
        let frames = Arc::new(Frames::new(move || {
            let _ = sender.send(());
        }));
        let capture = capture::Session::start(&source_id, frames.clone(), Box::new(|| {}))?;
        let arrived = receiver.recv_timeout(Duration::from_millis(700));
        let jpeg = arrived
            .ok()
            .and_then(|()| preview::jpeg(&frames, THUMBNAIL_WIDTH));
        capture.stop();
        Ok(Response::new(jpeg.unwrap_or_default()))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn stop_session(id: u32, sessions: State<'_, Sessions>) -> Result<(), String> {
    let session = {
        let mut running = sessions.running.lock().map_err(|e| e.to_string())?;
        let Some(index) = running.iter().position(|s| s.id == id) else {
            return Ok(());
        };
        running.remove(index)
    };
    // Remove from the registry first: viewers see the state change and learn the session ended.
    sessions
        .registry
        .write()
        .map_err(|e| e.to_string())?
        .remove(&session.token);
    session.shared.hub.live.send_replace(false);
    session.shared.sound.set_output(Output::Computer);
    session.capture.stop();
    Ok(())
}

#[tauri::command]
pub fn list_sessions(sessions: State<'_, Sessions>) -> Result<Vec<SessionInfo>, String> {
    let running = sessions.running.lock().map_err(|e| e.to_string())?;
    Ok(running.iter().map(info).collect())
}

/// Lifts a block; the device is asked about again when it retries.
#[tauri::command]
pub fn unblock_device(
    session_id: u32,
    device_id: u32,
    sessions: State<'_, Sessions>,
) -> Result<(), String> {
    let running = sessions.running.lock().map_err(|e| e.to_string())?;
    if let Some(session) = running.iter().find(|s| s.id == session_id) {
        session.shared.access.unblock(device_id);
    }
    Ok(())
}

/// Disconnects a device without blocking it; it has to be approved again.
#[tauri::command]
pub fn disconnect_device(
    session_id: u32,
    device_id: u32,
    sessions: State<'_, Sessions>,
) -> Result<(), String> {
    let running = sessions.running.lock().map_err(|e| e.to_string())?;
    if let Some(session) = running.iter().find(|s| s.id == session_id) {
        session.shared.access.disconnect(device_id);
    }
    Ok(())
}

/// Allows or blocks a device that waits for approval.
#[tauri::command]
pub fn decide_device(
    session_id: u32,
    device_id: u32,
    allow: bool,
    sessions: State<'_, Sessions>,
) -> Result<(), String> {
    let running = sessions.running.lock().map_err(|e| e.to_string())?;
    if let Some(session) = running.iter().find(|s| s.id == session_id) {
        session.shared.access.decide(device_id, allow);
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Step {
    /// Show the question, as if the device had asked.
    Ask,
    Allow,
    /// Refuse, or take the control back.
    Stop,
}

/// Gives a device a right, or takes it away. Only one device at a time, in all sessions, can
/// control the computer, and only one can be its microphone.
#[tauri::command]
pub fn permit_device(
    session_id: u32,
    device_id: u32,
    right: Right,
    step: Step,
    sessions: State<'_, Sessions>,
) -> Result<(), String> {
    let running = sessions.running.lock().map_err(|e| e.to_string())?;
    let Some(session) = running.iter().find(|s| s.id == session_id) else {
        return Ok(());
    };
    if right == Right::Control && session.shared.screen.is_none() {
        return Ok(());
    }
    let access = &session.shared.access;
    match (step, right) {
        (Step::Stop, _) => access.stop(device_id, right),
        // The choice was made on the computer, so there is nothing left to ask.
        (Step::Ask | Step::Allow, Right::Sound) => {
            let sound = &session.shared.sound;
            let starts = sound.output() == Output::Computer && *session.shared.hub.live.borrow();
            if starts {
                access.share_sound(Some(device_id));
            }
            access.allow(device_id, right);
            if starts {
                sound.set_output(Output::Both);
            }
        }
        (Step::Ask, _) => access.offer(device_id, right),
        (Step::Allow, _) => {
            for other in running.iter().filter(|s| s.id != session_id) {
                other.shared.access.take_back(right);
            }
            access.allow(device_id, right);
        }
    }
    Ok(())
}

/// Chooses where the sound of a session comes out.
#[tauri::command]
pub fn set_sound(
    session_id: u32,
    output: Output,
    sessions: State<'_, Sessions>,
) -> Result<(), String> {
    let running = sessions.running.lock().map_err(|e| e.to_string())?;
    if let Some(session) = running.iter().find(|s| s.id == session_id)
        && *session.shared.hub.live.borrow()
    {
        if session.shared.sound.output() == Output::Computer {
            session.shared.access.share_sound(None);
        }
        session.shared.sound.set_output(output);
    }
    Ok(())
}

#[derive(Serialize)]
pub struct Settings {
    secure: bool,
    /// Empty if HTTPS could not be started.
    fingerprint: Option<String>,
    /// Secure mode cannot be changed while sessions are open.
    locked: bool,
}

#[tauri::command]
pub fn get_settings(sessions: State<'_, Sessions>) -> Result<Settings, String> {
    let running = sessions.running.lock().map_err(|e| e.to_string())?;
    Ok(Settings {
        secure: sessions.server.secure(),
        fingerprint: sessions.server.fingerprint().ok(),
        locked: !running.is_empty(),
    })
}

/// Turns secure mode on or off. Existing connections would stay in the old
/// mode, so sessions have to be closed first.
#[tauri::command]
pub fn set_secure(secure: bool, sessions: State<'_, Sessions>) -> Result<(), String> {
    let running = sessions.running.lock().map_err(|e| e.to_string())?;
    if !running.is_empty() {
        return Err(tr(
            "Önce açık oturumları kapat.",
            "Close the open sessions first.",
        )
        .into());
    }
    sessions.server.set_secure(secure)
}

/// Preview of the session (JPEG), at most `width` pixels wide. Empty if there
/// is no frame yet, or if nothing changed since the last call; `force` sends it
/// anyway.
#[tauri::command]
pub async fn session_preview(
    id: u32,
    width: u32,
    force: bool,
    sessions: State<'_, Sessions>,
) -> Result<Response, String> {
    let found = {
        let running = sessions.running.lock().map_err(|e| e.to_string())?;
        running
            .iter()
            .find(|s| s.id == id)
            .map(|s| (s.frames.clone(), s.previewed.clone()))
    };
    let Some((frames, previewed)) = found else {
        return Ok(Response::new(Vec::new()));
    };
    tauri::async_runtime::spawn_blocking(move || {
        let width = width.clamp(THUMBNAIL_WIDTH, PREVIEW_WIDTH);
        let current = (frames.sequence(), width);
        let mut previewed = previewed.lock().map_err(|e| e.to_string())?;
        if *previewed == current && !force {
            return Ok(Response::new(Vec::new()));
        }
        let jpeg = preview::jpeg(&frames, width).unwrap_or_default();
        if !jpeg.is_empty() {
            *previewed = current;
        }
        Ok(Response::new(jpeg))
    })
    .await
    .map_err(|e| e.to_string())?
}
