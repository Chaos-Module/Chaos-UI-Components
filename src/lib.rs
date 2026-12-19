//! Chaos shared UI components (Apache-2.0).
//!
//! Native modules build their pages from these instead of assembling LVGL by
//! hand. Every drawing call goes through [`Backend`], a table of function
//! pointers the host fills in — so this crate contains **no firmware address**
//! and the same source runs against any target.
//!
//! Geometry and colour come from the measured design frames in
//! `design/Chaos`, not from eyeballing: card radius 36, surface #262626,
//! titles 32 px, values 28 px, clocks 24 px, primary buttons 32 px.

#![no_std]

use core::ffi::c_void;
pub mod floating;
pub mod cursor;
mod editor;
mod masked;
pub use masked::masked_keypad;
pub use editor::{edit_button, CardDrag, DropTarget, EditCard, EditKind, EDIT_BUTTON_HEIGHT, EDIT_GAP};
mod selector;
pub use selector::{layout_selector, selector_glass};

pub mod motion;
mod scroll_indicator;
pub use scroll_indicator::ScrollIndicator;

// ===========================================================================
// Theme
// ===========================================================================

pub struct Theme {
    pub bg: u32,
    pub surface: u32,
    pub surface_alt: u32,
    pub text: u32,
    pub text_dim: u32,
    pub text_faint: u32,
    pub accent: u32,
    pub danger: u32,

    pub font_clock: i32,
    pub font_title: i32,
    pub font_card: i32,
    pub font_button: i32,
    pub font_body: i32,

    pub screen_w: i32,
    pub screen_h: i32,
    pub card_x: i32,
    pub card_w: i32,
    pub card_radius: i32,
    pub btn_x: i32,
    pub btn_w: i32,
    pub btn_h: i32,
    pub sw_w: i32,
    pub sw_h: i32,
    pub sw_knob: i32,
    pub header_h: i32,
}

#[cfg(not(feature = "display-432x514"))]
pub const THEME: Theme = BASE_THEME;
#[cfg(feature = "display-432x514")]
pub const THEME: Theme = Theme {
    screen_w: 432,
    screen_h: 514,
    card_x: 15,
    card_w: 403,
    header_h: 110,
    btn_w: 432 - 2 * BASE_THEME.btn_x,
    ..BASE_THEME
};
const BASE_THEME: Theme = Theme {
    bg: 0x000000,
    surface: 0x262626,
    surface_alt: 0x3A3A3C,
    text: 0xFFFFFF,
    text_dim: 0xA8A8A8,
    text_faint: 0x999999,
    accent: 0x2478F5,
    danger: 0xF52427,

    font_clock: 24,
    font_title: 32,
    font_card: 32,
    font_button: 32,
    font_body: 28,

    screen_w: 336,
    screen_h: 480,
    card_x: 6,
    card_w: 324,
    card_radius: 36,
    btn_x: 12,
    btn_w: 312,
    btn_h: 70,
    sw_w: 78,
    sw_h: 50,
    sw_knob: 42,
    header_h: 80,
};

// Alignments as LVGL numbers, kept here so callers do not re-derive them.
pub const ALIGN_TOP_LEFT: u32 = 1;
pub const ALIGN_TOP_MID: u32 = 2;
pub const ALIGN_LEFT_MID: u32 = 7;
pub const ALIGN_CENTER: u32 = 9;
pub const ALIGN_RIGHT_MID: u32 = 8;

pub const FLAG_HIDDEN: u32 = 1;

pub const FLAG_CLICKABLE: u32 = 0x0002;
pub const FLAG_SCROLLABLE: u32 = 0x0010;
pub const FLAG_EVENT_BUBBLE: u32 = 0x4000;

// ===========================================================================
// Backend: everything the components are allowed to touch
// ===========================================================================

/// Host-provided drawing primitives. The Core fills this from its symbol
/// bindings; the components never reach for an address themselves.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Backend {
    pub label_create: unsafe extern "C" fn(parent: *mut c_void) -> *mut c_void,
    pub label_set_text: unsafe extern "C" fn(label: *mut c_void, text: *const u8),
    pub object_create: unsafe extern "C" fn(parent: *mut c_void) -> *mut c_void,
    pub object_set_size: unsafe extern "C" fn(obj: *mut c_void, w: i32, h: i32),
    pub object_align: unsafe extern "C" fn(obj: *mut c_void, align: u32, x: i32, y: i32),
    pub object_add_flag: unsafe extern "C" fn(obj: *mut c_void, flag: u32),
    pub object_clear_flag: unsafe extern "C" fn(obj: *mut c_void, flag: u32),
    /// Flat style: zero outline / border / padding / shadow.
    pub object_flatten: unsafe extern "C" fn(obj: *mut c_void),
    pub object_set_bg: unsafe extern "C" fn(obj: *mut c_void, color: u32),
    pub object_set_radius: unsafe extern "C" fn(obj: *mut c_void, radius: i32),
    pub label_set_color: unsafe extern "C" fn(label: *mut c_void, color: u32),
    pub label_set_font_size: unsafe extern "C" fn(label: *mut c_void, size: i32),
    pub object_on_click:
        unsafe extern "C" fn(obj: *mut c_void, cb: unsafe extern "C" fn(*mut c_void)),
}

// ===========================================================================
// Text
// ===========================================================================

pub struct LabelSpec<'a> {
    pub text: &'a [u8],
    pub size: i32,
    pub color: u32,
    pub x: i32,
    pub y: i32,
    /// When true the label is centred horizontally and `x` is ignored.
    pub centered: bool,
}

impl Default for LabelSpec<'_> {
    fn default() -> Self {
        Self {
            text: b"\0",
            size: THEME.font_body,
            color: THEME.text,
            x: 0,
            y: 0,
            centered: false,
        }
    }
}

pub unsafe fn label(b: &Backend, parent: *mut c_void, spec: LabelSpec) -> *mut c_void {
    let l = (b.label_create)(parent);
    if l.is_null() {
        return l;
    }
    (b.object_flatten)(l);
    (b.label_set_text)(l, spec.text.as_ptr());
    (b.label_set_font_size)(l, spec.size);
    (b.label_set_color)(l, spec.color);
    if spec.centered {
        (b.object_align)(l, ALIGN_TOP_MID, 0, spec.y);
    } else {
        (b.object_align)(l, ALIGN_TOP_LEFT, spec.x, spec.y);
    }
    l
}

pub unsafe fn label_set_text(b: &Backend, l: *mut c_void, text: &[u8]) {
    if !l.is_null() {
        (b.label_set_text)(l, text.as_ptr());
    }
}

pub unsafe fn label_set_color(b: &Backend, l: *mut c_void, color: u32) {
    if !l.is_null() {
        (b.label_set_color)(l, color);
    }
}

// ===========================================================================
// Card
// ===========================================================================

pub struct CardSpec {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl CardSpec {
    pub const fn at(x: i32, y: i32, h: i32) -> Self {
        Self {
            x,
            y,
            w: THEME.card_w,
            h,
        }
    }
}

/// Flat rounded card with the default neutral surface.
pub unsafe fn card(b: &Backend, parent: *mut c_void, spec: CardSpec) -> *mut c_void {
    card_with_background(b, parent, spec, THEME.surface)
}

/// Opaque 0xRRGGBB background; e.g. accent 0x2478F5 or danger 0xF52427.
/// Geometry and ownership match `card`; no firmware styling leaks to callers.
pub unsafe fn card_with_background(
    b: &Backend,
    parent: *mut c_void,
    spec: CardSpec,
    background: u32,
) -> *mut c_void {
    let c = (b.object_create)(parent);
    if c.is_null() {
        return c;
    }
    (b.object_flatten)(c);
    (b.object_set_size)(c, spec.w, spec.h);
    (b.object_set_radius)(c, THEME.card_radius);
    (b.object_set_bg)(c, background & 0xFFFFFF);
    (b.object_clear_flag)(c, FLAG_SCROLLABLE);
    (b.object_align)(c, ALIGN_TOP_LEFT, spec.x, spec.y);
    c
}

/// Card title, default position (20, 14) inside the card.
pub unsafe fn card_title(b: &Backend, c: *mut c_void, text: &'static [u8]) -> *mut c_void {
    label(
        b,
        c,
        LabelSpec {
            text,
            size: THEME.font_card,
            color: THEME.text,
            x: 20,
            y: 14,
            centered: false,
        },
    )
}

/// Card secondary line, default position (20, 61) inside the card.
pub unsafe fn card_value(b: &Backend, c: *mut c_void, text: &'static [u8]) -> *mut c_void {
    label(
        b,
        c,
        LabelSpec {
            text,
            size: 28,
            color: THEME.text_dim,
            x: 20,
            y: 61,
            centered: false,
        },
    )
}

/// New About page brand card. The logo is placed in the lower-right corner,
/// leaving the product name and version readable on the left.
pub unsafe fn about_brand_card(
    b: &Backend,
    images: &ImageBackend,
    parent: *mut c_void,
    y: i32,
    logo: *const c_void,
    product: &[u8],
    version: &[u8],
) -> *mut c_void {
    let surface = card(b, parent, CardSpec::at(THEME.card_x, y, 221));
    if surface.is_null() {
        return surface;
    }
    label(
        b,
        surface,
        LabelSpec {
            text: product,
            size: 36,
            color: THEME.text,
            x: 20,
            y: 24,
            centered: false,
        },
    );
    label(
        b,
        surface,
        LabelSpec {
            text: version,
            size: 32,
            color: THEME.text_dim,
            x: 20,
            y: 78,
            centered: false,
        },
    );
    let image = (images.create)(surface, logo);
    if !image.is_null() {
        (b.object_set_size)(image, 96, 96);
        (b.object_align)(
            image,
            ALIGN_TOP_LEFT,
            if cfg!(feature = "display-432x514") {
                298
            } else {
                208
            },
            109,
        );
    }
    surface
}

// ===========================================================================
// Button
// ===========================================================================

/// Full-page surface, including the fixed header. Its parent remains firmware
/// owned; a plugin host can delete this child without destroying that parent.
pub unsafe fn page_surface(b: &Backend, parent: *mut c_void) -> *mut c_void {
    let object = (b.object_create)(parent);
    if object.is_null() {
        return object;
    }
    (b.object_flatten)(object);
    (b.object_set_size)(object, THEME.screen_w, THEME.screen_h);
    (b.object_set_bg)(object, THEME.bg);
    (b.object_clear_flag)(object, FLAG_SCROLLABLE | FLAG_CLICKABLE);
    (b.object_align)(object, ALIGN_TOP_LEFT, 0, 0);
    object
}

/// Native content area below a fixed page header; the host configures scroll
/// direction and scrollbar behavior through its target adapter.
pub unsafe fn page_content(b: &Backend, parent: *mut c_void) -> *mut c_void {
    let content = (b.object_create)(parent);
    if content.is_null() {
        return content;
    }
    (b.object_flatten)(content);
    (b.object_set_size)(content, THEME.screen_w, THEME.screen_h - THEME.header_h);
    (b.object_set_bg)(content, THEME.bg);
    (b.object_align)(content, ALIGN_TOP_LEFT, 0, THEME.header_h);
    (b.object_add_flag)(content, FLAG_SCROLLABLE);
    content
}

/// A decorative content overlay that leaves the header and touch routing intact.
pub unsafe fn content_scrim(b: &Backend, parent: *mut c_void) -> *mut c_void {
    let overlay = page_content(b, parent);
    if !overlay.is_null() {
        (b.object_clear_flag)(
            overlay,
            FLAG_CLICKABLE | FLAG_SCROLLABLE | FLAG_EVENT_BUBBLE,
        );
    }
    overlay
}

/// Full viewport scrim used when the title and body enter together.
pub unsafe fn page_scrim(b: &Backend, parent: *mut c_void) -> *mut c_void {
    let overlay = page_surface(b, parent);
    if !overlay.is_null() {
        (b.object_clear_flag)(overlay, FLAG_EVENT_BUBBLE);
    }
    overlay
}

/// Positions and shading for the two live layers of a navigation stack.
/// The foreground travels one viewport; the background recedes a third.
pub struct PagePush {
    pub background_x: i32,
    pub foreground_x: i32,
    pub shade: u8,
}

impl PagePush {
    pub fn at(fraction: i32) -> Self {
        let t = fraction.clamp(0, motion::ONE);
        Self {
            background_x: -(THEME.screen_w / 3 * t + motion::ONE / 2) / motion::ONE,
            foreground_x: (THEME.screen_w * (motion::ONE - t) + motion::ONE / 2) / motion::ONE,
            shade: ((148 * t + motion::ONE / 2) / motion::ONE) as u8,
        }
    }

    pub unsafe fn place(b: &Backend, surface: *mut c_void, x: i32) {
        (b.object_align)(surface, ALIGN_TOP_LEFT, x, 0);
    }
}

/// Two live pages meet at a moving reveal edge beneath their shared header.
pub struct PageStep {
    pub previous_y: i32,
    pub next_y: i32,
    pub split_y: i32,
    pub previous_shade: u8,
    pub next_shade: u8,
}

impl PageStep {
    pub fn at(fraction: i32) -> Self {
        let t = fraction.clamp(0, motion::ONE);
        let remaining = motion::ONE - t;
        let height = THEME.screen_h - THEME.header_h;
        let position = |distance, amount| (distance * amount + motion::ONE / 2) / motion::ONE;
        Self {
            previous_y: -position(height * 54 / 100, t),
            next_y: position(height * 69 / 100, remaining),
            split_y: position(height, remaining),
            previous_shade: position(142, t) as u8,
            next_shade: position(142, remaining) as u8,
        }
    }
}

/// One bounded position for the keyboard, editor and dialog composer.
/// Keep the send action on the same baseline through interrupted gestures.
pub struct KeyboardPlacement {
    pub composer_y: i32,
    pub editor_y: i32,
}

impl KeyboardPlacement {
    pub const OPEN: i32 = THEME.screen_h - TEXT_KEYBOARD_HEIGHT - 65;
    pub const CLOSED: i32 = THEME.screen_h - 74;

    pub fn at(rest_y: i32, panel_y: i32) -> Self {
        let travel = (THEME.screen_h - rest_y).max(1);
        let offset = (panel_y - rest_y).clamp(0, travel);
        Self {
            composer_y: Self::OPEN + ((Self::CLOSED - Self::OPEN) * offset + travel / 2) / travel,
            editor_y: (12 * offset + travel / 2) / travel,
        }
    }
}

/// Coordinates a bottom keyboard with the editor above it.
pub struct KeyboardReveal {
    pub panel_y: i32,
    pub editor_shade: u8,
}

impl KeyboardReveal {
    pub fn at(rest_y: i32, offset: i32) -> Self {
        let rest_y = rest_y.clamp(THEME.header_h, THEME.screen_h);
        let travel = (THEME.screen_h - rest_y) * motion::ONE;
        let offset = offset.clamp(0, travel);
        let fade = (offset - travel / 3).max(0);
        let editor_shade = (144 * fade / (travel - travel / 3).max(1)) as u8;
        Self {
            panel_y: rest_y + (offset + motion::ONE / 2) / motion::ONE,
            editor_shade,
        }
    }
}

/// A returning page is revealed above the retreating keyboard. The editor
/// and the caller exchange at the dimmest point while the panel keeps moving.
pub struct KeyboardReturn {
    pub panel_y: i32,
    pub editor_shade: u8,
    pub caller_shade: u8,
    pub caller_visible: bool,
}

impl KeyboardReturn {
    pub fn at(rest_y: i32, initial: i32, offset: i32) -> Self {
        let rest_y = rest_y.clamp(THEME.header_h, THEME.screen_h);
        let travel = (THEME.screen_h - rest_y) * motion::ONE;
        let offset = offset.clamp(0, travel);
        let initial = initial.clamp(0, (travel - motion::ONE).max(0));
        let span = ((travel - initial + motion::ONE / 2) / motion::ONE).max(1);
        let progress = ((offset - initial) / span).clamp(0, motion::ONE);
        let exchange = motion::ONE * 2 / 5;
        let fade_in = motion::ONE * 2 / 5;
        let initial_shade = i32::from(KeyboardReveal::at(rest_y, initial).editor_shade);
        let caller_fade = (progress - exchange).clamp(0, fade_in);
        Self {
            panel_y: rest_y + (offset + motion::ONE / 2) / motion::ONE,
            editor_shade: (initial_shade
                + (255 - initial_shade) * progress.min(exchange) / exchange)
                as u8,
            caller_shade: (255 * (fade_in - caller_fade) / fade_in) as u8,
            caller_visible: progress >= exchange,
        }
    }
}

#[cfg(test)]
mod transition_tests {
    use super::*;

