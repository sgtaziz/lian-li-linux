use crate::daemon_probe;
use anyhow::{ensure, Context, Result};
use lianli_shared::daemon::{
    parse_service_invocation, DaemonInfo, DaemonMode, WriteGuard, GRACEFUL_SHUTDOWN, SERVICE_STOP,
};
use lianli_shared::installation::InstallationContext;
use lianli_shared::ipc::IpcRequest;
use lianli_shared::services::ServiceScope;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::time::{Duration, Instant};

pub fn stop(context: &InstallationContext, invocation: &str) -> Result<()> {
    stop_in_scope(context, ServiceScope::User, invocation)
}

pub fn stop_in_scope(
    context: &InstallationContext,
    scope: ServiceScope,
    invocation: &str,
) -> Result<()> {
    ensure!(
        !matches!(context, InstallationContext::UnsupportedContainer),
        "Unsupported container service context"
    );
    let invocation = parse_service_invocation(invocation).map_err(anyhow::Error::msg)?;
    let path = daemon_probe::socket_path(context, scope)?;
    let deadline = Instant::now() + Duration::from_secs(5);
    let (mut stream, peer) = match daemon_probe::connect(&path, deadline) {
        Ok(connection) => connection,
        Err(error) => {
            if daemon_probe::absent(&error) && finished_wrapper(context, scope, &invocation)? {
                return Ok(());
            }
            return Err(error);
        }
    };
    ensure!(
        peer.uid == unsafe { libc::geteuid() } && peer.pid > 0,
        "Service IPC belongs to another account or invisible process"
    );
    let process = ProcessExit::open(peer.pid)?;
    let info: DaemonInfo = serde_json::from_value(daemon_probe::send_request(
        &mut stream,
        &IpcRequest::GetDaemonInfo,
        deadline,
        64 * 1024,
    )?)?;
    let guard = validate_destination_in_scope(&info, peer.pid, &invocation, scope)?;
    let request = IpcRequest::Guarded {
        guard,
        request: Box::new(IpcRequest::StopService {
            invocation_id: invocation,
        }),
    };
    let response = daemon_probe::send_request(&mut stream, &request, deadline, 64 * 1024)
        .context("Service stop acknowledgement was not received. The request was not retried. Recheck the service before taking another action")?;
    ensure!(
        response
            .get("accepted")
            .and_then(serde_json::Value::as_bool)
            == Some(true),
        "Service stop was not acknowledged"
    );
    process.wait(Instant::now() + Duration::from_secs(90))
        .context("The daemon has not exited. Graceful shutdown may still be running. No forced signal was sent")
}

fn finished_wrapper(
    context: &InstallationContext,
    scope: ServiceScope,
    invocation: &str,
) -> Result<bool> {
    let InstallationContext::Distrobox { name } = context else {
        return Ok(false);
    };
    let route = crate::services::Route::detect(context)?;
    if crate::distrobox_service::inspect(&route, scope)?.as_deref() != Some(name.as_str()) {
        return Ok(false);
    }
    let state = || -> Result<Wrapper> {
        let output = route.output(
            "/usr/bin/systemctl",
            &[
                scope.argument(),
                "--no-pager",
                "--no-ask-password",
                "show",
                "--property=MainPID,ExecMainCode,ExecMainStatus,InvocationID,ActiveState,SubState",
                scope.unit(),
            ],
        )?;
        Ok(if output.status.success() {
            wrapper_state(&output.stdout, invocation)
        } else {
            Wrapper::Unknown
        })
    };
    let pid = match state()? {
        Wrapper::Exited => return Ok(true),
        Wrapper::Unknown => return Ok(false),
        Wrapper::Waiting(pid) => pid,
    };
    if crate::ownership::inspect(context, &route)?
        .owner_pid
        .is_some()
    {
        return Ok(false);
    }
    let process = ProcessExit::open(pid)?;
    if state()? != Wrapper::Waiting(pid) {
        return Ok(false);
    }
    // systemd sends the same SIGTERM after ExecStop; sending it now lets the wrapper wait succeed.
    process.terminate()?;
    process
        .wait(Instant::now() + Duration::from_secs(10))
        .context("The stuck Distrobox wrapper has not exited")?;
    Ok(true)
}

#[derive(Debug, PartialEq)]
enum Wrapper {
    Exited,
    Waiting(i32),
    Unknown,
}

