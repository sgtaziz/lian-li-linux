//! HydroShift II OLED Curve screen motor IPC handlers.
//!
//! Screen movements are relative and the firmware reports no position.
//! The daemon binds the last estimate to the USB connection in
//! `hs2-screen-position.json` next to the config.
//!
//! The firmware accepts a move at once and never reports when it ends, so a job
//! keeps the screen marked as moving until a generous estimate of that time.
//! The file is absent during travel, and stays absent if the move fails or
//! the system suspends, so an interrupted move asks for calibration instead of
//! trusting a position the screen may never have reached.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{ensure, Result};
use lianli_devices::winusb::hs2_oled_led::motor::{
    calibration_moves, plan as motor_plan, travel_time, Move, EXCHANGE_TIMEOUT,
    HEIGHT_DEFAULT_STEPS, HEIGHT_MAX_STEPS, TILT_MAX_DEGREES, TILT_MAX_STEPS,
    TILT_STEPS_PER_DEGREE,
};
use lianli_devices::winusb::hs2_oled_led::{screen_motor, Hs2OledLedController};
use lianli_shared::ipc::{IpcResponse, ScreenWaypoint};
use lianli_shared::ui_message::{UiError, UiMessage, UiText};
use parking_lot::{Condvar, Mutex};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tracing::{info, warn};

use crate::ipc::{EventSender, SharedState};
use crate::pidlock::OwnerChange;
use crate::service::suspend::ResumeWatch;

const BUSY_RETRY: Duration = Duration::from_millis(500);
const BUSY_TIMEOUT: Duration = Duration::from_secs(25);
const POSITION_FILE: &str = "hs2-screen-position.json";

#[derive(Serialize)]
struct Sequence {
    #[serde(skip)]
    device_id: String,
    run_id: String,
    step: usize,
    total: usize,
    phase: &'static str,
    cancel_requested: bool,
}

#[derive(Default)]
struct JobState {
    owners: Option<OwnerChange>,
    moving: bool,
    generation: u64,
    // Only the first open in a fresh daemon can inherit the stored position.
    calibrated_controller: u64,
    stopping: bool,
    exchanging: bool,
    last_error: Option<UiText>,
    sequence: Option<Sequence>,
}

/// Only one position file exists. All motor operations share this claim,
/// including a sequence's holds and the time taken to save each position.
#[derive(Default)]
pub(crate) struct ScreenJobs {
    state: Mutex<JobState>,
    changed: Condvar,
}

impl ScreenJobs {
    fn verify_owner(&self) -> Result<(), IpcResponse> {
        if self.state.lock().owners.is_none() {
            return Err(IpcResponse::error_ui(
                "Cannot verify the last hardware owner. Restart the daemon before moving the screen.",
                UiMessage::new("daemon.screenMotor.ownerUnknown"),
            ));
        }
        Ok(())
    }

    pub(crate) fn set_owners(&self, owners: Option<OwnerChange>) {
        self.state.lock().owners = owners;
    }

    pub(crate) fn shutdown(&self) {
        let mut state = self.state.lock();
        state.stopping = true;
        self.changed.notify_all();
        let deadline = Instant::now() + EXCHANGE_TIMEOUT;
        while state.exchanging {
            if self.changed.wait_until(&mut state, deadline).timed_out() && state.exchanging {
                warn!("Timed out waiting for the screen motor reply");
                break;
            }
        }
    }

    fn begin_exchange(&self) -> Result<Exchange<'_>> {
        let mut state = self.state.lock();
        ensure!(!state.stopping, shutting_down());
        debug_assert!(!state.exchanging);
        state.exchanging = true;
        Ok(Exchange(self))
    }

    fn cancel(&self, device_id: &str, run_id: &str) -> bool {
        let mut state = self.state.lock();
        let Some(sequence) = &mut state.sequence else {
            return false;
        };
        if sequence.device_id != device_id || sequence.run_id != run_id {
            return false;
        }
        sequence.cancel_requested = true;
        self.changed.notify_all();
        true
    }

    /// Cancellation wakes a hold or first-axis retry, never a settling motor
    /// or the second axis after the first has started.
    fn wait_until(&self, deadline: Instant, cancellable: bool) -> Result<()> {
        let mut state = self.state.lock();
        loop {
            ensure!(!state.stopping, shutting_down());
            if cancellable && state.sequence.as_ref().is_some_and(|s| s.cancel_requested) {
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Ok(());
            }
            self.changed.wait_until(&mut state, deadline);
        }
    }
}

/// Only the current request/reply pair needs to drain during shutdown.
struct Exchange<'a>(&'a ScreenJobs);

impl Drop for Exchange<'_> {
    fn drop(&mut self) {
        self.0.state.lock().exchanging = false;
        self.0.changed.notify_all();
    }
}

/// Exclusive use of the screen motors, released when dropped.
struct Claim(Arc<ScreenJobs>);

impl Claim {
    fn take(jobs: &Arc<ScreenJobs>) -> Option<Self> {
        let mut state = jobs.state.lock();
        if state.moving || state.stopping {
            return None;
        }
        state.moving = true;
        state.generation += 1;
        Some(Self(jobs.clone()))
    }

