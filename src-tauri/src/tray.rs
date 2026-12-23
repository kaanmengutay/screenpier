//! System tray: opens or quits the app while the window is hidden.

use crate::i18n::tr;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle, Emitter, Manager, UserAttentionType, WebviewWindow, Window, Wry};

/// Menu items whose labels change with the language.
struct Items {
    open: MenuItem<Wry>,
    quit: MenuItem<Wry>,
}

fn open_label() -> &'static str {
    tr("ScreenPier'i aç", "Open ScreenPier")
}

fn quit_label() -> &'static str {
    tr("Çıkış", "Quit")
}

pub fn relabel(app: &AppHandle) -> tauri::Result<()> {
    if let Some(items) = app.try_state::<Items>() {
        items.open.set_text(open_label())?;
        items.quit.set_text(quit_label())?;
    }
    Ok(())
}

/// Hides the window to the tray. Sharing goes on, but the interface rests.
#[tauri::command]
pub fn hide_window(window: WebviewWindow) -> Result<(), String> {
    window.hide().map_err(|e| e.to_string())?;
    rest(&window, true);
    Ok(())
}

/// Rests while the window is minimized to the taskbar.
pub fn follow_minimize(window: &Window) {
    if let Some(webview) = window.get_webview_window(window.label())
        && let Ok(minimized) = window.is_minimized()
    {
        // A window hidden in the tray keeps resting.
        rest(&webview, minimized || !window.is_visible().unwrap_or(true));
    }
}

/// Flashes the taskbar button without bringing the window forward.
pub fn alert(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.request_user_attention(Some(UserAttentionType::Critical));
    }
}

/// WebView2 does not notice that its window is hidden. Once told, it stops
/// drawing, gives memory back and the page gets a `visibilitychange` event.
#[cfg(windows)]
fn rest(window: &WebviewWindow, resting: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
        ICoreWebView2_19,
    };
    use windows::core::Interface;
    // Resizing the window asks for the same state over and over.
    static RESTING: AtomicBool = AtomicBool::new(false);
    if RESTING.swap(resting, Ordering::Relaxed) == resting {
        return;
    }
    let _ = window.with_webview(move |webview| unsafe {
        let controller = webview.controller();
        let _ = controller.SetIsVisible(!resting);
        // Older WebView2 versions do not have this setting.
        if let Ok(core) = controller.CoreWebView2()
            && let Ok(core) = core.cast::<ICoreWebView2_19>()
        {
            let _ = core.SetMemoryUsageTargetLevel(if resting {
                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
            } else {
                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
            });
        }
    });
}

#[cfg(not(windows))]
fn rest(_window: &WebviewWindow, _resting: bool) {}

pub fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        rest(&window, false);
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

pub fn create(app: &App) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", open_label(), true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", quit_label(), true, None::<&str>)?;
    let mut tray = TrayIconBuilder::new()
        .tooltip("ScreenPier")
        .menu(&Menu::with_items(app, &[&open, &quit])?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show(app),
            // If a device is connected the UI asks first, then quits the app.
            "quit" => {
                show(app);
                let _ = app.emit("quit-requested", ());
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    app.manage(Items { open, quit });
    Ok(())
}
