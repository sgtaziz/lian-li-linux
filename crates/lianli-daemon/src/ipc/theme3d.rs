use super::{EventSender, SharedState};
use lianli_shared::ipc::IpcResponse;
use lianli_shared::theme3d::{
    library_folder, list_themes, panel_to_landscape, resolve_manifest, Theme3dImportStatus,
    Theme3dLibrary, Theme3dManifest, Theme3dReadout, Theme3dSettings, Theme3dSlotSummary,
    Theme3dSummary,
};
use lianli_shared::ui_message::UiMessage;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_IMPORT: AtomicU64 = AtomicU64::new(1);

pub fn list(library: &Path, can_import: bool) -> IpcResponse {
    let themes = list_themes(library)
        .into_iter()
        .map(|(folder, manifest)| summarize(folder, manifest))
        .collect();
    IpcResponse::ok(Theme3dLibrary {
        can_import,
        folder: library.to_path_buf(),
        themes,
    })
}

pub fn readouts(library: &Path, settings: &Theme3dSettings) -> IpcResponse {
    let rendered = resolve_manifest(library, settings).and_then(|theme_json| {
        Ok(lianli_media::theme3d::render_readouts(
            &theme_json,
            settings,
        )?)
    });
    match rendered {
        Ok(readouts) => IpcResponse::ok(
            readouts
                .into_iter()
                .map(|readout| Theme3dReadout {
                    image_png_base64: super::server::base64_encode(&readout.png),
                    size: readout.size,
                    anchor: readout.anchor,
                    min: readout.min,
                    max: readout.max,
                })
                .collect::<Vec<_>>(),
        ),
        Err(error) => {
            tracing::warn!(
                "Drawing the readouts of 3D theme {} failed: {error:#}",
                settings.theme
            );
            IpcResponse::from_error(&error)
        }
    }
}

pub fn owner_only() -> IpcResponse {
    IpcResponse::error_ui(
        "Only the account running this daemon can import 3D themes. Import them with the user service, then switch services.",
        UiMessage::new("daemon.theme3d.importOwnerOnly"),
    )
}

pub fn import_status(state: &SharedState) -> IpcResponse {
    let job = state.lock().theme3d_import.clone();
    let status = job.lock().clone();
    IpcResponse::ok(&status)
}

pub fn start_import(state: &SharedState, tx: EventSender, source: PathBuf) -> IpcResponse {
    if !source.is_absolute() {
        return IpcResponse::error_ui(
            "Choose an absolute theme folder path",
            UiMessage::new("daemon.theme3d.importPathInvalid"),
        );
    }
    let (job, control, library, instance) = {
        let state = state.lock();
        (
            state.theme3d_import.clone(),
            state.theme3d_import_control.next_asset(),
            library_folder(&state.config_path),
            state.info.instance_id.clone(),
        )
    };
    if control.check().is_err() {
        return IpcResponse::error_ui(
            "The daemon is stopping. 3D theme import is unavailable",
            UiMessage::new("daemon.theme3d.importStopping"),
        );
    }
    let initial = {
        let mut current = job.lock();
        if current.as_ref().is_some_and(|status| !status.finished) {
            return IpcResponse::error_ui(
                "A 3D theme import is already running. Wait for it to finish.",
                UiMessage::new("daemon.theme3d.importRunning"),
            );
        }
        let status = Theme3dImportStatus {
            operation_id: format!("{instance}:{}", NEXT_IMPORT.fetch_add(1, Ordering::Relaxed)),
            finished: false,
            imported: 0,
            skipped: 0,
            failed: 0,
            error: None,
            error_ui: None,
        };
        *current = Some(status.clone());
        status
    };
    let worker_job = job.clone();
    // Detached like catalog installs; shutdown cancels FFmpeg through the shared control.
    let spawned = std::thread::Builder::new()
        .name("theme3d-import".into())
        .spawn(move || {
            let _permit = tx;
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                lianli_media::theme_import::import(&source, &library, &control)
            }))
            .unwrap_or_else(|_| Err(anyhow::anyhow!("the import worker stopped unexpectedly")));
            finish(&worker_job, result);
        });
    match spawned {
        Ok(_) => IpcResponse::ok(&initial),
        Err(error) => {
            finish(&job, Err(error.into()));
            import_status(state)
        }
    }
}

fn finish(
    job: &parking_lot::Mutex<Option<Theme3dImportStatus>>,
    result: anyhow::Result<lianli_media::theme_import::ImportReport>,
) {
    let mut current = job.lock();
    let Some(status) = current.as_mut() else {
        return;
    };
    status.finished = true;
    match result {
        Ok(report) => {
            status.imported = report.imported;
            status.skipped = report.skipped;
            status.failed = report.failed;
        }
        Err(error) => {
            let detail: String = format!("{error:#}").chars().take(2048).collect();
            tracing::warn!("3D theme import failed: {detail}");
            status.error = Some(format!("Could not import 3D themes. {detail}"));
            status.error_ui =
                Some(UiMessage::new("daemon.theme3d.importFailed").param("error", detail));
        }
    }
}