    fn start_sequence(&self, instance: &str, device_id: String, total: usize) -> String {
        let mut state = self.0.state.lock();
        let run_id = format!("{instance}-{}", state.generation);
        state.sequence = Some(Sequence {
            device_id,
            run_id: run_id.clone(),
            step: 1,
            total,
            phase: "moving",
            cancel_requested: false,
        });
        run_id
    }

    fn position(
        &self,
        path: &PositionFile,
        controller: u64,
        expected: (u32, u32),
    ) -> Result<Position, IpcResponse> {
        let current = load(path)
            .filter(|_| self.0.state.lock().calibrated_controller == controller)
            .ok_or_else(|| {
                IpcResponse::error_ui(
                    "The screen position is unknown. Calibrate first.",
                    UiMessage::new("daemon.screenMotor.unknown"),
                )
            })?;
        if expected != (current.tilt_steps, current.height_steps) {
            return Err(IpcResponse::error_ui(
                "The screen position changed. Check the starting position again.",
                UiMessage::new("daemon.screenMotor.changed"),
            ));
        }
        Ok(current)
    }
}

impl Drop for Claim {
    fn drop(&mut self) {
        let mut state = self.0.state.lock();
        state.sequence = None;
        state.moving = false;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Position {
    tilt_steps: u32,
    height_steps: u32,
}

impl Position {
    fn in_range(&self) -> bool {
        self.tilt_steps <= TILT_MAX_STEPS && self.height_steps <= HEIGHT_MAX_STEPS
    }
}

const CALIBRATED: Position = Position {
    tilt_steps: 0,
    height_steps: HEIGHT_DEFAULT_STEPS,
};

fn angle_to_steps(degrees: f32) -> u32 {
    (degrees.clamp(0.0, TILT_MAX_DEGREES) * TILT_STEPS_PER_DEGREE).round() as u32
}

fn percent_to_steps(percent: f32) -> u32 {
    (percent.clamp(0.0, 100.0) / 100.0 * HEIGHT_MAX_STEPS as f32).round() as u32
}

fn steps_to_percent(steps: u32) -> f32 {
    (steps as f32 / HEIGHT_MAX_STEPS as f32 * 1000.0).round() / 10.0
}

fn plan(from: Position, to: Position) -> Vec<Move> {
    motor_plan(
        (from.tilt_steps, from.height_steps),
        (to.tilt_steps, to.height_steps),
    )
}

/// When each motor should have stopped. The motors run concurrently, and a
/// motor accepts a move only after finishing its previous one, so an accepted
/// move replaces that motor's estimate. A move that may not have been accepted
/// can only extend it, because the motor may still be running the previous one.
#[derive(Default)]
struct Travel(Vec<(u8, Instant)>);

impl Travel {
    fn accepted(&mut self, mv: Move, at: Instant) {
        self.0.retain(|&(motor, _)| motor != mv.motor());
        self.0.push((mv.motor(), at + travel_time(mv)));
    }

    fn possibly_accepted(&mut self, mv: Move, at: Instant) {
        let end = at + travel_time(mv);
        match self.0.iter_mut().find(|(motor, _)| *motor == mv.motor()) {
            Some((_, current)) => *current = (*current).max(end),
            None => self.0.push((mv.motor(), end)),
        }
    }

    fn end(&self) -> Option<Instant> {
        self.0.iter().map(|&(_, end)| end).max()
    }
}

struct PositionFile {
    path: PathBuf,
    binding: String,
    previous: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct SavedPosition {
    binding: String,
    position: Position,
}

fn position_file(state: &SharedState, ctrl: &Hs2OledLedController) -> PositionFile {
    let state = state.lock();
    let path = state.config_path.with_file_name(POSITION_FILE);
    let owners = state.screen_jobs.state.lock().owners.clone();
    PositionFile::new(
        path,
        ctrl.motor_connection(),
        &state.info.instance_id,
        owners.as_ref(),
    )
}

impl PositionFile {
    fn new(
        path: PathBuf,
        connection: Option<&str>,
        instance: &str,
        owners: Option<&OwnerChange>,
    ) -> Self {
        let fingerprint = |identity: String| format!("{:x}", Sha256::digest(identity));
        // A different owner may have moved the same attachment using a separate config.
        let (binding, previous) = match (connection, owners) {
            (Some(id), Some(owners)) => (
                fingerprint(format!("usb:{id}:{}", owners.current)),
                Some(fingerprint(format!("usb:{id}:{}", owners.previous))),
            ),
            _ => (fingerprint(format!("daemon:{instance}")), None),
        };
        Self {
            path,
            binding,
            previous,
        }
    }
}

fn load(file: &PositionFile) -> Option<Position> {
    let saved: SavedPosition = serde_json::from_slice(&std::fs::read(&file.path).ok()?).ok()?;
    let matches = saved.binding == file.binding || file.previous.as_ref() == Some(&saved.binding);
    (matches && saved.position.in_range()).then_some(saved.position)
}

/// Removes the stored position and syncs its directory, so that a crash or a
/// power cut while the screen moves cannot bring back a position it has left.
fn forget(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(clear_failed(e).into()),
        _ => {
            let parent = path
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
                .unwrap_or(Path::new("."));
            std::fs::File::open(parent)
                .and_then(|directory| directory.sync_all())
                .map_err(|e| clear_failed(e).into())
        }
    }
}

fn save(file: &PositionFile, position: Position) -> Result<()> {
    let path = &file.path;
    let saved = SavedPosition {
        binding: file.binding.clone(),
        position,
    };
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(&saved)?)
        .and_then(|()| std::fs::rename(&tmp, path))
        .map_err(|e| {
            UiError::new(
                UiMessage::new("daemon.screenMotor.saveFailed").param("error", &e),
                format!("Saving the screen position: {e}"),
            )
            .into()
        })
}

/// No packet was sent or every reply confirmed the firmware dropped it.
#[derive(Debug)]
enum NotSent {
    StayedBusy(u8),
    Cancelled,
}

impl std::fmt::Display for NotSent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StayedBusy(motor) => write!(
                f,
                "Screen motor {motor} stayed busy for {}s",
                BUSY_TIMEOUT.as_secs()
            ),
            Self::Cancelled => f.write_str("Screen sequence cancelled before movement"),
        }
    }
}

