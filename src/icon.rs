//! Tray icons drawn at run time: the provider's letter on its colour, inside a
//! ring that fills clockwise with its most used limit. Own artwork, not the
//! providers' logos.

use crate::providers::Provider;
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

const SIZE: usize = 32;
const SCALE: usize = 2;
/// Width of the usage ring.
const RING: f64 = 6.0;
/// A dark rim that frames the light ring on the panel's pale background.
const EDGE: [u8; 3] = [16, 34, 79];
const EDGE_WIDTH: f64 = 1.5;
/// Samples per pixel side, for smooth edges.
const SAMPLES: usize = 4;

const TRACK: [u8; 3] = [104, 112, 130];
const NORMAL: [u8; 3] = [170, 225, 255];
const HIGH: [u8; 3] = [255, 205, 70];
const CRITICAL: [u8; 3] = [255, 120, 105];

/// 5x7 bitmaps, one row per byte, for the characters an icon can show.
fn glyph(letter: char) -> [u8; 7] {
    match letter {
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1E],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0E],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x19, 0x19, 0x15, 0x13, 0x13, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        '3' => [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        '6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
        _ => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x00, 0x04],
    }
}

/// Usage level shared by the icons and the panel: normal, high, critical.
pub fn level(used: f64) -> i32 {
    match used {
        u if u >= 90.0 => 2,
        u if u >= 70.0 => 1,
        _ => 0,
    }
}

/// The colour of one point of the icon, or `None` outside it. `fill` is the
/// used share of the ring, measured clockwise from the top.
fn sample(x: f64, y: f64, disc: [u8; 3], arc: [u8; 3], fill: f64) -> Option<[u8; 3]> {
    let center = SIZE as f64 / 2.0;
    let (dx, dy) = (x - center, y - center);
    let distance = dx.hypot(dy);
    if distance > center {
        return None;
    }
    if distance > center - EDGE_WIDTH {
        return Some(EDGE);
    }
    if distance <= center - RING {
        return Some(disc);
    }
    let turn = (dx.atan2(-dy) / std::f64::consts::TAU).rem_euclid(1.0);
    Some(if turn < fill { arc } else { TRACK })
}

fn pixels(provider: &Provider, used: Option<f64>) -> Vec<[u8; 4]> {
    // Grey until the first figures arrive.
    let disc = used.map_or([66, 72, 86], |_| provider.color.rgb());
    let arc = match used.map(level) {
        Some(2) => CRITICAL,
        Some(1) => HIGH,
        _ => NORMAL,
    };
    let fill = used.map_or(0.0, |u| u.clamp(0.0, 100.0) / 100.0);
    let letter = glyph(provider.letter);
    let (left, upper) = ((SIZE - 5 * SCALE) / 2, (SIZE - 7 * SCALE) / 2);

    let mut out = vec![[0u8; 4]; SIZE * SIZE];
    for y in 0..SIZE {
        for x in 0..SIZE {
            if (upper..upper + 7 * SCALE).contains(&y)
                && (left..left + 5 * SCALE).contains(&x)
                && letter[(y - upper) / SCALE] & (0x10 >> ((x - left) / SCALE)) != 0
            {
                out[y * SIZE + x] = [255, 255, 255, 255];
                continue;
            }
            let (mut sum, mut hits) = ([0usize; 3], 0usize);
            for step in 0..SAMPLES * SAMPLES {
                let offset = |i: usize| (i as f64 + 0.5) / SAMPLES as f64;
                let (px, py) = (
                    x as f64 + offset(step % SAMPLES),
                    y as f64 + offset(step / SAMPLES),
                );
                if let Some(color) = sample(px, py, disc, arc, fill) {
                    hits += 1;
                    for (total, value) in sum.iter_mut().zip(color) {
                        *total += value as usize;
                    }
                }
            }
            if hits > 0 {
                let [r, g, b] = sum.map(|total| (total / hits) as u8);
                let alpha = (hits * 255 / (SAMPLES * SAMPLES)) as u8;
                out[y * SIZE + x] = [r, g, b, alpha];
            }
        }
    }
    out
}

pub fn draw(provider: &Provider, used: Option<f64>) -> Image {
    let mut buffer = SharedPixelBuffer::<Rgba8Pixel>::new(SIZE as u32, SIZE as u32);
    for (target, [r, g, b, a]) in buffer
        .make_mut_slice()
        .iter_mut()
        .zip(pixels(provider, used))
    {
        *target = Rgba8Pixel { r, g, b, a };
    }
    Image::from_rgba8(buffer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ring_fills_clockwise_with_usage() {
        // Middle of the ring, to the right of the centre and to its left.
        let (right, left) = (16 * SIZE + 29, 16 * SIZE + 2);
        let ring = |used| {
            let drawn = pixels(&Provider::claude(None), Some(used));
            [drawn[right], drawn[left]].map(|[r, g, b, _]| [r, g, b])
        };
        assert_eq!(ring(0.0), [TRACK, TRACK]);
        assert_eq!(ring(50.0), [NORMAL, TRACK]);
        assert_eq!(ring(95.0), [CRITICAL, CRITICAL]);
    }
}
