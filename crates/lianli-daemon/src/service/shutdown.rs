use super::ServiceManager;
use tracing::info;

impl ServiceManager {
    pub(super) fn shutdown(&mut self) {
        let t0 = std::time::Instant::now();
        let mark = |step: &str, t0: std::time::Instant| {
            info!("shutdown step '{step}' done at {:?}", t0.elapsed());
        };

        info!("shutdown: begin");
        {
            let state = self.ipc.state.lock();
            state.catalog_control.stop();
            state.theme3d_import_control.cancel();
        }
        self.media_preparation.cancel();
        self.startup_image_job.take();
        self.display_switch.take();
        lianli_transport::usb::SHUTTING_DOWN.store(true, std::sync::atomic::Ordering::Relaxed);
        self.wireless_recovery.cancel();
        self.lcd_group_recovery.stop();

        // The direct-color writer shares this stop flag and is joined below.
        self.openrgb
            .stop
            .store(true, std::sync::atomic::Ordering::Relaxed);

        if let Some(writer) = self.controllers.direct_color_writer.take() {
            if writer.join().is_err() {
                tracing::warn!("Direct RGB writer panicked during shutdown");
            }
        }

        if let Some(rgb) = &self.controllers.rgb {
            rgb.lock().stop();
        }

        self.cancel_pixel_clean_preparation();
        self.pixel_clean_sessions.clear();
        self.desktop_displays.shutdown();
        mark("desktop_displays", t0);

        let turn_off_lcds = self
            .config
            .as_ref()
            .is_none_or(|config| config.turn_off_lcds_on_shutdown);
        let mut targets = std::mem::take(&mut *self.targets.lock());
        for target in targets.values_mut() {
            if let Err(e) = target.shutdown(
                Some(&self.wireless),
                &mut self.packet_builder,
                turn_off_lcds,
            ) {
                tracing::warn!("Failed to shut down LCD {}: {e:#}", target.device_identity);
            }
        }
        drop(targets);
        mark("targets", t0);

        // Controllers (fan / AIO / RGB / direct-color writer)
        self.controllers.shutdown();
        mark("controllers", t0);
        drop(std::mem::take(&mut self.media_preparation));

        // Drop RGB controller reference from IPC state before clearing the
        // device registry so device handles are released cleanly.
        {
            let mut state = self.ipc.state.lock();
            state.rgb_controller = None;
            state.pixel_clean_states.clear();
        }
        self.registry.clear();
        mark("registry", t0);

        self.wireless_recovery.shutdown();
        self.wireless.stop();
        if let Some((_, job)) = self.wireless_rebind_job.take() {
            if job.join().is_err() {
                tracing::warn!("Wireless rebind thread panicked during shutdown");
            }
        }
        mark("wireless", t0);
        self.openrgb.shutdown();
        mark("openrgb", t0);
        self.ipc.shutdown();
        mark("ipc", t0);
        info!("Daemon shutdown complete in {:?}", t0.elapsed());
    }
}
