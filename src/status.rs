//! Paired actions and two-status rows, Figma 88:709, 88:715 and 88:753.
//! The owner supplies localized text, selection and page-scoped callbacks.
use super::*;

type Click = unsafe extern "C" fn(*mut c_void);
const BLUE: u32 = 0x2E7CF6;
const INSET: u32 = 0x3A3A3E;

fn columns(width: i32, inset: i32) -> [(i32, i32); 2] {
    let space = width - 2 * inset - 10;
    [
        (inset, space / 2),
        (inset + space / 2 + 10, space - space / 2),
    ]
}

/// Strings must be NUL-terminated and the parent must outlive the controls.
pub unsafe fn styled_action_pair(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    text: [&[u8]; 2],
    kinds: [ButtonKind; 2],
    click: [Option<Click>; 2],
) -> [Button; 2] {
    let layout = columns(THEME.card_w, 0);
    core::array::from_fn(|i| {
        let (dx, w) = layout[i];
        let button = button_with_font(
            b,
            parent,
            ButtonSpec {
                x: THEME.card_x + dx,
                y,
                w,
                h: 74,
                kind: kinds[i],
                text: text[i],
            },
            THEME.font_button,
            click[i],
        );
        if !button.obj.is_null() {
            (b.object_set_radius)(button.obj, THEME.card_radius);
            if kinds[i] == ButtonKind::Primary {
                (b.object_set_bg)(button.obj, BLUE);
            }
        }
        button
    })
}

pub struct StatusCard<'a> {
    pub info: InfoCardSpec<'a>,
    pub captions: [&'a [u8]; 2],
    pub active: [bool; 2],
    pub selected: bool,
    pub open: Option<Click>,
    /// Both None in selection mode. Touches then belong to the outer card.
    pub actions: [Option<Click>; 2],
}

/// The inset row grows down with wrapped metadata. A child action must
/// never dispatch the outer action on the same press.
pub unsafe fn status_card(
    b: &Backend,
    parent: *mut c_void,
    spec: StatusCard<'_>,
) -> Option<(*mut c_void, i32)> {
    if spec.captions.iter().any(|s| s.last() != Some(&0)) {
        return None;
    }
    let (info, content_h) = wrapping_info_card(b, parent, spec.info, spec.open)?;
    let outer = info.surface;
    if outer.is_null() || info.title.is_null() || info.value.is_null() {
        return None;
    }
    let height = content_h + 75;
    (b.object_set_size)(outer, THEME.card_w, height);
    if spec.selected {
        (b.object_set_bg)(outer, BLUE);
        (b.label_set_color)(info.value, THEME.text);
    }
    for (i, (x, w)) in columns(THEME.card_w, 9).into_iter().enumerate() {
        let item = button_with_font(
            b,
            outer,
            ButtonSpec {
                x,
                y: height - 67,
                w,
                h: 58,
                kind: ButtonKind::Secondary,
                text: spec.captions[i],
            },
            THEME.font_button,
            spec.actions[i],
        );
        if item.obj.is_null() || item.label.is_null() {
            return None;
        }
        (b.object_clear_flag)(item.obj, FLAG_EVENT_BUBBLE);
        (b.object_clear_flag)(item.label, FLAG_EVENT_BUBBLE | FLAG_CLICKABLE);
        let tint = match (spec.active[i], spec.selected) {
            (true, true) => THEME.text,
            (true, false) => BLUE,
            _ => INSET,
        };
        (b.object_set_bg)(item.obj, tint);
        if tint == THEME.text {
            (b.label_set_color)(item.label, BLUE);
        }
    }
    Some((outer, height))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paired_buttons_fit_both_displays() {
        assert_eq!(columns(324, 9), [(9, 148), (167, 148)]);
        assert_eq!(columns(324, 0), [(0, 157), (167, 157)]);
        for inset in [0, 9] {
            let [(x, l), (y, r)] = columns(THEME.card_w, inset);
            assert_eq!(y - x - l, 10);
            assert_eq!(y + r + inset, THEME.card_w);
        }
        assert_eq!(info_card_height(1) + 75, 187);
    }
}