    #[test]
    fn vertical_page_step_keeps_content_on_both_sides_of_the_reveal() {
        let height = THEME.screen_h - THEME.header_h;
        let start = PageStep::at(0);
        let middle = PageStep::at(motion::ONE / 2);
        let end = PageStep::at(motion::ONE);
        assert_eq!((start.previous_y, start.split_y), (0, height));
        assert!(-height / 2 < middle.previous_y && middle.previous_y < 0);
        assert!(0 < middle.next_y && middle.next_y < middle.split_y);
        assert!(middle.previous_y + height >= middle.split_y);
        assert_eq!((middle.previous_shade, middle.next_shade), (71, 71));
        assert_eq!((end.split_y, end.next_y, end.next_shade), (0, 0, 0));
    }

    #[test]
    fn dialog_tracks_the_keyboard_without_drift_even_when_reversed() {
        let rest = THEME.screen_h - TEXT_KEYBOARD_HEIGHT;
        let mut previous = 0;
        for y in rest..=THEME.screen_h {
            let frame = KeyboardPlacement::at(rest, y);
            assert!(frame.composer_y >= previous && frame.composer_y + 60 <= y - 5);
            assert!((0..=12).contains(&frame.editor_y));
            previous = frame.composer_y;
        }
        assert_eq!(KeyboardPlacement::at(rest, 0).composer_y, rest - 65);
        assert_eq!(
            KeyboardPlacement::at(rest, THEME.screen_h + 20).composer_y,
            THEME.screen_h - 74
        );
        let mut spring = motion::Spring::new(0);
        spring.retarget(
            TEXT_KEYBOARD_HEIGHT * motion::ONE,
            motion::Preset::Keyboard,
            motion::Mode::Full,
        );
        let panel = KeyboardReveal::at(rest, spring.advance(96)).panel_y;
        let before = KeyboardPlacement::at(rest, panel).composer_y;
        spring.retarget(0, motion::Preset::Keyboard, motion::Mode::Full);
        assert_eq!(
            KeyboardPlacement::at(rest, KeyboardReveal::at(rest, spring.value()).panel_y)
                .composer_y,
            before
        );
        assert_eq!(KeyboardReveal::at(rest, spring.advance(4000)).panel_y, rest);
    }

    #[test]
    fn both_keyboards_reveal_their_editor_while_rising() {
        for rest_y in [
            THEME.screen_h - TEXT_KEYBOARD_HEIGHT,
            THEME.screen_h - NUMERIC_KEYBOARD_HEIGHT,
        ] {
            let travel = (THEME.screen_h - rest_y) * motion::ONE;
            let closed = KeyboardReveal::at(rest_y, travel);
            let middle = KeyboardReveal::at(rest_y, travel / 2);
            let open = KeyboardReveal::at(rest_y, 0);
            assert_eq!((closed.panel_y, closed.editor_shade), (THEME.screen_h, 144));
            assert!(rest_y < middle.panel_y && middle.panel_y < THEME.screen_h);
            assert!(0 < middle.editor_shade && middle.editor_shade < closed.editor_shade);
            assert_eq!((open.panel_y, open.editor_shade), (rest_y, 0));
        }
    }

    #[test]
    fn caller_returns_before_keyboards_leave_the_viewport() {
        for rest_y in [
            THEME.screen_h - TEXT_KEYBOARD_HEIGHT,
            THEME.screen_h - NUMERIC_KEYBOARD_HEIGHT,
        ] {
            let travel = (THEME.screen_h - rest_y) * motion::ONE;
            let start = KeyboardReturn::at(rest_y, 0, 0);
            let middle = KeyboardReturn::at(rest_y, 0, travel / 2);
            let end = KeyboardReturn::at(rest_y, 0, travel);
            assert!(!start.caller_visible);
            assert!(middle.caller_visible && middle.panel_y < THEME.screen_h);
            assert!(middle.caller_shade < 255 && middle.editor_shade == 255);
            assert_eq!((end.panel_y, end.caller_shade), (THEME.screen_h, 0));
            let interrupted = KeyboardReturn::at(rest_y, travel / 2, travel / 2);
            let opening = KeyboardReveal::at(rest_y, travel / 2);
            assert_eq!(interrupted.panel_y, opening.panel_y);
            assert_eq!(interrupted.editor_shade, opening.editor_shade);
            assert!(!interrupted.caller_visible);
        }
    }
}

/// Reveal a foreground viewport above a retained page. The live text stays
/// at its native size and uses the viewport's clipping during the motion.
pub struct PageReveal {
    pub opacity: u8,
    pub foreground_visible: bool,
    top: i32,
    inset: i32,
    height: i32,
    offset: i32,
}

impl PageReveal {
    pub fn at(fraction: i32, origin_y: i32) -> Self {
        let t = fraction.clamp(0, motion::ONE);
        let remaining = motion::ONE - t;
        let origin = origin_y.clamp(0, THEME.screen_h);
        Self {
            opacity: (82 * t / motion::ONE) as u8,
            foreground_visible: t > 0,
            top: origin * remaining / motion::ONE,
            inset: 18 * remaining / motion::ONE,
            height: (THEME.screen_h * t / motion::ONE).max(1),
            offset: 18 * remaining / motion::ONE,
        }
    }

    pub unsafe fn draw(&self, b: &Backend, viewport: *mut c_void, page: *mut c_void) {
        (b.object_set_size)(viewport, THEME.screen_w - self.inset * 2, self.height);
        (b.object_align)(viewport, ALIGN_TOP_LEFT, self.inset, self.top);
        (b.object_align)(page, ALIGN_TOP_LEFT, -self.inset, self.offset - self.top);
    }
}

pub unsafe fn page_slide_x(b: &Backend, surface: *mut c_void, position: i32) {
    let x = position
        .saturating_add(motion::ONE / 2)
        .div_euclid(motion::ONE);
    (b.object_align)(surface, ALIGN_TOP_LEFT, x, 0);
}

/// Shared list section title, measured from the homepage's tools heading.
pub unsafe fn section_heading(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    title: &[u8],
) -> *mut c_void {
    label(
        b,
        parent,
        LabelSpec {
            text: title,
            size: THEME.font_title,
            color: THEME.text,
            x: if cfg!(feature = "display-432x514") {
                35
            } else {
                20
            },
            y,
            centered: false,
        },
    )
}

/// Transparent, non-interactive layout space extending a list's scroll range.
pub unsafe fn list_spacer(b: &Backend, parent: *mut c_void, y: i32, height: i32) -> *mut c_void {
    if height <= 0 {
        return core::ptr::null_mut();
    }
    let space = label(
        b,
        parent,
        LabelSpec {
            text: b"\0",
            x: 0,
            y,
            ..LabelSpec::default()
        },
    );
    if !space.is_null() {
        (b.object_clear_flag)(space, FLAG_CLICKABLE | FLAG_SCROLLABLE | FLAG_EVENT_BUBBLE);
        (b.object_set_size)(space, 1, height);
    }
    space
}

/// One-line navigation surface from the homepage tools list (Figma 2:168).
/// An absent action leaves an explicitly unavailable entry non-clickable.
pub unsafe fn action_card(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    title: &[u8],
    on_click: Option<unsafe extern "C" fn(*mut c_void)>,
) -> *mut c_void {
    action_card_with_height(b, parent, y, 106, title, on_click)
}

/// Single-line action surfaces for permission lists and compact settings cards.
pub unsafe fn action_card_with_height(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    height: i32,
    title: &[u8],
    on_click: Option<unsafe extern "C" fn(*mut c_void)>,
) -> *mut c_void {
    action_card_title(b, parent, y, height, title, THEME.surface, on_click).0
}

/// Action card handles for owners that move the selected card between pages.
pub unsafe fn action_card_parts(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    height: i32,
    title: &[u8],
    on_click: Option<unsafe extern "C" fn(*mut c_void)>,
) -> InfoCard {
    let (surface, title) = action_card_title(b, parent, y, height, title, THEME.surface, on_click);
    InfoCard {
        surface,
        title,
        value: core::ptr::null_mut(),
    }
}

/// Figma 130:934 / 131:966 / 329:45: configurable action-card background.
pub unsafe fn action_card_with_background(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    height: i32,
    title: &[u8],
    background: u32,
    on_click: Option<unsafe extern "C" fn(*mut c_void)>,
) -> *mut c_void {
    action_card_title(b, parent, y, height, title, background, on_click).0
}

unsafe fn action_card_title(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    height: i32,
    title: &[u8],
    background: u32,
    on_click: Option<unsafe extern "C" fn(*mut c_void)>,
) -> (*mut c_void, *mut c_void) {
    let surface =
        card_with_background(b, parent, CardSpec::at(THEME.card_x, y, height), background);
    if surface.is_null() {
        return (surface, surface);
    }
    (b.object_clear_flag)(surface, FLAG_CLICKABLE | FLAG_EVENT_BUBBLE);
    if let Some(callback) = on_click {
        (b.object_add_flag)(surface, FLAG_CLICKABLE);
        (b.object_on_click)(surface, callback);
    }
    let text = label(
        b,
        surface,
        LabelSpec {
            text: title,
            size: THEME.font_card,
            color: THEME.text,
            x: 20,
            y: 0,
            centered: false,
        },
    );
    if !text.is_null() {
        (b.object_clear_flag)(text, FLAG_CLICKABLE | FLAG_SCROLLABLE | FLAG_EVENT_BUBBLE);
        (b.object_align)(text, ALIGN_LEFT_MID, 20, 0);
    }
    (surface, text)
}

/// Fixed menu labels have a 20px left inset and may use the final 16px
/// inset for nine full-width characters. Keep arbitrary prose on the normal
/// wrapping path and never shorten a label to make it fit.
pub unsafe fn menu_action_card(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    title: &[u8],
    on_click: Option<unsafe extern "C" fn(*mut c_void)>,
) -> (*mut c_void, i32) {
    if let Some(text) = title.strip_suffix(&[0]).and_then(|t| core::str::from_utf8(t).ok()) {
        if !text.contains('\n') && native_line_end(text, THEME.font_card, THEME.card_w - 36) == text.len() {
            return (action_card(b, parent, y, title, on_click), 106);
        }
    }
    wrapping_action_card(b, parent, y, title, on_click)
}

/// Lay out dynamic one-title rows using the same card padding as InfoCard.
pub unsafe fn wrapping_action_card(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    title: &[u8],
    on_click: Option<unsafe extern "C" fn(*mut c_void)>,
) -> (*mut c_void, i32) {
    let wrapped = wrap_card_text(title, THEME.font_card);
    let (title, lines) = match wrapped.as_ref() {
        Some(text) => (&text.bytes[..], i32::from(text.lines)),
        None => {
            let Some(text) = title
                .strip_suffix(&[0])
                .and_then(|text| core::str::from_utf8(text).ok())
            else {
                return (core::ptr::null_mut(), 0);
            };
            (title, card_lines(text, THEME.font_card).count() as i32)
        }
    };
    let text_height = INFO_TITLE_LINE * lines;
    let height = (text_height + 28).max(106);
    let (surface, label) = action_card_title(b, parent, y, height, title, THEME.surface, on_click);
    if lines > 1 && !label.is_null() {
        (b.object_set_size)(label, INFO_CARD_WIDTH, text_height);
    }
    (surface, height)
}

/// Host-owned images remain valid until their containing page tree is deleted.
#[derive(Clone, Copy)]
pub struct ImageBackend {
    pub create: unsafe extern "C" fn(*mut c_void, *const c_void) -> *mut c_void,
}

pub unsafe fn viewer_panel(b: &Backend, parent: *mut c_void, y: i32, height: i32) -> *mut c_void {
    let surface = card(b, parent, CardSpec::at(THEME.card_x, y, height.max(480)));
    if !surface.is_null() {
        (b.object_clear_flag)(
            surface,
            FLAG_CLICKABLE | FLAG_SCROLLABLE | FLAG_EVENT_BUBBLE,
        );
    }
    surface
}

/// File content is bounded by the caller. Preserve UTF-8 and newlines and grow
/// beyond the design's minimum 480 pixels when a page contains long lines.
pub unsafe fn viewer_text(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    text: &[u8],
) -> (*mut c_void, i32) {
    let Some(wrapped) = wrap_card_text(text, 24) else {
        return (core::ptr::null_mut(), 480);
    };
    let height = (i32::from(wrapped.lines) * 32 + 40).max(480);
    let surface = viewer_panel(b, parent, y, height);
    if !surface.is_null() {
        let text = label(
            b,
            surface,
            LabelSpec {
                text: &wrapped.bytes,
                size: 24,
                x: 20,
                y: 20,
                ..Default::default()
            },
        );
        if !text.is_null() {
            (b.object_set_size)(text, INFO_CARD_WIDTH, height - 40);
        }
    }
    (surface, height)
}

/// Figma 803:71. Preserve native pixels and let drags reach the scrolling page.
pub unsafe fn centered_image(
    b: &Backend,
    images: &ImageBackend,
    parent: *mut c_void,
    y: i32,
    source: *const c_void,
    side: i32,
) -> *mut c_void {
    if parent.is_null() || source.is_null() || side <= 0 {
        return core::ptr::null_mut();
    }
    let image = (images.create)(parent, source);
    if !image.is_null() {
        (b.object_set_size)(image, side, side);
        (b.object_align)(image, ALIGN_TOP_MID, 0, y);
        (b.object_clear_flag)(image, FLAG_CLICKABLE | FLAG_SCROLLABLE);
    }
    image
}

pub unsafe fn viewer_image(
    b: &Backend,
    images: &ImageBackend,
    parent: *mut c_void,
    y: i32,
    source: *const c_void,
    width: i32,
    height: i32,
) -> *mut c_void {
    let panel = viewer_panel(b, parent, y, 480);
    if panel.is_null()
        || source.is_null()
        || !(1..=284).contains(&width)
        || !(1..=440).contains(&height)
    {
        return panel;
    }
    let image = (images.create)(panel, source);
    if !image.is_null() {
        (b.object_set_size)(image, width, height);
        (b.object_align)(image, ALIGN_CENTER, 0, 0);
    }
    panel
}

/// The header/clock/back belong to the page. This adds Figma 40:423's two
/// exported trash glyphs and a single explicit destructive confirmation.
pub unsafe fn delete_confirmation(
    b: &Backend,
    images: &ImageBackend,
    parent: *mut c_void,
    small: *const c_void,
    large: *const c_void,
    on_confirm: Option<unsafe extern "C" fn(*mut c_void)>,
) {
    named_delete_confirmation(
        b,
        images,
        parent,
        small,
        large,
        on_confirm,
        "确认删除吗\0".as_bytes(),
        32,
    );
}

/// P67 85:274 / 85:296 share the native delete action and 128px symbol.
/// The caller supplies the localized question with an explicit name line.
pub unsafe fn named_delete_confirmation(
    b: &Backend,
    images: &ImageBackend,
    parent: *mut c_void,
    small: *const c_void,
    large: *const c_void,
    on_confirm: Option<unsafe extern "C" fn(*mut c_void)>,
    question: &[u8],
    size: i32,
) {
    let button = card(
        b,
        parent,
        CardSpec {
            x: THEME.screen_w - 78,
            y: 6,
            w: 72,
            h: 72,
        },
    );
    if !button.is_null() {
        (b.object_set_radius)(button, 36);
        (b.object_set_bg)(button, THEME.danger);
        (b.object_clear_flag)(button, FLAG_CLICKABLE | FLAG_SCROLLABLE | FLAG_EVENT_BUBBLE);
        if let Some(callback) = on_confirm {
            bind_card_click(b, button, callback);
        }
        if !small.is_null() {
            let icon = (images.create)(button, small);
            if !icon.is_null() {
                (b.object_align)(icon, ALIGN_CENTER, 0, 0);
            }
        }
    }
    let tile = card(
        b,
        parent,
        CardSpec {
            x: 104,
            y: 146,
            w: 128,
            h: 128,
        },
    );
    if !tile.is_null() && !large.is_null() {
        let icon = (images.create)(tile, large);
        if !icon.is_null() {
            (b.object_align)(icon, ALIGN_CENTER, 0, 0);
        }
    }
    label(
        b,
        parent,
        LabelSpec {
            text: question,
            size,
            y: 300,
            centered: true,
            ..Default::default()
        },
    );
}

pub struct ToggleCard {
    pub surface: *mut c_void,
    pub switch: Option<Switch>,
}

/// Plugin/settings toggle surface measured from Figma 130:957 / 130:959.
/// Resource ownership and enabled state belong to the caller. No timers.
pub unsafe fn toggle_card(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    title: &[u8],
    on: bool,
    on_click: Option<unsafe extern "C" fn(*mut c_void)>,
) -> ToggleCard {
    toggle_card_at_height(b, parent, y, 106, title, on, on_click)
}

const TOGGLE_TEXT_WIDTH: i32 = THEME.card_w - 128;

/// Use a measured caption width when the content comes from an external
/// catalog. The returned height includes all lines, excluding the row gap.
pub unsafe fn wrapping_toggle_card(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    title: &[u8],
    on: bool,
    on_click: Option<unsafe extern "C" fn(*mut c_void)>,
) -> Option<(ToggleCard, i32)> {
    let wrapped = wrap_card_text_width(title, THEME.font_card, TOGGLE_TEXT_WIDTH)?;
    let text_h = i32::from(wrapped.lines) * INFO_TITLE_LINE;
    let height = (text_h + 28).max(106);
    let (surface, caption) = action_card_title(
        b, parent, y, height, &wrapped.bytes, THEME.surface, on_click,
    );
    if surface.is_null() || caption.is_null() {
        return None;
    }
    (b.object_set_size)(caption, TOGGLE_TEXT_WIDTH, text_h);
    (b.object_align)(caption, ALIGN_LEFT_MID, 20, 0);
    let switch = Some(toggle_control(b, surface, height, on));
    Some((ToggleCard { surface, switch }, height))
}

/// Compact switch card from ChaosConnect (Figma 2:208).
pub unsafe fn compact_toggle_card(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    title: &[u8],
    on: bool,
    on_click: Option<unsafe extern "C" fn(*mut c_void)>,
) -> ToggleCard {
    toggle_card_at_height(b, parent, y, 74, title, on, on_click)
}

unsafe fn toggle_card_at_height(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    height: i32,
    title: &[u8],
    on: bool,
    on_click: Option<unsafe extern "C" fn(*mut c_void)>,
) -> ToggleCard {
    let surface = action_card_with_height(b, parent, y, height, title, on_click);
    let switch = if surface.is_null() {
        None
    } else {
        Some(toggle_control(b, surface, height, on))
    };
    ToggleCard { surface, switch }
}

unsafe fn toggle_control(b: &Backend, surface: *mut c_void, height: i32, on: bool) -> Switch {
    switch_geometry(b, surface, THEME.card_w - 96, (height - 46) / 2, on, 76, 46, 36, 5)
}

pub const RADIO_CARD_STEP: i32 = 116;
const RADIO_TEXT_WIDTH: i32 = THEME.card_w - 88; // 20px padding + 12px gap + 36px indicator.

/// Keep the same text width in both states so selecting a row never reflows it.
pub fn radio_card_height(title: &[u8]) -> i32 {
    radio_caption(title).map_or(106, |text| {
        if text.lines == 2 && title.contains(&b'\n') {
            149
        } else {
            (i32::from(text.lines) * 42 + 48).max(106)
        }
    })
}

fn radio_caption(title: &[u8]) -> Option<CardText> {
    // Seven full-width characters fit between the inset and the mark.
    // Preserve conservative metrics for arbitrary Latin product names.
    if title.strip_suffix(&[0]).and_then(|t| core::str::from_utf8(t).ok())
        .is_some_and(|s| s.chars().all(|c| matches!(c, '\u{4e00}'..='\u{9fff}' | ':' | '：' | '\n')))
    {
        return wrap_measured_text(title, THEME.font_card, RADIO_TEXT_WIDTH, native_line_end);
    }
    wrap_card_text_width(title, THEME.font_card, RADIO_TEXT_WIDTH)
}

/// Single-choice card from the system-version selection frame (Figma 44:1208).
/// The caller owns which row is checked. Both circles are decorative.
pub unsafe fn radio_card(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    title: &[u8],
    checked: bool,
    on_click: Option<unsafe extern "C" fn(*mut c_void)>,
) -> *mut c_void {
    radio_card_parts(b, parent, y, title, checked, on_click).0
}

/// Give a host the row and optional mark so it can animate the same design.
pub unsafe fn radio_card_parts(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    title: &[u8],
    checked: bool,
    on_click: Option<unsafe extern "C" fn(*mut c_void)>,
) -> (*mut c_void, Option<RadioVisual>) {
    let surface = radio_surface(b, parent, y, title, on_click);
    (surface, checked.then(|| radio_mark(b, surface)))
}

unsafe fn radio_surface(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    title: &[u8],
    on_click: Option<unsafe extern "C" fn(*mut c_void)>,
) -> *mut c_void {
    let Some(text) = radio_caption(title) else {
        return core::ptr::null_mut();
    };
    let height = radio_card_height(title);
    let surface = card(b, parent, CardSpec::at(THEME.card_x, y, height));
    if surface.is_null() {
        return surface;
    }
    (b.object_clear_flag)(surface, FLAG_CLICKABLE | FLAG_EVENT_BUBBLE);
    if let Some(callback) = on_click {
        (b.object_add_flag)(surface, FLAG_CLICKABLE);
        (b.object_on_click)(surface, callback);
    }
    let legend = label(
        b,
        surface,
        LabelSpec {
            text: &text.bytes,
            size: THEME.font_card,
            ..Default::default()
        },
    );
    if !legend.is_null() {
        (b.object_set_size)(legend, RADIO_TEXT_WIDTH, i32::from(text.lines) * 42);
        (b.object_align)(legend, ALIGN_LEFT_MID, 20, 0);
        (b.object_clear_flag)(legend, FLAG_CLICKABLE | FLAG_SCROLLABLE | FLAG_EVENT_BUBBLE);
    }
    surface
}

/// Retained selection mark for callers that animate a single-choice list.
/// The circles stay aligned at their full size throughout selection feedback.
#[derive(Clone, Copy)]
pub struct RadioVisual {
    pub ring: *mut c_void,
    dot: *mut c_void,
}

impl RadioVisual {
    pub unsafe fn draw(self, b: &Backend, fraction: i32, set_opacity: unsafe fn(*mut c_void, u8)) {
        if self.ring.is_null() {
            return;
        }
        let fraction = fraction.clamp(0, motion::ONE);
        if fraction == 0 {
            (b.object_add_flag)(self.ring, FLAG_HIDDEN);
            return;
        }
        // Even diameters keep both circles centered on the original pixel.
        let grow = |start, steps| start + 2 * ((steps * fraction + motion::ONE / 2) / motion::ONE);
        let ring_size = grow(26, 5);
        let dot_size = grow(16, 4);
        let opacity = (128 + (127 * fraction + motion::ONE / 2) / motion::ONE) as u8;
        resize_radio_circle(b, self.ring, ring_size);
        (b.object_align)(self.ring, ALIGN_RIGHT_MID, -20 - (36 - ring_size) / 2, 0);
        set_opacity(self.ring, opacity);
        if !self.dot.is_null() {
            resize_radio_circle(b, self.dot, dot_size);
            (b.object_align)(self.dot, ALIGN_CENTER, 0, 0);
            set_opacity(self.dot, opacity);
        }
        (b.object_clear_flag)(self.ring, FLAG_HIDDEN);
    }
}

pub unsafe fn retained_radio_card(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    title: &[u8],
    checked: bool,
    on_click: unsafe extern "C" fn(*mut c_void),
) -> RadioVisual {
    let surface = radio_surface(b, parent, y, title, Some(on_click));
    let visual = radio_mark(b, surface);
    if !checked && !visual.ring.is_null() {
        (b.object_add_flag)(visual.ring, FLAG_HIDDEN);
    }
    visual
}

unsafe fn radio_mark(b: &Backend, surface: *mut c_void) -> RadioVisual {
    let mut visual = RadioVisual {
        ring: core::ptr::null_mut(),
        dot: core::ptr::null_mut(),
    };
    if surface.is_null() {
        return visual;
    }
    visual.ring = (b.object_create)(surface);
    if visual.ring.is_null() {
        return visual;
    }
    style_radio_circle(b, visual.ring, 36, THEME.accent);
    (b.object_align)(visual.ring, ALIGN_RIGHT_MID, -20, 0);
    visual.dot = (b.object_create)(visual.ring);
    if !visual.dot.is_null() {
        style_radio_circle(b, visual.dot, 24, THEME.text);
        (b.object_align)(visual.dot, ALIGN_CENTER, 0, 0);
    }
    visual
}

unsafe fn style_radio_circle(b: &Backend, object: *mut c_void, diameter: i32, color: u32) {
    (b.object_flatten)(object);
    resize_radio_circle(b, object, diameter);
    (b.object_set_bg)(object, color);
    (b.object_clear_flag)(object, FLAG_SCROLLABLE | FLAG_CLICKABLE | FLAG_EVENT_BUBBLE);
}

unsafe fn resize_radio_circle(b: &Backend, object: *mut c_void, diameter: i32) {
    (b.object_set_size)(object, diameter, diameter);
    (b.object_set_radius)(object, diameter / 2);
}

/// Two lines measured from Figma, not a settings-specific business widget.
pub struct InfoCardSpec<'a> {
    pub y: i32,
    pub title: &'a [u8],
    pub value: &'a [u8],
}

