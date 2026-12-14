// SPDX-License-Identifier: Apache-2.0
//! Three stock layouts. The caller supplies a floating 288×96 parent and
//! binds native SHORT_CLICKED on the returned targets only after all exist.
//!
//! Cell 0 → preference 0 (compact 3×3 grid)
//! Cell 1 → preference 2 (2×2 large icons)
//! Cell 2 → preference 1 (3-row list)
//!
//! Visuals match old Chaos s541 pixel art intent: larger, crisper shapes that
//! clearly represent the three launcher layout families at 83×83 px per cell.
use super::{floating::surface, Backend, ALIGN_CENTER, ALIGN_TOP_LEFT, THEME};
use core::ffi::c_void;
type Object = *mut c_void;

unsafe fn mark(
    b: &Backend,
    parent: Object,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    color: u32,
) -> Option<()> {
    let obj = surface(b, parent, w, h, h / 2, color, false);
    if obj.is_null() {
        return None;
    }
    (b.object_align)(obj, ALIGN_CENTER, x, y);
    Some(())
}

pub unsafe fn layout_selector(b: &Backend, track: Object, index: usize) -> Option<[Object; 3]> {
    if index >= 3 || track.is_null() {
        return None;
    }
    let mut cells = [core::ptr::null_mut(); 3];
    for (i, cell) in cells.iter_mut().enumerate() {
        let on = i == index;
        let ink = if on { THEME.text } else { THEME.text_dim };
        // Cell background: accent when selected, surface otherwise.
        *cell = surface(
            b,
            track,
            83,
            83,
            42,
            if on { THEME.accent } else { THEME.surface },
            true,
        );
        if cell.is_null() {
            return None;
        }
        (b.object_align)(*cell, ALIGN_TOP_LEFT, 6 + 96 * i as i32, 6);

        match i {
            // ── Cell 0: compact 3×3 grid ─────────────────────────────────
            // Nine equal squares arranged in a 3×3 matrix, spaced ±20 px.
            // Mirrors old Chaos selector-0 pixel art (3×3 app grid).
            0 => {
                for row in 0i32..3 {
                    for col in 0i32..3 {
                        mark(b, *cell, (col - 1) * 20, (row - 1) * 20, 13, 13, ink)?;
                    }
                }
            }
            // ── Cell 1: 2×2 large icons ──────────────────────────────────
            // Four rounded squares (app icons) in a 2×2 arrangement with a
            // narrow label bar below each — mirrors old Chaos selector-2
            // pixel art (four-icon 2×2 layout).
            1 => {
                for row in 0i32..2 {
                    for col in 0i32..2 {
                        let cx = (col * 2 - 1) * 17;
                        let cy = (row * 2 - 1) * 16 - 3;
                        // Icon body
                        mark(b, *cell, cx, cy, 20, 20, ink)?;
                        // Label bar below each icon
                        mark(b, *cell, cx, cy + 14, 18, 3, ink)?;
                    }
                }
            }
            // ── Cell 2: 3-row list ────────────────────────────────────────
            // Three horizontal rows, each with a small square icon on the
            // left and a wider label bar on the right — mirrors old Chaos
            // selector-1 pixel art (list layout).
            _ => {
                for row in 0i32..3 {
                    let y = (row - 1) * 22;
                    // Icon dot
                    mark(b, *cell, -24, y, 13, 13, ink)?;
                    // Label bar
                    mark(b, *cell, 8, y, 30, 5, ink)?;
                }
            }
        }
    }
    Some(cells)
}
