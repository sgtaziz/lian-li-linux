use super::runtime::{FrameSource, LcdBackend};
use lianli_devices::winusb::lcd::{hide_frames_params, OverlayPusher, SharedTransport};
use lianli_media::Theme3dAsset;
use lianli_shared::screen::ScreenInfo;
use parking_lot::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use tracing::{debug, warn};

const OVERLAY_INTERVAL: Duration = Duration::from_secs(1);
const NO_HIDDEN_FRAMES: [u8; 32] = [0; 32];
const NEEDS_HS2: &str = "3D themes need the HydroShift II OLED Curve";

const _: fn() = || {
    fn shared_across_threads<T: Send + Sync + std::fmt::Debug>() {}
    shared_across_threads::<Theme3dAsset>();
};

/// The push lock is held across the stop check and the queueing, so once
/// `request` returns no overlay can reach the slot of the next stream.
#[derive(Default)]
struct OverlayStop {
    requested: AtomicBool,
    push: Mutex<()>,
}

impl OverlayStop {
    fn request(&self) {
        let _push = self.push.lock();
        self.requested.store(true, Ordering::Release);
    }

    fn push_unless_requested(
        &self,
        push: impl FnOnce() -> anyhow::Result<()>,
    ) -> anyhow::Result<()> {
        let _push = self.push.lock();
        if self.requested.load(Ordering::Acquire) {
            return Ok(());
        }
        push()
    }
}

/// Unparks the worker so it sees the stop now rather than after its interval wait.
fn stop_overlay(stop: &OverlayStop, overlay: Option<&JoinHandle<()>>) {
    stop.request();
    if let Some(overlay) = overlay {
        overlay.thread().unpark();
    }
}

/// The FrameRate sent with each overlay must match the rate the stream set.
fn overlay_fps(theme_fps: f32) -> u8 {
    let max_fps = ScreenInfo::HYDROSHIFT2_OLED_CURVE.max_fps as f32;
    theme_fps.round().clamp(1.0, max_fps) as u8
}

/// Streams a 3D theme's video untouched and overlays its sensor values once a second.
pub(super) struct Theme3dSource {
    asset: Arc<Theme3dAsset>,
    transport: Option<SharedTransport>,
    stop: Arc<OverlayStop>,
    started: bool,
    overlay: Option<JoinHandle<()>>,
}

impl Theme3dSource {
    pub(super) fn new(asset: Arc<Theme3dAsset>) -> Theme3dSource {
        Theme3dSource {
            asset,
            transport: None,
            stop: Arc::default(),
            started: false,
            overlay: None,
        }
    }

    fn spawn_overlay(&self, transport: SharedTransport) -> std::io::Result<JoinHandle<()>> {
        let asset = Arc::clone(&self.asset);
        let stop = Arc::clone(&self.stop);
        let mut pusher = OverlayPusher::new(transport, overlay_fps(self.asset.fps()));
        thread::Builder::new()
            .name("lcd-3d-overlay".into())
            .spawn(move || {
                run_overlay_loop(
                    OVERLAY_INTERVAL,
                    &stop.requested,
                    || asset.read_values(),
                    |values| Ok(asset.render_overlay(values)?),
                    |png| stop.push_unless_requested(|| pusher.push_png(png)),
                )
            })
    }
}

impl FrameSource for Theme3dSource {
    fn request_stop(&mut self) {
        stop_overlay(&self.stop, self.overlay.as_ref());
        if let Some(transport) = &self.transport {
            transport.set_hide_frames(NO_HIDDEN_FRAMES);
        }
    }

    fn retirement_complete(&self) -> bool {
        self.overlay.as_ref().is_none_or(JoinHandle::is_finished)
    }

