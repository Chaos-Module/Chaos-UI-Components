// SPDX-License-Identifier: Apache-2.0
//! s541 三键布局选择条。独立绘制 288×96 预乘 BGRA 图形。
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

mod artwork;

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

    // ── 1. 绘制前景 并构建描述符 ──────────────────────────────────────────
    if !READY[index] {
        let frame = &mut *core::ptr::addr_of_mut!(FRAMES[index]);
        artwork::draw(index, &mut frame.pixels);
        frame.descriptor = [
            0x11019,                      // pre-multiplied BGRA8888（同 fan.rs）
            (96u32 << 16) | 288u32,       // height<<16 | width
            288u32 * 4,                   // stride
            288u32 * 96 * 4,              // data size
            frame.pixels.as_ptr() as u32, // pixel data pointer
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
        (b.object_clear_flag)(obj, 0x0010);
        (b.object_add_flag)(obj, FLAG_FLOATING | 0x8000 | 2); // bubble gestures, accept clicks
        *cell = obj;
    }
    Some(cells)
}

/// Composite beneath the immutable foreground artwork. Input is a 4:1
/// sample of an already filtered background, never a screenshot of this bar.
pub fn selector_glass(samples: &[u32; 72 * 24], dst: &mut [u32; 288 * 96]) {
    for (index, pixel) in dst.iter_mut().enumerate() {
        let (x, y) = (index % 288, index / 288);
        let opacity = (u32::from(artwork::surface(x, y).1) * 160 / 138).min(160);
        *pixel = opacity << 24;
        if opacity == 0 {
            continue;
        }
        let left = x / 4;
        let right = (left + 1).min(71);
        let bottom = (y / 4 + 1).min(23);
        let (u, v) = ((x % 4) as u32, (y % 4) as u32);
        for shift in [0, 8, 16] {
            let mix_row = |row: usize| {
                let value = |col: usize| (samples[72 * row + col] >> shift) & 255u32;
                (4 - u) * value(left) + u * value(right)
            };
            let channel: u32 = ((4 - v) * mix_row(y / 4) + v * mix_row(bottom)) >> 4;
            *pixel |= (channel * opacity / 255u32) << shift;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_state_highlights_only_its_own_cell() {
        let mut frame = [0; 110592];
        for state in 0..3 {
            artwork::draw(state, &mut frame);
            let at = |x: usize, y: usize| frame[4 * (y * 288 + x) + 3];
            assert!(frame
                .chunks_exact(4)
                .all(|p| p[..3].iter().all(|c| *c <= p[3])));
            for (i, (x, y)) in [(48, 35), (135, 37), (227, 48)].into_iter().enumerate() {
                assert_eq!(at(x, y), if i == state { 255 } else { 185 });
                assert_eq!(at(i * 96 + 48, 16), if i == state { 43 } else { 20 });
            }
            assert_eq!(at(0, 0), 0);
            assert_eq!(at(287, 95), 0);
            assert!(at(96, 0) > at(96, 95));
        }
    }

    #[test]
    fn backdrop_uses_the_same_contour_and_premultiplied_edges() {
        let mut result = [0; 288 * 96];
        selector_glass(&[0x00ff_8040; 72 * 24], &mut result);
        assert_eq!(result[0], 0);
        assert_eq!(result[48 * 288 + 96], 0x17170b05);
        for (i, pixel) in result.into_iter().enumerate() {
            let alpha = u32::from(artwork::surface(i % 288, i / 288).1);
            assert_eq!(pixel >> 24, (alpha * 160 / 138).min(160));
            assert_eq!(pixel >> 24, (pixel >> 16) & 255);
        }
    }
}