#[derive(Clone, Copy)]
pub struct InfoCard {
    pub surface: *mut c_void,
    pub title: *mut c_void,
    pub value: *mut c_void,
}

pub struct WrappedText {
    bytes: [u8; 288],
    pub lines: u16,
}
impl WrappedText {
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// Insert real UTF-8 line breaks. Ten 28px glyphs fit the card's 284px body;
/// this does not depend on a firmware label's implicit long-mode setting.
pub fn wrap_text(value: &[u8], columns: usize) -> Option<WrappedText> {
    if columns == 0 {
        return None;
    }
    let end = value.iter().position(|byte| *byte == 0)?;
    let text = core::str::from_utf8(&value[..end]).ok()?;
    let mut result = WrappedText {
        bytes: [0; 288],
        lines: 1,
    };
    let (mut offset, mut count) = (0, 0);
    for character in text.chars() {
        if count == columns && character != '\n' {
            if offset + 1 >= result.bytes.len() {
                return None;
            }
            result.bytes[offset] = b'\n';
            offset += 1;
            result.lines += 1;
            count = 0;
        }
        let mut encoded = [0; 4];
        let bytes = character.encode_utf8(&mut encoded).as_bytes();
        if offset + bytes.len() >= result.bytes.len() {
            return None;
        }
        result.bytes[offset..offset + bytes.len()].copy_from_slice(bytes);
        offset += bytes.len();
        if character == '\n' {
            result.lines += 1;
            count = 0;
        } else {
            count += 1;
        }
    }
    Some(result)
}

/// Word-aware wrapping for model names. Preserve every non-whitespace character;
/// split a word only if it cannot fit on an otherwise empty line.
pub fn wrap_words(value: &[u8], columns: usize) -> Option<WrappedText> {
    if columns < 2 {
        return None;
    }
    let end = value.iter().position(|b| *b == 0)?;
    let text = core::str::from_utf8(&value[..end]).ok()?;
    let mut result = WrappedText {
        bytes: [0; 288],
        lines: 1,
    };
    let (mut offset, mut used) = (0, 0);
    for word in text.split_whitespace() {
        let width = word
            .chars()
            .map(|c| if c.is_ascii() { 1 } else { 2 })
            .sum::<usize>();
        if used > 0 {
            let newline = used + 1 + width > columns;
            if offset + 1 >= result.bytes.len() {
                return None;
            }
            result.bytes[offset] = if newline { b'\n' } else { b' ' };
            offset += 1;
            if newline {
                result.lines += 1;
                used = 0;
            } else {
                used += 1;
            }
        }
        for c in word.chars() {
            let width = if c.is_ascii() { 1 } else { 2 };
            if used + width > columns {
                if offset + 1 >= result.bytes.len() {
                    return None;
                }
                result.bytes[offset] = b'\n';
                offset += 1;
                result.lines += 1;
                used = 0;
            }
            let mut bytes = [0; 4];
            let encoded = c.encode_utf8(&mut bytes).as_bytes();
            if offset + encoded.len() >= result.bytes.len() {
                return None;
            }
            result.bytes[offset..offset + encoded.len()].copy_from_slice(encoded);
            offset += encoded.len();
            used += width;
        }
    }
    Some(result)
}

pub fn info_card_height(lines: u16) -> i32 {
    let lines = lines.max(1);
    61 + 37 * i32::from(lines) + if lines == 1 { 14 } else { 20 }
}

const INFO_CARD_WIDTH: i32 = THEME.card_w - 40;
const INFO_TITLE_SIZE: i32 = 32;
const INFO_VALUE_SIZE: i32 = 28;
const INFO_TITLE_LINE: i32 = 42;
const INFO_VALUE_LINE: i32 = 37;
pub const INFO_CARD_TEXT_BYTES: usize = 340;

struct CardText {
    bytes: [u8; 432],
    lines: u16,
}

fn wrap_card_text(value: &[u8], font_size: i32) -> Option<CardText> {
    wrap_card_text_width(value, font_size, INFO_CARD_WIDTH)
}
fn wrap_card_text_width(value: &[u8], font_size: i32, width: i32) -> Option<CardText> {
    wrap_measured_text(value, font_size, width, card_line_end)
}

fn wrap_measured_text(
    value: &[u8],
    font_size: i32,
    width: i32,
    line_end: fn(&str, i32, i32) -> usize,
) -> Option<CardText> {
    let len = value.iter().position(|&byte| byte == 0)?;
    if len > INFO_CARD_TEXT_BYTES {
        return None;
    }
    let value = core::str::from_utf8(&value[..len]).ok()?;
    let mut text = CardText {
        bytes: [0; 432],
        lines: 0,
    };
    let mut offset = 0;
    for line in measured_lines(value, font_size, width, line_end) {
        if text.lines != 0 {
            *text.bytes.get_mut(offset)? = b'\n';
            offset += 1;
        }
        text.lines += 1;
        text.bytes
            .get_mut(offset..offset + line.len())?
            .copy_from_slice(line.as_bytes());
        offset += line.len();
    }
    *text.bytes.get_mut(offset)? = 0;
    Some(text)
}

fn card_lines(value: &str, font_size: i32) -> impl Iterator<Item = &str> {
    measured_lines(value, font_size, INFO_CARD_WIDTH, card_line_end)
}

fn measured_lines(
    value: &str,
    font_size: i32,
    width: i32,
    line_end: fn(&str, i32, i32) -> usize,
) -> impl Iterator<Item = &str> {
    value.split('\n').flat_map(move |line| {
        let mut rest = Some(line);
        core::iter::from_fn(move || {
            let text = rest.take()?;
            let (line, next) = text.split_at(line_end(text, font_size, width));
            if !next.is_empty() {
                rest = Some(next);
            }
            Some(line)
        })
    })
}

fn native_line_end(value: &str, font_size: i32, width: i32) -> usize {
    let mut advance = 0;
    for (index, character) in value.char_indices() {
        let units = match character {
            ' ' | 'i' | 'j' | 'l' | 'I' | '.' | ',' | ':' | ';' | '!' => 8,
            'a'..='h' | 'k'..='z' => 16,
            '0'..='9' => 18,
            'A'..='Z' => 22,
            c if c.is_ascii() => 26,
            _ => 32,
        };
        advance += units * font_size;
        if advance > width * 32 {
            return index;
        }
    }
    value.len()
}

fn card_line_end(value: &str, font_size: i32, width: i32) -> usize {
    // The 28px MiSans value line fits ten full-width glyphs on P67.
    // Dotted identifiers have narrow stops and stems. Keep the conservative
    // title and path metrics for other content and never truncate an ID.
    let identifier = font_size == INFO_VALUE_SIZE
        && value.contains('.')
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'-'));
    let limit = width * 20;
    let mut width = 0;
    let mut separator = None;
    for (index, character) in value.char_indices() {
        // MiSans Medium parentheses advance 0.321 em. Round up to 7/20
        // so a closing parenthesis can share the line with the title.
        width += match character {
            '\u{3001}'..='\u{303f}' | '\u{4e00}'..='\u{9fff}' | '\u{ff01}'..='\u{ff5e}'
                if font_size == INFO_VALUE_SIZE =>
            {
                20
            }
            '.' | 'i' | 'j' | 'l' | 'I' if identifier => 6,
            'm' | 'w' if identifier => 19,
            'f' | 'r' | 't' if identifier => 9,
            'a'..='z' if identifier => 12,
            'i' | 'j' | 'l' | 'I' | '.' | ',' | ':' | ';' | '!' | '|' | '\'' => 8,
            ' ' | '-' | '_' | '/' | '\\' | 'f' | 'r' | 't' => 10,
            '(' | ')' => 7,
            'm' | 'w' | 'M' | 'W' | '@' | '%' => 22,
            'A'..='Z' => 18,
            ' '..='~' => 14,
            _ => 22,
        } * font_size;
        if width > limit {
            return separator.unwrap_or(index);
        }
        if width >= limit / 2 && matches!(character, ' ' | '-' | '_' | '/' | '\\') {
            separator = Some(index + character.len_utf8());
        }
    }
    value.len()
}