impl std::error::Error for NotSent {}

/// Keep the original controller generation without keeping the USB device
/// open during a wait. Reconnecting under the same id must not resume a job.
struct Session {
    controller: u64,
    resume: ResumeWatch,
}

impl Session {
    fn new(controller: Arc<Hs2OledLedController>) -> Self {
        Self {
            controller: controller.motor_generation(),
            resume: ResumeWatch::new(),
        }
    }

    fn check(&mut self, jobs: &ScreenJobs) -> Result<Arc<Hs2OledLedController>> {
        let (_, ctrl) = screen_motor(None)
            .filter(|(_, ctrl)| self.controller == ctrl.motor_generation())
            .ok_or_else(|| {
                UiError::new(
                    UiMessage::new("daemon.screenMotor.disconnected"),
                    "The screen controller disconnected, changed or is no longer unique.",
                )
            })?;
        ensure!(
            !jobs.state.lock().stopping && !lianli_transport::usb::shutting_down(),
            shutting_down()
        );
        ensure!(
            !self.resume.resumed(),
            UiError::new(UiMessage::new("daemon.screenMotor.suspended"), "The system suspended during the screen operation. Check the position before continuing.")
        );
        Ok(ctrl)
    }
}

fn check_cancel(jobs: &ScreenJobs, first_axis: bool) -> Result<()> {
    if first_axis
        && jobs
            .state
            .lock()
            .sequence
            .as_ref()
            .is_some_and(|s| s.cancel_requested)
    {
        return Err(NotSent::Cancelled.into());
    }
    Ok(())
}

fn retry_busy(
    jobs: &ScreenJobs,
    motor: u8,
    first_axis: bool,
    mut send: impl FnMut() -> Result<u8>,
) -> Result<()> {
    let deadline = Instant::now() + BUSY_TIMEOUT;
    loop {
        check_cancel(jobs, first_axis)?;
        if send()? == 0 {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(NotSent::StayedBusy(motor).into());
        }
        jobs.wait_until(Instant::now() + BUSY_RETRY, first_axis)?;
    }
}

/// Sends `moves` until one fails and returns when the screen should stop,
/// along with the failure. Unless its motor stayed busy, a failed move may
/// have reached the firmware, so it counts as running from when it failed.
fn send_moves(
    moves: &[Move],
    mut send_one: impl FnMut(Move) -> Result<()>,
) -> (Option<Instant>, Result<()>) {
    let mut travel = Travel::default();
    let sent = moves.iter().try_for_each(|&mv| {
        let result = send_one(mv);
        match &result {
            Ok(()) => travel.accepted(mv, Instant::now()),
            Err(e) if e.is::<NotSent>() => {}
            Err(_) => travel.possibly_accepted(mv, Instant::now()),
        }
        result
    });
    (travel.end(), sent)
}

/// Sends `moves`, then sleeps until the screen should have stopped. It sleeps
/// after a failed send too, because the moves sent before it keep running and
/// the failed one may have started.
fn drive(session: &mut Session, jobs: &ScreenJobs, moves: &[Move]) -> Result<()> {
    let mut first_axis = true;
    let (end, sent) = send_moves(moves, |mv| {
        retry_busy(jobs, mv.motor(), first_axis, || {
            let ctrl = session.check(jobs)?;
            ctrl.set_motor_checked(mv, || {
                // RGB or pump I/O may have held the LED lock across suspend.
                session.check(jobs)?;
                check_cancel(jobs, first_axis)?;
                jobs.begin_exchange()
            })
        })?;
        first_axis = false;
        Ok(())
    });
    if let Some(end) = end {
        jobs.wait_until(end, false)?;
    }
    sent?;
    session.check(jobs)?;
    Ok(())
}

/// Moves the screen with `drive` and stores `target` once `drive` returns.
/// Until then the stored position is unknown, and a failure or a suspend
/// leaves it unknown.
fn track(path: &PositionFile, target: Position, drive: impl FnOnce() -> Result<()>) -> Result<()> {
    let mut resume = ResumeWatch::new();
    forget(&path.path)?;
    let moved = drive();
    ensure!(
        !resume.resumed(),
        UiError::new(
            UiMessage::new("daemon.screenMotor.lostPosition"),
            "The system suspended while the screen was moving. The position is unknown."
        )
    );
    moved?;
    save(path, target)
}

fn shutting_down() -> UiError {
    UiError::new(
        UiMessage::new("daemon.screenMotor.stopping"),
        "The daemon is shutting down.",
    )
}

