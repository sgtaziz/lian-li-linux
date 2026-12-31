//! Digital clock — renders `chrono::Local::now()` via a strftime format string.

use super::super::helpers::draw_text_widget;
use ab_glyph::{Font, FontVec, ScaleFont};
use chrono::{Local, Timelike};
use image::{imageops, GenericImageView, Rgba, RgbaImage};
use lianli_shared::template::TextAlign;

#[allow(clippy::too_many_arguments)]
pub(in super::super) fn draw(
    sub: &mut RgbaImage,
    format: &str,
    font: &FontVec,
    size: f32,
    color: [u8; 4],
    align: TextAlign,
    ww: u32,
    wh: u32,
    letter_spacing: f32,
    flip: bool,
) {
    let now = Local::now();
    let text = crate::text_validation::format_clock(&now, format)
        .unwrap_or_else(|_| now.format("%H:%M").to_string());
    if flip && text.bytes().all(|b| b.is_ascii_digit()) && !text.is_empty() {
        let previous = now - chrono::TimeDelta::seconds(1);
        let old = crate::text_validation::format_clock(&previous, format).unwrap_or_default();
        let phase = (now.nanosecond() as f32 / 400_000_000.0).min(1.0);
        let scaled = font.as_scaled(size);
        let advance = scaled.h_advance(scaled.glyph_id('0'));
        let pitch = (advance + letter_spacing).max(1.0);
        let span = advance + pitch * (text.len() - 1) as f32;
        let left = match align {
            TextAlign::Left => 0.0,
            TextAlign::Center => (ww as f32 - span) / 2.0,
            TextAlign::Right => ww as f32 - span,
        };
        let cell_width = advance.ceil().max(1.0).min(ww as f32) as u32;
        let hinge = wh / 2;
        if hinge == 0 {
            return;
        }
        for (index, digit) in text.bytes().enumerate() {
            let x = (left + index as f32 * pitch).round() as i64;
            let raster = |digit: u8| {
                let mut cell = RgbaImage::new(cell_width, wh);
                let bytes = [digit];
                if let Ok(text) = std::str::from_utf8(&bytes) {
                    draw_text_widget(
                        &mut cell,
                        text,
                        font,
                        size,
                        color,
                        TextAlign::Center,
                        cell_width,
                        wh,
                        0.0,
                    );
                }
                cell
            };
            let next = raster(digit);
            let prior = old.as_bytes().get(index).copied().unwrap_or(digit);
            if phase >= 1.0 || old.len() != text.len() || prior == digit || !prior.is_ascii_digit()
            {
                imageops::overlay(sub, &next, x, 0);
            } else {
                let old = raster(prior);
                let top = imageops::crop_imm(&next, 0, 0, cell_width, hinge);
                let bottom = imageops::crop_imm(&old, 0, hinge, cell_width, wh - hinge);
                imageops::overlay(sub, &*top, x, 0);
                imageops::overlay(sub, &*bottom, x, i64::from(hinge));
                let folding = phase < 0.5;
                let flap = if folding {
                    imageops::crop_imm(&old, 0, 0, cell_width, hinge)
                } else {
                    imageops::crop_imm(&next, 0, hinge, cell_width, wh - hinge)
                };
                let scale = (phase * std::f32::consts::PI).cos().abs();
                let height = (flap.height() as f32 * scale).round() as u32;
                if height > 0 {
                    let mut face =
                        RgbaImage::from_pixel(cell_width, flap.height(), Rgba([31, 26, 21, 255]));
                    imageops::overlay(&mut face, &*flap, 0, 0);
                    let face =
                        imageops::resize(&face, cell_width, height, imageops::FilterType::Triangle);
                    imageops::overlay(
                        sub,
                        &face,
                        x,
                        i64::from(if folding { hinge - height } else { hinge }),
                    );
                }
            }
            for col in x.max(0)..(x + i64::from(cell_width)).min(i64::from(ww)) {
                let pixel = sub.get_pixel_mut(col as u32, hinge);
                for channel in &mut pixel.0[..3] {
                    *channel /= 4;
                }
            }
        }
        return;
    }
    draw_text_widget(sub, &text, font, size, color, align, ww, wh, letter_spacing);
}
