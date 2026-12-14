use crate::command_error::CommandError;
use lianli_shared::daemon::{DaemonInfo, DaemonMode};
use lianli_shared::theme3d::{library_folder, user_library};
use lianli_shared::ui_message::UiMessage;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri_plugin_dialog::DialogExt;

static IMPORTING: AtomicBool = AtomicBool::new(false);

struct ImportGuard;

impl Drop for ImportGuard {
    fn drop(&mut self) {
        IMPORTING.store(false, Ordering::Release);
    }
}

fn failed(error: impl std::fmt::Display) -> CommandError {
    let detail = format!("{error:#}");
    CommandError::ui(
        format!("Could not import 3D themes. {detail}"),
        UiMessage::new("gui.themeImport.failed").param("error", detail),
    )
}

fn target() -> Result<(String, PathBuf), CommandError> {
    if crate::service_operations::active() {
        return Err(failed("Wait for the service operation to finish."));
    }
    let data = crate::ipc::request("GetDaemonInfo", Value::Null).map_err(failed)?;
    let info: DaemonInfo = serde_json::from_value(data).map_err(failed)?;
    info.write_guard(env!("CARGO_PKG_VERSION"))
        .map_err(failed)?;
    let library = library_folder(&info.config_path);
    if info.mode != DaemonMode::User || user_library().as_ref() != Some(&library) {
        return Err(failed("Import requires the current user's theme library."));
    }
    Ok((info.instance_id, library))
}

#[tauri::command]
pub async fn import_curve_themes(
    window: tauri::WebviewWindow,
    title: Option<String>,
) -> Result<Option<Value>, CommandError> {
    if window.label() != "main" {
        return Err(failed("Open the theme library in the main window."));
    }
    if IMPORTING.swap(true, Ordering::AcqRel) {
        return Err(failed("A theme import is already in progress."));
    }
    let guard = ImportGuard;
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = guard;
        let before = target()?;
        let title = crate::ui_text(
            title,
            "Select your L-Connect 3 hydroshift-ii-oled-curve folder",
        );
        let Some(selected) = window
            .dialog()
            .file()
            .set_title(&title)
            .blocking_pick_folder()
        else {
            return Ok(None);
        };
        let source = selected.into_path().map_err(failed)?;
        let (instance, library) = target()?;
        if instance != before.0 || library != before.1 {
            return Err(failed(
                "The daemon changed. Refresh the library and try again.",
            ));
        }
        let report = lianli_media::theme_import::import(&source, &library).map_err(failed)?;
        Ok(Some(json!({
            "imported": report.imported,
            "skipped": report.skipped,
            "failed": report.failed,
        })))
    })
    .await
    .map_err(failed)?
}
