use super::core::SharedTransport;
use crate::crypto::PacketBuilder;
use lianli_transport::usb::IncompleteWrite;
use parking_lot::Mutex;
use std::time::{Duration, Instant};
use tracing::{debug, info, warn};

/// L-Connect pushes an overlay about once a second during H.264 play,
/// even at buffer level 3-4, so overlays are paced by time alone.
pub const OVERLAY_MIN_GAP: Duration = Duration::from_millis(900);

const MAX_OVERLAY_PNG: usize = 1_048_576;

/// Latest overlay batch waiting for the stream thread, plus when one last went out.
#[derive(Default)]
pub(crate) struct OverlaySlot {
    packets: Mutex<Option<Vec<Vec<u8>>>>,
    last_sent: Mutex<Option<Instant>>,
}

impl OverlaySlot {
    pub(crate) fn put(&self, packets: Vec<Vec<u8>>) {
        *self.packets.lock() = Some(packets);
    }

    pub(crate) fn take_due(&self, now: Instant) -> Option<Vec<Vec<u8>>> {
        let mut packets = self.packets.lock();
        packets.as_ref()?;
        let mut last_sent = self.last_sent.lock();
        if last_sent.is_some_and(|at| now.saturating_duration_since(at) < OVERLAY_MIN_GAP) {
            return None;
        }
        *last_sent = Some(now);
        packets.take()
    }

    pub(crate) fn clear(&self) {
        let mut packets = self.packets.lock();
        *packets = None;
        *self.last_sent.lock() = None;
    }
}

pub fn overlay_packets(
    builder: &mut PacketBuilder,
    png: &[u8],
    fps: u8,
) -> anyhow::Result<Vec<Vec<u8>>> {
    anyhow::ensure!(
        png.len() <= MAX_OVERLAY_PNG,
        "overlay PNG of {} bytes exceeds the {MAX_OVERLAY_PNG} byte LCD payload limit",
        png.len()
    );
    let frame_rate = builder.frame_rate_header_winusb(fps);
    let mut push_png = builder.png_header_winusb(png.len());
    push_png.extend_from_slice(png);
    Ok(vec![frame_rate, push_png])
}

/// Provisional HideShowFrames layout: up to four (start, end) frame pairs as
/// big-endian u32, the rest zero. Not yet confirmed against an L-Connect capture.
pub fn hide_frames_params(ranges: &[[u32; 2]]) -> [u8; 32] {
    let mut params = [0u8; 32];
    for (slot, [start, end]) in params.as_chunks_mut::<8>().0.iter_mut().zip(ranges) {
        slot[..4].copy_from_slice(&start.to_be_bytes());
        slot[4..].copy_from_slice(&end.to_be_bytes());
    }
    params
}

/// An overlay that sent nothing is dropped so the video continues. Batches
/// come about once a second, so `failing` limits that log to the first
/// failure and the recovery. A packet the panel may hold part of is returned
/// as an error instead, because nothing may follow it on the stream.
pub(crate) fn send_overlay_packets(
    packets: &[Vec<u8>],
    failing: &mut bool,
    mut send: impl FnMut(&[u8]) -> Result<(), IncompleteWrite>,
) -> anyhow::Result<usize> {
    for (sent, packet) in packets.iter().enumerate() {
        if let Err(failure) = send(packet) {
            let total = packets.len();
            if !failure.sent_nothing {
                let error = anyhow::Error::from(failure.error).context(format!(
                    "LCD overlay packet {} of {total} stopped after {} of {} bytes",
                    sent + 1,
                    failure.written,
                    packet.len()
                ));
                warn!("{error:#}; the panel may hold part of it, so the stream stops");
                return Err(error);
            }
            let error = failure.error;
            if std::mem::replace(failing, true) {
                debug!(
                    "LCD overlay write still failing after {sent} of {total} packets: {error:#}"
                );
            } else {
                warn!(
                    "LCD overlay write failed after {sent} of {total} packets; overlays are skipped until a write succeeds: {error:#}"
                );
            }
            return Ok(sent);
        }
    }
    if std::mem::take(failing) {
        info!("LCD overlay writes recovered");
    }
    Ok(packets.len())
}

