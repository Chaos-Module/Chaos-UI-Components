//! Drawing and geometry for a vertical scroll indicator. The host owns events,
//! visibility timing and its backend's floating-object flag.

use crate::{
    Backend, ALIGN_TOP_LEFT, FLAG_CLICKABLE, FLAG_EVENT_BUBBLE, FLAG_HIDDEN, FLAG_SCROLLABLE, THEME,
};
use core::ffi::c_void;

const WIDTH: i32 = 14;
const INSET: i32 = 2;
const MIN_THUMB: i32 = 14;
const MAX_TRACK: i32 = 86;

#[derive(Clone, Copy)]
pub struct ScrollIndicator {
    track: *mut c_void,
    thumb: *mut c_void,
}

impl ScrollIndicator {
    pub unsafe fn create(b: &Backend, parent: *mut c_void, floating: u32) -> Option<Self> {
        let track = (b.object_create)(parent);
        if track.is_null() {
            return None;
        }
        (b.object_add_flag)(track, FLAG_HIDDEN | floating);
        style(b, track, THEME.surface_alt, WIDTH / 2);
        let thumb = (b.object_create)(track);
        if thumb.is_null() {
            return None;
        }
        style(b, thumb, THEME.text, (WIDTH - INSET * 2) / 2);
        Some(Self { track, thumb })
    }

    /// Returns false if everything fits. Position and remaining extent are
    /// signed so the thumb can compress against either edge during overscroll.
    pub unsafe fn layout(self, b: &Backend, viewport: i32, position: i32, remaining: i32) -> bool {
        let Some((track, y, height)) = geometry(viewport, position, remaining) else {
            return false;
        };
        (b.object_set_size)(self.track, WIDTH, track);
        let y_on_screen = ((viewport - track - THEME.header_h) / 2).max(0);
        (b.object_align)(
            self.track,
            ALIGN_TOP_LEFT,
            THEME.screen_w - WIDTH - 7,
            y_on_screen,
        );
        (b.object_set_size)(self.thumb, WIDTH - INSET * 2, height);
        (b.object_align)(self.thumb, ALIGN_TOP_LEFT, INSET, y);
        true
    }

    pub unsafe fn show(self, b: &Backend, amount: u8, opacity: unsafe fn(*mut c_void, u8)) {
        if amount == 0 {
            (b.object_add_flag)(self.track, FLAG_HIDDEN);
        } else {
            opacity(self.track, ((u16::from(amount) * 196) / 255) as u8);
            opacity(self.thumb, amount);
            (b.object_clear_flag)(self.track, FLAG_HIDDEN);
        }
    }
}

unsafe fn style(b: &Backend, object: *mut c_void, color: u32, radius: i32) {
    (b.object_flatten)(object);
    (b.object_set_bg)(object, color);
    (b.object_set_radius)(object, radius);
    (b.object_clear_flag)(object, FLAG_CLICKABLE | FLAG_SCROLLABLE | FLAG_EVENT_BUBBLE);
}

fn geometry(viewport: i32, position: i32, remaining: i32) -> Option<(i32, i32, i32)> {
    // A larger extent has subpixel resolution in this track. Bound the
    // products so a firmware build can use the CPU's 32-bit divide directly.
    let extent = position.saturating_add(remaining).min(i32::MAX / MAX_TRACK);
    let viewport = viewport.clamp(0, THEME.screen_h);
    let track = (viewport - 24).min(MAX_TRACK);
    let span = track - INSET * 2;
    if extent <= 0 || span <= MIN_THUMB {
        return None;
    }
    let normal = span * viewport / (viewport + extent);
    let (offset, height) = elastic_thumb(span, normal, MIN_THUMB, position, extent);
    Some((track, INSET + offset, height))
}

/// Follow the native drag and recoil, including an interrupted bounce. No
/// second timer or easing curve. Keep the outside edge pinned during stretch.
pub(super) fn elastic_thumb(
    span: i32,
    normal: i32,
    min: i32,
    position: i32,
    extent: i32,
) -> (i32, i32) {
    let clamped = position.clamp(0, extent);
    let over = position.saturating_sub(clamped).saturating_abs() / 2;
    let length = normal.saturating_sub(over).clamp(min, span - 1);
    (clamped * (span - length) / extent, length)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumb_tracks_the_range_with_an_inset() {
        assert_eq!(geometry(400, 0, -20), None);
        assert_eq!(geometry(400, 11, -11), None);
        assert_eq!(geometry(400, 0, 400), Some((86, 2, 41)));
        assert_eq!(geometry(400, 200, 200), Some((86, 22, 41)));
        assert_eq!(geometry(400, 400, 0), Some((86, 43, 41)));
        assert_eq!(geometry(400, 0, 35), Some((86, 2, 75)));
        assert_eq!(geometry(400, 0, 800), Some((86, 2, 27)));
    }

    #[test]
    fn overscroll_shortens_the_thumb_and_keeps_it_at_the_edge() {
        assert_eq!(geometry(400, -24, 424), Some((86, 2, 29)));
        assert_eq!(geometry(400, 424, -24), Some((86, 55, 29)));
        assert_eq!(geometry(400, 450, 20_000), Some((86, 3, MIN_THUMB)));
    }
}
