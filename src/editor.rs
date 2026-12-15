//! Retained cards for a single-column editor. The host keeps the actual list,
//! callbacks, capture and timer. The component never stores a borrowed title.
use super::*;
use core::ptr;

type Action = unsafe extern "C" fn(*mut c_void);
pub const EDIT_GAP: i32 = 8;
pub const EDIT_BUTTON_HEIGHT: i32 = 60;
const BUTTON_WIDTH: i32 = 136;
const BADGE: i32 = 46;

pub unsafe fn edit_button(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    editing: bool,
    click: Action,
) -> Button {
    button_with_font(
        b,
        parent,
        ButtonSpec {
            x: (THEME.screen_w - BUTTON_WIDTH) / 2,
            y,
            w: BUTTON_WIDTH,
            h: EDIT_BUTTON_HEIGHT,
            kind: if editing {
                ButtonKind::Primary
            } else {
                ButtonKind::Secondary
            },
            text: if editing {
                "完成\0".as_bytes()
            } else {
                "编辑\0".as_bytes()
            },
        },
        THEME.font_body,
        Some(click),
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditKind {
    Tool { pinned: bool },
    Hidden,
    Home { removable: bool },
}
impl EditKind {
    fn badges(self) -> (bool, bool) {
        match self {
            Self::Tool { pinned } => (!pinned, true),
            Self::Hidden => (true, false),
            Self::Home { removable } => (false, removable),
        }
    }
}

/// Use geometry for the signs so a custom typeface cannot turn them into
/// missing-glyph boxes. The entire circle is a hit target.
unsafe fn corner(b: &Backend, owner: *mut c_void, add: bool, click: Action) -> *mut c_void {
    let x = if add { 9 } else { THEME.card_w - 9 - BADGE };
    let obj = card_with_background(
        b,
        owner,
        CardSpec {
            x,
            y: 6,
            w: BADGE,
            h: BADGE,
        },
        if add { THEME.accent } else { THEME.danger },
    );
    if obj.is_null() {
        return obj;
    }
    (b.object_add_flag)(obj, FLAG_CLICKABLE);
    (b.object_clear_flag)(obj, FLAG_EVENT_BUBBLE);
    (b.object_on_click)(obj, click);
    for (w, h) in [(22, 4), (4, 22)].into_iter().take(if add { 2 } else { 1 }) {
        let bar = card_with_background(
            b,
            obj,
            CardSpec {
                x: (BADGE - w) / 2,
                y: (BADGE - h) / 2,
                w,
                h,
            },
            THEME.text,
        );
        if !bar.is_null() {
            (b.object_clear_flag)(bar, FLAG_CLICKABLE | FLAG_EVENT_BUBBLE);
        }
    }
    obj
}

#[derive(Clone, Copy)]
pub struct EditCard {
    pub object: *mut c_void,
    pub left: *mut c_void,
    pub right: *mut c_void,
    pub height: i32,
    title: *mut c_void,
    mark: *mut c_void,
}
impl EditCard {
    pub unsafe fn draw(
        b: &Backend,
        parent: *mut c_void,
        y: i32,
        text: &[u8],
        kind: EditKind,
        click: Action,
    ) -> Option<Self> {
        let wrapped = wrap_card_text(text, THEME.font_card)?;
        let lines = i32::from(wrapped.lines).max(1);
        let height = 106 + (lines - 1) * INFO_TITLE_LINE;
        let object = card(b, parent, CardSpec::at(THEME.card_x, y, height));
        if object.is_null() {
            return None;
        }
        (b.object_clear_flag)(object, FLAG_EVENT_BUBBLE);
        if kind == EditKind::Hidden {
            (b.object_clear_flag)(object, FLAG_CLICKABLE);
        } else {
            (b.object_add_flag)(object, FLAG_CLICKABLE);
        }
        let (plus, minus) = kind.badges();
        let left = if plus {
            corner(b, object, true, click)
        } else {
            ptr::null_mut()
        };
        let right = if minus {
            corner(b, object, false, click)
        } else {
            ptr::null_mut()
        };
        let title = label(
            b,
            object,
            LabelSpec {
                text: &wrapped.bytes,
                size: THEME.font_card,
                x: 20,
                y: 53,
                ..Default::default()
            },
        );
        if !title.is_null() {
            (b.object_clear_flag)(title, FLAG_CLICKABLE | FLAG_EVENT_BUBBLE | FLAG_SCROLLABLE);
            if lines > 1 {
                (b.object_set_size)(title, INFO_CARD_WIDTH, lines * INFO_TITLE_LINE);
            }
        }
        let mark = match kind {
            EditKind::Tool { pinned: true } | EditKind::Hidden => label(
                b,
                object,
                LabelSpec {
                    text: if kind == EditKind::Hidden {
                        "恢复\0".as_bytes()
                    } else {
                        "已在主页\0".as_bytes()
                    },
                    size: 20,
                    color: THEME.text_dim,
                    centered: true,
                    y: 13,
                    ..Default::default()
                },
            ),
            _ => card_with_background(
                b,
                object,
                CardSpec {
                    x: (THEME.card_w - 46) / 2,
                    y: 23,
                    w: 46,
                    h: 5,
                },
                THEME.text_faint,
            ),
        };
        if !mark.is_null() {
            (b.object_clear_flag)(mark, FLAG_CLICKABLE | FLAG_EVENT_BUBBLE | FLAG_SCROLLABLE);
        }
        Some(Self {
            object,
            left,
            right,
            height,
            title,
            mark,
        })
    }
    /// Reposition without replacing the object that owns the pointer press.
    pub unsafe fn place(self, b: &Backend, y: i32) {
        (b.object_align)(self.object, ALIGN_TOP_LEFT, THEME.card_x, y);
    }
    /// Leave a blank slot at the insertion point while a separate, passive
    /// card follows the finger above the list.
    pub unsafe fn placeholder(self, b: &Backend, on: bool) {
        for part in [self.title, self.mark, self.left, self.right] {
            if part.is_null() {
                continue;
            }
            if on {
                (b.object_add_flag)(part, FLAG_HIDDEN)
            } else {
                (b.object_clear_flag)(part, FLAG_HIDDEN)
            }
        }
        (b.object_set_bg)(
            self.object,
            if on { THEME.surface_alt } else { THEME.surface },
        );
    }
    pub unsafe fn floating(b: &Backend, parent: *mut c_void, y: i32, text: &[u8]) -> *mut c_void {
        let (object, _) = wrapping_action_card(b, parent, y, text, None);
        if !object.is_null() {
            (b.object_set_bg)(object, THEME.accent);
        }
        object
    }
}

#[derive(Clone, Copy)]
pub struct DropTarget(*mut c_void);
impl DropTarget {
    pub const HEIGHT: i32 = 74;
    pub unsafe fn draw(b: &Backend, parent: *mut c_void, y: i32, text: &[u8]) -> Self {
        let obj = button_with_font(
            b,
            parent,
            ButtonSpec {
                x: THEME.card_x,
                y,
                w: THEME.card_w,
                h: Self::HEIGHT,
                kind: ButtonKind::Secondary,
                text,
            },
            THEME.font_body,
            None,
        );
        label_set_color(b, obj.label, THEME.text_dim);
        Self(obj.obj)
    }
    pub unsafe fn highlight(self, b: &Backend, on: bool) {
        if !self.0.is_null() {
            (b.object_set_bg)(self.0, if on { THEME.danger } else { THEME.surface });
        }
    }
}

/// A scroll and a held card are mutually exclusive until the next press.
/// Time is supplied by the host, so this remains deterministic at low FPS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardDrag {
    origin: (i32, i32),
    started: u32,
    scroll: i32,
    offset: i32,
    pub position: (i32, i32),
    pub held: bool,
}
impl CardDrag {
    pub const HOLD_MS: u32 = 340;
    pub fn start(at: (i32, i32), now: u32, scroll: i32, row_top: i32) -> Self {
        Self {
            origin: at,
            started: now,
            scroll,
            offset: at.1 + scroll - row_top,
            position: at,
            held: false,
        }
    }
    /// False means that scrolling or swiping has won. Discard the session.
    pub fn update(&mut self, point: (i32, i32), now: u32, scroll: i32) -> bool {
        if !self.held {
            if point.0.abs_diff(self.origin.0) > 12
                || point.1.abs_diff(self.origin.1) > 12
                || scroll.abs_diff(self.scroll) > 3
            {
                return false;
            }
            self.held = now.wrapping_sub(self.started) >= Self::HOLD_MS;
        }
        self.position = point;
        true
    }
    pub fn floating_y(&self, height: i32) -> i32 {
        (self.position.1 - self.offset).clamp(
            THEME.header_h,
            (THEME.screen_h - height).max(THEME.header_h),
        )
    }
    /// Maximum 18 px per 30 ms tick, with a gradual start at each edge.
    pub fn scroll_step(&self) -> i32 {
        if !self.held {
            return 0;
        }
        let top = THEME.header_h + 54 - self.position.1;
        let bottom = self.position.1 - (THEME.screen_h - 54);
        (bottom.max(0) - top.max(0)).clamp(-54, 54) / 3
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn more_corners_are_distinct_and_pins_are_idempotent() {
        assert_eq!(EditKind::Tool { pinned: false }.badges(), (true, true));
        assert_eq!(EditKind::Tool { pinned: true }.badges(), (false, true));
        assert_eq!(EditKind::Hidden.badges(), (true, false));
        assert_eq!(EditKind::Home { removable: true }.badges(), (false, true));
        assert_eq!(EditKind::Home { removable: false }.badges(), (false, false));
        assert!(THEME.card_w > 2 * (9 + BADGE));
    }
    #[test]
    fn drag_does_not_steal_scroll_or_swipe() {
        let mut d = CardDrag::start((175, 205), 15, 100, 244);
        assert!(!d.update((162, 205), 16, 100));
        assert!(!d.update((175, 225), 500, 100));
        assert!(!d.update((175, 207), 500, 106));
        assert!(!d.held);
    }
    #[test]
    fn long_press_survives_clock_wrap_and_tracks_both_edges() {
        let mut d = CardDrag::start((120, 205), u32::MAX - 50, 100, 244);
        assert!(d.update((120, 205), 265, 100) && !d.held);
        assert!(d.update((120, 205), 290, 100) && d.held);
        assert_eq!(d.floating_y(106), 144);
        assert_eq!(d.scroll_step(), 0);
        assert!(d.update((122, 0), 300, 70));
        assert_eq!(d.floating_y(106), THEME.header_h);
        assert_eq!(d.scroll_step(), -18);
        assert!(d.update((129, THEME.screen_h), 325, 75));
        assert_eq!(d.scroll_step(), 18);
        assert_eq!(d.floating_y(106), THEME.screen_h - 106);
    }
}