fn clear_failed(error: std::io::Error) -> UiError {
    UiError::new(
        UiMessage::new("daemon.screenMotor.clearFailed").param("error", &error),
        format!("Clearing the screen position: {error}"),
    )
}

fn motor_error(error: &anyhow::Error) -> UiText {
    let mut text = UiText::from_error(error);
    if text.ui.is_none() {
        text.ui = Some(match error.downcast_ref::<NotSent>() {
            Some(NotSent::StayedBusy(motor)) => UiMessage::new("daemon.screenMotor.stayedBusy")
                .param("motor", motor)
                .param("seconds", BUSY_TIMEOUT.as_secs()),
            _ => UiMessage::new("daemon.screenMotor.failed").param("error", &text.english),
        });
    }
    text
}

fn find(device_id: Option<String>) -> Result<(String, Arc<Hs2OledLedController>), IpcResponse> {
    // Even an explicit id cannot disambiguate a position saved for another screen.
    let found = screen_motor(None).ok_or_else(|| {
        IpcResponse::error_ui(
            "Connect exactly one HydroShift II OLED Curve LED controller.",
            UiMessage::new("daemon.screenMotor.controller"),
        )
    })?;
    if device_id.is_some_and(|id| id != found.0) {
        return Err(IpcResponse::error_ui(
            "The selected screen is no longer connected.",
            UiMessage::new("daemon.screenMotor.missing"),
        ));
    }
    Ok(found)
}

/// Runs `job` on a worker thread that keeps `claim` until the job ends.
fn spawn(
    label: &'static str,
    claim: Claim,
    tx: EventSender,
    job: impl FnOnce(&ScreenJobs) -> Result<()> + Send + 'static,
) -> Result<(), IpcResponse> {
    claim.0.verify_owner()?;
    claim.0.state.lock().last_error = None;
    // The claim outlives the USB exchange. Shutdown drains that exchange only.
    thread::Builder::new()
        .name("screen-motor".to_string())
        .spawn(move || {
            if let Err(e) = job(&claim.0) {
                warn!("HS2 screen {label} failed: {e:#}");
                claim.0.state.lock().last_error = Some(motor_error(&e));
            }
            drop(claim);
            // Keep the service write permit through the last position save.
            drop(tx);
        })
        .map(|_detached| ())
        .map_err(|e| {
            IpcResponse::error_ui(
                format!("Could not start the screen {label}: {e}"),
                UiMessage::new("daemon.screenMotor.startFailed").param("error", e),
            )
        })
}

fn describe(
    device_id: &str,
    controller: u64,
    path: &PositionFile,
    jobs: &ScreenJobs,
) -> serde_json::Value {
    // A job forgets the position before it moves and stores the result and any
    // error before it releases its claim, so a read that overlaps either step
    // reports moving.
    let (moving, generation) = {
        let state = jobs.state.lock();
        (state.moving, state.generation)
    };
    let position = load(path);
    let state = jobs.state.lock();
    let position = position.filter(|_| state.calibrated_controller == controller);
    let moving = moving || state.moving || state.generation != generation;
    serde_json::json!({
        "device_id": device_id,
        "calibrated": position.is_some(),
        "moving": moving,
        "angle": position.map(|p| p.tilt_steps as f32 / TILT_STEPS_PER_DEGREE),
        "height": position.map(|p| steps_to_percent(p.height_steps)),
        "tilt_steps": position.map(|p| p.tilt_steps),
        "height_steps": position.map(|p| p.height_steps),
        "angle_max": TILT_MAX_DEGREES,
        "last_error": state.last_error.as_ref().map(|e| &e.english),
        "last_error_ui": state.last_error.as_ref().and_then(|e| e.ui.as_ref()),
        "supports_sequences": true,
        "sequence": state.sequence.as_ref().filter(|s| s.device_id == device_id),
    })
}

pub fn get_position(state: &SharedState, device_id: Option<String>) -> IpcResponse {
    match find(device_id) {
        Ok((id, ctrl)) => {
            let jobs = state.lock().screen_jobs.clone();
            IpcResponse::ok(describe(
                &id,
                ctrl.motor_generation(),
                &position_file(state, &ctrl),
                &jobs,
            ))
        }
        Err(response) => response,
    }
}

pub fn calibrate(state: &SharedState, device_id: Option<String>, tx: EventSender) -> IpcResponse {
    let (id, ctrl) = match find(device_id) {
        Ok(found) => found,
        Err(response) => return response,
    };
    let path = position_file(state, &ctrl);
    let mut session = Session::new(ctrl);
    let Some(claim) = Claim::take(&state.lock().screen_jobs) else {
        return IpcResponse::error_ui(
            "The screen is already moving.",
            UiMessage::new("daemon.screenMotor.busy"),
        );
    };
    let job = move |jobs: &ScreenJobs| {
        track(&path, CALIBRATED, || {
            drive(&mut session, jobs, &calibration_moves())
        })?;
        jobs.state.lock().calibrated_controller = session.controller;
        info!("HS2 screen calibrated");
        Ok(())
    };
    match spawn("calibration", claim, tx, job) {
        Ok(()) => IpcResponse::ok(serde_json::json!({ "accepted": true, "device_id": id })),
        Err(response) => response,
    }
}