/// Fit caller-owned/native labels whose neighbours need explicit reflow.
/// `wrap_width` can reserve extra glyph margin inside the object's real width.
pub struct ExistingLabelLayout {
    pub width: i32,
    pub wrap_width: i32,
    pub font_size: i32,
    pub line_height: i32,
    pub bottom_padding: i32,
}

/// Keeps the label's native font, colour, alignment and click handlers.
/// Text is borrowed for this call only; Backend must copy it synchronously.
pub unsafe fn fit_existing_label(
    b: &Backend,
    object: *mut c_void,
    text: &[u8],
    layout: ExistingLabelLayout,
) -> Option<i32> {
    if object.is_null()
        || !(64..=4096).contains(&layout.width)
        || !(64..=layout.width).contains(&layout.wrap_width)
        || !(1..=64).contains(&layout.font_size)
        || !(layout.font_size..=128).contains(&layout.line_height)
        || !(0..=128).contains(&layout.bottom_padding)
    {
        return None;
    }
    let text = wrap_measured_text(text, layout.font_size, layout.wrap_width, native_line_end)?;
    let height = i32::from(text.lines) * layout.line_height + layout.bottom_padding;
    (b.label_set_text)(object, text.bytes.as_ptr());
    (b.object_set_size)(object, layout.width, height);
    (b.object_clear_flag)(object, FLAG_SCROLLABLE);
    Some(height)
}

/// For text such as file names and paths whose width is unknown until display.
/// Returns the card and occupied height so the caller can place the next row.
pub unsafe fn wrapping_info_card(
    b: &Backend,
    parent: *mut c_void,
    spec: InfoCardSpec<'_>,
    on_click: Option<unsafe extern "C" fn(*mut c_void)>,
) -> Option<(InfoCard, i32)> {
    let card = retained_info_card(b, parent, spec, on_click)?;
    let height = card.occupied_height();
    Some((card.info, height))
}

/// A wrapping card whose value can change while its interaction target and
/// containing scroll view stay alive. Keep the returned height in the layout.
pub struct RetainedInfoCard {
    pub info: InfoCard,
    title_lines: u16,
    value_lines: u16,
}

fn info_height(title_lines: u16, value_lines: u16) -> i32 {
    info_card_height(value_lines) + INFO_TITLE_LINE * (i32::from(title_lines) - 1)
}

impl RetainedInfoCard {
    pub fn occupied_height(&self) -> i32 {
        info_height(self.title_lines, self.value_lines)
    }

    pub unsafe fn set_value(&mut self, b: &Backend, value: &[u8]) -> bool {
        let Some(wrapped) = wrap_card_text(value, INFO_VALUE_SIZE) else {
            return false;
        };
        if self.info.value.is_null() {
            return false;
        }
        (b.label_set_text)(self.info.value, wrapped.bytes.as_ptr());
        if self.value_lines != wrapped.lines {
            self.value_lines = wrapped.lines;
            (b.object_set_size)(
                self.info.value,
                INFO_CARD_WIDTH,
                INFO_VALUE_LINE * i32::from(wrapped.lines),
            );
            (b.object_set_size)(self.info.surface, THEME.card_w, self.occupied_height());
        }
        true
    }

    pub unsafe fn place(&self, b: &Backend, y: i32) {
        if !self.info.surface.is_null() {
            (b.object_align)(self.info.surface, ALIGN_TOP_LEFT, THEME.card_x, y);
        }
    }
}

pub unsafe fn retained_info_card(
    b: &Backend,
    parent: *mut c_void,
    spec: InfoCardSpec<'_>,
    on_click: Option<unsafe extern "C" fn(*mut c_void)>,
) -> Option<RetainedInfoCard> {
    let title = wrap_card_text(spec.title, INFO_TITLE_SIZE)?;
    let value = wrap_card_text(spec.value, INFO_VALUE_SIZE)?;
    let spec = InfoCardSpec {
        y: spec.y,
        title: &title.bytes,
        value: &value.bytes,
    };
    let info = info_card_text(b, parent, spec, title.lines, value.lines);
    if let Some(callback) = on_click {
        bind_card_click(b, info.surface, callback);
    }
    Some(RetainedInfoCard {
        info,
        title_lines: title.lines,
        value_lines: value.lines,
    })
}

/// The visible card rectangle, relative to the scrolling content viewport.
#[derive(Clone, Copy)]
pub struct CardAnchor {
    pub y: i32,
    pub height: i32,
}

impl CardAnchor {
    pub fn title_visible(self) -> bool {
        // The title must have physical pixels on screen for a matched route.
        let title_top = self.y.saturating_add(14);
        title_top >= 0
            && title_top.saturating_add(INFO_TITLE_LINE) <= THEME.screen_h - THEME.header_h
    }
}

/// Noninteractive shared card and scrim, clipped below the fixed header.
/// The owner supplies the transition lifetime and the destination page.
pub struct CardTransition {
    pub overlay: *mut c_void,
    pub card: *mut c_void,
    pub title: *mut c_void,
    pub value: *mut c_void,
}

impl CardTransition {
    pub unsafe fn create(b: &Backend, parent: *mut c_void, title: &[u8], value: &[u8]) -> Self {
        let overlay = content_scrim(b, parent);
        let info = if overlay.is_null() {
            None
        } else {
            wrapping_info_card(b, overlay, InfoCardSpec { y: 0, title, value }, None)
                .map(|(card, _)| card)
        };
        Self::with_card(overlay, info)
    }

    pub unsafe fn action(b: &Backend, parent: *mut c_void, title: &[u8], height: i32) -> Self {
        let overlay = content_scrim(b, parent);
        let info =
            (!overlay.is_null()).then(|| action_card_parts(b, overlay, 0, height, title, None));
        Self::with_card(overlay, info)
    }

    fn with_card(overlay: *mut c_void, info: Option<InfoCard>) -> Self {
        let empty = core::ptr::null_mut();
        let info = info.unwrap_or(InfoCard {
            surface: empty,
            title: empty,
            value: empty,
        });
        Self {
            overlay,
            card: info.surface,
            title: info.title,
            value: info.value,
        }
    }

    /// Draw geometry and return the scrim opacity for the current frame.
    /// Both endpoints match the actual card layout. The small expansion in
    /// between gives the moving card room away from its neighboring rows.
    pub unsafe fn draw(&self, b: &Backend, from: CardAnchor, to: CardAnchor, fraction: i32) -> u8 {
        let t = fraction.clamp(0, motion::ONE);
        let arc = 4 * (t * (motion::ONE - t) / motion::ONE);
        let grow = (5 * arc + motion::ONE / 2) / motion::ONE;
        let y = from.y + ((to.y - from.y) * t + motion::ONE / 2).div_euclid(motion::ONE);
        let height =
            from.height + ((to.height - from.height) * t + motion::ONE / 2).div_euclid(motion::ONE);
        (b.object_set_size)(self.card, THEME.card_w + 2 * grow, height + 2 * grow);
        (b.object_align)(self.card, ALIGN_TOP_LEFT, THEME.card_x - grow, y - grow);
        // Ease both sides of the brief page handoff. Around the midpoint the
        // two page backgrounds exchange underneath a fully covered viewport.
        let fade = (5 * t.min(motion::ONE - t) / 2).min(motion::ONE);
        let smooth = (fade * fade / motion::ONE) * (3 * motion::ONE - 2 * fade) / motion::ONE;
        ((255 * smooth + motion::ONE / 2) / motion::ONE) as u8
    }
}

pub unsafe fn info_card(b: &Backend, parent: *mut c_void, spec: InfoCardSpec<'_>) -> InfoCard {
    info_card_lines(b, parent, spec, 1)
}

/// Expand values such as a real device model without clipping into other rows.
pub unsafe fn info_card_lines(
    b: &Backend,
    parent: *mut c_void,
    spec: InfoCardSpec<'_>,
    lines: u16,
) -> InfoCard {
    info_card_text(b, parent, spec, 1, lines.max(1))
}

unsafe fn info_card_text(
    b: &Backend,
    parent: *mut c_void,
    spec: InfoCardSpec<'_>,
    title_lines: u16,
    value_lines: u16,
) -> InfoCard {
    let extra_title_height = INFO_TITLE_LINE * i32::from(title_lines - 1);
    let surface = card(
        b,
        parent,
        CardSpec::at(
            THEME.card_x,
            spec.y,
            info_card_height(value_lines) + extra_title_height,
        ),
    );
    if surface.is_null() {
        return InfoCard {
            surface,
            title: surface,
            value: surface,
        };
    }
    (b.object_clear_flag)(surface, FLAG_CLICKABLE | FLAG_EVENT_BUBBLE);
    let title = label(
        b,
        surface,
        LabelSpec {
            text: spec.title,
            size: INFO_TITLE_SIZE,
            color: THEME.text,
            x: 20,
            y: 14,
            centered: false,
        },
    );
    let value = label(
        b,
        surface,
        LabelSpec {
            text: spec.value,
            size: INFO_VALUE_SIZE,
            color: THEME.text_dim,
            x: 20,
            y: 61 + extra_title_height,
            centered: false,
        },
    );
    if !value.is_null() {
        (b.object_set_size)(
            value,
            INFO_CARD_WIDTH,
            INFO_VALUE_LINE * i32::from(value_lines),
        );
    }
    InfoCard {
        surface,
        title,
        value,
    }
}

pub unsafe fn navigation_card(
    b: &Backend,
    parent: *mut c_void,
    spec: InfoCardSpec<'_>,
    on_click: unsafe extern "C" fn(*mut c_void),
) -> InfoCard {
    let item = info_card(b, parent, spec);
    bind_card_click(b, item.surface, on_click);
    item
}

unsafe fn bind_card_click(
    b: &Backend,
    surface: *mut c_void,
    on_click: unsafe extern "C" fn(*mut c_void),
) {
    if !surface.is_null() {
        (b.object_add_flag)(surface, FLAG_CLICKABLE);
        (b.object_on_click)(surface, on_click);
    }
}

/// Fixed five-line contributor block; names are content owned by the caller.
pub unsafe fn contributors_card(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    title: &[u8],
    names: [&[u8]; 5],
) -> *mut c_void {
    let surface = card(b, parent, CardSpec::at(THEME.card_x, y, 256));
    if surface.is_null() {
        return surface;
    }
    (b.object_clear_flag)(surface, FLAG_CLICKABLE | FLAG_EVENT_BUBBLE);
    label(
        b,
        surface,
        LabelSpec {
            text: title,
            size: 32,
            color: THEME.text,
            x: 20,
            y: 14,
            centered: false,
        },
    );
    for (index, name) in names.iter().enumerate() {
        label(
            b,
            surface,
            LabelSpec {
                text: name,
                size: 24,
                color: THEME.text,
                x: 20,
                y: 61 + index as i32 * 37,
                centered: false,
            },
        );
    }
    surface
}

pub unsafe fn titled_header(
    b: &Backend,
    overlay: &OverlayBackend,
    parent: *mut c_void,
    title: &[u8],
    on_back: unsafe extern "C" fn(*mut c_void),
) -> PageHeader {
    let title = label(
        b,
        parent,
        LabelSpec {
            text: title,
            size: 32,
            color: THEME.text,
            x: 0,
            y: 35,
            centered: true,
        },
    );
    let mut header = page_header(overlay, parent, on_back);
    header.title = title;
    header
}

/// Height of the full-screen text toolbar's black-to-transparent backdrop.
pub const SCROLLING_HEADER_HEIGHT: i32 = 102;

/// The caller places this parent above the viewport and below the controls.
/// The asset is decorative and never owns the page's scroll or tap events.
pub unsafe fn scrolling_header_fade(
    b: &Backend,
    images: &ImageBackend,
    backdrop: *mut c_void,
    source: *const c_void,
) -> bool {
    if backdrop.is_null() || source.is_null() {
        return false;
    }
    let image = (images.create)(backdrop, source);
    if image.is_null() {
        return false;
    }
    (b.object_set_size)(backdrop, THEME.screen_w, SCROLLING_HEADER_HEIGHT);
    (b.object_clear_flag)(image, FLAG_SCROLLABLE | FLAG_CLICKABLE | FLAG_EVENT_BUBBLE);
    (b.object_align)(image, ALIGN_TOP_LEFT, 0, 0);
    true
}

/// Optional page composition offset, measured from Figma 44:893 (+14px).
/// Keep long titles clear of the back button without reimplementing a header.
pub unsafe fn header_title_offset(b: &Backend, title: *mut c_void, x: i32) {
    if !title.is_null() {
        (b.object_align)(title, ALIGN_TOP_MID, x.clamp(-24, 24), 35);
    }
}

