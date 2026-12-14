//! Curve motors accept relative steps and never report position or completion.

use super::{CMD_SET_MOTOR, LCD_WRITE_TIMEOUT, PACKET_SIZE, REPLY_TIMEOUT};
use std::os::unix::fs::{FileTypeExt, MetadataExt};
use std::time::{Duration, SystemTime};

pub const TILT_MAX_STEPS: u32 = 270;
pub const TILT_STEPS_PER_DEGREE: f32 = 6.0;
pub const TILT_MAX_DEGREES: f32 = TILT_MAX_STEPS as f32 / TILT_STEPS_PER_DEGREE;
pub const HEIGHT_MAX_STEPS: u32 = 1771;
pub const HEIGHT_DEFAULT_STEPS: u32 = 980;
const TILT_MOTOR: u8 = 1;
const HEIGHT_MOTOR: u8 = 2;
const SPEED_MOVE: u8 = 1;
const SPEED_CALIBRATE: u8 = 2;

// Include a scheduling margin when waiting for the in-flight reply at shutdown.
pub const EXCHANGE_TIMEOUT: Duration = LCD_WRITE_TIMEOUT
    .saturating_add(REPLY_TIMEOUT)
    .saturating_add(Duration::from_millis(100));

// A port can be reused by a different controller. Only the same USB node
// within the same boot can carry calibration across a daemon restart.
pub(super) fn connection(bus: u8, address: u8) -> Option<String> {
    let node = std::fs::symlink_metadata(format!("/dev/bus/usb/{bus:03}/{address:03}")).ok()?;
    if !node.file_type().is_char_device() {
        return None;
    }
    let boot = std::fs::read_to_string("/proc/sys/kernel/random/boot_id").ok()?;
    connection_stamp(&boot, bus, address, node.ino(), node.created().ok()?)
}

fn connection_stamp(
    boot: &str,
    bus: u8,
    address: u8,
    inode: u64,
    created: SystemTime,
) -> Option<String> {
    let boot =
        lianli_shared::daemon::parse_service_invocation(&boot.trim().replace('-', "")).ok()?;
    let born = created
        .duration_since(SystemTime::UNIX_EPOCH)
        .ok()?
        .as_nanos();
    if bus == 0 || !(1..=127).contains(&address) || inode == 0 || born == 0 {
        return None;
    }
    Some(format!("{boot}:{bus}:{address}:{inode}:{born}"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    pub(super) motor: u8,
    pub(super) dir: u8,
    pub(super) steps: u32,
    pub(super) speed: u8,
}

impl Move {
    pub fn motor(self) -> u8 {
        self.motor
    }

    pub(super) fn packet(self) -> [u8; PACKET_SIZE] {
        let [a, b, c, d] = self.steps.to_be_bytes();
        [CMD_SET_MOTOR, self.motor, self.dir, a, b, c, d, self.speed]
    }
}

/// Both positions are (tilt, height) in steps.
pub fn plan(from: (u32, u32), to: (u32, u32)) -> Vec<Move> {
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
    [
        axis(TILT_MOTOR, from.0, to.0, 2, 1),
        axis(HEIGHT_MOTOR, from.1, to.1, 1, 2),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Calibration drives both axes past full travel into their end stops,
/// then raises the screen to the default height.
pub fn calibration_moves() -> [Move; 3] {
    [
        Move {
            motor: TILT_MOTOR,
            dir: 1,
            steps: 315,
            speed: SPEED_CALIBRATE,
        },
        Move {
            motor: HEIGHT_MOTOR,
            dir: 2,
            steps: 1800,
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

// In the capture, 1681 steps at speed 1 took at most 6.2 s, and
// 1800 steps at speed 2 took at most 8.6 s.
const MOVE_STEPS_PER_SECOND: u64 = 270;
const CALIBRATE_STEPS_PER_SECOND: u64 = 200;
const TRAVEL_MARGIN: Duration = Duration::from_millis(500);

pub fn travel_time(mv: Move) -> Duration {
    let steps_per_second = match mv.speed {
        SPEED_MOVE => MOVE_STEPS_PER_SECOND,
        _ => CALIBRATE_STEPS_PER_SECOND,
    };
    Duration::from_millis((u64::from(mv.steps) * 1000).div_ceil(steps_per_second)) + TRAVEL_MARGIN
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connection_requires_boot_and_node_lifetime_even_at_the_same_address() {
        let boot = "abcde123-4567-89ab-cdef-123456789abc";
        let born = SystemTime::UNIX_EPOCH + Duration::from_secs(10);
        let stamp = |id, inode, created| connection_stamp(id, 1, 2, inode, created);
        let original = stamp(boot, 3, born);
        assert!(original.is_some());
        assert_ne!(original, stamp(boot, 4, born));
        assert_ne!(original, stamp(boot, 3, born + Duration::from_nanos(1)));
        assert_ne!(
            original,
            stamp("abcd1234-5678-90ab-cdef-123456789abc", 3, born)
        );
        assert_eq!(stamp("", 3, born), None);
        assert_eq!(stamp(boot, 0, born), None);
        assert_eq!(stamp(boot, 3, SystemTime::UNIX_EPOCH), None);
    }

    #[test]
    fn calibration_matches_the_three_captured_commands() {
        assert_eq!(
            calibration_moves().map(Move::packet),
            [
                [0x50, 1, 1, 0, 0, 0x01, 0x3b, 2],
                [0x50, 2, 2, 0, 0, 0x07, 0x08, 2],
                [0x50, 2, 1, 0, 0, 0x03, 0xd4, 2],
            ]
        );
    }

    #[test]
    fn tilt_and_lift_have_opposite_directions_for_an_increase() {
        let packets = |from, to| {
            plan(from, to)
                .into_iter()
                .map(Move::packet)
                .collect::<Vec<_>>()
        };
        let home = (0, HEIGHT_DEFAULT_STEPS);
        let top = (TILT_MAX_STEPS, HEIGHT_MAX_STEPS);
        assert_eq!(
            packets(home, top),
            [[0x50, 1, 2, 0, 0, 1, 14, 1], [0x50, 2, 1, 0, 0, 3, 23, 1]]
        );
        assert_eq!(
            packets(top, home),
            [[0x50, 1, 1, 0, 0, 1, 14, 1], [0x50, 2, 2, 0, 0, 3, 23, 1]]
        );
        assert!(plan(home, home).is_empty());
        assert_eq!(packets((0, 0), (0, 1)), [[0x50, 2, 1, 0, 0, 0, 1, 1]]);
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
        assert!(travel_time(height(1681, SPEED_MOVE)) > ms(6_223));
        assert!(travel_time(calibration_moves()[1]) > ms(8_625));
        assert_eq!(travel_time(height(0, SPEED_MOVE)), TRAVEL_MARGIN);
        assert_eq!(travel_time(height(1, SPEED_MOVE)), ms(504));
        assert_eq!(travel_time(height(270, SPEED_MOVE)), ms(1_500));
        assert_eq!(travel_time(height(200, SPEED_CALIBRATE)), ms(1_500));
    }
}
