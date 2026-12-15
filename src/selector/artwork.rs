// SPDX-License-Identifier: Apache-2.0
//! The three launcher choices use only circles, rounded bars and a shared
//! capsule. Coordinates use eighths of a pixel, with samples at pixel centres.

const WIDTH: usize = 288;
const HEIGHT: usize = 96;
const R: i32 = 48 * 8;

/// Inside the capsule the base is 8% white. A narrow specular rim fades
/// from top to bottom. Return premultiplied white and overall opacity.
pub(super) fn surface(x: usize, y: usize) -> (u8, u8) {
    let u = x as i32 * 8 + 4;
    let v = y as i32 * 8 + 4;
    let dx = u - u.clamp(R, 5 * R);
    let d2 = dx * dx + (v - R) * (v - R);
    if d2 <= (R - 48) * (R - 48) {
        return (20, 20);
    }
    if d2 >= (R + 4) * (R + 4) {
        return (0, 0);
    }
    // A single Newton step for the signed distance in the outer six pixels.
    let depth = (R * R - d2) / (2 * R);
    let depth = depth + depth * depth / (2 * R);
    let coverage = (depth + 4).clamp(0, 8);
    let rim = (8 - (depth - 4).abs()).max(0);
    let height = HEIGHT as i32 - y as i32;
    let shine = (height * (height + 16) * 79) / (96 * 112);
    let fade = (44 - depth).clamp(0, 32);
    let shadow = fade * fade * (height + 10) / 4096;
    let edge = (shine + 11) * rim / 8;
    let a = (20 + edge + shadow * (8 - rim) / 8) * coverage / 8;
    let gray = (20 + edge * 6 / 7 + shadow * (8 - rim) / 18) * coverage / 8;
    (gray as u8, a as u8)
}

struct Canvas<'a>(&'a mut [u8; WIDTH * HEIGHT * 4]);

impl Canvas<'_> {
    // The short labels are horizontal capsules. A zero half-length gives a dot.
    fn mark(&mut self, cx: i32, cy: i32, half: i32, r: i32, alpha: i32) {
        let start_x = ((cx - half - r - 4) / 8).max(0);
        let end_x = ((cx + half + r + 4) / 8).min(WIDTH as i32 - 1);
        for y in ((cy - r - 4) / 8).max(0)..=((cy + r + 4) / 8).min(HEIGHT as i32 - 1) {
            let dy = (y * 8 + 4 - cy).abs();
            for x in start_x..=end_x {
                let dx = ((x * 8 + 4 - cx).abs() - half).max(0);
                let area = (r + 4) * (r + 4) - dx * dx - dy * dy;
                if area <= 0 {
                    continue;
                }
                let strength = alpha * area.min(16 * r) / (16 * r);
                let i = (y as usize * WIDTH + x as usize) * 4;
                let base = i32::from(self.0[i + 3]);
                let light = base + ((255 - base) * strength + 127) / 255;
                self.0[i..i + 4].fill(light as u8);
            }
        }
    }
}

pub(super) fn draw(selected: usize, pixels: &mut [u8; WIDTH * HEIGHT * 4]) {
    for (i, pixel) in pixels.chunks_exact_mut(4).enumerate() {
        let (gray, alpha) = surface(i % WIDTH, i / WIDTH);
        pixel.copy_from_slice(&[gray, gray, gray, alpha]);
    }
    let mut canvas = Canvas(pixels);
    canvas.mark(R + selected as i32 * 2 * R, R, 0, 332, 25);
    for i in 0..3 {
        let cx = R + i as i32 * 2 * R;
        let (strong, soft) = if selected == i {
            (255, 160)
        } else {
            (179, 102)
        };
        match i {
            0 => {
                // Honeycomb: two central icons surrounded by eight satellites.
                for side in [-1, 1] {
                    canvas.mark(cx + side * 48, R, 0, 37, strong);
                    canvas.mark(cx + side * 128, R, 0, 25, soft);
                    canvas.mark(cx, R + side * 104, 0, 32, strong);
                    for row in [-1, 1] {
                        canvas.mark(cx + side * 83, R + row * 90, 0, 25, soft);
                    }
                }
            }
            1 => {
                for x in [cx - 70, cx + 70] {
                    for y in [R - 86, R + 53] {
                        canvas.mark(x, y, 0, 39, strong);
                        canvas.mark(x, y + 63, 35, 10, soft);
                    }
                }
            }
            _ => {
                for row in [-1i32, 0, 1] {
                    let end = row.abs();
                    let y = R + row * 93;
                    canvas.mark(cx - 104 + end * 22, y, 0, 42 - end * 13, strong);
                    canvas.mark(cx + 58, y, 79 - end * 17, 17 - end * 2, soft);
                }
            }
        }
    }
}