fn wrapper_state(text: &str, invocation: &str) -> Wrapper {
    let mut fields = std::collections::HashMap::new();
    for line in text.lines() {
        let Some((name, value)) = line.split_once('=') else {
            return Wrapper::Unknown;
        };
        if fields.insert(name, value).is_some() {
            return Wrapper::Unknown;
        }
    }
    let field = |name| fields.get(name).copied();
    if field("InvocationID") != Some(invocation)
        || field("ActiveState") != Some("deactivating")
        || field("SubState") != Some("stop")
    {
        return Wrapper::Unknown;
    }
    match (
        field("MainPID"),
        field("ExecMainCode"),
        field("ExecMainStatus"),
    ) {
        (Some("0"), Some("1"), Some("0")) => Wrapper::Exited,
        (Some(pid), Some("0"), Some("0")) => match pid.parse() {
            Ok(pid) if pid > 0 => Wrapper::Waiting(pid),
            _ => Wrapper::Unknown,
        },
        _ => Wrapper::Unknown,
    }
}

fn validate_destination_in_scope(
    info: &DaemonInfo,
    peer_pid: i32,
    invocation: &str,
    scope: ServiceScope,
) -> Result<WriteGuard> {
    ensure!(
        peer_pid > 0 && info.pid == peer_pid as u32,
        "Service IPC identity does not match its process"
    );
    let mode = match scope {
        ServiceScope::User => DaemonMode::User,
        ServiceScope::System => DaemonMode::System,
    };
    ensure!(info.mode == mode && info.service_invocation.as_deref() == Some(invocation),
        "The running daemon does not belong to the requested service mode and invocation. It was not stopped");
    ensure!(
        [GRACEFUL_SHUTDOWN, SERVICE_STOP]
            .iter()
            .all(|capability| info.capabilities.iter().any(|value| value == capability)),
        "Update the daemon before using guarded service shutdown"
    );
    info.write_guard(env!("CARGO_PKG_VERSION"))
        .map_err(anyhow::Error::msg)
}

struct ProcessExit(OwnedFd);