fn summarize(folder: PathBuf, manifest: Theme3dManifest) -> Theme3dSummary {
    let preview_jpeg_base64 =
        lianli_shared::theme3d::read_regular(&folder.join(&manifest.preview), 96 * 1024)
            .map(|bytes| super::server::base64_encode(&bytes))
            .unwrap_or_default();
    Theme3dSummary {
        theme_json: folder.join("theme.json"),
        video_mp4: folder.join(&manifest.video_mp4),
        id: manifest.id,
        name: manifest.name,
        labels: manifest.labels,
        slots: manifest
            .slots
            .iter()
            .map(|slot| Theme3dSlotSummary {
                metric: slot.metric.clone(),
                has_bar: slot.bar.is_some(),
                position: Some(panel_to_landscape(slot.label_center)),
            })
            .collect(),
        preview_jpeg_base64,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn import_runs_off_the_request_thread_and_reports_keyed_failures() {
        let root = tempfile::tempdir().unwrap();
        let state = std::sync::Arc::new(parking_lot::Mutex::new(crate::ipc::DaemonState::new(
            root.path().join("config.json"),
        )));
        let sender = || EventSender::from(std::sync::mpsc::channel().0);
        assert!(matches!(
            start_import(&state, sender(), "relative".into()),
            IpcResponse::Error { ui: Some(ui), .. } if ui.key == "daemon.theme3d.importPathInvalid"
        ));

        let IpcResponse::Ok { data } = start_import(&state, sender(), root.path().into()) else {
            panic!("expected the import to start");
        };
        let operation = data["operation_id"].clone();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let finished = loop {
            let IpcResponse::Ok { data } = import_status(&state) else {
                panic!("status is always readable");
            };
            if data["finished"] == true {
                break data;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "import never finished"
            );
            std::thread::sleep(std::time::Duration::from_millis(10));
        };
        assert_eq!(finished["operation_id"], operation);
        assert_eq!(finished["error_ui"]["key"], "daemon.theme3d.importFailed");
        assert!(!library_folder(&root.path().join("config.json")).exists());

        state.lock().theme3d_import_control.cancel();
        assert!(matches!(
            start_import(&state, sender(), root.path().into()),
            IpcResponse::Error { ui: Some(ui), .. } if ui.key == "daemon.theme3d.importStopping"
        ));
    }

    #[test]
    fn import_start_is_guarded_but_status_is_read_only() {
        use lianli_shared::ipc::IpcRequest;
        assert!(!IpcRequest::StartTheme3dImport {
            source: "/themes".into()
        }
        .is_read_only());
        assert!(IpcRequest::GetTheme3dImportStatus.is_read_only());
    }

    const MANIFEST: &str = r#"{"version":1,"id":"3D9tech","name":"3D9tech","fps":25.0,"video":"video.h264",
      "video_mp4":"video.mp4","preview":"preview.jpg","hide_ranges":[[150,308]],
      "labels":["CPULOAD","CPUTEMP"],"units":["PERCENT","C"],
      "slots":[{"metric":"CPULOAD","label_center":[940,349],"value_center":[860,349],"unit_center":[770,349]}]}"#;

    #[test]
    fn list_returns_library_and_empty_when_missing() {
        let config = tempfile::tempdir().unwrap();
        let library = library_folder(&config.path().join("config.json"));
        assert_eq!(library, config.path().join("3d-themes"));
        let expected_folder = serde_json::json!(library);
        let empty = list(&library, false);
        assert!(matches!(&empty, IpcResponse::Ok { data }
            if data == &serde_json::json!({"folder": expected_folder, "themes": [], "can_import": false})));

        let folder = library.join("3D9tech");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("theme.json"), MANIFEST).unwrap();
        std::fs::write(folder.join("preview.jpg"), b"\xff\xd8x").unwrap();

        let IpcResponse::Ok { data } = list(&library, false) else {
            panic!("expected ok");
        };
        assert_eq!(data["folder"], expected_folder);
        let summaries = data["themes"].as_array().unwrap();
        assert_eq!(summaries.len(), 1);
        let summary = &summaries[0];
        assert_eq!(summary["id"], "3D9tech");
        assert_eq!(summary["preview_jpeg_base64"], "/9h4");
        assert!(summary["theme_json"]
            .as_str()
            .unwrap()
            .ends_with("3D9tech/theme.json"));
        assert!(summary["video_mp4"]
            .as_str()
            .unwrap()
            .ends_with("3D9tech/video.mp4"));
        assert_eq!(summary["slots"][0]["metric"], "CPULOAD");
        assert_eq!(summary["slots"][0]["has_bar"], false);
        assert_eq!(
            summary["slots"][0]["position"],
            serde_json::json!([349, 139])
        );
    }
}
