// SPDX-License-Identifier: Apache-2.0
//! Three stock layouts. The caller supplies a floating 288x96 parent and
//! binds native SHORT_CLICKED on the returned targets only after all exist.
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
            0 => {
                for y in [-14, 0, 14] {
                    for x in [-14, 0, 14] {
                        mark(b, *cell, x, y, 10, 10, ink)?;
                    }
                }
            }
            1 => {
                for y in [-13, 9] {
                    for x in [-11, 11] {
                        mark(b, *cell, x, y, 13, 13, ink)?;
                        mark(b, *cell, x, y + 10, 16, 3, ink)?;
                    }
                }
            }
            _ => {
                for y in [-13, 0, 13] {
                    mark(b, *cell, -16, y, 8, 8, ink)?;
                    mark(b, *cell, 7, y, 27, 5, ink)?;
                }
            }
        }
    }
    Some(cells)
}
