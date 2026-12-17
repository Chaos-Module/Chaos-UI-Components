// SPDX-License-Identifier: Apache-2.0
//! Independent numeric entry. The view never receives or retains a secret.
use super::*;

type Click = unsafe extern "C" fn(*mut c_void);
const KEYS: [&[u8]; 11] = [
    b"0\0",
    b"1\0",
    b"2\0",
    b"3\0",
    b"4\0",
    b"5\0",
    b"6\0",
    b"7\0",
    b"8\0",
    b"9\0",
    "删除\0".as_bytes(),
];

fn slot(key: usize) -> CardSpec {
    let index = match key {
        0 => 10,
        10 => 11,
        n => n - 1,
    } as i32;
    let w = (THEME.card_w - 12) / 3;
    let h = (THEME.screen_h - THEME.header_h - 16) / 4;
    CardSpec {
        x: THEME.card_x + (index % 3) * (w + 6),
        y: THEME.header_h + index / 3 * (h + 5),
        w,
        h,
    }
}

/// Draw under the normal header on a non-scrolling parent. Indices 0..9
/// deliver those digits. Index 10 deletes the last digit. Ownership and
/// validation stay with the caller. Dots convey only the length, up to six.
pub unsafe fn masked_keypad(
    b: &Backend,
    parent: *mut c_void,
    filled: usize,
    callbacks: [Click; 11],
) -> bool {
    if parent.is_null() || filled > 6 {
        return false;
    }
    for (i, text) in KEYS.iter().enumerate() {
        let key = card_with_background(b, parent, slot(i), 0x333333);
        if key.is_null() {
            return false;
        }
        (b.object_set_radius)(key, 32);
        (b.object_clear_flag)(key, FLAG_EVENT_BUBBLE);
        let caption = label(
            b,
            key,
            LabelSpec {
                text,
                size: if i == 10 {
                    THEME.font_body
                } else {
                    THEME.font_title
                },
                color: if i == 10 && filled == 0 {
                    THEME.text_faint
                } else {
                    THEME.text
                },
                ..Default::default()
            },
        );
        if caption.is_null() {
            return false;
        }
        (b.object_align)(caption, ALIGN_CENTER, 0, 0);
        (b.object_clear_flag)(
            caption,
            FLAG_CLICKABLE | FLAG_SCROLLABLE | FLAG_EVENT_BUBBLE,
        );
        (b.object_add_flag)(key, FLAG_CLICKABLE);
        (b.object_on_click)(key, callbacks[i]);
    }
    let base = slot(0);
    let left = THEME.card_x + (base.w - 80) / 2;
    for i in 0..6 {
        let dot = (b.object_create)(parent);
        if dot.is_null() {
            return false;
        }
        style_radio_circle(
            b,
            dot,
            10,
            if i < filled {
                THEME.text
            } else {
                THEME.surface_alt
            },
        );
        (b.object_align)(
            dot,
            ALIGN_TOP_LEFT,
            left + i as i32 * 14,
            base.y + (base.h - 10) / 2,
        );
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keypad_has_distinct_hits_inside_the_header_and_screen_bounds() {
        for i in 0..KEYS.len() {
            let k = slot(i);
            assert!(k.y >= THEME.header_h && k.y + k.h <= THEME.screen_h);
            assert!(k.x >= THEME.card_x && k.x + k.w <= THEME.screen_w - THEME.card_x);
            for j in 0..i {
                let other = slot(j);
                assert!((k.x - other.x).abs() >= k.w + 6 || (k.y - other.y).abs() >= k.h + 5);
            }
        }
        assert_eq!(slot(0).x, slot(2).x);
        assert_eq!(slot(10).x, slot(3).x);
        assert_eq!(slot(0).y, slot(10).y);
        #[cfg(not(feature = "display-432x514"))]
        assert_eq!(
            (slot(0).w, slot(0).h, slot(1).x, slot(10).x),
            (104, 96, 6, 226)
        );
    }
}