    fn start(&mut self, lcd: &LcdBackend) -> anyhow::Result<()> {
        if self.started || self.stop.requested.load(Ordering::Acquire) {
            return Ok(());
        }
        let LcdBackend::WinUsb(sender) = lcd else {
            anyhow::bail!(NEEDS_HS2);
        };
        anyhow::ensure!(sender.is_hs2_oled_curve(), NEEDS_HS2);
        let transport = sender
            .shared_transport()
            .ok_or_else(|| anyhow::anyhow!("LCD transport unavailable"))?;
        self.transport = Some(Arc::clone(&transport));
        transport.set_hide_frames(hide_frames_params(self.asset.hide_ranges()));
        sender.stream_h264(
            self.asset.video_path().to_path_buf(),
            true,
            self.asset.fps(),
        )?;
        self.started = true;
        if !self.asset.has_overlay() {
            return Ok(());
        }
        match self.spawn_overlay(transport) {
            Ok(overlay) => self.overlay = Some(overlay),
            Err(error) => {
                warn!("3D theme overlay worker did not start; playing without overlays: {error}")
            }
        }
        Ok(())
    }

    fn is_autonomous(&self) -> bool {
        true
    }
}

impl Drop for Theme3dSource {
    fn drop(&mut self) {
        // Hide frames are reset only in request_stop. A retired source is
        // dropped on the retirement worker, after the next source set its own.
        stop_overlay(&self.stop, self.overlay.as_ref());
        let Some(overlay) = self.overlay.take() else {
            return;
        };
        let deadline = Instant::now() + Duration::from_millis(100);
        while !overlay.is_finished() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(5));
        }
        if overlay.is_finished() {
            let _ = overlay.join();
        } else {
            // Safe to detach: it queues an overlay only after checking stop under the push lock.
            warn!("3D theme overlay worker is still reading sensors or rendering; detaching");
        }
    }
}

/// Renders only when the values differ from the last successful render and
/// pushes the latest PNG every tick, so an overlay dropped at stream start
/// comes back on the next tick. Failures are logged and never end the loop.
pub(super) fn run_overlay_loop(
    interval: Duration,
    stop: &AtomicBool,
    mut read: impl FnMut() -> Vec<Option<f32>>,
    mut render: impl FnMut(&[Option<f32>]) -> anyhow::Result<Vec<u8>>,
    mut push: impl FnMut(&[u8]) -> anyhow::Result<()>,
) {
    let mut rendered: Option<(Vec<Option<f32>>, Vec<u8>)> = None;
    let (mut render_failing, mut push_failing) = (false, false);
    while !stop.load(Ordering::Acquire) {
        let values = read();
        if rendered.as_ref().is_none_or(|(last, _)| *last != values) {
            match render(&values) {
                Ok(png) => {
                    rendered = Some((values, png));
                    render_failing = false;
                }
                Err(error) => log_overlay_failure(&mut render_failing, "render", &error),
            }
        }
        if stop.load(Ordering::Acquire) {
            break;
        }
        if let Some((_, png)) = &rendered {
            match push(png) {
                Ok(()) => push_failing = false,
                Err(error) => log_overlay_failure(&mut push_failing, "push", &error),
            }
        }
        thread::park_timeout(interval);
    }
}

