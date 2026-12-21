// Shortcut Trainer: a small Rust (Tauri) app that shows the trainer page
// from ../src/index.html in a native Mac window.
//
// Progress sync: the page sends its progress here as JSON text. It is saved in
// iCloud Drive (so every Mac on the same Apple ID sees it) and also kept as a
// local backup on this Mac. If iCloud Drive is off, only the local copy is used.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

const FILE: &str = "progress.json";
const MAX_SIZE: usize = 2_000_000;

fn home() -> Result<PathBuf, String> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| "Couldn't find your home folder".to_string())
}

/// `iCloud Drive/Shortcut Trainer`, if iCloud Drive is turned on.
fn icloud_dir() -> Option<PathBuf> {
    let drive = home().ok()?.join("Library/Mobile Documents/com~apple~CloudDocs");
    if drive.is_dir() {
        Some(drive.join("Shortcut Trainer"))
    } else {
        None
    }
}

/// Local backup: `~/Library/Application Support/com.ivertalyot.shortcuttrainer`.
fn local_dir() -> Result<PathBuf, String> {
    Ok(home()?.join("Library/Application Support/com.ivertalyot.shortcuttrainer"))
}

fn read_in(dir: &Path) -> std::io::Result<Option<String>> {
    match fs::read_to_string(dir.join(FILE)) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// Writes to a temporary file first, then renames it, so a half-written
/// file never replaces good progress.
fn write_in(dir: &Path, data: &str) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    let tmp = dir.join(".progress.json.tmp");
    {
        let mut file = fs::File::create(&tmp)?;
        file.write_all(data.as_bytes())?;
        file.sync_all()?;
    }
    fs::rename(&tmp, dir.join(FILE))
}

fn shown(dir: &Path) -> String {
    dir.join(FILE).display().to_string()
}

/// Returns (saved progress or nothing, "icloud" or "local", file path).
#[tauri::command]
fn load_progress() -> Result<(Option<String>, String, String), String> {
    let local = local_dir()?;
    let local_data = read_in(&local).unwrap_or(None);
    if let Some(cloud) = icloud_dir() {
        if let Ok(cloud_data) = read_in(&cloud) {
            // Nothing in iCloud yet: start from this Mac's backup.
            return Ok((cloud_data.or(local_data), "icloud".into(), shown(&cloud)));
        }
    }
    Ok((local_data, "local".into(), shown(&local)))
}

/// Saves progress locally and, when possible, to iCloud Drive.
/// Returns ("icloud" or "local", file path).
#[tauri::command]
fn save_progress(data: String) -> Result<(String, String), String> {
    if data.len() > MAX_SIZE {
        return Err("Progress data is too large".into());
    }
    let local = local_dir()?;
    let local_result = write_in(&local, &data);
    if let Some(cloud) = icloud_dir() {
        if write_in(&cloud, &data).is_ok() {
            return Ok(("icloud".into(), shown(&cloud)));
        }
    }
    local_result.map_err(|e| format!("Couldn't save progress: {e}"))?;
    Ok(("local".into(), shown(&local)))
}

/// The app's version, from tauri.conf.json.
#[tauri::command]
fn app_version(app: tauri::AppHandle) -> String {
    app.package_info().version.to_string()
}

/// Opens a download link in the default browser. Only this app's own
/// GitHub pages are allowed.
#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    const ALLOWED: &str = "https://github.com/I-vertalyot/Shortcut_Trainer/";
    if !url.starts_with(ALLOWED) || url.contains(char::is_whitespace) {
        return Err("Only Shortcut Trainer's GitHub pages can be opened".into());
    }
    std::process::Command::new("open")
        .arg(&url)
        .spawn()
        .map_err(|e| format!("Couldn't open the browser: {e}"))?;
    Ok(())
}

/// Asks GitHub for a signed update. Returns (version, notes) when there is one.
#[tauri::command]
async fn check_update(app: tauri::AppHandle) -> Result<Option<(String, String)>, String> {
    use tauri_plugin_updater::UpdaterExt;
    let update = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())?;
    Ok(update.map(|u| (u.version.clone(), u.body.clone().unwrap_or_default())))
}

/// Downloads the update, checks its signature, installs it and restarts.
/// Sends "update-progress" events (bytes so far, total bytes) to the page.
#[tauri::command]
async fn install_update(app: tauri::AppHandle) -> Result<(), String> {
    use tauri::Emitter;
    use tauri_plugin_updater::UpdaterExt;
    let Some(update) = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())?
    else {
        return Err("No update is available".into());
    };
    let mut downloaded: u64 = 0;
    let events = app.clone();
    update
        .download_and_install(
            |chunk, total| {
                downloaded += chunk as u64;
                let _ = events.emit("update-progress", (downloaded, total));
            },
            || {},
        )
        .await
        .map_err(|e| e.to_string())?;
    app.restart();
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            load_progress,
            save_progress,
            app_version,
            open_url,
            check_update,
            install_update
        ])
        .run(tauri::generate_context!())
        .expect("error while running Shortcut Trainer");
}