#[cfg(test)]
mod wrapping_tests {
    use super::*;
    #[test]
    fn display_preserves_design_margins_and_control_sizes() {
        let expected = if cfg!(feature = "display-432x514") {
            (432, 514, 403, 363, 408)
        } else {
            (336, 480, 324, 284, 312)
        };
        assert_eq!(
            (
                THEME.screen_w,
                THEME.screen_h,
                CardSpec::at(THEME.card_x, 92, 112).w,
                INFO_CARD_WIDTH,
                THEME.btn_w
            ),
            expected
        );
        assert_eq!(
            (THEME.header_h, THEME.card_radius, THEME.font_title),
            (
                if cfg!(feature = "display-432x514") {
                    110
                } else {
                    80
                },
                36,
                32
            )
        );
        assert_eq!(RADIO_TEXT_WIDTH + 12 + 36 + 40, THEME.card_w);
    }
    #[test]
    fn explicit_choice_lines_and_catalog_names_reserve_control_space() {
        assert_eq!(radio_card_height("甲乙丙丁戊己庚\0".as_bytes()), 106);
        assert_eq!(radio_card_height("甲乙:丙丁戊己\n甲乙丙丁\0".as_bytes()), 149);
        let title = "很长的快应用名称不会盖住开关\0".as_bytes();
        let text = wrap_card_text_width(title, THEME.font_card, TOGGLE_TEXT_WIDTH).unwrap();
        assert!(text.lines >= 2);
        assert_eq!(20 + TOGGLE_TEXT_WIDTH + 12 + 76 + 20, THEME.card_w);
    }
    #[test]
    fn radio_titles_grow_without_clipping_or_using_indicator_space() {
        for title in [
            "小米手环10 Pro 陶瓷版",
            "小米手环11 Pro 陶瓷版",
            "MMMMMMMMMMMMMMMMMMMM",
        ] {
            let input = std::format!("{title}\0");
            let wrapped = wrap_card_text_width(input.as_bytes(), 32, RADIO_TEXT_WIDTH).unwrap();
            let end = wrapped.bytes.iter().position(|&b| b == 0).unwrap();
            let display = core::str::from_utf8(&wrapped.bytes[..end]).unwrap();
            assert_eq!(display.replace('\n', ""), title);
            assert!(wrapped.lines > 1 && radio_card_height(input.as_bytes()) >= 132);
            for line in display.lines() {
                assert_eq!(card_line_end(line, 32, RADIO_TEXT_WIDTH), line.len());
            }
            assert!(radio_card_height(input.as_bytes()) >= i32::from(wrapped.lines) * 42 + 48);
        }
        assert_eq!(radio_card_height(b"M2553B1\0"), 106);
        assert_eq!(radio_card_height("官方(关闭模糊)\0".as_bytes()), 106);
    }
    #[test]
    fn viewer_wrapping_preserves_whitespace_and_utf8() {
        for input in [
            "第一行\n\n第二行",
            "  indented\n  text",
            "😀测试长文件内容 不截断\n",
            "00000020\n00 01 FF FE  ....",
        ] {
            let source = std::format!("{input}\0");
            let text = wrap_card_text(source.as_bytes(), 24).unwrap();
            let end = text.bytes.iter().position(|&b| b == 0).unwrap();
            let displayed = core::str::from_utf8(&text.bytes[..end]).unwrap();
            assert_eq!(displayed.replace('\n', ""), input.replace('\n', ""));
            assert!(text.lines >= input.lines().count() as u16);
        }
    }
    #[test]
    fn status_and_info_values_use_the_full_card_width() {
        for value in [
            "org.tests.labelid",
            "com.timer.reading",
            "音乐、视频和其他内容",
        ] {
            let bytes = std::format!("{value}\0");
            let text = wrap_card_text(bytes.as_bytes(), INFO_VALUE_SIZE).unwrap();
            assert_eq!(text.lines, 1, "{value}");
            assert_eq!(&text.bytes[..value.len()], value.as_bytes());
        }
        for value in [
            "com.vendor.mmmmmmmmmmmmmmm",
            "应用程序使用详情和今日活动数据记录",
        ] {
            let bytes = std::format!("{value}\0");
            let text = wrap_card_text(bytes.as_bytes(), INFO_VALUE_SIZE).unwrap();
            assert!(text.lines >= 2);
            let end = text.bytes.iter().position(|&b| b == 0).unwrap();
            assert_eq!(
                core::str::from_utf8(&text.bytes[..end])
                    .unwrap()
                    .replace('\n', ""),
                value
            );
        }
    }
    #[test]
    fn wrapping_card_preserves_full_paths_and_wide_names() {
        for (value, size) in [
            ("/data/qa-demo/note.txt", INFO_VALUE_SIZE),
            ("media_manage_data.bin", INFO_TITLE_SIZE),
            ("MMMMMMMMMMMMMMMMMMMMMMMM", INFO_TITLE_SIZE),
            ("目录/节日照片/长文件名 1234567890.txt", INFO_TITLE_SIZE),
        ] {
            let input = std::format!("{value}\0");
            let wrapped = wrap_card_text(input.as_bytes(), size).unwrap();
            let end = wrapped.bytes.iter().position(|&byte| byte == 0).unwrap();
            let rendered = core::str::from_utf8(&wrapped.bytes[..end]).unwrap();
            assert!(wrapped.lines > 1);
            assert_eq!(rendered.replace('\n', ""), value);
        }
        let mut maximum = [b'W'; INFO_CARD_TEXT_BYTES + 1];
        maximum[INFO_CARD_TEXT_BYTES] = 0;
        let wrapped = wrap_card_text(&maximum, INFO_TITLE_SIZE).unwrap();
        assert_eq!(
            wrapped.bytes.iter().filter(|&&byte| byte == b'W').count(),
            INFO_CARD_TEXT_BYTES
        );
        let wrapped = wrap_card_text(
            b"p67-long-file-name-with-a-complete-extension.txt\0",
            INFO_TITLE_SIZE,
        )
        .unwrap();
        let end = wrapped.bytes.iter().position(|&byte| byte == 0).unwrap();
        let expected = match INFO_CARD_WIDTH {
            284 | 363 => "p67-long-file-\nname-with-a-\ncomplete-\nextension.txt",
            _ => panic!("missing width fixture"),
        };
        assert_eq!(
            core::str::from_utf8(&wrapped.bytes[..end]).unwrap(),
            expected
        );
    }
    #[test]
    fn device_names_have_two_word_preserving_lines_and_safe_bottom_padding() {
        for (input, expected) in [
            ("Xiaomi Smart Band 10 Pro\0", "Xiaomi Smart Band\n10 Pro\0"),
            (
                "Xiaomi Smart Band 10 Pro Ceramic\0",
                "Xiaomi Smart Band\n10 Pro Ceramic\0",
            ),
        ] {
            let wrapped = wrap_words(input.as_bytes(), 17).unwrap();
            assert_eq!(wrapped.lines, 2);
            assert_eq!(&wrapped.as_bytes()[..expected.len()], expected.as_bytes());
        }
        assert_eq!(info_card_height(1), 112);
        assert_eq!(info_card_height(2) - (61 + 74), 20);
        let wrapped = wrap_words("小米手环10Pro 陶瓷版\0".as_bytes(), 17).unwrap();
        let end = wrapped.as_bytes().iter().position(|b| *b == 0).unwrap();
        assert!(core::str::from_utf8(&wrapped.as_bytes()[..end]).is_ok());
        assert!(wrap_words(b"bad", 17).is_none());
    }
    #[test]
    fn runtime_text_wraps_without_truncating_or_splitting_utf8() {
        let text = wrap_text("小米手环10Pro Ceramic\0".as_bytes(), 10).unwrap();
        assert_eq!(text.lines, 2);
        assert_eq!(
            &text.as_bytes()[.."小米手环10Pro \nCeramic\0".len()],
            "小米手环10Pro \nCeramic\0".as_bytes()
        );
        let input = [b'W'; 256];
        let mut input = input;
        input[255] = 0;
        let wrapped = wrap_text(&input, 10).unwrap();
        assert_eq!(wrapped.lines, 26);
        assert_eq!(
            wrapped.as_bytes().iter().filter(|b| **b == b'W').count(),
            255
        );
        assert!(wrap_text(b"bad", 10).is_none());
        assert!(wrap_text(b"ok\0", 0).is_none());
        assert!(wrap_text(b"\xff\0", 10).is_none());
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Danger,
}

fn button_color(kind: ButtonKind) -> u32 {
    match kind {
        ButtonKind::Primary => THEME.accent,
        ButtonKind::Secondary => THEME.surface,
        ButtonKind::Danger => THEME.danger,
    }
}

pub struct ButtonSpec<'a> {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub kind: ButtonKind,
    pub text: &'a [u8],
}

impl<'a> ButtonSpec<'a> {
    pub const fn new(y: i32, kind: ButtonKind, text: &'a [u8]) -> Self {
        Self {
            x: THEME.btn_x,
            y,
            w: THEME.btn_w,
            h: THEME.btn_h,
            kind,
            text,
        }
    }
}

pub struct Button {
    pub obj: *mut c_void,
    pub label: *mut c_void,
}

pub unsafe fn button(
    b: &Backend,
    parent: *mut c_void,
    spec: ButtonSpec<'_>,
    on_click: unsafe extern "C" fn(*mut c_void),
) -> Button {
    button_with_font(b, parent, spec, THEME.font_button, Some(on_click))
}

unsafe fn button_with_font(
    b: &Backend,
    parent: *mut c_void,
    spec: ButtonSpec<'_>,
    font: i32,
    on_click: Option<unsafe extern "C" fn(*mut c_void)>,
) -> Button {
    let obj = (b.object_create)(parent);
    if obj.is_null() {
        return Button { obj, label: obj };
    }
    (b.object_flatten)(obj);
    (b.object_set_size)(obj, spec.w, spec.h);
    (b.object_set_radius)(obj, spec.h / 2);
    (b.object_set_bg)(obj, button_color(spec.kind));
    (b.object_clear_flag)(obj, FLAG_SCROLLABLE);
    (b.object_align)(obj, ALIGN_TOP_LEFT, spec.x, spec.y);
    if let Some(on_click) = on_click {
        (b.object_add_flag)(obj, FLAG_CLICKABLE);
        (b.object_add_flag)(obj, FLAG_EVENT_BUBBLE);
        (b.object_on_click)(obj, on_click);
    } else {
        (b.object_clear_flag)(obj, FLAG_CLICKABLE);
    }

    let l = (b.label_create)(obj);
    if !l.is_null() {
        (b.object_flatten)(l);
        (b.label_set_text)(l, spec.text.as_ptr());
        (b.label_set_color)(l, THEME.text);
        (b.label_set_font_size)(l, font);
        (b.object_align)(l, ALIGN_CENTER, 0, 0);
    }
    Button { obj, label: l }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KeyLayout {
    Lower,
    Upper,
    Symbols,
    Chinese,
}

pub const KEYBOARD_SHIFT: u16 = 128;
pub const KEYBOARD_MODE: u16 = 129;
pub const KEYBOARD_BACKSPACE: u16 = 130;
pub const KEYBOARD_CLEAR: u16 = 131;
pub const KEYBOARD_SUBMIT: u16 = 132;
/// Finish the current input session from the small Enter key beside Space.
pub const KEYBOARD_ENTER: u16 = 135;

/// Draw an input grid. Key callbacks are supplied by the page owner.
/// The grid returns its content height and retains no input state.
pub unsafe fn keyboard(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    layout: KeyLayout,
    mut callback: impl FnMut(u16) -> Option<unsafe extern "C" fn(*mut c_void)>,
) -> i32 {
    const KEY_STEP: i32 = 32;
    const ROW_STEP: i32 = 54;
    const KEY_HEIGHT: i32 = 48;
    const TOOL_WIDTH: i32 = 62;
    const TOOL_STEP: i32 = 66;

    let rows: [&[u8]; 3] = match layout {
        KeyLayout::Lower | KeyLayout::Chinese => [b"qwertyuiop", b"asdfghjkl", b"zxcvbnm"],
        KeyLayout::Upper => [b"QWERTYUIOP", b"ASDFGHJKL", b"ZXCVBNM"],
        KeyLayout::Symbols => [b"1234567890", b"-_.+@#()!", b"&,$[]=~"],
    };
    for (row, keys) in rows.into_iter().enumerate() {
        let x = (THEME.screen_w - keys.len() as i32 * KEY_STEP + 2) / 2;
        for (column, &key) in keys.iter().enumerate() {
            let text = [key, 0];
            button_with_font(
                b,
                parent,
                ButtonSpec {
                    x: x + column as i32 * KEY_STEP,
                    y: y + row as i32 * ROW_STEP,
                    w: KEY_STEP - 2,
                    h: KEY_HEIGHT,
                    kind: ButtonKind::Secondary,
                    text: &text,
                },
                24,
                callback(u16::from(key)),
            );
        }
    }

    let (mode, edit, edit_key): (&[u8], &[u8], u16) = match layout {
        KeyLayout::Lower | KeyLayout::Chinese => (b"123\0", "大写\0".as_bytes(), KEYBOARD_SHIFT),
        KeyLayout::Upper => (b"123\0", "小写\0".as_bytes(), KEYBOARD_SHIFT),
        KeyLayout::Symbols => (b"ABC\0", "清空\0".as_bytes(), KEYBOARD_CLEAR),
    };
    let controls = [
        (KEYBOARD_MODE, mode),
        (edit_key, edit),
        (u16::from(b' '), "空格\0".as_bytes()),
        (KEYBOARD_BACKSPACE, "退格\0".as_bytes()),
        (KEYBOARD_SUBMIT, "确定\0".as_bytes()),
    ];
    let x = (THEME.screen_w - (controls.len() as i32 - 1) * TOOL_STEP - TOOL_WIDTH) / 2;
    for (column, (key, text)) in controls.into_iter().enumerate() {
        let action = callback(key);
        let kind = if key == KEYBOARD_SUBMIT && action.is_some() {
            ButtonKind::Primary
        } else {
            ButtonKind::Secondary
        };
        button_with_font(
            b,
            parent,
            ButtonSpec {
                x: x + column as i32 * TOOL_STEP,
                y: y + 3 * ROW_STEP,
                w: TOOL_WIDTH,
                h: KEY_HEIGHT,
                kind,
                text,
            },
            24,
            action,
        );
    }
    4 * ROW_STEP
}

/// Latest Figma keyboard. Separate backend extension preserves the original
/// 52-byte Backend ABI used by existing plugins.
#[derive(Clone, Copy)]
pub struct KeyboardBackend {
    pub horizontal_scroll: unsafe extern "C" fn(*mut c_void),
    pub get_x: unsafe extern "C" fn(*mut c_void) -> i32,
    pub set_x: unsafe extern "C" fn(*mut c_void, i32),
    pub key_feedback: unsafe fn(key: *mut c_void, fill: *mut c_void),
    pub watch_scroll: unsafe fn(*mut c_void),
}
/// Page-owned viewport snapshot. Capture before deleting the old objects;
/// restoring uses the backend's bounded absolute scroll with animation off.
pub struct KeyboardScroll {
    pub keys: [i32; 2],
    pub candidates: i32,
    pub key_view: *mut c_void,
    pub candidate_view: *mut c_void,
    layout: usize,
    content_width: i32,
    thumb: *mut c_void,
}

impl KeyboardScroll {
    pub const fn new() -> Self {
        let empty = core::ptr::null_mut();
        Self {
            keys: [0; 2],
            candidates: 0,
            key_view: empty,
            candidate_view: empty,
            layout: 0,
            content_width: 0,
            thumb: empty,
        }
    }

    pub unsafe fn capture(&mut self, b: &KeyboardBackend) {
        if !self.key_view.is_null() {
            self.keys[self.layout] = (b.get_x)(self.key_view).max(0);
        }
        if !self.candidate_view.is_null() {
            self.candidates = (b.get_x)(self.candidate_view).max(0);
        }
        self.key_view = core::ptr::null_mut();
        self.candidate_view = core::ptr::null_mut();
        self.thumb = core::ptr::null_mut();
    }

    pub unsafe fn update_indicator(
        &self,
        b: &Backend,
        keyboard: &KeyboardBackend,
        viewport: *mut c_void,
    ) {
        self.follow_scroll(b, keyboard, viewport, false);
    }

    pub unsafe fn follow_scroll(
        &self,
        b: &Backend,
        keyboard: &KeyboardBackend,
        viewport: *mut c_void,
        reduced: bool,
    ) {
        if self.thumb.is_null() || viewport != self.key_view {
            return;
        }
        let Some((x, width)) =
            keyboard_thumb(self.content_width, (keyboard.get_x)(viewport), reduced)
        else {
            return;
        };
        (b.object_set_size)(self.thumb, width, 6);
        (b.object_align)(self.thumb, ALIGN_TOP_LEFT, x, 0);
    }
}

fn keyboard_thumb(content: i32, position: i32, reduced: bool) -> Option<(i32, i32)> {
    if !(KEY_VIEW_WIDTH + 1..=i32::MAX / 80).contains(&content) {
        return None;
    }
    let extent = content - KEY_VIEW_WIDTH;
    let normal = (80 * KEY_VIEW_WIDTH / content).clamp(16, 80);
    let x = if reduced {
        position.clamp(0, extent)
    } else {
        position
    };
    Some(scroll_indicator::elastic_thumb(80, normal, 16, x, extent))
}

#[test]
fn keyboard_thumb_keeps_design_size_and_recoils_at_both_ends() {
    for content in [641, 833] {
        let extent = content - KEY_VIEW_WIDTH;
        let width = 80 * KEY_VIEW_WIDTH / content;
        for pos in 0..=extent {
            assert_eq!(
                keyboard_thumb(content, pos, false),
                Some(((80 - width) * pos / extent, width))
            );
        }
        for drag in [2, 12, 42, 16, 4, 0] {
            let compressed = (width - drag / 2).max(16);
            assert_eq!(keyboard_thumb(content, -drag, false), Some((0, compressed)));
            assert_eq!(
                keyboard_thumb(content, extent + drag, false),
                Some((80 - compressed, compressed))
            );
            assert_eq!(keyboard_thumb(content, -drag, true), Some((0, width)));
        }
        assert_eq!(keyboard_thumb(content, i32::MIN, false), Some((0, 16)));
        assert_eq!(keyboard_thumb(content, i32::MAX, false), Some((64, 16)));
    }
}
pub const KEYBOARD_CANDIDATE_TOGGLE: u16 = 136;
pub const KEYBOARD_CANDIDATE_PREVIOUS: u16 = 137;
pub const KEYBOARD_CANDIDATE_NEXT: u16 = 138;
pub const KEYBOARD_CANDIDATE_BASE: u16 = 256;
pub const KEYBOARD_CANDIDATES: usize = 12;

#[derive(Clone, Copy)]
pub struct KeyboardIcons {
    pub candidates: *const c_void,
    pub shift: *const c_void,
    pub caps: *const c_void,
    pub backspace: *const c_void,
    pub space: *const c_void,
    pub english: *const c_void,
}
pub const KEYBOARD_HIDE: u16 = 133;
pub const KEYBOARD_LANGUAGE: u16 = 134;

/// Position an existing panel between the bottom lip and its docked position.
pub unsafe fn position_keyboard_panel(b: &Backend, panel: *mut c_void, height: i32, fraction: i32) {
    let visible = (height * fraction.clamp(0, motion::ONE) + motion::ONE / 2) / motion::ONE;
    (b.object_align)(panel, ALIGN_TOP_LEFT, 0, THEME.screen_h - visible);
}

const CONTROL_HEIGHT: i32 = 60;
const LETTER_WIDTH: i32 = 60;
const LETTER_HEIGHT: i32 = 60;
const KEY_VIEW_WIDTH: i32 = 330;
const KEY_VIEW_HEIGHT: i32 = 170;
pub const TEXT_KEYBOARD_HEIGHT: i32 = 249;
pub const NUMERIC_KEYBOARD_HEIGHT: i32 = 271;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KeyboardEditor {
    Dialog,
    Mixed,
    Numeric { percent: bool },
}

impl KeyboardEditor {
    pub const fn title(self) -> &'static [u8] {
        match self {
            Self::Dialog => "对话\0".as_bytes(),
            Self::Mixed => "混合输入\0".as_bytes(),
            Self::Numeric { .. } => "数字输入\0".as_bytes(),
        }
    }
}

