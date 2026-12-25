use super::SharedState;
use crate::state_backups::{self, Locations};
use lianli_shared::backups::BackupTarget;
use lianli_shared::config::AppConfig;
use lianli_shared::ipc::IpcResponse;
use lianli_shared::ui_message::{UiError, UiMessage};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

static RUNNING: AtomicBool = AtomicBool::new(false);
struct Running;
impl Drop for Running {
    fn drop(&mut self) {
        RUNNING.store(false, Ordering::Release);
    }
}

pub enum Operation {
    List,
    Preview {
        target: BackupTarget,
        preserved: bool,
    },
    Restore {
        target: BackupTarget,
        sha256: String,
    },
    Delete {
        target: BackupTarget,
        preserved: bool,
        sha256: String,
    },
}

pub fn run(state: &SharedState, operation: Operation, tx: super::EventSender) -> IpcResponse {
    if RUNNING
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return IpcResponse::error_ui(
            "A backup operation is already running. Try again shortly.",
            UiMessage::new("daemon.backups.alreadyRunning"),
        );
    }
    let running = Running;
    let locations = {
        let state = state.lock();
        Locations {
            config: state.config_path.clone(),
            templates: state.templates_path(),
            presets: state.presets_path.clone(),
        }
    };
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);
    let shared = state.clone();
    if let Err(error) = std::thread::Builder::new()
        .name("state-backup".into())
        .spawn(move || {
            let _running = running;
            let result = match operation {
                Operation::Restore { target, sha256 } => restore(&shared, &locations, target, &sha256)
                    .and_then(|()| {
                        tx.send(crate::service::DaemonEvent::IpcUpdate).map_err(|_| UiError::new(UiMessage::new("daemon.backups.reloadNotConfirmed"), "Backup was restored on disk, but the daemon stopped before reload. Reconnect and review settings"))?;
                        Ok(IpcResponse::ok(serde_json::json!(null)))
                    }),
                Operation::Preview { target, preserved } => {
                    let result = if preserved { state_backups::preview_record(&locations, target, true) }
                        else { state_backups::preview(&locations, target) };
                    result.map(|preview| IpcResponse::ok(&preview))
                }
                Operation::Delete { target, preserved, sha256 } => state_backups::delete(&locations, target, preserved, &sha256)
                    .map(|()| IpcResponse::ok(serde_json::json!(null))),
                Operation::List => state_backups::list(&locations).map(|entries| IpcResponse::ok(&entries)),
            };
            drop(tx);
            let _ = sender
                .send(result.unwrap_or_else(|error| IpcResponse::from_error(&error)));
        })
    {
        return IpcResponse::error_ui(
            format!("Could not start backup worker: {error}"),
            UiMessage::new("daemon.backups.workerStartFailed").param("error", error),
        );
    }
    // A stalled operation retains its worker and write permit after the IPC deadline.
    receiver.recv_timeout(Duration::from_secs(3)).unwrap_or_else(|_| IpcResponse::error_ui("Backup operation did not finish within three seconds and may still complete. Check state storage and reconnect to review settings before retrying", UiMessage::new("daemon.backups.unconfirmed")))
}

fn restore(
    shared: &SharedState,
    locations: &Locations,
    target: BackupTarget,
    sha256: &str,
) -> anyhow::Result<()> {
    if target != BackupTarget::Configuration {
        return state_backups::restore(locations, target, sha256);
    }
    let mut state = shared.lock();
    state_backups::restore(locations, target, sha256)?;
    if let Ok((config, _)) = AppConfig::load(&locations.config) {
        state.store_ipc_config(config);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configuration_restore_replaces_the_in_memory_config() {
        let root = tempfile::tempdir().unwrap();
        let config_path = root.path().join("config.json");
        std::fs::write(&config_path, b"{\"default_fps\":30}").unwrap();
        let shared: SharedState = std::sync::Arc::new(parking_lot::Mutex::new(
            super::super::DaemonState::new(config_path.clone()),
        ));
        shared
            .lock()
            .store_ipc_config(AppConfig::load(&config_path).unwrap().0);
        let revision = shared.lock().config_revision;
        std::fs::write(
            crate::persistence::backup_path(&config_path),
            b"{\"default_fps\":20}",
        )
        .unwrap();
        let locations = Locations {
            config: config_path,
            templates: root.path().join("lcd_templates.json"),
            presets: root.path().join("rgb_presets.json"),
        };
        let review = state_backups::preview(&locations, BackupTarget::Configuration).unwrap();
        restore(
            &shared,
            &locations,
            BackupTarget::Configuration,
            &review.sha256,
        )
        .unwrap();
        let state = shared.lock();
        assert_eq!(state.config.as_ref().unwrap().default_fps, 20.0);
        assert_ne!(state.config_revision, revision);
    }
}