fn log_overlay_failure(failing: &mut bool, stage: &str, error: &anyhow::Error) {
    if std::mem::replace(failing, true) {
        debug!("3D theme overlay {stage} still failing: {error:#}");
    } else {
        warn!("3D theme overlay {stage} failed; the video keeps playing: {error:#}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unchanged_values_render_once_but_push_every_tick() {
        let stop = AtomicBool::new(false);
        let (mut renders, mut pushes) = (0, 0);
        let mut ticks = 0;
        run_overlay_loop(
            Duration::from_millis(5),
            &stop,
            || {
                ticks += 1;
                if ticks == 4 {
                    stop.store(true, Ordering::Relaxed)
                }
                vec![Some(58.0)]
            },
            |_| {
                renders += 1;
                Ok(vec![1])
            },
            |_| {
                pushes += 1;
                Ok(())
            },
        );
        assert_eq!(renders, 1);
        assert!(pushes >= 3);
    }

    #[test]
    fn changed_values_render_again() {
        let stop = AtomicBool::new(false);
        let readings = [58.0, 58.0, 61.0, 61.0];
        let mut ticks = 0;
        let mut rendered = Vec::new();
        let mut pushed = Vec::new();
        run_overlay_loop(
            Duration::from_millis(5),
            &stop,
            || {
                let value = readings[ticks];
                ticks += 1;
                if ticks == readings.len() {
                    stop.store(true, Ordering::Relaxed)
                }
                vec![Some(value)]
            },
            |values| {
                rendered.push(values.to_vec());
                Ok(vec![values[0].unwrap() as u8])
            },
            |png| {
                pushed.push(png.to_vec());
                Ok(())
            },
        );
        assert_eq!(rendered, vec![vec![Some(58.0)], vec![Some(61.0)]]);
        assert_eq!(pushed, vec![vec![58], vec![58], vec![61]]);
    }

    #[test]
    fn push_errors_do_not_end_the_loop() {
        let stop = AtomicBool::new(false);
        let (mut ticks, mut pushes) = (0, 0);
        run_overlay_loop(
            Duration::from_millis(5),
            &stop,
            || {
                ticks += 1;
                if ticks == 4 {
                    stop.store(true, Ordering::Relaxed)
                }
                vec![Some(58.0)]
            },
            |_| Ok(vec![1]),
            |_| {
                pushes += 1;
                anyhow::bail!("overlay PNG exceeds the LCD payload limit")
            },
        );
        assert_eq!(ticks, 4);
        assert_eq!(pushes, 3);
    }

    #[test]
    fn failed_render_is_retried_and_nothing_is_pushed_before_a_success() {
        let stop = AtomicBool::new(false);
        let (mut ticks, mut renders) = (0, 0);
        let mut pushed = Vec::new();
        run_overlay_loop(
            Duration::from_millis(5),
            &stop,
            || {
                ticks += 1;
                if ticks == 4 {
                    stop.store(true, Ordering::Relaxed)
                }
                vec![Some(58.0)]
            },
            |_| {
                renders += 1;
                if renders == 1 {
                    anyhow::bail!("sprite decode failed")
                }
                Ok(vec![renders])
            },
            |png| {
                pushed.push(png.to_vec());
                Ok(())
            },
        );
        assert_eq!(renders, 2);
        assert_eq!(pushed, vec![vec![2], vec![2]]);
    }

    #[test]
    fn stop_during_render_skips_the_push() {
        let stop = AtomicBool::new(false);
        let mut pushes = 0;
        run_overlay_loop(
            Duration::from_millis(5),
            &stop,
            || vec![Some(58.0)],
            |_| {
                stop.store(true, Ordering::Relaxed);
                Ok(vec![1])
            },
            |_| {
                pushes += 1;
                Ok(())
            },
        );
        assert_eq!(pushes, 0);
    }

    #[test]
    fn stop_wakes_the_worker_long_before_its_interval_ends() {
        let stop = Arc::new(OverlayStop::default());
        let (pushed, pushes) = std::sync::mpsc::channel();
        let worker = {
            let stop = Arc::clone(&stop);
            thread::spawn(move || {
                run_overlay_loop(
                    Duration::from_secs(10),
                    &stop.requested,
                    || vec![Some(58.0)],
                    |_| Ok(vec![1]),
                    |_| {
                        let _ = pushed.send(());
                        Ok(())
                    },
                )
            })
        };
        pushes.recv_timeout(Duration::from_secs(5)).unwrap();
        // The push is the last step before the interval wait; let the worker park.
        thread::sleep(Duration::from_millis(100));
        let stopped_at = Instant::now();
        stop_overlay(&stop, Some(&worker));
        while !worker.is_finished() && stopped_at.elapsed() < Duration::from_secs(1) {
            thread::sleep(Duration::from_millis(5));
        }
        assert!(
            worker.is_finished(),
            "overlay worker still waiting 1 s after stop"
        );
        worker.join().unwrap();
    }

    #[test]
    fn overlay_frame_rate_is_the_clamped_stream_rate() {
        assert_eq!(overlay_fps(25.0), 25);
        assert_eq!(overlay_fps(29.97), 30);
        assert_eq!(overlay_fps(0.2), 1);
        assert_eq!(overlay_fps(144.0), 60);
    }
}