/// Coordinate, outline and fill for keyboard caps and editor fields.
#[derive(Clone, Copy)]
struct KeySurface {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    radius: i32,
    fill: u32,
    edge: u32,
}

impl KeySurface {
    const fn cap(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
            radius: height / 2,
            fill: THEME.surface,
            edge: 0x343434,
        }
    }

    unsafe fn draw(self, b: &Backend, parent: *mut c_void) -> (*mut c_void, *mut c_void) {
        let outer = card_with_background(
            b,
            parent,
            CardSpec {
                x: self.x,
                y: self.y,
                w: self.width,
                h: self.height,
            },
            self.edge,
        );
        if outer.is_null() {
            return (outer, outer);
        }
        (b.object_set_radius)(outer, self.radius);
        (b.object_clear_flag)(outer, FLAG_CLICKABLE | FLAG_EVENT_BUBBLE);
        let inner = card_with_background(
            b,
            outer,
            CardSpec {
                x: 2,
                y: 2,
                w: self.width - 4,
                h: self.height - 4,
            },
            self.fill,
        );
        if !inner.is_null() {
            (b.object_set_radius)(inner, self.radius - 2);
            (b.object_clear_flag)(inner, FLAG_CLICKABLE | FLAG_EVENT_BUBBLE);
        }
        (outer, inner)
    }
}

fn input_preview_text(committed: &[u8], composing: Option<&[u8]>) -> Option<CardText> {
    let end = committed.iter().position(|&byte| byte == 0)?;
    let source = core::str::from_utf8(&committed[..end]).ok()?;
    let spelling = match composing {
        Some(bytes) => {
            let spelling = &bytes[..bytes.iter().position(|&byte| byte == 0)?];
            if spelling.len() > 32 || !spelling.iter().all(u8::is_ascii_alphabetic) {
                return None;
            }
            spelling
        }
        None => &[],
    };
    let mut start = source.len().saturating_sub(105);
    while !source.is_char_boundary(start) {
        start += 1;
    }
    loop {
        let mut bytes = [0; 160];
        let mut end = 0;
        if start != 0 {
            bytes[..3].copy_from_slice("…".as_bytes());
            end = 3;
        }
        let tail = &source.as_bytes()[start..];
        bytes[end..end + tail.len()].copy_from_slice(tail);
        end += tail.len();
        if !spelling.is_empty() {
            if end > 0 {
                bytes[end] = b'\n';
                end += 1;
            }
            let caption = "拼音: ".as_bytes();
            bytes[end..end + caption.len()].copy_from_slice(caption);
            end += caption.len();
            bytes[end..end + spelling.len()].copy_from_slice(spelling);
        } else if end == 0 {
            let hint = if composing.is_some() {
                "请输入拼音"
            } else {
                "请输入"
            };
            bytes[..hint.len()].copy_from_slice(hint.as_bytes());
        }
        let wrapped = wrap_measured_text(&bytes, 24, 282, native_line_end)?;
        if wrapped.lines <= 3 {
            return Some(wrapped);
        }
        start += source[start..].chars().next()?.len_utf8();
    }
}

fn fit_editor_tail(text: &str, size: i32, width: i32, suffix: &[u8]) -> [u8; 128] {
    let mut start = text.len().saturating_sub(110);
    while !text.is_char_boundary(start) {
        start += 1;
    }
    while native_line_end(
        &text[start..],
        size,
        width - if start > 0 { size } else { 0 },
    ) < text.len() - start
    {
        start += text[start..].chars().next().map_or(0, char::len_utf8);
    }
    let mut value = [0; 128];
    let ellipsis = if start > 0 { "…".as_bytes() } else { b"" };
    value[..ellipsis.len()].copy_from_slice(ellipsis);
    let tail = &text.as_bytes()[start..];
    let end = ellipsis.len() + tail.len();
    value[ellipsis.len()..end].copy_from_slice(tail);
    value[end..end + suffix.len()].copy_from_slice(suffix);
    value
}

/// The caller owns the message prompt, number and session. The editor only
/// formats and draws the portion of its value that fits the watch.
pub unsafe fn keyboard_editor(
    b: &Backend,
    parent: *mut c_void,
    editor: KeyboardEditor,
    committed: &[u8],
    composing: Option<&[u8]>,
    dialog_prompt: Option<&[u8]>,
    dialog_y: i32,
) -> bool {
    let Some(end) = committed.iter().position(|&byte| byte == 0) else {
        return false;
    };
    let Ok(source) = core::str::from_utf8(&committed[..end]) else {
        return false;
    };
    let geometry = match editor {
        KeyboardEditor::Dialog => (6, dialog_y, 258, 60, 30, 0x262626, 0x0d6eff),
        KeyboardEditor::Mixed => (6, 86, 324, 136, 37, 0x000000, 0x262626),
        KeyboardEditor::Numeric { .. } => (6, 86, 324, 115, 37, 0x000000, 0x262626),
    };
    let (x, y, width, height, radius, fill, edge) = geometry;
    let (surface, _) = KeySurface {
        x,
        y,
        width,
        height,
        radius,
        fill,
        edge,
    }
    .draw(b, parent);
    if surface.is_null() {
        return false;
    }
    match editor {
        KeyboardEditor::Dialog => {
            if let Some(prompt) = dialog_prompt {
                label(
                    b,
                    parent,
                    LabelSpec {
                        text: prompt,
                        size: 28,
                        x: 24,
                        y: 79,
                        ..Default::default()
                    },
                );
            }
            let pending = composing.unwrap_or(b"\0");
            let pending =
                core::str::from_utf8(pending.strip_suffix(b"\0").unwrap_or(pending)).unwrap_or("");
            let display = if pending.is_empty() { source } else { pending };
            let blank = display.is_empty();
            let value = fit_editor_tail(display, 28, 208, b"");
            let text = label(
                b,
                surface,
                LabelSpec {
                    text: if blank {
                        "输入消息\0".as_bytes()
                    } else {
                        &value
                    },
                    size: 28,
                    x: 20,
                    y: 8,
                    color: if blank { THEME.text_dim } else { THEME.text },
                    ..Default::default()
                },
            );
            if !text.is_null() {
                (b.object_set_size)(text, 214, 45);
            }
        }
        KeyboardEditor::Mixed => {
            let Some(value) = input_preview_text(committed, composing) else {
                return false;
            };
            let text = label(
                b,
                surface,
                LabelSpec {
                    text: &value.bytes,
                    size: 24,
                    x: 16,
                    y: 12,
                    ..Default::default()
                },
            );
            if !text.is_null() {
                (b.object_set_size)(text, 292, 114);
            }
        }
        KeyboardEditor::Numeric { percent } => {
            label(
                b,
                surface,
                LabelSpec {
                    text: "调整至\0".as_bytes(),
                    size: 24,
                    y: 14,
                    centered: true,
                    color: THEME.text_dim,
                    ..Default::default()
                },
            );
            let value = fit_editor_tail(
                source,
                40,
                if percent { 235 } else { 270 },
                if percent { b"%" } else { b"" },
            );
            label(
                b,
                surface,
                LabelSpec {
                    text: if source.is_empty() {
                        "—\0".as_bytes()
                    } else {
                        &value
                    },
                    size: 36,
                    y: 46,
                    centered: true,
                    ..Default::default()
                },
            );
        }
    }
    true
}

#[cfg(test)]
mod input_preview_tests {
    use super::*;

    #[test]
    fn preedit_and_utf8_tail_fit_the_mixed_editor() {
        let text = input_preview_text(b"\0", Some(b"n\0")).unwrap();
        assert!(core::str::from_utf8(&text.bytes)
            .unwrap()
            .starts_with("拼音: n"));
        let long = "你好世界你好世界你好世界你好世界你好世界\0".as_bytes();
        assert!(
            input_preview_text(long, Some(b"abcdefghijklmnopqrstuvwxyzabcdef\0"))
                .unwrap()
                .lines
                <= 3
        );
        assert!(input_preview_text(b"\0", Some(b"wrong!\0")).is_none());
    }
}

unsafe fn keyboard_keycap(
    b: &Backend,
    images: &ImageBackend,
    keyboard: &KeyboardBackend,
    parent: *mut c_void,
    spec: KeySurface,
    text: &[u8],
    size: i32,
    icon: *const c_void,
    callback: Option<unsafe extern "C" fn(*mut c_void)>,
) -> *mut c_void {
    let (outer, inner) = spec.draw(b, parent);
    if outer.is_null() {
        return outer;
    }
    if let Some(callback) = callback {
        bind_card_click(b, outer, callback);
        if !inner.is_null() {
            (keyboard.key_feedback)(outer, inner);
        }
    }
    if !icon.is_null() {
        let image = (images.create)(outer, icon);
        if !image.is_null() {
            (b.object_align)(image, ALIGN_CENTER, 0, 0);
        }
    } else if text.first().is_some_and(|&ch| ch != 0) {
        let legend = label(
            b,
            outer,
            LabelSpec {
                text,
                size,
                ..Default::default()
            },
        );
        if !legend.is_null() {
            (b.object_align)(legend, ALIGN_CENTER, 0, 0);
        }
    }
    outer
}

/// Keyboard chrome shares assets and hit rectangles with the regular header.
pub unsafe fn keyboard_header_action(
    b: &Backend,
    images: &ImageBackend,
    overlay: &OverlayBackend,
    parent: *mut c_void,
    x: i32,
    icon: *const c_void,
    action: unsafe extern "C" fn(*mut c_void),
) {
    let image = (images.create)(parent, icon);
    if !image.is_null() {
        (b.object_align)(image, ALIGN_TOP_LEFT, x, 6);
    }
    (overlay.hit_create)(parent, x, 6, 72, 72, action);
}

unsafe fn keyboard_root(b: &Backend, parent: *mut c_void, y: i32, height: i32) -> *mut c_void {
    let root = card_with_background(
        b,
        parent,
        CardSpec {
            x: 0,
            y,
            w: 336,
            h: height,
        },
        THEME.bg,
    );
    if !root.is_null() {
        (b.object_set_radius)(root, 0);
        (b.object_clear_flag)(root, FLAG_CLICKABLE | FLAG_EVENT_BUBBLE);
    }
    root
}

pub unsafe fn numeric_keyboard_panel(
    b: &Backend,
    images: &ImageBackend,
    keyboard: &KeyboardBackend,
    parent: *mut c_void,
    y: i32,
    backspace: *const c_void,
    mut callback: impl FnMut(u16) -> Option<unsafe extern "C" fn(*mut c_void)>,
) -> *mut c_void {
    let root = keyboard_root(b, parent, y, NUMERIC_KEYBOARD_HEIGHT);
    if root.is_null() {
        return root;
    }
    for (index, digit) in b"7894561230".iter().copied().enumerate() {
        let cap = KeySurface::cap(
            6 + (index % 3) as i32 * 109,
            (index / 3) as i32 * 67,
            if digit == b'0' { 215 } else { 106 },
            64,
        );
        keyboard_keycap(
            b,
            images,
            keyboard,
            root,
            cap,
            &[digit, 0],
            36,
            core::ptr::null(),
            callback(u16::from(digit)),
        );
    }
    keyboard_keycap(
        b,
        images,
        keyboard,
        root,
        KeySurface::cap(224, 201, 106, 64),
        b"\0",
        32,
        backspace,
        callback(KEYBOARD_BACKSPACE),
    );
    root
}

/// The composer is a single moving object, independent of the scrolling text.
pub unsafe fn keyboard_composer(
    b: &Backend,
    parent: *mut c_void,
    prompt_parent: *mut c_void,
    prompt: Option<&[u8]>,
) -> *mut c_void {
    if let Some(text) = prompt {
        label(
            b,
            prompt_parent,
            LabelSpec {
                text,
                size: 28,
                x: 24,
                y: 79,
                ..Default::default()
            },
        );
    }
    let group = (b.object_create)(parent);
    if !group.is_null() {
        (b.object_flatten)(group);
        (b.object_set_size)(group, THEME.screen_w, 60);
        (b.object_align)(group, ALIGN_TOP_LEFT, 0, KeyboardPlacement::OPEN);
        (b.object_clear_flag)(group, FLAG_CLICKABLE | FLAG_EVENT_BUBBLE | FLAG_SCROLLABLE);
    }
    group
}

pub unsafe fn keyboard_send_action(
    b: &Backend,
    images: &ImageBackend,
    keyboard: &KeyboardBackend,
    parent: *mut c_void,
    y: i32,
    icon: *const c_void,
    action: unsafe extern "C" fn(*mut c_void),
) {
    let cap = KeySurface {
        fill: 0x1768e7,
        edge: 0x1768e7,
        ..KeySurface::cap(270, y, 60, 60)
    };
    keyboard_keycap(
        b,
        images,
        keyboard,
        parent,
        cap,
        b"\0",
        32,
        icon,
        Some(action),
    );
}