impl ProcessExit {
    fn open(pid: i32) -> Result<Self> {
        ensure!(pid > 0, "Invalid service process ID");
        let descriptor = unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) };
        ensure!(
            descriptor >= 0,
            "Cannot monitor service exit with pidfd_open: {}",
            std::io::Error::last_os_error()
        );
        Ok(Self(unsafe { OwnedFd::from_raw_fd(descriptor as i32) }))
    }

    fn terminate(&self) -> Result<()> {
        let result = unsafe {
            libc::syscall(
                libc::SYS_pidfd_send_signal,
                self.0.as_raw_fd(),
                libc::SIGTERM,
                std::ptr::null::<libc::siginfo_t>(),
                0,
            )
        };
        let error = std::io::Error::last_os_error();
        ensure!(
            result == 0 || error.raw_os_error() == Some(libc::ESRCH),
            "Cannot signal the service process: {error}"
        );
        Ok(())
    }

    fn wait(&self, deadline: Instant) -> Result<()> {
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            ensure!(!remaining.is_zero(), "Service exit verification timed out");
            let mut poll = libc::pollfd {
                fd: self.0.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            };
            let result = unsafe {
                libc::poll(
                    &mut poll,
                    1,
                    remaining.as_millis().clamp(1, i32::MAX as u128) as i32,
                )
            };
            if result > 0 {
                ensure!(
                    poll.revents & (libc::POLLIN | libc::POLLHUP) != 0,
                    "Cannot observe service process exit"
                );
                return Ok(());
            }
            if result < 0
                && std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted
            {
                return Err(std::io::Error::last_os_error().into());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_clean_exited_wrapper_in_the_requested_stop_invocation_is_finished() {
        let source = "MainPID=0\nExecMainCode=1\nExecMainStatus=0\nInvocationID=expected\nActiveState=deactivating\nSubState=stop\n";
        assert_eq!(wrapper_state(source, "expected"), Wrapper::Exited);
        assert_eq!(wrapper_state(source, "another"), Wrapper::Unknown);
        for (before, after) in [
            ("MainPID=0", "MainPID=123"),
            ("ExecMainCode=1", "ExecMainCode=2"),
            ("ExecMainStatus=0", "ExecMainStatus=1"),
            ("SubState=stop", "SubState=running"),
            ("ActiveState=deactivating", "ActiveState=active"),
            ("MainPID=0\n", ""),
        ] {
            assert_eq!(
                wrapper_state(&source.replace(before, after), "expected"),
                Wrapper::Unknown
            );
        }
        assert_eq!(
            wrapper_state(&format!("{source}MainPID=0\n"), "expected"),
            Wrapper::Unknown
        );
    }

    #[test]
    fn a_wrapper_still_entering_the_box_during_its_own_stop_is_waiting() {
        let source = "MainPID=4242\nExecMainCode=0\nExecMainStatus=0\nInvocationID=expected\nActiveState=deactivating\nSubState=stop\n";
        assert_eq!(wrapper_state(source, "expected"), Wrapper::Waiting(4242));
        assert_eq!(wrapper_state(source, "another"), Wrapper::Unknown);
        for (before, after) in [
            ("MainPID=4242", "MainPID=-1"),
            ("MainPID=4242", "MainPID=abc"),
            ("ExecMainStatus=0", "ExecMainStatus=1"),
            ("SubState=stop", "SubState=running"),
            ("ActiveState=deactivating", "ActiveState=active"),
        ] {
            assert_eq!(
                wrapper_state(&source.replace(before, after), "expected"),
                Wrapper::Unknown
            );
        }
    }

    #[test]
    fn terminating_a_monitored_process_waits_for_its_exit() {
        let mut child = std::process::Command::new("/bin/sh")
            .args(["-c", "exec sleep 30"])
            .spawn()
            .unwrap();
        let process = ProcessExit::open(child.id() as i32).unwrap();
        process.terminate().unwrap();
        let result = process.wait(Instant::now() + Duration::from_secs(5));
        child.wait().unwrap();
        result.unwrap();
        process.terminate().unwrap();
    }

    #[test]
    fn stop_refuses_another_invocation_process_scope_or_older_daemon() {
        let validate_destination = |info: &DaemonInfo, pid, invocation: &str| {
            validate_destination_in_scope(info, pid, invocation, ServiceScope::User)
        };
        let invocation = "abcdef0123456789abcdef0123456789";
        let mut info = DaemonInfo {
            version: env!("CARGO_PKG_VERSION").into(),
            protocol_version: lianli_shared::daemon::IPC_PROTOCOL_VERSION,
            instance_id: "test".into(),
            pid: 123,
            mode: DaemonMode::User,
            config_path: "/test/config.json".into(),
            ownership_lock: None,
            service_invocation: Some(invocation.into()),
            service_operation_lock: None,
            capabilities: vec![
                lianli_shared::daemon::GUARDED_WRITES.into(),
                GRACEFUL_SHUTDOWN.into(),
                SERVICE_STOP.into(),
            ],
        };
        let guard = validate_destination(&info, 123, invocation).unwrap();
        assert_eq!(guard.instance_id, "test");
        assert!(validate_destination(&info, 456, invocation).is_err());
        assert!(validate_destination(&info, 123, "other").is_err());
        info.mode = DaemonMode::System;
        assert!(validate_destination(&info, 123, invocation).is_err());
        assert!(
            validate_destination_in_scope(&info, 123, invocation, ServiceScope::System).is_ok()
        );
        assert!(
            validate_destination_in_scope(&info, 456, invocation, ServiceScope::System).is_err()
        );
        assert!(validate_destination_in_scope(&info, 123, "other", ServiceScope::System).is_err());
        info.mode = DaemonMode::User;
        assert!(
            validate_destination_in_scope(&info, 123, invocation, ServiceScope::System).is_err()
        );
        info.service_invocation = None;
        assert!(validate_destination(&info, 123, invocation).is_err());
        info.service_invocation = Some(invocation.into());
        info.capabilities
            .retain(|capability| capability != GRACEFUL_SHUTDOWN);
        assert!(validate_destination(&info, 123, invocation).is_err());
    }

    #[test]
    fn process_exit_wait_is_bounded_and_observes_only_its_process() {
        let own = ProcessExit::open(std::process::id() as i32).unwrap();
        assert!(own.wait(Instant::now() + Duration::from_millis(5)).is_err());
        let mut child = std::process::Command::new("/bin/sh")
            .args(["-c", "exit 0"])
            .spawn()
            .unwrap();
        let process = ProcessExit::open(child.id() as i32).unwrap();
        let result = process.wait(Instant::now() + Duration::from_secs(5));
        child.wait().unwrap();
        result.unwrap();
        assert!(own.wait(Instant::now() + Duration::from_millis(5)).is_err());
    }
}
