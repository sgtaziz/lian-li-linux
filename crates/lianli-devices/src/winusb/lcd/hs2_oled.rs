use anyhow::Result;
use lianli_shared::screen::ScreenInfo;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration as StdDuration;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::core::{SharedTransport, WinUsbLcdCore};
use super::trait_::{BoxedWinUsbLcd, WinUsbLcd};

const WRITE_TIMEOUT: Duration = Duration::from_millis(2_000);
const READ_TIMEOUT: Duration = Duration::from_millis(200);
const STOP_CLOCK_ACK_POLLS: u32 = 40;
const NO_HIDDEN_FRAMES: [u8; 32] = [0; 32];

pub struct Hs2OledWinUsbLcd {
    core: WinUsbLcdCore,
    play_tick: u32,
    hide_frames_sent: [u8; 32],
}

/// HideShowFrames goes out only in `do_init_with`, so a changed value needs the
/// init again before the next stream, as L-Connect's theme switch does.
fn stream_init_needed(initialized: bool, sent: &[u8; 32], wanted: &[u8; 32]) -> bool {
    !initialized || sent != wanted
}

impl Hs2OledWinUsbLcd {
    pub(crate) fn new(
        device: rusb::Device<lianli_transport::UsbContext>,
        screen: ScreenInfo,
        name: &str,
    ) -> Result<Self> {
        let core = WinUsbLcdCore::open(device, screen, name, WRITE_TIMEOUT, READ_TIMEOUT, true)?;
        Ok(Self {
            core,
            play_tick: 0,
            hide_frames_sent: [0; 32],
        })
    }

    pub(crate) fn from_shared(
        transport: SharedTransport,
        screen: ScreenInfo,
        name: String,
    ) -> Self {
        Self {
            core: WinUsbLcdCore::from_shared(
                transport,
                screen,
                name,
                WRITE_TIMEOUT,
                READ_TIMEOUT,
                true,
            ),
            play_tick: 0,
            hide_frames_sent: [0; 32],
        }
    }

    fn do_init(&mut self) -> Result<()> {
        self.do_init_with(self.core.shared_transport().hide_frames())
    }

    fn do_init_with(&mut self, hide_frames: [u8; 32]) -> Result<()> {
        self.core.init_logging();
        self.core.reset_failure_state();
        self.core.read_firmware();

        let warn = self.core.builder_mut().warn_switch_header_winusb(false);
        self.core.send_command(warn, "WarnSwitch");

        self.core.stop_playback()?;

        let hide_show = self
            .core
            .builder_mut()
            .hide_show_frames_header_winusb(&hide_frames);
        self.core.send_command(hide_show, "SetHideShowFrames");
        self.hide_frames_sent = hide_frames;

        let sync = self.core.builder_mut().sync_clock_header_winusb(2);
        self.core.send_command(sync, "SyncClock");

        let mut _drained = false;
        for _ in 0..STOP_CLOCK_ACK_POLLS {
            match self.core.stop_clock_resp() {
                Some(resp) if resp.len() > 9 && resp[8] == 0xFF && resp[9] == 0xFF => {
                    _drained = true;
                    break;
                }
                Some(_) => std::thread::sleep(StdDuration::from_millis(50)),
                None => break,
            }
        }

        self.core.clear_png_cmd();
        self.core.clear_png_cmd();
        self.core.clear_jpg_layer();

        self.core.query_h264_block();
        self.core.initialized = true;
        Ok(())
    }

    fn init_for_stream(&mut self, wanted: [u8; 32]) -> Result<()> {
        if stream_init_needed(self.core.initialized, &self.hide_frames_sent, &wanted) {
            self.do_init_with(wanted)?;
        }
        Ok(())
    }

    fn capture_play_tick(&mut self) {
        const DOTNET_EPOCH_OFFSET_100NS: u64 = 621_355_680_000_000_000;
        let ticks100ns = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() / 100)
            .unwrap_or(0) as u64
            + DOTNET_EPOCH_OFFSET_100NS;
        self.play_tick = (ticks100ns & 0xFFFF_FFFF) as u32;
    }
}

impl WinUsbLcd for Hs2OledWinUsbLcd {
    fn packet_builder(&mut self) -> &mut crate::crypto::PacketBuilder {
        self.core.builder_mut()
    }
    fn observe_h264_transfer(&mut self, transferred: std::sync::Arc<AtomicBool>) {
        self.core.h264_transferred = Some(transferred);
    }
    fn screen_info(&self) -> &ScreenInfo {
        self.core.screen()
    }
    fn firmware_str(&self) -> Option<&str> {
        self.core.firmware_str()
    }
    fn shared_transport(&self) -> SharedTransport {
        self.core.shared_transport()
    }
    fn stop_playback(&mut self) -> Result<()> {
        self.core.stop_playback()
    }
    fn initialize(&mut self) -> Result<()> {
        if !self.core.initialized {
            self.do_init()?;
        }
        Ok(())
    }
    fn send_frame(&mut self, frame: &[u8]) -> Result<()> {
        if !self.core.initialized {
            self.do_init()?;
        }
        self.core.send_frame(frame)
    }
    fn send_frame_verified(&mut self, frame: &[u8]) -> Result<()> {
        if !self.core.initialized {
            self.do_init()?;
        }
        self.core.send_frame_verified(frame)
    }
    fn set_brightness_val(&mut self, brightness: u8) -> Result<()> {
        self.core.set_brightness_val(brightness)
    }
    fn switch_to_desktop_mode(&mut self) -> Result<()> {
        self.core.switch_to_desktop_mode()
    }
    fn stream_h264(
        &mut self,
        path: &Path,
        looping: bool,
        stop: &AtomicBool,
        fps: f32,
    ) -> Result<()> {
        self.init_for_stream(self.core.shared_transport().hide_frames())?;
        self.capture_play_tick();
        self.core.apply_stream_fps(fps)?;
        self.core.stream_h264(
            path,
            looping,
            stop,
            fps,
            self.core.screen().play_count,
            self.play_tick,
        )
    }
    fn stream_h264_reader(
        &mut self,
        reader: &mut dyn std::io::Read,
        stop: &AtomicBool,
        fps: f32,
    ) -> Result<()> {
        // Live streams are never 3D themes. The shared value is left alone so the
        // daemon stays its only writer and cannot lose a theme's ranges to this thread.
        self.init_for_stream(NO_HIDDEN_FRAMES)?;
        self.capture_play_tick();
        self.core.apply_stream_fps(fps)?;
        self.core
            .stream_h264_reader(reader, stop, self.core.screen().play_count, self.play_tick)
    }
}

pub(crate) fn boxed(
    device: rusb::Device<lianli_transport::UsbContext>,
    screen: ScreenInfo,
    name: &str,
) -> Result<BoxedWinUsbLcd> {
    Ok(Box::new(Hs2OledWinUsbLcd::new(device, screen, name)?))
}

#[cfg(test)]
mod tests {
    use super::super::overlay::hide_frames_params;
    use super::*;

    #[test]
    fn changed_hide_frames_reinit_once_and_unchanged_values_do_not() {
        let none = [0u8; 32];
        let flower = hide_frames_params(&[[150, 308], [455, 569]]);
        assert!(!stream_init_needed(true, &none, &none));
        assert!(stream_init_needed(true, &none, &flower));
        assert!(!stream_init_needed(true, &flower, &flower));
        assert!(stream_init_needed(true, &flower, &none));
        assert!(stream_init_needed(false, &none, &none));
    }
}
