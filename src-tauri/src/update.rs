//! Looks for a newer version on GitHub and installs it when the user asks.
//! The updater plugin only accepts installers signed with the key in tauri.conf.json.

use serde::Serialize;
use std::sync::Mutex;
use std::time::Duration;
use tauri::ipc::Channel;
use tauri::{AppHandle, State};
use tauri_plugin_updater::{Update, UpdaterExt};

const CHECK_TIMEOUT: Duration = Duration::from_secs(20);

/// The newer version found by the last check.
#[derive(Default)]
pub struct Found(Mutex<Option<Update>>);

#[derive(Serialize)]
pub struct UpdateInfo {
    version: String,
    notes: String,
}

#[tauri::command]
pub async fn check_update(
    app: AppHandle,
    found: State<'_, Found>,
) -> Result<Option<UpdateInfo>, String> {
    let updater = app.updater().map_err(|e| e.to_string())?;
    let update = tokio::time::timeout(CHECK_TIMEOUT, updater.check())
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    let info = update.as_ref().map(|update| UpdateInfo {
        version: update.version.clone(),
        notes: update.body.clone().unwrap_or_default(),
    });
    *found.0.lock().unwrap() = update;
    Ok(info)
}

/// Downloads the version found last and starts its installer, which ends this process
/// and opens the new version. `progress` receives percentages.
#[tauri::command]
pub async fn install_update(found: State<'_, Found>, progress: Channel<u8>) -> Result<(), String> {
    let update = found.0.lock().unwrap().clone();
    let update = update.ok_or("no update was found")?;
    let mut received = 0;
    let mut reported = 0;
    let on_chunk = |chunk: usize, total: Option<u64>| {
        received += chunk as u64;
        let percent = (received * 100 / total.unwrap_or(u64::MAX).max(1)).min(100) as u8;
        if percent != reported {
            reported = percent;
            let _ = progress.send(percent);
        }
    };
    update
        .download_and_install(on_chunk, crate::audio::restore_speakers)
        .await
        .map_err(|e| e.to_string())
}
