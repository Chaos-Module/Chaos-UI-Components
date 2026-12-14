//! P65 447:1229. The host owns navigation, refresh and all native handles.
use super::*;
pub type HeaderAction = (*const c_void, unsafe extern "C" fn(*mut c_void));

pub unsafe fn watch_header(
    b: &Backend,
    images: &ImageBackend,
    parent: *mut c_void,
    title: &[u8],
    back: HeaderAction,
    more: Option<HeaderAction>,
) -> PageHeader {
    let icon = |x, (src, cb): HeaderAction| {
        let object = (images.create)(parent, src);
        if !object.is_null() {
            (b.object_align)(object, ALIGN_TOP_LEFT, x, 26);
            bind_card_click(b, object, cb);
        }
        object
    };
    let back = icon(33, back);
    if let Some(action) = more {
        icon(327, action);
    }
    let clock = label(
        b,
        parent,
        LabelSpec {
            text: b"--:--\0",
            size: 24,
            color: THEME.text_faint,
            x: 0,
            y: 14,
            centered: true,
        },
    );
    let title = label(
        b,
        parent,
        LabelSpec {
            text: title,
            size: 32,
            color: THEME.text,
            x: 0,
            y: 47,
            centered: true,
        },
    );
    PageHeader { title, clock, back }
}

#[derive(Clone, Copy)]
pub struct MetricCard {
    pub value: *mut c_void,
    fill: *mut c_void,
}
impl MetricCard {
    pub unsafe fn update(self, b: &Backend, text: &[u8], percent: Option<u32>) {
        label_set_text(b, self.value, text);
        if self.fill.is_null() {
            return;
        }
        let width = INFO_CARD_WIDTH * percent.unwrap_or(0).min(100) as i32 / 100;
        if width == 0 {
            (b.object_add_flag)(self.fill, FLAG_HIDDEN);
        } else {
            (b.object_set_size)(self.fill, width, 13);
            (b.object_clear_flag)(self.fill, FLAG_HIDDEN);
        }
    }
}

pub unsafe fn metric_card(
    b: &Backend,
    parent: *mut c_void,
    y: i32,
    title: &[u8],
    bar: bool,
) -> MetricCard {
    let surface = card(
        b,
        parent,
        CardSpec::at(THEME.card_x, y, home_readout_height(bar)),
    );
    let mut result = MetricCard {
        value: core::ptr::null_mut(),
        fill: core::ptr::null_mut(),
    };
    if surface.is_null() {
        return result;
    }
    (b.object_clear_flag)(surface, FLAG_CLICKABLE);
    label(
        b,
        surface,
        LabelSpec {
            text: title,
            size: THEME.font_card,
            x: 20,
            y: 14,
            ..LabelSpec::default()
        },
    );
    result.value = card_value(b, surface, b"--\0");
    if bar {
        let rail = CardSpec {
            x: 20,
            y: 103,
            w: INFO_CARD_WIDTH,
            h: 13,
        };
        let track = card_with_background(b, surface, rail, 0x555555);
        if !track.is_null() {
            (b.object_clear_flag)(track, FLAG_CLICKABLE);
            result.fill = card_with_background(
                b,
                track,
                CardSpec {
                    x: 0,
                    y: 0,
                    w: 1,
                    h: 13,
                },
                0xd9d9d9,
            );
            if !result.fill.is_null() {
                (b.object_clear_flag)(result.fill, FLAG_CLICKABLE);
                (b.object_add_flag)(result.fill, FLAG_HIDDEN);
            }
        }
    }
    result
}