pub unsafe fn keyboard_panel_stateful(
    b: &Backend,
    images: &ImageBackend,
    scroll: &KeyboardBackend,
    parent: *mut c_void,
    y: i32,
    layout: KeyLayout,
    icons: KeyboardIcons,
    candidates: &[&[u8]],
    state: &mut KeyboardScroll,
    mut callback: impl FnMut(u16) -> Option<unsafe extern "C" fn(*mut c_void)>,
) -> *mut c_void {
    let root = keyboard_root(b, parent, y, TEXT_KEYBOARD_HEIGHT);
    if root.is_null() {
        return root;
    }
    let empty = core::ptr::null();
    let lang = if layout == KeyLayout::Chinese {
        "中\0".as_bytes()
    } else {
        b"EN\0"
    };
    keyboard_keycap(
        b,
        images,
        scroll,
        root,
        KeySurface::cap(6, 0, 60, CONTROL_HEIGHT),
        lang,
        28,
        empty,
        callback(KEYBOARD_LANGUAGE),
    );
    keyboard_keycap(
        b,
        images,
        scroll,
        root,
        KeySurface::cap(270, 0, 60, CONTROL_HEIGHT),
        b"\0",
        28,
        icons.backspace,
        callback(KEYBOARD_BACKSPACE),
    );
    match layout {
        KeyLayout::Chinese => {
            state.candidate_view =
                keyboard_candidate_strip(b, images, scroll, root, candidates, icons, &mut callback);
            if !state.candidate_view.is_null() {
                (scroll.set_x)(state.candidate_view, state.candidates);
            }
        }
        KeyLayout::Symbols => {
            keyboard_keycap(
                b,
                images,
                scroll,
                root,
                KeySurface::cap(72, 0, 192, CONTROL_HEIGHT),
                b"\0",
                28,
                icons.english,
                callback(KEYBOARD_MODE),
            );
        }
        KeyLayout::Lower | KeyLayout::Upper => {
            let icon = if layout == KeyLayout::Upper {
                icons.caps
            } else {
                icons.shift
            };
            keyboard_keycap(
                b,
                images,
                scroll,
                root,
                KeySurface::cap(72, 0, 92, CONTROL_HEIGHT),
                b"\0",
                28,
                icon,
                callback(KEYBOARD_SHIFT),
            );
            keyboard_keycap(
                b,
                images,
                scroll,
                root,
                KeySurface::cap(168, 0, 94, CONTROL_HEIGHT),
                b"123\0",
                28,
                empty,
                callback(KEYBOARD_MODE),
            );
        }
    }

    let viewport = (b.object_create)(root);
    if viewport.is_null() {
        return root;
    }
    (b.object_flatten)(viewport);
    (b.object_set_size)(viewport, KEY_VIEW_WIDTH, KEY_VIEW_HEIGHT);
    (b.object_align)(viewport, ALIGN_TOP_LEFT, 6, 66);
    (b.object_clear_flag)(viewport, FLAG_CLICKABLE | FLAG_EVENT_BUBBLE);
    (b.object_add_flag)(viewport, FLAG_SCROLLABLE);
    (scroll.horizontal_scroll)(viewport);
    let area = (b.object_create)(viewport);
    if area.is_null() {
        return root;
    }
    (b.object_flatten)(area);
    (b.object_align)(area, ALIGN_TOP_LEFT, 0, 0);
    (b.object_clear_flag)(area, FLAG_SCROLLABLE | FLAG_CLICKABLE);

    let symbol_layout = layout == KeyLayout::Symbols;
    let rows = if symbol_layout {
        ["1234567890", "~!@#%“”*?/", "{}()-_:;,。."]
    } else {
        ["QWERTYUIOP", "ASDFGHJKL", "ZXCVBNM "]
    };
    let mut rightmost = 0;
    for (row, keys) in rows.iter().enumerate() {
        for (column, key) in keys.chars().enumerate() {
            let x = row as i32 * 32 + column as i32 * 64;
            let y = row as i32 * 55;
            let mut text = [0; 5];
            key.encode_utf8(&mut text);
            keyboard_keycap(
                b,
                images,
                scroll,
                area,
                KeySurface::cap(x, y, LETTER_WIDTH, LETTER_HEIGHT),
                &text,
                32,
                if key == ' ' { icons.space } else { empty },
                callback(key as u16),
            );
            rightmost = rightmost.max(x + LETTER_WIDTH);
        }
    }
    let enter_x = 64 + rows[2].chars().count() as i32 * 64;
    keyboard_keycap(
        b,
        images,
        scroll,
        area,
        KeySurface::cap(enter_x, 110, LETTER_WIDTH, LETTER_HEIGHT),
        "↵\0".as_bytes(),
        32,
        empty,
        callback(KEYBOARD_ENTER),
    );
    let area_width = rightmost.max(enter_x + LETTER_WIDTH) + 5;
    (b.object_set_size)(area, area_width, KEY_VIEW_HEIGHT);
    state.layout = usize::from(symbol_layout);
    state.key_view = viewport;
    state.content_width = area_width;
    let track = card_with_background(
        b,
        root,
        CardSpec {
            x: 128,
            y: 241,
            w: 80,
            h: 6,
        },
        0x383838,
    );
    if !track.is_null() {
        (b.object_set_radius)(track, 3);
        (b.object_clear_flag)(track, FLAG_CLICKABLE);
        state.thumb = card_with_background(
            b,
            track,
            CardSpec {
                x: 0,
                y: 0,
                w: 42,
                h: 6,
            },
            0xeeeeee,
        );
        if !state.thumb.is_null() {
            (b.object_set_radius)(state.thumb, 3);
            (b.object_clear_flag)(state.thumb, FLAG_CLICKABLE);
        }
    }
    (scroll.set_x)(viewport, state.keys[state.layout]);
    state.update_indicator(b, scroll, viewport);
    (scroll.watch_scroll)(viewport);
    root
}

/// The picker reuses the keyboard footprint. The provider owns the ranking,
/// strings, paging and commit actions.
pub unsafe fn keyboard_candidate_page(
    b: &Backend,
    images: &ImageBackend,
    scroll: &KeyboardBackend,
    parent: *mut c_void,
    y: i32,
    candidates: &[&[u8]],
    previous: bool,
    next: bool,
    configure_list: unsafe fn(*mut c_void),
    mut callback: impl FnMut(u16) -> Option<unsafe extern "C" fn(*mut c_void)>,
) -> *mut c_void {
    let root = keyboard_root(b, parent, y, TEXT_KEYBOARD_HEIGHT);
    if root.is_null() {
        return root;
    }
    for (column, (title, key, enabled)) in [
        ("上一组\0", KEYBOARD_CANDIDATE_PREVIOUS, previous),
        ("收起\0", KEYBOARD_CANDIDATE_TOGGLE, true),
        ("下一组\0", KEYBOARD_CANDIDATE_NEXT, next),
    ]
    .into_iter()
    .enumerate()
    {
        let cap = KeySurface::cap(6 + column as i32 * 109, 0, 106, CONTROL_HEIGHT);
        if enabled {
            keyboard_keycap(
                b,
                images,
                scroll,
                root,
                cap,
                title.as_bytes(),
                24,
                core::ptr::null(),
                callback(key),
            );
        } else {
            let (item, _) = cap.draw(b, root);
            if item.is_null() {
                continue;
            }
            let text = label(
                b,
                item,
                LabelSpec {
                    text: title.as_bytes(),
                    size: 24,
                    color: THEME.text_faint,
                    ..Default::default()
                },
            );
            if !text.is_null() {
                (b.object_align)(text, ALIGN_CENTER, 0, 0);
            }
        }
    }
    let list = page_content(b, root);
    if list.is_null() {
        return root;
    }
    (b.object_align)(list, ALIGN_TOP_LEFT, 6, 66);
    (b.object_set_size)(list, 324, KEY_VIEW_HEIGHT);
    configure_list(list);
    let mut row = CandidateRow::default();
    for (index, word) in candidates.iter().take(KEYBOARD_CANDIDATES).enumerate() {
        let Some(text) = wrap_text(word, 10) else {
            continue;
        };
        let count = core::str::from_utf8(word.strip_suffix(b"\0").unwrap_or(word))
            .map_or(1, |s| s.chars().count());
        let cap = row.place(count, text.lines);
        keyboard_keycap(
            b,
            images,
            scroll,
            list,
            cap,
            text.as_bytes(),
            28,
            core::ptr::null(),
            callback(KEYBOARD_CANDIDATE_BASE + index as u16),
        );
    }
    root
}

#[derive(Default)]
struct CandidateRow {
    x: i32,
    y: i32,
}

impl CandidateRow {
    fn place(&mut self, glyphs: usize, lines: u16) -> KeySurface {
        let columns = ((glyphs.min(10) as i32 * 28 + 24 + 81) / 82).clamp(1, 4);
        let width = 82 * columns - 4;
        if self.x + width > 324 {
            self.y += 58;
            self.x = 0;
        }
        let extra = (i32::from(lines) - 1).max(0) * 40;
        let cap = KeySurface {
            radius: 27,
            ..KeySurface::cap(self.x, self.y, width, 54 + extra)
        };
        self.x += 82 * columns;
        self.y += extra;
        cap
    }
}

#[test]
fn candidates_fit_twelve_singles_and_wrap_full_phrases() {
    let mut row = CandidateRow::default();
    for index in 0..12 {
        let cap = row.place(1, 1);
        assert_eq!(
            (cap.x, cap.y, cap.width, cap.height),
            (index % 4 * 82, index / 4 * 58, 78, 54)
        );
    }
    let phrase = row.place(16, 2);
    assert_eq!(
        (phrase.x, phrase.y, phrase.width, phrase.height),
        (0, 174, 324, 94)
    );
    assert_eq!(row.place(2, 1).y, 272);
}

unsafe fn keyboard_candidate_strip(
    b: &Backend,
    images: &ImageBackend,
    scroll: &KeyboardBackend,
    parent: *mut c_void,
    candidates: &[&[u8]],
    icons: KeyboardIcons,
    mut callback: impl FnMut(u16) -> Option<unsafe extern "C" fn(*mut c_void)>,
) -> *mut c_void {
    let none = core::ptr::null();
    let capsule = keyboard_keycap(
        b,
        images,
        scroll,
        parent,
        KeySurface::cap(72, 0, 192, CONTROL_HEIGHT),
        b"\0",
        28,
        none,
        None,
    );
    if capsule.is_null() {
        return capsule;
    }
    let viewport = (b.object_create)(capsule);
    if viewport.is_null() {
        return viewport;
    }
    (b.object_flatten)(viewport);
    (b.object_set_size)(viewport, 152, 56);
    (b.object_align)(viewport, ALIGN_TOP_LEFT, 3, 2);
    (b.object_clear_flag)(viewport, FLAG_CLICKABLE | FLAG_EVENT_BUBBLE);
    (b.object_add_flag)(viewport, FLAG_SCROLLABLE);
    (scroll.horizontal_scroll)(viewport);
    if !candidates.is_empty() {
        // Keep the arrow fixed and its touch area outside the scrolling words.
        let expand = (b.object_create)(capsule);
        if !expand.is_null() {
            (b.object_flatten)(expand);
            (b.object_clear_flag)(expand, FLAG_SCROLLABLE | FLAG_EVENT_BUBBLE);
            (b.object_set_size)(expand, 37, CONTROL_HEIGHT);
            (b.object_align)(expand, ALIGN_TOP_LEFT, 155, 0);
            let arrow = (images.create)(expand, icons.candidates);
            if !arrow.is_null() {
                (b.object_align)(arrow, ALIGN_TOP_LEFT, 0, 16);
            }
            if let Some(cb) = callback(KEYBOARD_CANDIDATE_TOGGLE) {
                bind_card_click(b, expand, cb);
                (scroll.key_feedback)(expand, core::ptr::null_mut());
            }
        }
    }
    let area = (b.object_create)(viewport);
    if area.is_null() {
        return core::ptr::null_mut();
    }
    (b.object_flatten)(area);
    (b.object_clear_flag)(area, FLAG_CLICKABLE | FLAG_SCROLLABLE);
    (b.object_align)(area, ALIGN_TOP_LEFT, 0, 0);
    if candidates.is_empty() {
        label(
            b,
            area,
            LabelSpec {
                text: "拼音\0".as_bytes(),
                size: 28,
                x: 10,
                y: 9,
                ..Default::default()
            },
        );
    }
    let mut x = 0;
    for (index, text) in candidates.iter().take(KEYBOARD_CANDIDATES).enumerate() {
        let content = &text[..text.len().saturating_sub(1)];
        let count = core::str::from_utf8(content).map_or(1, |s| s.chars().count());
        let width = count as i32 * 28 + 22;
        let item = (b.object_create)(area);
        if item.is_null() {
            continue;
        }
        (b.object_flatten)(item);
        (b.object_set_size)(item, width, 56);
        (b.object_align)(item, ALIGN_TOP_LEFT, x, 0);
        (b.object_clear_flag)(item, FLAG_CLICKABLE | FLAG_SCROLLABLE | FLAG_EVENT_BUBBLE);
        if let Some(cb) = callback(KEYBOARD_CANDIDATE_BASE + index as u16) {
            bind_card_click(b, item, cb);
            (scroll.key_feedback)(item, core::ptr::null_mut());
        }
        let legend = label(
            b,
            item,
            LabelSpec {
                text,
                size: 28,
                ..Default::default()
            },
        );
        if !legend.is_null() {
            (b.object_align)(legend, ALIGN_CENTER, 0, 0);
        }
        x += width;
    }
    (b.object_set_size)(area, x.max(152), 56);
    viewport
}

// ===========================================================================
// Switch
// ===========================================================================

pub struct Switch {
    pub track: *mut c_void,
    pub knob: *mut c_void,
    pub on: bool,
    inset: i32,
    travel: i32,
}

/// The geometry needed to paint a switch frame on its existing objects.
#[derive(Clone, Copy)]
pub struct SwitchVisual {
    track: *mut c_void,
    knob: *mut c_void,
    inset: i32,
    travel: i32,
}

impl SwitchVisual {
    pub unsafe fn draw(self, b: &Backend, fraction: i32) {
        let fraction = fraction.clamp(0, motion::ONE);
        if !self.track.is_null() {
            (b.object_set_bg)(
                self.track,
                motion::mix_color(THEME.surface_alt, THEME.accent, fraction),
            );
        }
        if !self.knob.is_null() {
            let x = self.inset + (self.travel * fraction + motion::ONE / 2) / motion::ONE;
            (b.object_align)(self.knob, ALIGN_LEFT_MID, x, 0);
        }
    }
}

impl Switch {
    pub fn visual(&self) -> SwitchVisual {
        SwitchVisual {
            track: self.track,
            knob: self.knob,
            inset: self.inset,
            travel: self.travel,
        }
    }
}

pub unsafe fn switch(b: &Backend, parent: *mut c_void, x: i32, y: i32, on: bool) -> Switch {
    switch_geometry(
        b,
        parent,
        x,
        y,
        on,
        THEME.sw_w,
        THEME.sw_h,
        THEME.sw_knob,
        4,
    )
}

unsafe fn switch_geometry(
    b: &Backend,
    parent: *mut c_void,
    x: i32,
    y: i32,
    on: bool,
    width: i32,
    height: i32,
    knob_size: i32,
    inset: i32,
) -> Switch {
    let track = (b.object_create)(parent);
    let travel = width - knob_size - 2 * inset;
    if track.is_null() {
        return Switch {
            track,
            knob: track,
            on,
            inset,
            travel,
        };
    }
    (b.object_flatten)(track);
    (b.object_set_size)(track, width, height);
    (b.object_set_radius)(track, height / 2);
    (b.object_set_bg)(track, if on { THEME.accent } else { THEME.surface_alt });
    (b.object_clear_flag)(track, FLAG_SCROLLABLE);
    // The track itself is not clickable: taps belong to the whole row.
    (b.object_clear_flag)(track, FLAG_CLICKABLE);
    (b.object_align)(track, ALIGN_TOP_LEFT, x, y);

    let knob = (b.object_create)(track);
    if knob.is_null() {
        return Switch {
            track,
            knob,
            on,
            inset,
            travel,
        };
    }
    (b.object_flatten)(knob);
    (b.object_set_size)(knob, knob_size, knob_size);
    (b.object_set_radius)(knob, knob_size / 2);
    (b.object_set_bg)(knob, THEME.text);
    (b.object_clear_flag)(knob, FLAG_SCROLLABLE);
    (b.object_clear_flag)(knob, FLAG_CLICKABLE);
    (b.object_align)(
        knob,
        if on { ALIGN_RIGHT_MID } else { ALIGN_LEFT_MID },
        if on { -inset } else { inset },
        0,
    );

    Switch {
        track,
        knob,
        on,
        inset,
        travel,
    }
}

pub unsafe fn switch_apply(b: &Backend, s: &mut Switch, on: bool) {
    s.on = on;
    s.visual().draw(b, if on { motion::ONE } else { 0 });
}

// ===========================================================================
// Runtime layers over design-derived page images
// ===========================================================================

/// The small drawing surface P1 actually uses. A bitmap supplies the static
/// design; these components supply live text, progress, and genuine hit targets.
/// No component creates timers or retains the backend beyond a call.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OverlayBackend {
    pub text_create:
        unsafe extern "C" fn(*mut c_void, *const u8, i32, u8, u32, i32, i32) -> *mut c_void,
    pub text_set: unsafe extern "C" fn(*mut c_void, *const u8),
    pub hit_create: unsafe extern "C" fn(
        *mut c_void,
        i32,
        i32,
        i32,
        i32,
        unsafe extern "C" fn(*mut c_void),
    ) -> *mut c_void,
    pub progress_create: unsafe extern "C" fn(*mut c_void, i32, i32, i32, i32) -> *mut c_void,
    pub progress_set: unsafe extern "C" fn(*mut c_void, u32),
}

/// Versioned C-layout drawing tables borrowed from Core by a plugin page.
/// Drawing handles belong to that page. Callbacks and handles must be forgotten
/// on close; neither backend may be used from a worker or interrupt context.
#[repr(C)]
pub struct PluginUi {
    pub size: u32,
    pub version: u32,
    pub backend: Backend,
    pub overlay: OverlayBackend,
    pub back: unsafe extern "C" fn(*mut c_void),
    /// Apply this target's vertical scrolling and scrollbar policy.
    pub configure_content: unsafe extern "C" fn(*mut c_void),
}

impl PluginUi {
    pub const VERSION: u32 = 1;
    pub const fn new(
        backend: Backend,
        overlay: OverlayBackend,
        back: unsafe extern "C" fn(*mut c_void),
        configure_content: unsafe extern "C" fn(*mut c_void),
    ) -> Self {
        Self {
            size: core::mem::size_of::<Self>() as u32,
            version: Self::VERSION,
            backend,
            overlay,
            back,
            configure_content,
        }
    }
    /// # Safety
    /// Pointer must come directly from the current host page-render callback.
    /// The returned borrow and every created handle expire when that page closes.
    pub unsafe fn from_raw<'a>(raw: *const c_void) -> Option<&'a Self> {
        if raw.is_null() || raw as usize % core::mem::align_of::<Self>() != 0 {
            return None;
        }
        let words = raw.cast::<u32>();
        if words.read() < core::mem::size_of::<Self>() as u32
            || words.add(1).read() != Self::VERSION
        {
            return None;
        }
        Some(&*raw.cast::<Self>())
    }
}