/// Advance only after both axes have settled and the new position is saved.
/// The phase transition and cancellation share a lock, so a cancel during a
/// hold can never start another waypoint.
fn run_steps(
    path: &PositionFile,
    mut current: Position,
    steps: &[ScreenWaypoint],
    jobs: &ScreenJobs,
    mut drive: impl FnMut(&[Move]) -> Result<()>,
) -> Result<()> {
    for (index, step) in steps.iter().enumerate() {
        {
            let mut state = jobs.state.lock();
            ensure!(!state.stopping, shutting_down());
            let sequence = state.sequence.as_mut().ok_or_else(|| {
                UiError::new(
                    UiMessage::new("daemon.screenMotor.inactive"),
                    "This screen sequence is no longer active.",
                )
            })?;
            if sequence.cancel_requested {
                break;
            }
            sequence.step = index + 1;
            sequence.phase = "moving";
        }
        ensure!(
            load(path) == Some(current),
            UiError::new(
                UiMessage::new("daemon.screenMotor.changed"),
                "The screen position changed. Check the starting position again."
            )
        );
        let target = Position {
            tilt_steps: angle_to_steps(step.angle),
            height_steps: percent_to_steps(step.height),
        };
        let moves = plan(current, target);
        if moves.is_empty() {
            // Recheck the session even at a hold-only waypoint.
            drive(&[])?;
        } else if let Err(e) = track(path, target, || drive(&moves)) {
            if matches!(e.downcast_ref::<NotSent>(), Some(NotSent::Cancelled)) {
                save(path, current)?;
                break;
            }
            return Err(e);
        }
        current = target;
        if step.hold_ms > 0 {
            let end = Instant::now() + Duration::from_millis(step.hold_ms.into());
            if let Some(sequence) = &mut jobs.state.lock().sequence {
                sequence.phase = "holding";
            }
            jobs.wait_until(end, true)?;
        }
    }
    Ok(())
}

pub fn run_sequence(
    state: &SharedState,
    device_id: String,
    expected: (u32, u32),
    steps: Vec<ScreenWaypoint>,
    tx: EventSender,
) -> IpcResponse {
    if !ScreenWaypoint::valid_sequence(&steps) {
        return IpcResponse::error_ui(
            "Use 1–16 steps with angles 0–45°, heights 0–100% and holds 0–30000 ms.",
            UiMessage::new("daemon.screenMotor.invalid"),
        );
    }
    let (id, ctrl) = match find(Some(device_id)) {
        Ok(found) => found,
        Err(response) => return response,
    };
    let path = position_file(state, &ctrl);
    let mut session = Session::new(ctrl);
    let Some(claim) = Claim::take(&state.lock().screen_jobs) else {
        return IpcResponse::error_ui(
            "The screen is already moving.",
            UiMessage::new("daemon.screenMotor.busy"),
        );
    };
    let current = match claim.position(&path, session.controller, expected) {
        Ok(current) => current,
        Err(response) => return response,
    };
    let run_id = claim.start_sequence(&state.lock().info.instance_id, id, steps.len());
    match spawn("sequence", claim, tx, move |jobs| {
        run_steps(&path, current, &steps, jobs, |moves| {
            drive(&mut session, jobs, moves)
        })?;
        // A cancelled or final hold has no subsequent command to detect a disconnect.
        session.check(jobs)?;
        Ok(())
    }) {
        Ok(()) => IpcResponse::ok(serde_json::json!({ "accepted": true, "run_id": run_id })),
        Err(response) => response,
    }
}

