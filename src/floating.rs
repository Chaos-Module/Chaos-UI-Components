//! Non-scrolling children of the host's system overlay.
use super::*;

pub unsafe fn surface(
    b: &Backend,
    parent: *mut c_void,
    w: i32,
    h: i32,
    r: i32,
    color: u32,
    hit: bool,
) -> *mut c_void {
    if parent.is_null() {
        return core::ptr::null_mut();
    }
    let obj = (b.object_create)(parent);
    if !obj.is_null() {
        (b.object_flatten)(obj);
        (b.object_clear_flag)(
            obj,
            FLAG_SCROLLABLE | FLAG_CLICKABLE | FLAG_EVENT_BUBBLE | 0x180,
        );
        (b.object_set_size)(obj, w, h);
        (b.object_set_radius)(obj, r);
        (b.object_set_bg)(obj, color);
        if hit {
            (b.object_add_flag)(obj, FLAG_CLICKABLE);
        }
    }
    obj
}

#[derive(Clone, Copy)]
pub struct Ring {
    pub root: *mut c_void,
    marks: [*mut c_void; 16],
}
impl Ring {
    pub unsafe fn create(b: &Backend, parent: *mut c_void, d: i32, hit: bool) -> Option<Self> {
        let root = surface(b, parent, d, d, d / 2, 0x262626, hit);
        if root.is_null() {
            return None;
        }
        let mut ring = Self {
            root,
            marks: [core::ptr::null_mut(); 16],
        };
        for m in &mut ring.marks {
            *m = surface(b, root, 4, 4, 2, 0x32d583, false);
        }
        ring.draw(b, d, 0);
        Some(ring)
    }
    pub unsafe fn draw(self, b: &Backend, d: i32, percent: u32) {
        const UNIT: [(i32, i32); 16] = [
            (0, -100),
            (38, -92),
            (71, -71),
            (92, -38),
            (100, 0),
            (92, 38),
            (71, 71),
            (38, 92),
            (0, 100),
            (-38, 92),
            (-71, 71),
            (-92, 38),
            (-100, 0),
            (-92, -38),
            (-71, -71),
            (-38, -92),
        ];
        (b.object_set_size)(self.root, d, d);
        (b.object_set_radius)(self.root, d / 2);
        let radius = (d / 2 - 4).max(0);
        for (i, m) in self.marks.iter().copied().enumerate() {
            if m.is_null() {
                continue;
            }
            let (x, y) = UNIT[i];
            (b.object_align)(m, ALIGN_CENTER, x * radius / 100, y * radius / 100);
            (b.object_set_bg)(
                m,
                if i * 100 < percent as usize * 16 {
                    0x32d583
                } else {
                    0x505050
                },
            );
        }
    }
}

pub unsafe fn chip(
    b: &Backend,
    parent: *mut c_void,
    text: &[u8],
    width: i32,
    hit: bool,
) -> *mut c_void {
    let obj = surface(b, parent, width, 60, 30, 0x262626, hit);
    if !obj.is_null() {
        let l = label(
            b,
            obj,
            LabelSpec {
                text,
                size: 24,
                centered: true,
                ..Default::default()
            },
        );
        if !l.is_null() {
            (b.object_align)(l, ALIGN_CENTER, 0, 0);
        }
    }
    obj
}

/// Position a quarter circle relative to the actual docked center. Motion
/// follows the original 180ms cubic tween, even across a timer wrap.
#[derive(Clone, Copy)]
pub struct FanPose {
    pub x: i32,
    pub y: i32,
    pub diameter: i32,
    pub opacity: u8,
}

impl FanPose {
    pub fn at(center: (i32, i32), geometry: u32, elapsed: u32) -> Option<Self> {
        let (cx, cy) = center;
        let r = (geometry & 255) as i32;
        if !(1..=192).contains(&r) || geometry > 1023 {
            return None;
        }
        let t = 1000 - elapsed.min(180) * 1000 / 180;
        let p = 1000 - t * t * t / 1_000_000;
        let diameter = r * (720 + p as i32 * 280 / 1000) / 1000;
        Some(Self {
            x: if geometry & 256 != 0 {
                cx - diameter
            } else {
                cx
            },
            y: if geometry & 512 != 0 {
                cy - diameter
            } else {
                cy
            },
            diameter,
            opacity: (255 * p / 1000) as u8,
        })
    }
}
impl Ring {
    pub unsafe fn show_marks(&self, b: &Backend, visible: bool) {
        for m in self.marks {
            if !m.is_null() {
                if visible {
                    (b.object_clear_flag)(m, FLAG_HIDDEN);
                } else {
                    (b.object_add_flag)(m, FLAG_HIDDEN);
                }
            }
        }
    }
}

#[cfg(test)]
#[test]
fn fan_preserves_pivot_on_all_four_edges() {
    for g in [130, 386, 642, 898] {
        let mut d = 0;
        for ms in 0..=180 {
            let p = FanPose::at((163, 231), g, ms).unwrap();
            assert_eq!(p.x + if g & 256 != 0 { p.diameter } else { 0 }, 163);
            assert_eq!(p.y + if g & 512 != 0 { p.diameter } else { 0 }, 231);
            assert!(p.diameter >= d);
            d = p.diameter;
        }
        assert_eq!(d, 130);
    }
    assert!(FanPose::at((0, 0), 0, 0).is_none());
}
