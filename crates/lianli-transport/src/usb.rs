//! USB bulk / WinUSB-style transport.
//!
//! Wraps a `rusb::DeviceHandle` for devices that speak bulk or interrupt
//! transfers on fixed endpoints (EP 0x01 out, EP 0x81 in). Used by every
//! non-HID USB device: wireless dongles, WinUSB LCDs (HydroShift II / Lancool
//! 207 / Universal Screen), WinUSB LED controllers, and TURZX desktop-mode
//! displays.

use crate::error::TransportError;
use crate::UsbContext;
use rusb::{Device, DeviceHandle};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tracing::{debug, warn};

/// Default OUT endpoint address (vendor-defined but consistent across the
/// Lian Li USB-bulk fleet).
pub const EP_OUT: u8 = 0x01;
/// Default IN endpoint address.
pub const EP_IN: u8 = 0x81;
/// Default timeout for ordinary control transfers.
pub const USB_TIMEOUT: Duration = Duration::from_millis(5_000);
/// Per-frame write timeout for LCD streaming (tight to keep frame pacing tight).
pub const LCD_WRITE_TIMEOUT: Duration = Duration::from_millis(200);
/// Per-frame read timeout for LCD status polling.
pub const LCD_READ_TIMEOUT: Duration = Duration::from_millis(2_000);

/// Stops ordinary I/O while workers drain during daemon shutdown.
pub static SHUTTING_DOWN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