pub fn cancel_sequence(state: &SharedState, device_id: &str, run_id: &str) -> IpcResponse {
    if !state.lock().screen_jobs.cancel(device_id, run_id) {
        return IpcResponse::error_ui(
            "This screen sequence is no longer active.",
            UiMessage::new("daemon.screenMotor.inactive"),
        );
    }
    IpcResponse::ok(serde_json::json!({ "accepted": true }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_and_clamps_user_units() {
        assert_eq!(angle_to_steps(0.0), 0);
        assert_eq!(angle_to_steps(5.0), 30);
        assert_eq!(angle_to_steps(45.0), 270);
        assert_eq!(angle_to_steps(90.0), 270);
        assert_eq!(angle_to_steps(-3.0), 0);
        assert_eq!(percent_to_steps(100.0), HEIGHT_MAX_STEPS);
        assert_eq!(percent_to_steps(150.0), HEIGHT_MAX_STEPS);
        assert_eq!(percent_to_steps(0.0), 0);
        assert_eq!(steps_to_percent(HEIGHT_DEFAULT_STEPS), 55.3);
    }

    #[test]
    fn an_unrecorded_owner_cannot_start_a_motor_job() {
        let jobs = ScreenJobs::default();
        assert!(jobs.verify_owner().is_err());
        jobs.set_owners(Some(OwnerChange {
            previous: "old".into(),
            current: "new".into(),
        }));
        assert!(jobs.verify_owner().is_ok());
    }

    #[test]
    fn positions_require_the_same_attachment_across_daemon_restarts() {
        let dir = tempfile::tempdir().unwrap();
        let file = |connection, instance| {
            let owners = OwnerChange {
                previous: if instance == "two" { "one" } else { "other" }.into(),
                current: String::from(instance),
            };
            PositionFile::new(
                dir.path().join(POSITION_FILE),
                connection,
                instance,
                Some(&owners),
            )
        };
        let first = file(Some("first"), "one");
        let same = file(Some("first"), "two");
        let next = file(Some("second"), "two");
        let jobs = Arc::new(ScreenJobs::default());
        let claim = Claim::take(&jobs).unwrap();
        let accepts = |path: &PositionFile, allowed: bool| {
            assert_eq!(describe("screen", 0, path, &jobs)["calibrated"], allowed);
            assert_eq!(claim.position(path, 0, (0, 980)).is_ok(), allowed);
        };
        std::fs::write(&first.path, r#"{"tilt_steps":0,"height_steps":980}"#).unwrap();
        accepts(&same, false);
        save(&first, CALIBRATED).unwrap();
        // A rollback must not treat this as an unbound legacy position.
        assert!(serde_json::from_slice::<Position>(&std::fs::read(&first.path).unwrap()).is_err());
        accepts(&same, true);
        accepts(&next, false);
        accepts(&file(Some("first"), "three"), false);
        accepts(
            &PositionFile::new(first.path.clone(), Some("first"), "two", None),
            false,
        );
        let unknown = file(None, "one");
        accepts(&unknown, false);
        save(&unknown, CALIBRATED).unwrap();
        accepts(&unknown, true);
        accepts(&file(None, "two"), false);
        accepts(&first, false);
        save(
            &first,
            Position {
                tilt_steps: 271,
                ..CALIBRATED
            },
        )
        .unwrap();
        assert!(load(&first).is_none());
        save(
            &first,
            Position {
                height_steps: 1772,
                ..CALIBRATED
            },
        )
        .unwrap();
        assert!(load(&first).is_none());
        std::fs::write(&first.path, b"{").unwrap();
        assert!(load(&first).is_none());
    }

    #[test]
    fn shutdown_drains_only_an_active_exchange_and_closes_admission() {
        let jobs = Arc::new(ScreenJobs::default());
        let _claim = Claim::take(&jobs).unwrap();
        let exchange = jobs.begin_exchange().unwrap();
        thread::scope(|scope| {
            let shutdown = scope.spawn(|| jobs.shutdown());
            let mut state = jobs.state.lock();
            let deadline = Instant::now() + Duration::from_secs(2);
            while !state.stopping {
                assert!(!jobs.changed.wait_until(&mut state, deadline).timed_out());
            }
            drop(state);
            assert!(!shutdown.is_finished());
            assert!(jobs.begin_exchange().is_err());
            drop(exchange);
            shutdown.join().unwrap();
        });
        assert!(jobs.begin_exchange().is_err());
    }

    #[test]
    fn the_screen_claim_is_exclusive_until_dropped() {
        let jobs = Arc::new(ScreenJobs::default());
        let claim = Claim::take(&jobs).expect("the screen is free");
        assert!(Claim::take(&jobs).is_none());
        assert!(
            Claim::take(&jobs).is_none(),
            "a rejection released the claim"
        );
        drop(claim);
        assert!(Claim::take(&jobs).is_some());
    }

    #[test]
    fn replacement_or_changed_start_refuses_the_stored_position() {
        let dir = tempfile::tempdir().unwrap();
        let path = PositionFile::new(dir.path().join(POSITION_FILE), Some("first"), "one", None);
        save(&path, CALIBRATED).unwrap();
        let jobs = Arc::new(ScreenJobs::default());
        let claim = Claim::take(&jobs).unwrap();
        assert_eq!(claim.position(&path, 0, (0, 980)).unwrap(), CALIBRATED);
        assert!(claim.position(&path, 0, (1, 980)).is_err());
        assert!(claim.position(&path, 0, (0, 979)).is_err());
        assert!(claim.position(&path, 1, (0, 980)).is_err());
        assert_eq!(describe("screen", 1, &path, &jobs)["calibrated"], false);
        jobs.state.lock().calibrated_controller = 1;
        assert_eq!(claim.position(&path, 1, (0, 980)).unwrap(), CALIBRATED);
        assert!(claim.position(&path, 0, (0, 980)).is_err());
    }

    #[test]
    fn cancellation_after_a_busy_first_axis_keeps_the_previous_position() {
        let dir = tempfile::tempdir().unwrap();
        let path = PositionFile::new(dir.path().join(POSITION_FILE), Some("first"), "one", None);
        save(&path, CALIBRATED).unwrap();
        let jobs = Arc::new(ScreenJobs::default());
        let claim = Claim::take(&jobs).unwrap();
        let id = claim.start_sequence("test", "screen".into(), 2);
        let step = ScreenWaypoint {
            angle: 45.0,
            height: 100.0,
            hold_ms: 0,
        };
        let mut calls = 0;
        run_steps(&path, CALIBRATED, &[step, step], &jobs, |moves| {
            let (end, sent) = send_moves(moves, |mv| {
                retry_busy(&jobs, mv.motor(), true, || {
                    calls += 1;
                    assert_eq!(calls, 1, "cancelled before any command was accepted");
                    assert!(jobs.cancel("screen", &id));
                    Ok(mv.motor())
                })
            });
            assert_eq!(end, None);
            sent
        })
        .unwrap();
        assert_eq!(calls, 1);
        assert_eq!(load(&path), Some(CALIBRATED));
        assert!(
            check_cancel(&jobs, false).is_ok(),
            "a second axis must finish"
        );
    }

    #[test]
    fn cancelling_during_travel_finishes_only_the_current_waypoint() {
        let dir = tempfile::tempdir().unwrap();
        let path = PositionFile::new(dir.path().join(POSITION_FILE), Some("first"), "one", None);
        save(&path, CALIBRATED).unwrap();
        let jobs = Arc::new(ScreenJobs::default());
        let claim = Claim::take(&jobs).unwrap();
        let id = claim.start_sequence("test", "screen".into(), 2);
        let step = ScreenWaypoint {
            angle: 45.0,
            height: 100.0,
            hold_ms: 30_000,
        };
        let mut calls = 0;
        run_steps(&path, CALIBRATED, &[step, step], &jobs, |moves| {
            calls += 1;
            assert_eq!(moves.len(), 2);
            assert_eq!(load(&path), None);
            assert!(!jobs.cancel("other", &id));
            assert!(!jobs.cancel("screen", "previous"));
            assert!(jobs.cancel("screen", &id));
            assert!(Claim::take(&jobs).is_none());
            let status = describe("screen", 0, &path, &jobs);
            assert_eq!(status["moving"], true);
            assert_eq!(status["supports_sequences"], true);
            assert_eq!(
                status["sequence"],
                serde_json::json!({
                    "run_id": id, "step": 1, "total": 2,
                    "phase": "moving", "cancel_requested": true
                })
            );
            Ok(())
        })
        .unwrap();
        assert_eq!(calls, 1);
        drop(claim);
        let status = describe("screen", 0, &path, &jobs);
        assert_eq!(status["moving"], false);
        assert!(status["sequence"].is_null());
        assert_eq!(status["tilt_steps"], 270);
        assert_eq!(status["height_steps"], 1771);
        let next = Claim::take(&jobs).unwrap();
        assert_ne!(next.start_sequence("test", "screen".into(), 1), id);
        assert!(!jobs.cancel("screen", &id));
    }

    #[test]
    fn cancelling_a_hold_wakes_the_worker_without_starting_another_move() {
        let dir = tempfile::tempdir().unwrap();
        let path = PositionFile::new(dir.path().join(POSITION_FILE), Some("first"), "one", None);
        save(&path, CALIBRATED).unwrap();
        let jobs = Arc::new(ScreenJobs::default());
        let claim = Claim::take(&jobs).unwrap();
        let id = claim.start_sequence("test", "screen".into(), 2);
        let step = ScreenWaypoint {
            angle: 5.0,
            height: 50.0,
            hold_ms: 30_000,
        };
        thread::scope(|scope| {
            let runner = scope.spawn(|| {
                run_steps(&path, CALIBRATED, &[step, step], &jobs, |moves| {
                    assert!(!moves.is_empty(), "second step ran");
                    Ok(())
                })
            });
            let deadline = Instant::now() + Duration::from_secs(3);
            while describe("screen", 0, &path, &jobs)["sequence"]["phase"] != "holding" {
                assert!(Instant::now() < deadline);
                thread::sleep(Duration::from_millis(5));
            }
            assert!(Claim::take(&jobs).is_none());
            assert!(jobs.cancel("screen", &id));
            runner.join().unwrap().unwrap();
            assert!(Instant::now() < deadline);
        });
        assert_eq!(load(&path).unwrap().tilt_steps, 30);
    }

    #[test]
    fn sequence_stops_at_the_first_failed_move_and_invalidates_position() {
        let dir = tempfile::tempdir().unwrap();
        let path = PositionFile::new(dir.path().join(POSITION_FILE), Some("first"), "one", None);
        save(&path, CALIBRATED).unwrap();
        let jobs = Arc::new(ScreenJobs::default());
        let claim = Claim::take(&jobs).unwrap();
        claim.start_sequence("test", "screen".into(), 3);
        let first = ScreenWaypoint {
            angle: 10.0,
            height: 100.0,
            hold_ms: 0,
        };
        let second = ScreenWaypoint {
            angle: 5.0,
            ..first
        };
        let mut calls = 0;
        let result = run_steps(&path, CALIBRATED, &[first, second, first], &jobs, |moves| {
            calls += 1;
            if calls == 2 {
                assert_eq!(moves.len(), 1);
                assert_eq!(moves, &motor_plan((60, 1771), (30, 1771)));
                anyhow::bail!("reply lost");
            }
            Ok(())
        });
        assert_eq!(result.unwrap_err().to_string(), "reply lost");
        assert_eq!(calls, 2);
        assert_eq!(load(&path), None);
    }

    #[test]
    fn changed_position_and_shutdown_each_prevent_dispatch() {
        let dir = tempfile::tempdir().unwrap();
        let path = PositionFile::new(dir.path().join(POSITION_FILE), Some("first"), "one", None);
        let jobs = Arc::new(ScreenJobs::default());
        let claim = Claim::take(&jobs).unwrap();
        claim.start_sequence("test", "screen".into(), 1);
        let step = ScreenWaypoint {
            angle: 10.0,
            height: 100.0,
            hold_ms: 0,
        };
        let run = || {
            run_steps(&path, CALIBRATED, &[step], &jobs, |_| {
                panic!("unexpected move")
            })
        };
        assert!(run().is_err());
        save(&path, CALIBRATED).unwrap();
        jobs.shutdown();
        assert!(run().is_err());
        drop(claim);
        assert!(Claim::take(&jobs).is_none());
        assert_eq!(load(&path), Some(CALIBRATED));
    }

    #[test]
    fn each_motor_stops_after_its_last_accepted_move() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let [tilt_home, height_home, height_default] = calibration_moves();

        let mut travel = Travel::default();
        assert_eq!(travel.end(), None);
        travel.accepted(tilt_home, at(0));
        travel.accepted(height_home, at(500));
        assert_eq!(travel.end(), Some(at(500) + travel_time(height_home)));
        travel.accepted(height_default, at(8_600));
        assert_eq!(travel.end(), Some(at(8_600) + travel_time(height_default)));

        let mut travel = Travel::default();
        let nudge = motor_plan((0, 0), (0, 10))[0];
        travel.accepted(height_home, at(0));
        travel.accepted(nudge, at(6_600));
        assert_eq!(travel.end(), Some(at(6_600) + travel_time(nudge)));
    }

    #[test]
    fn a_move_that_may_not_have_started_only_extends_its_motor_estimate() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let [tilt_home, height_home, height_default] = calibration_moves();

        let mut travel = Travel::default();
        travel.possibly_accepted(tilt_home, at(0));
        assert_eq!(travel.end(), Some(at(0) + travel_time(tilt_home)));

        let mut travel = Travel::default();
        travel.accepted(height_home, at(0));
        travel.possibly_accepted(height_default, at(100));
        assert_eq!(travel.end(), Some(at(0) + travel_time(height_home)));
        travel.possibly_accepted(height_default, at(8_600));
        assert_eq!(travel.end(), Some(at(8_600) + travel_time(height_default)));
    }

    #[test]
    fn a_failed_send_counts_as_moving_unless_the_motor_stayed_busy() {
        let [tilt_home, height_home, height_default] = calibration_moves();
        let lost_reply = || anyhow::anyhow!("SetMotor reply lost");
        let stayed_busy =
            || anyhow::Error::from(NotSent::StayedBusy(calibration_moves()[1].motor()));
        let failing = |failed: Move, error: fn() -> anyhow::Error| {
            move |mv: Move| if mv == failed { Err(error()) } else { Ok(()) }
        };
        let ends_after = |end: Option<Instant>, started: Instant, travel: Duration| {
            end.is_some_and(|end| started + travel <= end && end <= Instant::now() + travel)
        };

        let started = Instant::now();
        let (end, sent) = send_moves(&[height_default], failing(height_default, lost_reply));
        assert_eq!(sent.unwrap_err().to_string(), "SetMotor reply lost");
        assert!(ends_after(end, started, travel_time(height_default)));

        let (end, sent) = send_moves(&[height_default], failing(height_default, stayed_busy));
        assert_eq!(
            sent.unwrap_err().to_string(),
            "Screen motor 2 stayed busy for 25s"
        );
        assert_eq!(end, None);

        let started = Instant::now();
        let (end, _) = send_moves(
            &[tilt_home, height_default],
            failing(height_default, stayed_busy),
        );
        assert!(ends_after(end, started, travel_time(tilt_home)));

        // The last calibration move fails just after the homing move started.
        // Whether or not the firmware took it, the height motor runs at least
        // until the homing move ends.
        let started = Instant::now();
        let (end, _) = send_moves(&calibration_moves(), failing(height_default, lost_reply));
        assert!(ends_after(end, started, travel_time(height_home)));
    }

    #[test]
    fn a_job_leaves_the_position_unknown_until_it_stores_the_target() {
        let dir = tempfile::tempdir().unwrap();
        let path = PositionFile::new(dir.path().join(POSITION_FILE), Some("first"), "one", None);
        let origin = Position {
            tilt_steps: 30,
            height_steps: HEIGHT_DEFAULT_STEPS,
        };
        let target = Position {
            tilt_steps: TILT_MAX_STEPS,
            height_steps: HEIGHT_MAX_STEPS,
        };
        save(&path, origin).unwrap();

        track(&path, target, || {
            assert!(
                !path.path.exists(),
                "moved while the old position was stored"
            );
            Ok(())
        })
        .unwrap();
        assert_eq!(load(&path), Some(target));

        let failed = track(&path, origin, || {
            anyhow::bail!("Screen motor 2 stayed busy")
        });
        assert_eq!(
            failed.unwrap_err().to_string(),
            "Screen motor 2 stayed busy"
        );
        assert_eq!(load(&path), None);

        std::fs::create_dir(&path.path).unwrap();
        let refused = track(&path, target, || {
            panic!("moved without clearing the position")
        });
        assert_eq!(
            refused
                .unwrap_err()
                .downcast_ref::<UiError>()
                .unwrap()
                .message
                .key,
            "daemon.screenMotor.clearFailed"
        );
    }

    #[test]
    fn worker_error_keeps_localized_reason_and_english_fallback() {
        let jobs = ScreenJobs::default();
        let dir = tempfile::tempdir().unwrap();
        let file = PositionFile::new(dir.path().join(POSITION_FILE), None, "test", None);
        jobs.state.lock().last_error = Some(motor_error(&shutting_down().into()));
        let status = describe("screen", 0, &file, &jobs);
        assert_eq!(
            status["last_error_ui"]["key"],
            "daemon.screenMotor.stopping"
        );
        assert_eq!(status["last_error"], "The daemon is shutting down.");
        let busy = motor_error(&NotSent::StayedBusy(2).into()).ui.unwrap();
        assert_eq!(busy.params["motor"], "2");
    }
}
