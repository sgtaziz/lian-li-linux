//! HydroShift II OLED Curve screen motor IPC handlers.
//!
//! The protocol was captured from L-Connect 3. Motor 1 tilts the screen
//! (direction 1 goes towards the minimum, 270 steps = 45°). Motor 2 lifts it
//! (direction 1 goes up, about 1771 steps of travel). Moves are relative and
//! the firmware reports no position, so the daemon keeps track of it in
//! `hs2-screen-position.json` next to the config. A move sent while that motor
//! is still running is dropped by the firmware and retried here.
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

use anyhow::{ensure, Context, Result};
use lianli_devices::winusb::hs2_oled_led::{screen_motor, Hs2OledLedController};
use lianli_shared::ipc::{IpcResponse, ScreenWaypoint};
use lianli_shared::ui_message::UiMessage;
use parking_lot::{Condvar, Mutex};
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

use crate::ipc::{EventSender, SharedState};
use crate::service::suspend::ResumeWatch;

const TILT_MOTOR: u8 = 1;
const HEIGHT_MOTOR: u8 = 2;
const TILT_MAX_STEPS: u32 = 270;
const TILT_STEPS_PER_DEGREE: f32 = 6.0;
const TILT_MAX_DEGREES: f32 = TILT_MAX_STEPS as f32 / TILT_STEPS_PER_DEGREE;
const HEIGHT_MAX_STEPS: u32 = 1771;
/// Height L-Connect 3 moves to after calibrating.
const HEIGHT_DEFAULT_STEPS: u32 = 980;
/// Calibration overdrives each motor into its end stop.
const TILT_HOME_STEPS: u32 = 315;
const HEIGHT_HOME_STEPS: u32 = 1800;
const SPEED_MOVE: u8 = 1;
const SPEED_CALIBRATE: u8 = 2;
/// Lower bounds on the step rates from the L-Connect 3 capture: 1681 steps at
/// speed 1 finished within 6.2 s, and 1800 steps at speed 2 within 8.6 s.
const MOVE_STEPS_PER_SECOND: u64 = 270;
const CALIBRATE_STEPS_PER_SECOND: u64 = 200;
const TRAVEL_MARGIN: Duration = Duration::from_millis(500);
const BUSY_RETRY: Duration = Duration::from_millis(500);
const BUSY_TIMEOUT: Duration = Duration::from_secs(25);
const POSITION_FILE: &str = "hs2-screen-position.json";
const BUSY: &str = "The screen is already moving";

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
    moving: bool,
    generation: u64,
    // Only the first open in a fresh daemon can inherit the stored position.
    calibrated_controller: u64,
    stopping: bool,
    last_error: Option<String>,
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
    pub(crate) fn shutdown(&self) {
        self.state.lock().stopping = true;
        self.changed.notify_all();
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
            ensure!(!state.stopping, "The daemon is shutting down");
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
        path: &Path,
        controller: u64,
        expected: (u32, u32),
    ) -> Result<Position, IpcResponse> {
        let current = load(path)
            .filter(|_| self.0.state.lock().calibrated_controller == controller)
            .ok_or_else(|| error("The screen position is unknown: run calibration first"))?;
        if expected != (current.tilt_steps, current.height_steps) {
            return Err(error(
                "The screen position changed. Check the starting position again",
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

/// One relative motor command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Move {
    motor: u8,
    dir: u8,
    steps: u32,
    speed: u8,
}

fn angle_to_steps(degrees: f32) -> u32 {
    (degrees.clamp(0.0, TILT_MAX_DEGREES) * TILT_STEPS_PER_DEGREE).round() as u32
}

fn percent_to_steps(percent: f32) -> u32 {
    (percent.clamp(0.0, 100.0) / 100.0 * HEIGHT_MAX_STEPS as f32).round() as u32
}

fn steps_to_percent(steps: u32) -> f32 {
    (steps as f32 / HEIGHT_MAX_STEPS as f32 * 1000.0).round() / 10.0
}

/// Relative moves that take the screen from `from` to `to`.
fn plan(from: Position, to: Position) -> Vec<Move> {
    let axis = |motor, current: u32, target: u32, increase_dir, decrease_dir| {
        (current != target).then(|| Move {
            motor,
            dir: if target > current {
                increase_dir
            } else {
                decrease_dir
            },
            steps: current.abs_diff(target),
            speed: SPEED_MOVE,
        })
    };
    // Tilt: dir 2 raises the angle. Height: dir 1 goes up.
    [
        axis(TILT_MOTOR, from.tilt_steps, to.tilt_steps, 2, 1),
        axis(HEIGHT_MOTOR, from.height_steps, to.height_steps, 1, 2),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn calibration_moves() -> [Move; 3] {
    [
        Move {
            motor: TILT_MOTOR,
            dir: 1,
            steps: TILT_HOME_STEPS,
            speed: SPEED_CALIBRATE,
        },
        Move {
            motor: HEIGHT_MOTOR,
            dir: 2,
            steps: HEIGHT_HOME_STEPS,
            speed: SPEED_CALIBRATE,
        },
        Move {
            motor: HEIGHT_MOTOR,
            dir: 1,
            steps: HEIGHT_DEFAULT_STEPS,
            speed: SPEED_CALIBRATE,
        },
    ]
}

/// Upper estimate of how long a move runs once the firmware has accepted it.
fn travel_time(mv: Move) -> Duration {
    let steps_per_second = match mv.speed {
        SPEED_MOVE => MOVE_STEPS_PER_SECOND,
        _ => CALIBRATE_STEPS_PER_SECOND,
    };
    Duration::from_millis((u64::from(mv.steps) * 1000).div_ceil(steps_per_second)) + TRAVEL_MARGIN
}

/// When each motor should have stopped. The motors run concurrently, and a
/// motor accepts a move only after finishing its previous one, so an accepted
/// move replaces that motor's estimate. A move that may not have been accepted
/// can only extend it, because the motor may still be running the previous one.
#[derive(Default)]
struct Travel(Vec<(u8, Instant)>);

impl Travel {
    fn accepted(&mut self, mv: Move, at: Instant) {
        self.0.retain(|&(motor, _)| motor != mv.motor);
        self.0.push((mv.motor, at + travel_time(mv)));
    }

    fn possibly_accepted(&mut self, mv: Move, at: Instant) {
        let end = at + travel_time(mv);
        match self.0.iter_mut().find(|(motor, _)| *motor == mv.motor) {
            Some((_, current)) => *current = (*current).max(end),
            None => self.0.push((mv.motor, end)),
        }
    }

    fn end(&self) -> Option<Instant> {
        self.0.iter().map(|&(_, end)| end).max()
    }
}

fn position_path(state: &SharedState) -> PathBuf {
    state.lock().config_path.with_file_name(POSITION_FILE)
}

fn load(path: &Path) -> Option<Position> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok().filter(Position::in_range)
}

/// Removes the stored position and syncs its directory, so that a crash or a
/// power cut while the screen moves cannot bring back a position it has left.
fn forget(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(e).context("Clearing the screen position")
        }
        _ => {
            let parent = path
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
                .unwrap_or(Path::new("."));
            std::fs::File::open(parent)
                .and_then(|directory| directory.sync_all())
                .context("Clearing the screen position")
        }
    }
}

fn save(path: &Path, position: Position) -> Result<()> {
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(&position)?)
        .and_then(|()| std::fs::rename(&tmp, path))
        .context("Saving the screen position")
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
            .context("The screen controller disconnected, changed or is no longer unique")?;
        ensure!(
            !jobs.state.lock().stopping && !lianli_transport::usb::shutting_down(),
            "The daemon is shutting down"
        );
        ensure!(
            !self.resume.resumed(),
            "The system suspended during the screen job"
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
        retry_busy(jobs, mv.motor, first_axis, || {
            let ctrl = session.check(jobs)?;
            ctrl.set_motor_checked(mv.motor, mv.dir, mv.steps, mv.speed, || {
                // RGB or pump I/O may have held the LED lock across suspend.
                session.check(jobs)?;
                check_cancel(jobs, first_axis)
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
fn track(path: &Path, target: Position, drive: impl FnOnce() -> Result<()>) -> Result<()> {
    let mut resume = ResumeWatch::new();
    forget(path)?;
    let moved = drive();
    ensure!(
        !resume.resumed(),
        "The system suspended while the screen was moving, so its position is unknown"
    );
    moved?;
    save(path, target)
}

fn error(message: impl Into<String>) -> IpcResponse {
    let message = message.into();
    IpcResponse::error_ui(
        message.clone(),
        UiMessage::new("daemon.screenMotor.failed").param("error", message),
    )
}

fn find(device_id: Option<String>) -> Result<(String, Arc<Hs2OledLedController>), IpcResponse> {
    // Even an explicit id cannot disambiguate a position saved for another screen.
    let found = screen_motor(None)
        .ok_or_else(|| error("No single HydroShift II OLED Curve LED device is connected"))?;
    if device_id.is_some_and(|id| id != found.0) {
        return Err(error("The selected screen is no longer connected"));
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
    claim.0.state.lock().last_error = None;
    // Not joined: an unfinished job leaves the position unknown, so the daemon
    // may exit while one runs.
    thread::Builder::new()
        .name("screen-motor".to_string())
        .spawn(move || {
            if let Err(e) = job(&claim.0) {
                warn!("HS2 screen {label} failed: {e:#}");
                claim.0.state.lock().last_error = Some(format!("{e:#}"));
            }
            drop(claim);
            // Keep the service write permit through the last position save.
            drop(tx);
        })
        .map(|_detached| ())
        .map_err(|e| error(format!("Could not start the screen {label}: {e}")))
}

fn describe(device_id: &str, controller: u64, path: &Path, jobs: &ScreenJobs) -> serde_json::Value {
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
        "last_error": state.last_error,
        "last_error_ui": state.last_error.as_ref().map(|message|
            UiMessage::new("daemon.screenMotor.failed").param("error", message)),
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
                &position_path(state),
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
    let mut session = Session::new(ctrl);
    let path = position_path(state);
    let Some(claim) = Claim::take(&state.lock().screen_jobs) else {
        return error(BUSY);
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
    path: &Path,
    mut current: Position,
    steps: &[ScreenWaypoint],
    jobs: &ScreenJobs,
    mut drive: impl FnMut(&[Move]) -> Result<()>,
) -> Result<()> {
    for (index, step) in steps.iter().enumerate() {
        {
            let mut state = jobs.state.lock();
            ensure!(!state.stopping, "The daemon is shutting down");
            let sequence = state
                .sequence
                .as_mut()
                .context("No active screen sequence")?;
            if sequence.cancel_requested {
                break;
            }
            sequence.step = index + 1;
            sequence.phase = "moving";
        }
        ensure!(
            load(path) == Some(current),
            "The stored screen position changed during the sequence"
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
        return error("Use 1–16 steps with angles 0–45°, heights 0–100% and holds 0–30000 ms");
    }
    let (id, ctrl) = match find(Some(device_id)) {
        Ok(found) => found,
        Err(response) => return response,
    };
    let mut session = Session::new(ctrl);
    let path = position_path(state);
    let Some(claim) = Claim::take(&state.lock().screen_jobs) else {
        return error(BUSY);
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
        return error("This screen sequence is no longer active");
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
    fn plans_moves_in_the_captured_directions() {
        let home = Position {
            tilt_steps: 0,
            height_steps: HEIGHT_DEFAULT_STEPS,
        };
        // Matches L-Connect 3: angle max = tilt dir 2 x270, height max = dir 1 x791.
        let top = Position {
            tilt_steps: 270,
            height_steps: HEIGHT_MAX_STEPS,
        };
        assert_eq!(
            plan(home, top),
            [
                Move {
                    motor: 1,
                    dir: 2,
                    steps: 270,
                    speed: 1
                },
                Move {
                    motor: 2,
                    dir: 1,
                    steps: 791,
                    speed: 1
                },
            ]
        );
        assert_eq!(
            plan(top, home),
            [
                Move {
                    motor: 1,
                    dir: 1,
                    steps: 270,
                    speed: 1
                },
                Move {
                    motor: 2,
                    dir: 2,
                    steps: 791,
                    speed: 1
                },
            ]
        );
        assert!(plan(home, home).is_empty());
    }

    #[test]
    fn calibration_matches_l_connect() {
        let bytes: Vec<[u8; 3]> = calibration_moves()
            .iter()
            .map(|m| [m.motor, m.dir, m.speed])
            .collect();
        assert_eq!(bytes, [[1, 1, 2], [2, 2, 2], [2, 1, 2]]);
        assert_eq!(
            calibration_moves().map(|m| m.steps),
            [TILT_HOME_STEPS, HEIGHT_HOME_STEPS, HEIGHT_DEFAULT_STEPS]
        );
    }

    #[test]
    fn loads_saved_positions_and_treats_out_of_range_ones_as_unknown() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(POSITION_FILE);
        let load_text = |text: &str| {
            std::fs::write(&path, text).unwrap();
            load(&path)
        };
        let load_steps = |tilt: i64, height: i64| {
            load_text(&format!(
                r#"{{"tilt_steps": {tilt}, "height_steps": {height}}}"#
            ))
        };
        assert_eq!(load(&path), None);
        assert_eq!(
            load_text("{\n  \"tilt_steps\": 0,\n  \"height_steps\": 980\n}"),
            Some(Position {
                tilt_steps: 0,
                height_steps: HEIGHT_DEFAULT_STEPS
            })
        );
        assert_eq!(
            load_steps(270, 1771),
            Some(Position {
                tilt_steps: TILT_MAX_STEPS,
                height_steps: HEIGHT_MAX_STEPS
            })
        );
        assert_eq!(load_steps(271, 0), None);
        assert_eq!(load_steps(0, 1772), None);
        assert_eq!(load_steps(0, 9800), None);
        assert_eq!(load_steps(-1, 0), None);
        assert_eq!(load_text("{\"tilt_steps\": 0"), None);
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
        let path = dir.path().join(POSITION_FILE);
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
        let path = dir.path().join(POSITION_FILE);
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
                retry_busy(&jobs, mv.motor, true, || {
                    calls += 1;
                    assert_eq!(calls, 1, "cancelled before any command was accepted");
                    assert!(jobs.cancel("screen", &id));
                    Ok(mv.motor)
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
        let path = dir.path().join(POSITION_FILE);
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
        let path = dir.path().join(POSITION_FILE);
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
        let path = dir.path().join(POSITION_FILE);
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
                assert_eq!((moves[0].dir, moves[0].steps), (1, 30));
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
        let path = dir.path().join(POSITION_FILE);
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
    fn travel_estimates_outlast_the_captured_moves() {
        let ms = Duration::from_millis;
        let height = |steps, speed| Move {
            motor: HEIGHT_MOTOR,
            dir: 2,
            steps,
            speed,
        };
        // The longest these moves can have taken in the capture.
        assert!(travel_time(height(1681, SPEED_MOVE)) > ms(6_223));
        assert!(travel_time(height(HEIGHT_HOME_STEPS, SPEED_CALIBRATE)) > ms(8_625));
        assert_eq!(travel_time(height(0, SPEED_MOVE)), TRAVEL_MARGIN);
        assert_eq!(travel_time(height(1, SPEED_MOVE)), ms(504));
        assert_eq!(travel_time(height(270, SPEED_MOVE)), ms(1_500));
        assert_eq!(travel_time(height(200, SPEED_CALIBRATE)), ms(1_500));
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
        let nudge = Move {
            steps: 10,
            ..height_default
        };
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
        let stayed_busy = || anyhow::Error::from(NotSent::StayedBusy(HEIGHT_MOTOR));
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
        let path = dir.path().join(POSITION_FILE);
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
            assert!(!path.exists(), "moved while the old position was stored");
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

        std::fs::create_dir(&path).unwrap();
        let refused = track(&path, target, || {
            panic!("moved without clearing the position")
        });
        assert_eq!(
            refused.unwrap_err().to_string(),
            "Clearing the screen position"
        );
    }
}