#[cfg(target_pointer_width = "32")]
const _: () = {
    assert!(core::mem::size_of::<Backend>() == 52);
    assert!(core::mem::size_of::<OverlayBackend>() == 20);
    assert!(core::mem::size_of::<PluginUi>() == 88);
};

pub struct PageHeader {
    pub title: *mut c_void,
    pub clock: *mut c_void,
    pub back: *mut c_void,
}

pub unsafe fn page_header(
    b: &OverlayBackend,
    root: *mut c_void,
    on_back: unsafe extern "C" fn(*mut c_void),
) -> PageHeader {
    PageHeader {
        title: core::ptr::null_mut(),
        clock: (b.text_create)(root, b"--:--\0".as_ptr(), 24, 153, ALIGN_TOP_MID, 0, 7),
        back: (b.hit_create)(root, 6, 6, 72, 72, on_back),
    }
}

#[derive(Clone, Copy)]
pub struct ReadoutSpec {
    pub x: i32,
    pub y: i32,
    /// (x, y, width, height), relative to the same scrolling parent.
    pub progress: Option<(i32, i32, i32, i32)>,
}

#[derive(Clone, Copy)]
pub struct CardReadout {
    pub value: *mut c_void,
    pub progress: *mut c_void,
}

pub unsafe fn card_readout(
    b: &OverlayBackend,
    parent: *mut c_void,
    spec: ReadoutSpec,
) -> CardReadout {
    let value = (b.text_create)(
        parent,
        b"--\0".as_ptr(),
        28,
        153,
        ALIGN_TOP_LEFT,
        spec.x,
        spec.y,
    );
    let progress = match spec.progress {
        Some((x, y, w, h)) => (b.progress_create)(parent, x, y, w, h),
        None => core::ptr::null_mut(),
    };
    if !progress.is_null() {
        (b.progress_set)(progress, 0);
    }
    CardReadout { value, progress }
}

/// A module-registered home readout, measured from Figma 7:689.
/// The module supplies all text and data; this is a generic shared component.
pub const fn home_readout_height(progress: bool) -> i32 {
    if progress {
        125
    } else {
        112
    }
}
pub unsafe fn home_readout_card(
    b: &Backend,
    overlay: &OverlayBackend,
    parent: *mut c_void,
    y: i32,
    title: &[u8],
    progress: bool,
) -> CardReadout {
    let surface = card(
        b,
        parent,
        CardSpec::at(
            if cfg!(feature = "display-432x514") {
                THEME.card_x
            } else {
                7
            },
            y,
            home_readout_height(progress),
        ),
    );
    if surface.is_null() {
        return CardReadout {
            value: surface,
            progress: surface,
        };
    }
    label(
        b,
        surface,
        LabelSpec {
            text: title,
            size: 32,
            color: THEME.text,
            x: 20,
            y: 14,
            centered: false,
        },
    );
    card_readout(
        overlay,
        surface,
        ReadoutSpec {
            x: 20,
            y: 61,
            progress: if progress {
                Some((20, 103, INFO_CARD_WIDTH, 13))
            } else {
                None
            },
        },
    )
}

/// floor(used * 100 / total), without overflow or a target-specific u64 divide
/// runtime. UI owners call this at most once per refresh, outside draw loops.
pub fn usage_percent(used: u32, total: u32) -> Option<u32> {
    if total == 0 || used > total {
        return None;
    }
    let mut remainder = 0;
    let mut percent = 0;
    for _ in 0..100 {
        if remainder >= total - used {
            remainder -= total - used;
            percent += 1;
        } else {
            remainder += used;
        }
    }
    Some(percent)
}

pub unsafe fn update_readout(
    b: &OverlayBackend,
    readout: CardReadout,
    text: &[u8],
    percent: Option<u32>,
) {
    if !readout.value.is_null() {
        (b.text_set)(readout.value, text.as_ptr());
    }
    if !readout.progress.is_null() {
        (b.progress_set)(readout.progress, percent.unwrap_or(0).min(100));
    }
}

#[cfg(test)]
extern crate std;
#[cfg(test)]
mod overlay_tests {
    use super::*;
    use std::{
        sync::{
            atomic::{AtomicU32, Ordering},
            Mutex,
        },
        vec::Vec,
    };
    static CLICKS: AtomicU32 = AtomicU32::new(0);
    static PROGRESS: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    unsafe extern "C" fn text(
        _: *mut c_void,
        s: *const u8,
        size: i32,
        opacity: u8,
        _: u32,
        _: i32,
        _: i32,
    ) -> *mut c_void {
        assert!(!s.is_null());
        assert!([24, 28].contains(&size));
        assert_eq!(opacity, 153);
        core::ptr::dangling_mut()
    }
    unsafe extern "C" fn text_set(_: *mut c_void, s: *const u8) {
        assert!(!s.is_null());
    }
    unsafe extern "C" fn back(_: *mut c_void) {
        CLICKS.fetch_add(1, Ordering::SeqCst);
    }
    unsafe extern "C" fn hit(
        _: *mut c_void,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        callback: unsafe extern "C" fn(*mut c_void),
    ) -> *mut c_void {
        assert_eq!((x, y, w, h), (6, 6, 72, 72));
        callback(core::ptr::dangling_mut());
        core::ptr::dangling_mut()
    }
    unsafe extern "C" fn progress(_: *mut c_void, _: i32, _: i32, w: i32, h: i32) -> *mut c_void {
        assert_eq!((w, h), (284, 13));
        core::ptr::dangling_mut()
    }
    unsafe extern "C" fn progress_set(_: *mut c_void, n: u32) {
        PROGRESS.lock().unwrap().push(n);
    }

    #[test]
    fn header_binds_real_clicks_and_card_updates_have_a_progress_value() {
        let b = OverlayBackend {
            text_create: text,
            text_set,
            hit_create: hit,
            progress_create: progress,
            progress_set,
        };
        unsafe {
            let header = page_header(&b, core::ptr::dangling_mut(), back);
            assert!(!header.clock.is_null());
            assert!(!header.back.is_null());
            assert_eq!(CLICKS.load(Ordering::SeqCst), 1);
            let card = card_readout(
                &b,
                core::ptr::dangling_mut(),
                ReadoutSpec {
                    x: 27,
                    y: 197,
                    progress: Some((27, 239, 284, 13)),
                },
            );
            update_readout(&b, card, b"48M/128M\0", usage_percent(48, 128));
            update_readout(&b, card, b"--\0", None);
        }
        assert_eq!(*PROGRESS.lock().unwrap(), [0, 37, 0]);
    }
    #[test]
    fn percentages_cover_limits_without_overflow() {
        assert_eq!(usage_percent(0, 0), None);
        assert_eq!(usage_percent(2, 1), None);
        for (used, total) in [(0, 1), (1, 1), (1, 3), (48, 128), (u32::MAX - 1, u32::MAX)] {
            assert_eq!(
                usage_percent(used, total),
                Some((used as u64 * 100 / total as u64) as u32)
            );
        }
    }
}

// ===========================================================================
// Row: one tappable settings line
// ===========================================================================

pub struct RowSpec {
    pub y: i32,
    pub h: i32,
    pub label: &'static [u8],
    /// `Some(on)` renders a switch on the right and makes the whole row toggle.
    pub switch: Option<bool>,
}

pub struct Row {
    pub bg: *mut c_void,
    pub label: *mut c_void,
    pub switch: Option<Switch>,
}

pub unsafe fn row(
    b: &Backend,
    parent: *mut c_void,
    spec: RowSpec,
    on_click: unsafe extern "C" fn(*mut c_void),
) -> Row {
    let bg = card(
        b,
        parent,
        CardSpec {
            x: THEME.card_x,
            y: spec.y,
            w: THEME.card_w,
            h: spec.h,
        },
    );
    if bg.is_null() {
        return Row {
            bg,
            label: bg,
            switch: None,
        };
    }
    let l = label(
        b,
        bg,
        LabelSpec {
            text: spec.label,
            size: THEME.font_card,
            color: THEME.text,
            x: 22,
            y: 22,
            centered: false,
        },
    );
    let sw = spec.switch.map(|on| {
        switch(
            b,
            bg,
            THEME.card_w - THEME.sw_w - 14,
            (spec.h - THEME.sw_h) / 2,
            on,
        )
    });
    // Whole card is the hit target — a 78x50 capsule is a bad target on a
    // 336-wide screen, and this was called out on device.
    (b.object_add_flag)(bg, FLAG_CLICKABLE);
    (b.object_add_flag)(bg, FLAG_EVENT_BUBBLE);
    (b.object_on_click)(bg, on_click);
    Row {
        bg,
        label: l,
        switch: sw,
    }
}

/// Fixed-height output viewport from Figma NSH 85:45. Paging/history belongs
/// to the caller; child text is clipped inside the rounded surface.
pub unsafe fn fixed_text_panel(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    height: i32,
    text: &[u8],
) -> *mut c_void {
    let panel = card(b, parent, CardSpec::at(THEME.card_x, y, height));
    if panel.is_null() {
        return panel;
    }
    let viewport = (b.object_create)(panel);
    if viewport.is_null() {
        return panel;
    }
    (b.object_flatten)(viewport);
    (b.object_set_bg)(viewport, THEME.surface);
    (b.object_set_size)(viewport, INFO_CARD_WIDTH, height - 28);
    (b.object_align)(viewport, ALIGN_TOP_LEFT, 20, 14);
    (b.object_clear_flag)(
        viewport,
        FLAG_SCROLLABLE | FLAG_CLICKABLE | FLAG_EVENT_BUBBLE,
    );
    let value = label(
        b,
        viewport,
        LabelSpec {
            text,
            size: 20,
            x: 0,
            y: 0,
            ..Default::default()
        },
    );
    if !value.is_null() {
        (b.object_set_size)(value, INFO_CARD_WIDTH, height - 28);
    }
    panel
}
/// Two independently clickable, centered pill buttons (Figma85:50/56).
pub unsafe fn action_pair(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    left: &[u8],
    right: &[u8],
    on_left: Option<unsafe extern "C" fn(*mut c_void)>,
    on_right: Option<unsafe extern "C" fn(*mut c_void)>,
) -> [Button; 2] {
    styled_action_pair(
        b, parent, y, [left, right], [ButtonKind::Secondary; 2], [on_left, on_right],
    )
}

mod status;
pub use status::{
    edition_brand_card, status_card, status_card_height, styled_action_pair, tinted_info_card, StatusCard,
};

/// Figma 80:1363. One lower switch or two mutually exclusive choices.
/// Strings are borrowed NUL-terminated UTF-8. Callbacks belong to the page.
pub struct Preference<'a> {
    pub title: &'a [u8],
    pub detail: &'a [u8],
    pub first: &'a [u8],
    pub second: Option<&'a [u8]>,
    pub selected: bool,
    pub click: [unsafe extern "C" fn(*mut c_void); 2],
}

pub unsafe fn preference_card(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    p: Preference<'_>,
) -> Option<(*mut c_void, i32)> {
    let choices = p.second.is_some();
    let lines = 1 + p.detail.iter().filter(|&&c| c == b'\n').count();
    let (height, start) = match (choices, lines) {
        (true, 1) => (250, 105),
        (false, 2) => (229, 141),
        (false, 3) => (282, 184),
        _ => return None,
    };
    let surface = card(b, parent, CardSpec::at(THEME.card_x, y, height));
    if surface.is_null() {
        return None;
    }
    (b.object_clear_flag)(surface, FLAG_CLICKABLE | FLAG_EVENT_BUBBLE);
    label(
        b,
        surface,
        LabelSpec {
            text: p.title,
            size: 32,
            x: 20,
            y: 14,
            ..Default::default()
        },
    );
    label(
        b,
        surface,
        LabelSpec {
            text: p.detail,
            size: 28,
            color: THEME.text_dim,
            x: 20,
            y: if choices { 58 } else { 61 },
            ..Default::default()
        },
    );
    if let Some(second) = p.second {
        for (i, text) in [p.first, second].into_iter().enumerate() {
            let row = card(b, surface, CardSpec::at(0, start + 64 * i as i32, 64));
            if row.is_null() {
                return None;
            }
            (b.object_add_flag)(row, FLAG_CLICKABLE);
            (b.object_on_click)(row, p.click[i]);
            let legend = label(
                b,
                row,
                LabelSpec {
                    text,
                    size: 32,
                    x: 81,
                    y: 14,
                    ..Default::default()
                },
            );
            if !legend.is_null() {
                (b.object_clear_flag)(legend, FLAG_CLICKABLE);
            }
            let mark = (b.object_create)(row);
            if mark.is_null() {
                return None;
            }
            let checked = p.selected == (i == 1);
            style_radio_circle(
                b,
                mark,
                36,
                if checked {
                    THEME.accent
                } else {
                    THEME.surface_alt
                },
            );
            (b.object_align)(mark, ALIGN_TOP_LEFT, 20, 17);
            if checked {
                // Draw the check without relying on a firmware symbol font.
                for x in 0..17 {
                    let dot = (b.object_create)(mark);
                    if dot.is_null() {
                        return None;
                    }
                    style_radio_circle(b, dot, 3, THEME.text);
                    (b.object_align)(dot, ALIGN_TOP_LEFT, 9 + x, 22 - (x - 5i32).abs());
                }
            }
        }
    } else {
        let row = compact_toggle_card(b, surface, start, p.first, p.selected, Some(p.click[0]));
        if row.surface.is_null() {
            return None;
        }
        (b.object_align)(row.surface, ALIGN_TOP_LEFT, 0, start);
    }
    Some((surface, height))
}

/// Read-only identity for a host that provides static text and images before
/// the full styling backend is available. The caller owns the page root.
pub struct IdentityBackend {
    pub image: unsafe extern "C" fn(*mut c_void, *const u8) -> *mut c_void,
    pub text: unsafe extern "C" fn(*mut c_void, *const u8) -> *mut c_void,
    pub align: unsafe extern "C" fn(*mut c_void, u32, i32, i32),
}

/// All strings and the image path must remain valid for the page lifetime.
pub unsafe fn identity_stack(
    b: &IdentityBackend,
    parent: *mut c_void,
    logo: &'static [u8],
    lines: [&'static [u8]; 3],
) -> bool {
    if parent.is_null() || logo.last() != Some(&0) || lines.iter().any(|s| s.last() != Some(&0)) {
        return false;
    }
    let image = (b.image)(parent, logo.as_ptr());
    if !image.is_null() {
        (b.align)(image, ALIGN_CENTER, 0, -96);
    }
    let mut complete = !image.is_null();
    for (line, y) in lines.iter().zip([0, 50, 100]) {
        let label = (b.text)(parent, line.as_ptr());
        if label.is_null() {
            complete = false;
        } else {
            (b.align)(label, ALIGN_CENTER, 0, y);
        }
    }
    complete
}

#[cfg(test)]
#[test]
fn identity_stack_checks_static_sources_and_centering() {
    use core::sync::atomic::{AtomicUsize, Ordering};
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    unsafe extern "C" fn create(p: *mut c_void, _: *const u8) -> *mut c_void {
        p
    }
    unsafe extern "C" fn align(_: *mut c_void, a: u32, x: i32, y: i32) {
        let index = COUNT.fetch_add(1, Ordering::Relaxed);
        assert_eq!((a, x, y), (ALIGN_CENTER, 0, [-96, 0, 50, 100][index]));
    }
    let backend = IdentityBackend {
        image: create,
        text: create,
        align,
    };
    let parent = core::ptr::dangling_mut();
    unsafe {
        assert!(!identity_stack(&backend, parent, b"logo", [b"text\0"; 3]));
        assert!(!identity_stack(&backend, parent, b"logo\0", [b"text"; 3]));
        assert!(identity_stack(&backend, parent, b"logo\0", [b"text\0"; 3]));
    }
    assert_eq!(COUNT.load(Ordering::Relaxed), 4);
}

#[cfg(feature = "display-432x514")]
pub mod watch;
#[cfg(feature = "display-432x514")]
pub use watch::*;
