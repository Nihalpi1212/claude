//! The test scene: a soft-edged disc of textured foreground over a textured background, the
//! true coverage, and a rough hard selection of it.

use crate::segment::RgbImage;

pub(crate) const W: usize = 96;
pub(crate) const H: usize = 96;

/// Deterministic hash noise in 0..1.
fn noise(x: usize, y: usize, seed: u32) -> f32 {
    let mut v = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ seed.wrapping_mul(0xC2B2_AE3D);
    v ^= v >> 15;
    v = v.wrapping_mul(0x2C1B_3C6D);
    v ^= v >> 12;
    (v & 0xFFFF) as f32 / 65535.0
}

/// (image, true alpha, rough selection): the disc is centred at (48, 48) with radius 24 and a
/// 3-pixel soft rim; the selection is a hard disc of radius 26.
pub(crate) fn scene() -> (RgbImage, Vec<f32>, Vec<f32>) {
    let (cx, cy) = (48.0f32, 48.0f32);
    let mut alpha = vec![0.0f32; W * H];
    let mut sel = vec![0.0f32; W * H];
    for y in 0..H {
        for x in 0..W {
            let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
            alpha[y * W + x] = ((24.0 - d) / 3.0 + 0.5).clamp(0.0, 1.0);
            sel[y * W + x] = if d <= 26.0 { 1.0 } else { 0.0 };
        }
    }
    let img = RgbImage::from_fn(W, H, |x, y| {
        let a = alpha[y * W + x];
        // Foreground: warm, lightly textured. Background: cool stripes with noise.
        let f = [0.85 + 0.1 * noise(x, y, 1), 0.55 + 0.1 * noise(x, y, 2), 0.25 + 0.05 * noise(x, y, 3)];
        let stripe = if (x / 4 + y / 7) % 2 == 0 { 0.15 } else { 0.0 };
        let b = [0.15 + 0.2 * noise(x, y, 4), 0.35 + stripe + 0.15 * noise(x, y, 5), 0.6 + 0.2 * noise(x, y, 6)];
        [0, 1, 2].map(|c| a * f[c] + (1.0 - a) * b[c])
    });
    (img, alpha, sel)
}

/// FNV-1a over the coverage quantised to 16 bits.
pub(crate) fn digest(v: &[f32]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for x in v {
        for b in ((x.clamp(0.0, 1.0) * 65535.0).round() as u16).to_le_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    }
    h
}