thread_local! {
    static TEARDOWN_DEADLINE: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// Permit a bounded teardown transaction on the calling thread only.
pub fn with_teardown_io<T>(timeout: Duration, operation: impl FnOnce() -> T) -> T {
    struct Reset(Option<Instant>);
    impl Drop for Reset {
        fn drop(&mut self) {
            TEARDOWN_DEADLINE.set(self.0);
        }
    }
    let deadline = Instant::now() + timeout;
    let previous = TEARDOWN_DEADLINE.get();
    let _reset = Reset(previous);
    TEARDOWN_DEADLINE.set(Some(previous.map_or(deadline, |old| old.min(deadline))));
    operation()
}

/// True once shutdown has begun; long loops must bail out promptly.
pub fn shutting_down() -> bool {
    SHUTTING_DOWN.load(std::sync::atomic::Ordering::Relaxed)
        && !TEARDOWN_DEADLINE
            .get()
            .is_some_and(|until| Instant::now() < until)
}

fn transfer_timeout(timeout: Duration) -> Result<Duration, TransportError> {
    if shutting_down() {
        return Err(TransportError::Usb(rusb::Error::Interrupted));
    }
    if let Some(until) = TEARDOWN_DEADLINE.get() {
        let remaining = until.saturating_duration_since(Instant::now());
        if remaining < Duration::from_millis(1) {
            return Err(TransportError::Usb(rusb::Error::Interrupted));
        }
        return Ok(timeout.min(remaining));
    }
    Ok(timeout)
}

pub struct RusbBulk {
    handle: DeviceHandle<UsbContext>,
    ep_out: u8,
    ep_in: u8,
    ep_in_interrupt: bool,
    ep_out_interrupt: bool,
    /// All interfaces we hold for the lifetime of this transport.
    /// Held continuously so the kernel can't re-bind and reject our writes.
    claimed: Vec<u8>,
    disconnected: AtomicBool,
}

impl RusbBulk {
    pub fn open(vid: u16, pid: u16) -> Result<Self, TransportError> {
        let device = crate::usb_context::devices()?
            .iter()
            .find(|d| {
                d.device_descriptor()
                    .map(|desc| desc.vendor_id() == vid && desc.product_id() == pid)
                    .unwrap_or(false)
            })
            .ok_or(TransportError::DeviceNotFound { vid, pid })?;
        let (ep_in_interrupt, ep_out_interrupt) = detect_endpoint_types(&device);
        let handle = device.open()?;
        Ok(Self {
            handle,
            ep_out: EP_OUT,
            ep_in: EP_IN,
            ep_in_interrupt,
            ep_out_interrupt,
            claimed: Vec::new(),
            disconnected: AtomicBool::new(false),
        })
    }

    pub fn open_device(device: Device<UsbContext>) -> Result<Self, TransportError> {
        let (ep_in_interrupt, ep_out_interrupt) = detect_endpoint_types(&device);
        let handle = device.open()?;
        Ok(Self {
            handle,
            ep_out: EP_OUT,
            ep_in: EP_IN,
            ep_in_interrupt,
            ep_out_interrupt,
            claimed: Vec::new(),
            disconnected: AtomicBool::new(false),
        })
    }

    /// Detaches kernel drivers, selects configuration 1 and claims the vendor
    /// interfaces. Does not send SET_INTERFACE: the dongles drop the next OUT packet after it.
    pub fn detach_and_configure(&mut self, name: &str) -> Result<(), TransportError> {
        self.detach_and_configure_with_cancel(name, || false)
    }

    pub fn detach_and_configure_with_cancel(
        &mut self,
        name: &str,
        cancelled: impl Fn() -> bool,
    ) -> Result<(), TransportError> {
        if shutting_down() || cancelled() {
            return Err(rusb::Error::Interrupted.into());
        }
        match self.handle.kernel_driver_active(0) {
            Ok(true) => {
                self.handle.detach_kernel_driver(0)?;
                debug!("Detached kernel driver from {name}");
            }
            Ok(false) => {}
            Err(rusb::Error::NotSupported) => {}
            Err(e) => return Err(e.into()),
        }

        let need_reconfig = self
            .handle
            .device()
            .active_config_descriptor()
            .ok()
            .map(|c| c.number() != 1)
            .unwrap_or(true);
        if need_reconfig {
            match self.handle.set_active_configuration(1) {
                Ok(()) | Err(rusb::Error::Busy) | Err(rusb::Error::NotFound) => {}
                Err(e) => {
                    debug!("{name} set_active_configuration: {e}, continuing");
                }
            }
        }

        match self.handle.claim_interface(0) {
            Ok(()) => {
                self.claimed.push(0);
            }
            Err(rusb::Error::Busy) => {
                // A busy interface is expected once shutdown starts, since
                // handles are still held while their owners are being
                // joined. Do not warn or sit through the retry loop.
                if shutting_down() || cancelled() {
                    debug!("{name} interface 0 busy while shutting down, not retrying");
                    return Err(rusb::Error::Busy.into());
                }
                warn!("{name} interface 0 busy, retrying...");
                let mut claimed = false;
                for attempt in 1..=20u32 {
                    if shutting_down() || cancelled() {
                        debug!("{name}: aborting interface claim, shutting down");
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(250));
                    if shutting_down() || cancelled() {
                        return Err(rusb::Error::Interrupted.into());
                    }
                    if let Ok(true) = self.handle.kernel_driver_active(0) {
                        let _ = self.handle.detach_kernel_driver(0);
                    }
                    match self.handle.claim_interface(0) {
                        Ok(()) => {
                            claimed = true;
                            break;
                        }
                        Err(rusb::Error::Busy) => {
                            debug!("{name} interface 0 still busy (attempt {attempt}/20)");
                            continue;
                        }
                        Err(e) => return Err(e.into()),
                    }
                }
                if !claimed {
                    return Err(rusb::Error::Busy.into());
                }
                self.claimed.push(0);
            }
            Err(e) => return Err(e.into()),
        }

        if let Ok(config) = self.handle.device().active_config_descriptor() {
            for iface in config.interfaces() {
                let num = iface.number();
                if num == 0 || self.claimed.contains(&num) {
                    continue;
                }
                if let Ok(true) = self.handle.kernel_driver_active(num) {
                    let _ = self.handle.detach_kernel_driver(num);
                }
                match self.handle.claim_interface(num) {
                    Ok(()) => {
                        self.claimed.push(num);
                        debug!("{name}: claimed extra interface {num}");
                    }
                    Err(e) => warn!("{name}: claim extra interface {num} failed: {e}"),
                }
            }
        }

        Ok(())
    }

    fn observe<T>(&self, result: rusb::Result<T>) -> rusb::Result<T> {
        if matches!(result, Err(rusb::Error::NoDevice)) {
            self.disconnected.store(true, Ordering::Relaxed);
        }
        result
    }

    pub fn is_disconnected(&self) -> bool {
        self.disconnected.load(Ordering::Relaxed)
    }

    pub fn write(&self, data: &[u8], timeout: Duration) -> Result<usize, TransportError> {
        let timeout = transfer_timeout(timeout)?;
        let n = self.observe(if self.ep_out_interrupt {
            self.handle.write_interrupt(self.ep_out, data, timeout)
        } else {
            self.handle.write_bulk(self.ep_out, data, timeout)
        })?;
        if n != data.len() {
            warn!(
                "USB short write: {n}/{} bytes on EP 0x{:02x} ({})",
                data.len(),
                self.ep_out,
                if self.ep_out_interrupt {
                    "interrupt"
                } else {
                    "bulk"
                }
            );
        }
        Ok(n)
    }

    /// Write all data, handling short writes by continuing from the offset
    /// where the previous transfer left off. Each sub-transfer uses the same
    /// timeout, so the total worst-case is `timeout * number_of_chunks`.
    pub fn write_full(&self, data: &[u8], timeout: Duration) -> Result<(), TransportError> {
        let timeout = transfer_timeout(timeout)?;
        let mut offset = 0usize;
        while offset < data.len() {
            let timeout = transfer_timeout(timeout)?;
            let n = self.observe(if self.ep_out_interrupt {
                self.handle
                    .write_interrupt(self.ep_out, &data[offset..], timeout)
            } else {
                self.handle
                    .write_bulk(self.ep_out, &data[offset..], timeout)
            })?;
            if n == 0 {
                return Err(TransportError::Write(format!(
                    "zero-length USB write at offset {offset}/{}",
                    data.len()
                )));
            }
            offset += n;
        }
        Ok(())
    }

    /// Like `write_full`, but a failure reports how much of `data` the device
    /// accepted and whether it can have received any of it.
    pub fn write_full_counted(
        &self,
        data: &[u8],
        timeout: Duration,
    ) -> Result<(), IncompleteWrite> {
        write_counted(data, self.ep_out_interrupt, |rest| {
            let timeout = transfer_timeout(timeout)?;
            Ok(self.observe(if self.ep_out_interrupt {
                self.handle.write_interrupt(self.ep_out, rest, timeout)
            } else {
                self.handle.write_bulk(self.ep_out, rest, timeout)
            })?)
        })
    }

    pub fn read(&self, buf: &mut [u8], timeout: Duration) -> Result<usize, TransportError> {
        let timeout = transfer_timeout(timeout)?;
        if self.ep_in_interrupt {
            Ok(self.observe(self.handle.read_interrupt(self.ep_in, buf, timeout))?)
        } else {
            Ok(self.observe(self.handle.read_bulk(self.ep_in, buf, timeout))?)
        }
    }

    pub fn control_in(
        &self,
        request_type: u8,
        request: u8,
        value: u16,
        index: u16,
        buf: &mut [u8],
        timeout: Duration,
    ) -> Result<usize, TransportError> {
        if shutting_down() {
            return Err(TransportError::Usb(rusb::Error::Interrupted));
        }
        Ok(self
            .handle
            .read_control(request_type, request, value, index, buf, timeout)?)
    }

    pub fn control_out(
        &self,
        request_type: u8,
        request: u8,
        value: u16,
        index: u16,
        data: &[u8],
        timeout: Duration,
    ) -> Result<usize, TransportError> {
        if shutting_down() {
            return Err(TransportError::Usb(rusb::Error::Interrupted));
        }
        Ok(self
            .handle
            .write_control(request_type, request, value, index, data, timeout)?)
    }

    /// Drain any remaining data from the read pipe.
    pub fn read_flush(&self) {
        let mut buf = [0u8; 512];
        loop {
            match self.read(&mut buf, Duration::from_millis(5)) {
                Ok(n) if n > 0 => continue,
                _ => break,
            }
        }
    }

    /// Read chunks until silence (mirrors WinUsb `ReadAll`). Returns total bytes.
    pub fn read_silence(
        &self,
        buf: &mut [u8],
        first_timeout: Duration,
        chunk_timeout: Duration,
    ) -> usize {
        let mut chunk = [0u8; 64];
        let mut total = 0usize;
        let mut timeout = first_timeout;
        loop {
            match self.read(&mut chunk, timeout) {
                Ok(n) if n > 0 => {
                    timeout = chunk_timeout;
                    let n = n.min(buf.len() - total);
                    buf[total..total + n].copy_from_slice(&chunk[..n]);
                    total += n;
                    if total == buf.len() {
                        break;
                    }
                }
                _ => break,
            }
        }
        total
    }

    /// Silence ends a response successfully; other USB errors discard partial data.
    pub fn read_silence_checked(
        &self,
        buf: &mut [u8],
        first_timeout: Duration,
        chunk_timeout: Duration,
    ) -> Result<usize, TransportError> {
        read_chunks_until_silence(buf, first_timeout, chunk_timeout, |chunk, timeout| {
            self.read(chunk, timeout)
        })
    }

    pub fn release(&self) {
        for &iface in self.claimed.iter().rev() {
            let _ = self.handle.release_interface(iface);
        }
    }

    pub fn reset(&self) -> Result<(), TransportError> {
        Ok(self.handle.reset()?)
    }

    pub fn clear_halt(&self, endpoint: u8) -> Result<(), TransportError> {
        Ok(self.handle.clear_halt(endpoint)?)
    }

    /// Clears halts on both bulk endpoints; a reopen alone does not.
    pub fn clear_halts(&self) -> Result<(), TransportError> {
        let out = self.clear_halt(self.ep_out);
        let input = self.clear_halt(self.ep_in);
        out.and(input)
    }

    pub fn inner(&self) -> &DeviceHandle<UsbContext> {
        &self.handle
    }

    pub fn read_serial(&self, device: &Device<UsbContext>) -> Option<String> {
        let desc = device.device_descriptor().ok()?;
        self.handle.read_serial_number_string_ascii(&desc).ok()
    }
}

impl Drop for RusbBulk {
    fn drop(&mut self) {
        for &iface in self.claimed.iter().rev() {
            let _ = self.handle.release_interface(iface);
            let _ = self.handle.attach_kernel_driver(iface);
        }
    }
}

fn read_chunks_until_silence(
    buf: &mut [u8],
    first_timeout: Duration,
    chunk_timeout: Duration,
    mut read: impl FnMut(&mut [u8], Duration) -> Result<usize, TransportError>,
) -> Result<usize, TransportError> {
    let mut total = 0;
    let mut timeout = first_timeout;
    let mut chunk = [0u8; 64];
    while total < buf.len() {
        match read(&mut chunk, timeout) {
            Ok(0)
            | Err(TransportError::Usb(rusb::Error::Timeout))
            | Err(TransportError::Timeout) => break,
            Ok(n) => {
                let n = n.min(chunk.len()).min(buf.len() - total);
                buf[total..total + n].copy_from_slice(&chunk[..n]);
                total += n;
                timeout = chunk_timeout;
            }
            Err(error) => return Err(error),
        }
    }
    Ok(total)
}

/// A write that stopped before all of its data was sent.
#[derive(Debug)]
pub struct IncompleteWrite {
    /// Bytes the device accepted before the transfer that failed.
    pub written: usize,
    /// No byte of the data can have reached the device.
    pub sent_nothing: bool,
    pub error: TransportError,
}

/// rusb reports a transfer that moved data before it timed out or was
/// interrupted as a short `Ok`, so those errors mean it moved nothing. The
/// exception is a timed-out interrupt transfer: rusb drops its count, as it
/// does for every other error.
fn write_counted(
    data: &[u8],
    ep_out_interrupt: bool,
    mut write: impl FnMut(&[u8]) -> Result<usize, TransportError>,
) -> Result<(), IncompleteWrite> {
    let mut written = 0;
    while written < data.len() {
        match write(&data[written..]) {
            Ok(0) => {
                return Err(IncompleteWrite {
                    written,
                    sent_nothing: written == 0,
                    error: TransportError::Write(format!(
                        "zero-length USB write at offset {written}/{}",
                        data.len()
                    )),
                })
            }
            Ok(n) => written += n,
            Err(error) => {
                let moved_nothing = match error {
                    TransportError::Usb(rusb::Error::Interrupted) => true,
                    TransportError::Usb(rusb::Error::Timeout) => !ep_out_interrupt,
                    _ => false,
                };
                return Err(IncompleteWrite {
                    written,
                    sent_nothing: written == 0 && moved_nothing,
                    error,
                });
            }
        }
    }
    Ok(())
}

/// Detect whether EP_IN and EP_OUT are interrupt endpoints by reading the
/// USB descriptor. Returns `(ep_in_is_interrupt, ep_out_is_interrupt)`.
fn detect_endpoint_types(device: &Device<UsbContext>) -> (bool, bool) {
    let config = match device.active_config_descriptor() {
        Ok(c) => c,
        Err(_) => return (false, false),
    };
    let mut in_interrupt = false;
    let mut out_interrupt = false;
    for iface in config.interfaces() {
        for desc in iface.descriptors() {
            for ep in desc.endpoint_descriptors() {
                if ep.address() == EP_IN && ep.transfer_type() == rusb::TransferType::Interrupt {
                    in_interrupt = true;
                }
                if ep.address() == EP_OUT && ep.transfer_type() == rusb::TransferType::Interrupt {
                    out_interrupt = true;
                }
            }
        }
    }
    debug!(
        "Endpoint types: IN=0x{:02x} {}, OUT=0x{:02x} {}",
        EP_IN,
        if in_interrupt { "interrupt" } else { "bulk" },
        EP_OUT,
        if out_interrupt { "interrupt" } else { "bulk" },
    );
    (in_interrupt, out_interrupt)
}

/// Find all USB devices matching a VID/PID, sorted by bus/address.
pub fn find_usb_devices(vid: u16, pid: u16) -> Result<Vec<Device<UsbContext>>, TransportError> {
    let devices = crate::usb_context::devices()?;
    let mut list = Vec::new();
    for device in devices.iter() {
        if let Ok(desc) = device.device_descriptor() {
            if desc.vendor_id() == vid && desc.product_id() == pid {
                list.push(device);
            }
        }
    }
    list.sort_by_key(|dev| (dev.bus_number(), dev.address()));
    Ok(list)
}

#[cfg(test)]
mod teardown_tests {
    use super::*;

    #[test]
    fn teardown_permission_is_thread_local_and_restored_after_unwind() {
        assert!(TEARDOWN_DEADLINE.get().is_none());
        let result = std::panic::catch_unwind(|| {
            with_teardown_io(Duration::from_secs(1), || {
                assert!(TEARDOWN_DEADLINE.get().is_some());
                std::thread::spawn(|| assert!(TEARDOWN_DEADLINE.get().is_none()))
                    .join()
                    .unwrap();
                panic!("exercise teardown unwind");
            });
        });
        assert!(result.is_err());
        assert!(TEARDOWN_DEADLINE.get().is_none());
    }

    #[test]
    fn expired_teardown_never_uses_a_zero_usb_timeout() {
        with_teardown_io(Duration::ZERO, || {
            assert!(transfer_timeout(Duration::from_secs(5)).is_err());
            with_teardown_io(Duration::from_secs(5), || {
                assert!(transfer_timeout(Duration::from_secs(5)).is_err());
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_read_returns_empty_response_on_initial_timeout() {
        let result = read_chunks_until_silence(&mut [0; 512], USB_TIMEOUT, USB_TIMEOUT, |_, _| {
            Err(rusb::Error::Timeout.into())
        });
        assert_eq!(result.unwrap(), 0);
    }

    #[test]
    fn checked_read_keeps_partial_response_on_silence() {
        let first = Duration::from_millis(100);
        let next = Duration::from_millis(10);
        let mut calls = 0;
        let mut buf = [0; 512];
        let len = read_chunks_until_silence(&mut buf, first, next, |chunk, timeout| {
            calls += 1;
            if calls == 1 {
                assert_eq!(timeout, first);
                chunk[..3].copy_from_slice(&[0x10, 0, 0x80]);
                Ok(3)
            } else {
                assert_eq!(timeout, next);
                Err(rusb::Error::Timeout.into())
            }
        })
        .unwrap();
        assert_eq!(len, 3);
        assert_eq!(&buf[..len], &[0x10, 0, 0x80]);
    }

    #[test]
    fn checked_read_reports_disconnect_after_partial_response() {
        let mut calls = 0;
        let result =
            read_chunks_until_silence(&mut [0; 512], USB_TIMEOUT, USB_TIMEOUT, |chunk, _| {
                calls += 1;
                if calls == 1 {
                    chunk.fill(0x10);
                    Ok(64)
                } else {
                    Err(rusb::Error::NoDevice.into())
                }
            });
        assert!(matches!(
            result,
            Err(TransportError::Usb(rusb::Error::NoDevice))
        ));
    }

    #[test]
    fn checked_read_stops_at_capacity_and_empty_buffers_do_not_read() {
        let mut calls = 0;
        let mut buf = [0; 64];
        assert_eq!(
            read_chunks_until_silence(&mut buf, USB_TIMEOUT, USB_TIMEOUT, |chunk, _| {
                calls += 1;
                chunk.fill(9);
                Ok(64)
            })
            .unwrap(),
            64
        );
        assert_eq!(calls, 1);
        assert_eq!(buf, [9; 64]);
        assert_eq!(
            read_chunks_until_silence(&mut [], USB_TIMEOUT, USB_TIMEOUT, |_, _| panic!(
                "empty buffer"
            ))
            .unwrap(),
            0
        );
    }

    #[test]
    fn counted_write_finishes_data_split_over_short_transfers() {
        let data = [0; 10];
        let mut offsets = Vec::new();
        let mut accepted = [3, 3, 4].into_iter();
        write_counted(&data, false, |rest| {
            offsets.push(data.len() - rest.len());
            Ok(accepted.next().expect("no transfer once all data is sent"))
        })
        .unwrap();
        assert_eq!(offsets, [0, 3, 6]);
    }

    #[test]
    fn counted_write_reports_bytes_accepted_before_the_failing_transfer() {
        let mut results = [Ok(4), Ok(3), Err(rusb::Error::Timeout.into())].into_iter();
        let failure = write_counted(&[0; 10], false, |_| {
            results.next().expect("no transfer after a failure")
        })
        .unwrap_err();
        assert_eq!(failure.written, 7);
        assert!(!failure.sent_nothing);
        assert!(matches!(
            failure.error,
            TransportError::Usb(rusb::Error::Timeout)
        ));

        let mut results = [Ok(3), Ok(0)].into_iter();
        let failure = write_counted(&[0; 10], false, |_| {
            results.next().expect("no transfer after a failure")
        })
        .unwrap_err();
        assert_eq!(failure.written, 3);
        assert!(!failure.sent_nothing);
        assert!(matches!(failure.error, TransportError::Write(_)));
    }

    #[test]
    fn counted_write_sent_nothing_only_when_no_byte_can_have_moved() {
        let first_transfer = |result: Result<usize, TransportError>, ep_out_interrupt| {
            let mut result = Some(result);
            let failure = write_counted(&[0; 4], ep_out_interrupt, |_| {
                result.take().expect("no transfer after a failure")
            })
            .unwrap_err();
            assert_eq!(failure.written, 0);
            failure.sent_nothing
        };
        assert!(first_transfer(Err(rusb::Error::Timeout.into()), false));
        assert!(!first_transfer(Err(rusb::Error::Timeout.into()), true));
        assert!(first_transfer(Err(rusb::Error::Interrupted.into()), false));
        assert!(first_transfer(Err(rusb::Error::Interrupted.into()), true));
        assert!(first_transfer(Ok(0), false));
        for error in [
            rusb::Error::Pipe,
            rusb::Error::Io,
            rusb::Error::NoDevice,
            rusb::Error::Overflow,
        ] {
            assert!(!first_transfer(Err(error.into()), false), "{error}");
        }
    }
}
