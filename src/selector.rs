// SPDX-License-Identifier: Apache-2.0
//! s541 控制条选择器，使用旧版 Chaos 真实像素资产（288×96 BGRA RLE）。
//!
//! 完全对齐 fan.rs 的图像发布方式：
//!   - LV_OBJ_FLAG_FLOATING (0x40000) 使图像浮在布局之外
//!   - flush 对整个对齐块（像素 + 描述符）一起刷新
//!   - 描述符格式 0x11019（预乘 BGRA8888）与 fan.rs 一致
use super::{Backend, ImageBackend, ALIGN_TOP_LEFT};
use core::ffi::c_void;
type Object = *mut c_void;

// LV_OBJ_FLAG_FLOATING — 浮层标志，与 fan.rs / dot.rs 保持一致
const FLAG_FLOATING: u32 = 0x40000;

static COMPRESSED: [&[u8]; 3] = [
    include_bytes!("../assets/s541/selector-0.rle"),
    include_bytes!("../assets/s541/selector-2.rle"),
    include_bytes!("../assets/s541/selector-1.rle"),
];

/// 像素 + 描述符在同一个对齐块内，flush 时一次性覆盖整个结构体。
/// 与 fan.rs 的 Frame<N> 完全对齐。
#[repr(align(64))]
struct Frame {
    descriptor: [u32; 7],
    _pad: [u32; 9], // pad to 16 u32 like fan.rs Frame
    pixels: [u8; 110592],
}
impl Frame {
    const EMPTY: Self = Self {
        descriptor: [0u32; 7],
        _pad: [0u32; 9],
        pixels: [0u8; 110592],
    };
}
static mut FRAMES: [Frame; 3] = [Frame::EMPTY, Frame::EMPTY, Frame::EMPTY];
static mut READY: [bool; 3] = [false; 3];

fn unpack(encoded: &[u8], out: &mut [u8; 110592]) -> bool {
    if encoded.len() % 6 != 0 {
        return false;
    }
    let mut at = 0usize;
    for rec in encoded.chunks_exact(6) {
        let count = u16::from_le_bytes([rec[0], rec[1]]) as usize;
        if count == 0 {
            return false;
        }
        let Some(end) = at.checked_add(count * 4) else {
            return false;
        };
        let Some(dst) = out.get_mut(at..end) else {
            return false;
        };
        for px in dst.chunks_exact_mut(4) {
            px.copy_from_slice(&rec[2..]);
        }
        at = end;
    }
    at == out.len()
}

pub unsafe fn layout_selector(
    b: &Backend,
    images: &ImageBackend,
    flush: unsafe fn(*const c_void, usize),
    track: Object,
    index: usize,
) -> Option<[Object; 3]> {
    if index >= 3 || track.is_null() {
        return None;
    }

    // ── 1. 解码 RLE 并构建描述符 ──────────────────────────────────────────
    if !READY[index] {
        let frame = &mut *core::ptr::addr_of_mut!(FRAMES[index]);
        if !unpack(COMPRESSED[index], &mut frame.pixels) {
            return None;
        }
        frame.descriptor = [
            0x11019,                            // pre-multiplied BGRA8888（同 fan.rs）
            (96u32 << 16) | 288u32,            // height<<16 | width
            288u32 * 4,                         // stride
            288u32 * 96 * 4,                    // data size
            frame.pixels.as_ptr() as u32,      // pixel data pointer
            0,
            0,
        ];
        // 整个 Frame 结构（描述符 + 像素）一次性 flush，同 fan.rs clean(self)
        flush(
            core::ptr::addr_of!(*frame).cast(),
            core::mem::size_of::<Frame>(),
        );
        READY[index] = true;
    }

    // ── 2. 放置图像：LV_OBJ_FLAG_FLOATING，完全对齐 fan.rs attach() ──────
    let frame = &*core::ptr::addr_of!(FRAMES[index]);
    let desc = frame.descriptor.as_ptr().cast::<c_void>();
    let img = (images.create)(track, desc);
    if img.is_null() {
        return None;
    }
    // LV_OBJ_FLAG_FLOATING：浮层图像不参与布局，直接合成到帧缓冲
    (b.object_add_flag)(img, FLAG_FLOATING);
    (b.object_clear_flag)(img, 0x0002 | 0x0010); // CLICKABLE | SCROLLABLE
    (b.object_align)(img, ALIGN_TOP_LEFT, 0, 0);

    // ── 3. 创建3个透明可点击区域 ─────────────────────────────────────────
    let mut cells = [core::ptr::null_mut::<c_void>(); 3];
    for (i, cell) in cells.iter_mut().enumerate() {
        let obj = (b.object_create)(track);
        if obj.is_null() {
            return None;
        }
        (b.object_flatten)(obj);
        (b.object_set_size)(obj, 83, 83);
        (b.object_align)(obj, ALIGN_TOP_LEFT, 6 + 96 * i as i32, 6);
        (b.object_add_flag)(obj, 0x8000); // LV_OBJ_FLAG_GESTURE_BUBBLE
        *cell = obj;
    }
    Some(cells)
}