/// Queues overlay PNGs for the stream thread to send between H.264 chunks.
pub struct OverlayPusher {
    link: SharedTransport,
    builder: PacketBuilder,
    fps: u8,
}

impl OverlayPusher {
    pub fn new(link: SharedTransport, fps: u8) -> Self {
        Self {
            link,
            builder: PacketBuilder::new(),
            fps,
        }
    }

    pub fn push_png(&mut self, png: &[u8]) -> anyhow::Result<()> {
        let packets = overlay_packets(&mut self.builder, png, self.fps)?;
        self.link.queue_overlay(packets);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use des::cipher::{block_padding::Pkcs7, BlockDecryptMut, KeyIvInit};

    fn header(packet: &[u8]) -> Vec<u8> {
        let mut encrypted = packet[..504].to_vec();
        cbc::Decryptor::<des::Des>::new_from_slices(b"slv3tuzx", b"slv3tuzx")
            .unwrap()
            .decrypt_padded_mut::<Pkcs7>(&mut encrypted)
            .unwrap()
            .to_vec()
    }

    #[test]
    fn slot_is_latest_wins_and_paced() {
        let slot = OverlaySlot::default();
        let t0 = Instant::now();
        slot.put(vec![vec![1]]);
        slot.put(vec![vec![2]]);
        assert_eq!(slot.take_due(t0), Some(vec![vec![2]]));
        slot.put(vec![vec![3]]);
        assert_eq!(slot.take_due(t0 + Duration::from_millis(500)), None);
        assert_eq!(slot.take_due(t0 + OVERLAY_MIN_GAP), Some(vec![vec![3]]));
    }

    #[test]
    fn cleared_slot_yields_nothing() {
        let slot = OverlaySlot::default();
        slot.put(vec![vec![1]]);
        slot.clear();
        assert_eq!(slot.take_due(Instant::now() + Duration::from_secs(5)), None);
    }

    #[test]
    fn clear_at_stream_begin_drops_late_push_and_restarts_pacing() {
        let slot = OverlaySlot::default();
        let t0 = Instant::now();
        slot.put(vec![vec![1]]);
        assert_eq!(slot.take_due(t0), Some(vec![vec![1]]));
        slot.put(vec![vec![2]]);
        slot.clear();
        let first_chunk = t0 + Duration::from_millis(10);
        assert_eq!(slot.take_due(first_chunk), None);
        slot.put(vec![vec![3]]);
        assert_eq!(slot.take_due(first_chunk), Some(vec![vec![3]]));
    }

    #[test]
    fn overlay_packets_are_framerate_then_png() {
        let mut b = PacketBuilder::new();
        let png = vec![0x89, b'P', b'N', b'G', 1, 2, 3];
        let p = overlay_packets(&mut b, &png, 25).unwrap();
        assert_eq!(p.len(), 2);
        assert_eq!(header(&p[0])[0], crate::crypto::CMD_FRAME_RATE);
        assert_eq!(header(&p[0])[8], 25);
        assert_eq!(header(&p[1])[0], crate::crypto::CMD_PUSH_PNG);
        assert_eq!(&header(&p[1])[8..12], &(png.len() as u32).to_be_bytes());
        assert_eq!(&p[1][512..], &png[..]);
        let timestamp =
            |packet: &[u8]| u32::from_le_bytes(header(packet)[4..8].try_into().unwrap());
        assert!(timestamp(&p[0]) < timestamp(&p[1]));
        assert!(overlay_packets(&mut b, &vec![0; 1_048_577], 25).is_err());
    }

    #[test]
    fn hide_frames_params_encode_flower_ranges() {
        let p = hide_frames_params(&[[150, 308], [455, 569]]);
        assert_eq!(
            &p[..16],
            &[0, 0, 0, 0x96, 0, 0, 1, 0x34, 0, 0, 1, 0xC7, 0, 0, 2, 0x39]
        );
        assert!(p[16..].iter().all(|b| *b == 0));
        assert_eq!(hide_frames_params(&[]), [0u8; 32]);
    }

    #[test]
    fn hide_show_frames_header_carries_params_and_none_stays_zero() {
        let mut b = PacketBuilder::new();
        let params = hide_frames_params(&[[150, 308], [455, 569]]);
        let packet = header(&b.hide_show_frames_header_winusb(&params));
        assert_eq!(packet[0], crate::crypto::CMD_HIDE_SHOW_FRAMES);
        assert_eq!(&packet[8..40], &params);
        let none = header(&b.hide_show_frames_none_header_winusb());
        assert_eq!(none[0], crate::crypto::CMD_HIDE_SHOW_FRAMES);
        assert!(none[8..].iter().all(|b| *b == 0));
    }

    fn sent_nothing() -> IncompleteWrite {
        IncompleteWrite {
            written: 0,
            sent_nothing: true,
            error: rusb::Error::Timeout.into(),
        }
    }

    #[test]
    fn overlay_that_sent_nothing_is_dropped_without_error() {
        let mut sent = Vec::new();
        let n = send_overlay_packets(&[vec![1], vec![2]], &mut false, |p| {
            sent.push(p.to_vec());
            Err(sent_nothing())
        })
        .unwrap();
        assert_eq!(n, 0);
        assert_eq!(sent, vec![vec![1]]);
    }

    #[test]
    fn overlay_cut_off_part_way_ends_the_batch_with_its_error() {
        let mut sent = Vec::new();
        let error = send_overlay_packets(&[vec![1], vec![2], vec![3]], &mut false, |p| {
            sent.push(p.to_vec());
            if p == [2] {
                return Err(IncompleteWrite {
                    written: 1,
                    sent_nothing: false,
                    error: rusb::Error::Timeout.into(),
                });
            }
            Ok(())
        })
        .unwrap_err();
        assert_eq!(sent, vec![vec![1], vec![2]]);
        assert!(matches!(
            error.downcast_ref::<lianli_transport::TransportError>(),
            Some(lianli_transport::TransportError::Usb(rusb::Error::Timeout))
        ));
    }

    fn logs_of(run: impl FnOnce()) -> String {
        #[derive(Clone, Default)]
        struct Buffer(std::sync::Arc<Mutex<Vec<u8>>>);
        impl std::io::Write for Buffer {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                self.0.lock().extend_from_slice(bytes);
                Ok(bytes.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let buffer = Buffer::default();
        let writer = buffer.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_max_level(tracing::Level::INFO)
            .with_ansi(false)
            .with_writer(move || writer.clone())
            .finish();
        tracing::subscriber::with_default(subscriber, run);
        let logs = buffer.0.lock().clone();
        String::from_utf8(logs).unwrap()
    }

    #[test]
    fn repeated_overlay_failures_log_once_and_the_recovery_once() {
        let mut failing = false;
        let failing_logs = logs_of(|| {
            for _ in 0..3 {
                send_overlay_packets(&[vec![1], vec![2]], &mut failing, |_| Err(sent_nothing()))
                    .unwrap();
            }
        });
        assert_eq!(failing_logs.matches("WARN").count(), 1, "{failing_logs}");
        let recovered_logs = logs_of(|| {
            for _ in 0..2 {
                send_overlay_packets(&[vec![1], vec![2]], &mut failing, |_| Ok(())).unwrap();
            }
        });
        assert_eq!(
            recovered_logs.matches("recovered").count(),
            1,
            "{recovered_logs}"
        );
    }
}
