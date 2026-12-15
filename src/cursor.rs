// SPDX-License-Identifier: Apache-2.0
//! A passive overlay. The host owns the system layer, its lifetime and input.
use super::{
    Backend, ALIGN_CENTER, ALIGN_TOP_LEFT, FLAG_CLICKABLE, FLAG_EVENT_BUBBLE, FLAG_HIDDEN,
    FLAG_SCROLLABLE, THEME,
};
use core::ffi::c_void;
type Object = *mut c_void;

pub struct CursorBackend {
    /// Create a passive indicator whose visible sweep starts at the bottom.
    pub arc: unsafe fn(Object, i32, u32) -> Object,
    pub sweep: unsafe fn(Object, u32),
    pub outline: unsafe fn(Object, i32, u32),
    pub opacity: unsafe fn(Object, u8),
    pub discard: unsafe fn(Object),
}

const SIZE: i32 = 48;
const DOT: i32 = 20;
const WAITING: u32 = 0xf5b942;
const LIVE: u32 = 0xffffff;
const INERT: u32 = FLAG_SCROLLABLE | FLAG_CLICKABLE | FLAG_EVENT_BUBBLE | 0x180;
const FLOATING: u32 = 0x40000;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Paint {
    origin: (i32, i32),
    color: u32,
    progress: u32,
}
impl Paint {
    fn new(x: i32, y: i32, progress: u32, ready: bool) -> Self {
        Self {
            origin: (
                (x.clamp(SIZE / 2, THEME.screen_w - 1 - SIZE / 2)) - SIZE / 2,
                (y.clamp(SIZE / 2, THEME.screen_h - 1 - SIZE / 2)) - SIZE / 2,
            ),
            color: if ready { LIVE } else { WAITING },
            progress: if ready { progress.min(100) } else { 0 },
        }
    }
}

pub struct WristCursor {
    pub root: Object,
    arc: Object,
    dot: Object,
    last: Option<Paint>,
}
impl WristCursor {
    pub unsafe fn create(b: &Backend, c: &CursorBackend, layer: Object) -> Option<Self> {
        if layer.is_null() {
            return None;
        }
        let root = (b.object_create)(layer);
        if root.is_null() {
            return None;
        }
        (b.object_flatten)(root);
        (b.object_clear_flag)(root, INERT);
        (b.object_add_flag)(root, FLAG_HIDDEN | FLOATING);
        (b.object_set_size)(root, SIZE, SIZE);
        (c.opacity)(root, 0);
        let arc = (c.arc)(root, 4, 0x32d583);
        let dot = (b.object_create)(root);
        if dot.is_null() || arc.is_null() {
            (c.discard)(root);
            return None;
        }
        (b.object_flatten)(dot);
        for (o, d) in [(arc, SIZE), (dot, DOT)] {
            (b.object_clear_flag)(o, INERT);
            (b.object_set_size)(o, d, d);
            (b.object_align)(o, ALIGN_CENTER, 0, 0);
        }
        (b.object_set_radius)(dot, DOT / 2);
        (c.outline)(dot, 2, 0x102018);
        Some(Self {
            root,
            arc,
            dot,
            last: None,
        })
    }

    pub unsafe fn hide(&mut self, b: &Backend) {
        if self.last.take().is_some() {
            (b.object_add_flag)(self.root, FLAG_HIDDEN);
        }
    }

    /// Skip all layout and style changes on an unchanged sensor frame.
    pub unsafe fn show(
        &mut self,
        b: &Backend,
        c: &CursorBackend,
        x: i32,
        y: i32,
        progress: u32,
        ready: bool,
    ) {
        let next = Paint::new(x, y, progress, ready);
        let old = self.last;
        if old == Some(next) {
            return;
        }
        if old.is_none_or(|v| v.origin != next.origin) {
            (b.object_align)(self.root, ALIGN_TOP_LEFT, next.origin.0, next.origin.1);
        }
        if old.is_none_or(|v| v.color != next.color) {
            (b.object_set_bg)(self.dot, next.color);
            (c.opacity)(self.dot, 230);
        }
        if old.is_none_or(|v| v.progress != next.progress) {
            (c.sweep)(self.arc, next.progress);
        }
        if old.is_none() {
            (b.object_clear_flag)(self.root, FLAG_HIDDEN)
        }
        self.last = Some(next);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preparation_has_no_dwell_and_edges_are_visible() {
        let p = Paint::new(i32::MIN, -1, 80, false);
        assert_eq!(p.origin, (0, 0));
        assert_eq!((p.color, p.progress), (WAITING, 0));
        let p = Paint::new(i32::MAX, i32::MAX, 300, true);
        assert_eq!(p.origin, (THEME.screen_w - 49, THEME.screen_h - 49));
        assert_eq!((p.color, p.progress), (LIVE, 100));
        assert_eq!(Paint::new(168, 240, 35, true).origin, (144, 216));
    }
}
