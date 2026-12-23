//! Capture through Windows Graphics Capture.

use super::{ClosedSink, Frames, Source, SourceKind};
use crate::i18n::tr;
use std::sync::Arc;
use std::time::Duration;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::UI::WindowsAndMessaging::IsIconic;
use windows_capture::capture::{CaptureControl, Context, GraphicsCaptureApiHandler};
use windows_capture::frame::Frame;
use windows_capture::graphics_capture_api::{GraphicsCaptureApi, InternalCaptureControl};
use windows_capture::monitor::Monitor;
use windows_capture::settings::{
    ColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings,
    GraphicsCaptureItemType, MinimumUpdateIntervalSettings, SecondaryWindowSettings, Settings,
};
use windows_capture::window::Window;

/// Minimum time requested from Windows between two frames. Windows enforces the
/// limit, so the last change on screen is never lost. For 60 it is kept below
/// 16.7 ms so that displays whose refresh rate is not a multiple of 60 do not drop to 48.
fn frame_interval() -> Duration {
    Duration::from_millis(if super::fps() == 60 { 13 } else { 33 })
}

type BoxError = Box<dyn std::error::Error + Send + Sync>;

struct Handler {
    frames: Arc<Frames>,
    on_closed: ClosedSink,
}

impl GraphicsCaptureApiHandler for Handler {
    type Flags = (Arc<Frames>, ClosedSink);
    type Error = BoxError;

    fn new(ctx: Context<Self::Flags>) -> Result<Self, Self::Error> {
        let (frames, on_closed) = ctx.flags;
        Ok(Self { frames, on_closed })
    }

    fn on_frame_arrived(
        &mut self,
        frame: &mut Frame,
        _control: InternalCaptureControl,
    ) -> Result<(), Self::Error> {
        self.frames.store(
            frame.device(),
            frame.device_context(),
            frame.as_raw_texture(),
            (frame.width(), frame.height()),
        )?;
        Ok(())
    }

    fn on_closed(&mut self) -> Result<(), Self::Error> {
        (self.on_closed)();
        Ok(())
    }
}

pub struct Session(CaptureControl<Handler, BoxError>);

impl Session {
    pub fn start(
        source_id: &str,
        frames: Arc<Frames>,
        on_closed: ClosedSink,
    ) -> Result<Self, String> {
        let flags = (frames, on_closed);
        let unknown = || format!("{}: {source_id}", tr("bilinmeyen kaynak", "unknown source"));
        match source_id.split_once(':') {
            Some(("monitor", index)) => {
                let index = index.parse().map_err(|_| unknown())?;
                let monitor = Monitor::from_index(index).map_err(|e| e.to_string())?;
                run(monitor, flags)
            }
            Some(("window", handle)) => {
                let handle: isize = handle.parse().map_err(|_| unknown())?;
                let window = Window::from_raw_hwnd(handle as *mut _);
                if !window.is_valid() {
                    return Err(
                        tr("pencere artık açık değil", "the window is no longer open").into(),
                    );
                }
                run(window, flags)
            }
            _ => Err(unknown()),
        }
    }

    pub fn stop(self) {
        if let Err(error) = self.0.stop() {
            eprintln!("could not stop capture: {error}");
        }
    }
}

fn run<T>(item: T, flags: (Arc<Frames>, ClosedSink)) -> Result<Session, String>
where
    T: TryInto<GraphicsCaptureItemType> + Send + 'static,
{
    // Windows 10 knows neither of these settings and would not start capturing at all.
    // The yellow border shows there, and the encoder drops the extra frames.
    let border = match GraphicsCaptureApi::is_border_settings_supported() {
        Ok(true) => DrawBorderSettings::WithoutBorder,
        _ => DrawBorderSettings::Default,
    };
    let interval = match GraphicsCaptureApi::is_minimum_update_interval_supported() {
        Ok(true) => MinimumUpdateIntervalSettings::Custom(frame_interval()),
        _ => MinimumUpdateIntervalSettings::Default,
    };
    let settings = Settings::new(
        item,
        CursorCaptureSettings::Default,
        border,
        SecondaryWindowSettings::Default,
        interval,
        DirtyRegionSettings::Default,
        ColorFormat::Bgra8,
        flags,
    );
    Handler::start_free_threaded(settings)
        .map(Session)
        .map_err(|e| e.to_string())
}

pub fn list_sources() -> Result<Vec<Source>, String> {
    let mut sources = Vec::new();
    for monitor in Monitor::enumerate().map_err(|e| e.to_string())? {
        let index = monitor.index().map_err(|e| e.to_string())?;
        // Some monitors have no readable name; the device name is shown instead.
        let name = monitor
            .name()
            .or_else(|_| monitor.device_name())
            .unwrap_or_default();
        sources.push(Source {
            id: format!("monitor:{index}"),
            kind: SourceKind::Monitor,
            name: format!("{} {index}: {name}", tr("Ekran", "Screen")),
            detail: format!(
                "{}×{}, {} Hz",
                monitor.width().map_err(|e| e.to_string())?,
                monitor.height().map_err(|e| e.to_string())?,
                monitor.refresh_rate().unwrap_or(0)
            ),
            minimized: false,
        });
    }
    for window in Window::enumerate().map_err(|e| e.to_string())? {
        let title = window.title().unwrap_or_default();
        // Do not list our own window or windows that are not visible.
        if title.trim().is_empty()
            || window.process_id().ok() == Some(std::process::id())
            || is_cloaked(&window)
        {
            continue;
        }
        let handle = window.as_raw_hwnd();
        let minimized = unsafe { IsIconic(HWND(handle)) }.as_bool();
        let detail = if minimized {
            tr(
                "Simge durumunda. Görüntü için pencereyi aç.",
                "Minimized. Open the window to see it.",
            )
            .to_owned()
        } else {
            window.process_name().unwrap_or_default()
        };
        sources.push(Source {
            id: format!("window:{}", handle as isize),
            kind: SourceKind::Window,
            name: title,
            detail,
            minimized,
        });
    }
    Ok(sources)
}

fn is_cloaked(window: &Window) -> bool {
    let mut cloaked = 0u32;
    let result = unsafe {
        DwmGetWindowAttribute(
            HWND(window.as_raw_hwnd()),
            DWMWA_CLOAKED,
            (&raw mut cloaked).cast(),
            size_of::<u32>() as u32,
        )
    };
    result.is_ok() && cloaked != 0
}
