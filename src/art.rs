//! Draws the app's icons in code: a mouse with its left button as the accent.
//!
//! Shared by the app (menu bar and window icons, rendered at startup) and by
//! `examples/render_icons.rs` (the app bundle's PNGs), so all of them match.
//! Everything is in a unit square (0..1, y down) and antialiased by
//! supersampling.

/// Samples per pixel along each axis.
const SUPERSAMPLE: u32 = 4;

/// The mouse body: a capsule centred in the unit square.
const BODY_CENTER: (f32, f32) = (0.5, 0.5);
const BODY_HALF_WIDTH: f32 = 0.27;
const BODY_HALF_HEIGHT: f32 = 0.40;
/// Where the buttons end and the palm rest begins.
const BUTTON_LINE_Y: f32 = 0.44;
const STROKE: f32 = 0.075;

/// How much of each kind of ink covers a sample point.
#[derive(Clone, Copy, Default)]
struct Ink {
    /// The outline and button dividers.
    line: f32,
    /// The left button's face.
    left_button: f32,
}

/// Signed distance to the body's edge: negative inside.
fn body_distance(x: f32, y: f32) -> f32 {
    let radius = BODY_HALF_WIDTH;
    let qx = (x - BODY_CENTER.0).abs() - (BODY_HALF_WIDTH - radius);
    let qy = (y - BODY_CENTER.1).abs() - (BODY_HALF_HEIGHT - radius);
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    outside + qx.max(qy).min(0.0) - radius
}

fn ink_at(x: f32, y: f32) -> Ink {
    let d = body_distance(x, y);
    let half = STROKE / 2.0;
    let top = BODY_CENTER.1 - BODY_HALF_HEIGHT;

    let outline = d.abs() <= half;
    let button_line = (y - BUTTON_LINE_Y).abs() <= half && d < 0.0;
    let divider = (x - BODY_CENTER.0).abs() <= half && y >= top && y <= BUTTON_LINE_Y;
    let left_button = d < 0.0 && y < BUTTON_LINE_Y && x < BODY_CENTER.0;

    Ink {
        line: if outline || button_line || divider {
            1.0
        } else {
            0.0
        },
        left_button: if left_button { 1.0 } else { 0.0 },
    }
}

/// Averages `ink_at` over each pixel of a `size`×`size` image, mapping the
/// unit square onto `[offset, offset + scale]` of the image.
fn sample(size: u32, offset: f32, scale: f32, mut put: impl FnMut(usize, Ink)) {
    let n = SUPERSAMPLE as f32;
    for py in 0..size {
        for px in 0..size {
            let mut total = Ink::default();
            for sy in 0..SUPERSAMPLE {
                for sx in 0..SUPERSAMPLE {
                    let ix = (px as f32 + (sx as f32 + 0.5) / n) / size as f32;
                    let iy = (py as f32 + (sy as f32 + 0.5) / n) / size as f32;
                    let ink = ink_at((ix - offset) / scale, (iy - offset) / scale);
                    total.line += ink.line;
                    total.left_button += ink.left_button;
                }
            }
            let samples = n * n;
            total.line /= samples;
            total.left_button /= samples;
            put((py * size + px) as usize, total);
        }
    }
}

/// A single-colour mouse glyph for the menu bar or system tray, as RGBA.
/// With `left_button_lit`, the left button is filled in.
pub fn tray_glyph(size: u32, rgb: [u8; 3], left_button_lit: bool) -> Vec<u8> {
    let mut rgba = vec![0; (size * size * 4) as usize];
    sample(size, 0.0, 1.0, |i, ink| {
        let fill = if left_button_lit {
            ink.left_button
        } else {
            0.0
        };
        let alpha = ink.line.max(fill);
        rgba[i * 4..i * 4 + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], to_byte(alpha)]);
    });
    rgba
}

/// The full-colour application icon, as RGBA: a light mouse with an orange
/// left button on a dark rounded square, laid out on the macOS icon grid.
pub fn app_icon(size: u32) -> Vec<u8> {
    const MARGIN: f32 = 0.1; // transparent border around the rounded square
    const CORNER: f32 = 0.18; // corner radius of the rounded square
    const TOP: [f32; 3] = [0.20, 0.24, 0.32];
    const BOTTOM: [f32; 3] = [0.08, 0.10, 0.15];
    const LINE: [f32; 3] = [0.95, 0.96, 0.98];
    const ACCENT: [f32; 3] = [1.0, 0.56, 0.20];
    const GLYPH_SCALE: f32 = 0.62;

    let mut rgba = vec![0; (size * size * 4) as usize];

    // The rounded square, with a vertical gradient.
    let n = SUPERSAMPLE as f32;
    for py in 0..size {
        for px in 0..size {
            let mut coverage = 0.0;
            for sy in 0..SUPERSAMPLE {
                for sx in 0..SUPERSAMPLE {
                    let x = (px as f32 + (sx as f32 + 0.5) / n) / size as f32;
                    let y = (py as f32 + (sy as f32 + 0.5) / n) / size as f32;
                    if rounded_square_distance(x, y, MARGIN, CORNER) < 0.0 {
                        coverage += 1.0;
                    }
                }
            }
            let t = py as f32 / size as f32;
            let i = ((py * size + px) * 4) as usize;
            let bg = lerp(TOP, BOTTOM, t);
            rgba[i..i + 3].copy_from_slice(&bg.map(to_byte));
            rgba[i + 3] = to_byte(coverage / (n * n));
        }
    }

    // The mouse, centred on it.
    let offset = (1.0 - GLYPH_SCALE) / 2.0;
    sample(size, offset, GLYPH_SCALE, |i, ink| {
        let pixel = &mut rgba[i * 4..i * 4 + 3];
        let mut color = [pixel[0], pixel[1], pixel[2]].map(|c| c as f32 / 255.0);
        color = lerp(color, ACCENT, ink.left_button);
        color = lerp(color, LINE, ink.line);
        pixel.copy_from_slice(&color.map(to_byte));
    });

    rgba
}

fn rounded_square_distance(x: f32, y: f32, margin: f32, corner: f32) -> f32 {
    let half = 0.5 - margin;
    let qx = (x - 0.5).abs() - (half - corner);
    let qy = (y - 0.5).abs() - (half - corner);
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    outside + qx.max(qy).min(0.0) - corner
}

fn lerp(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

fn to_byte(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alpha_at(rgba: &[u8], size: u32, x: u32, y: u32) -> u8 {
        rgba[((y * size + x) * 4 + 3) as usize]
    }

    #[test]
    fn lit_glyph_fills_only_the_left_button() {
        let size = 64;
        let idle = tray_glyph(size, [0, 0, 0], false);
        let lit = tray_glyph(size, [0, 0, 0], true);
        // Middle of the left button: empty when idle, filled when lit.
        assert_eq!(alpha_at(&idle, size, 24, 18), 0);
        assert_eq!(alpha_at(&lit, size, 24, 18), 255);
        // Middle of the right button and the palm rest: empty either way.
        assert_eq!(alpha_at(&lit, size, 40, 18), 0);
        assert_eq!(alpha_at(&lit, size, 32, 45), 0);
        // Corners: transparent.
        assert_eq!(alpha_at(&lit, size, 0, 0), 0);
    }

    #[test]
    fn app_icon_is_transparent_outside_the_rounded_square() {
        let size = 128;
        let icon = app_icon(size);
        assert_eq!(icon.len(), (size * size * 4) as usize);
        assert_eq!(alpha_at(&icon, size, 1, 1), 0);
        assert_eq!(alpha_at(&icon, size, 64, 64), 255);
    }
}
