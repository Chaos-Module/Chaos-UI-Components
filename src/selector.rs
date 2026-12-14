// SPDX-License-Identifier: Apache-2.0
//! s541 控制条选择器，使用旧版 Chaos 真实像素资产（288×96 BGRA RLE）。
//!
//! 每个 .rle 文件表示整个288×96控制条在某一档选中状态下的完整外观：
//!   selector-0.rle → 格子视图选中（3×3 grid，preference 0）
//!   selector-2.rle → 2×2大图标选中（preference 2，对应条内索引1）
//!   selector-1.rle → 列表视图选中（preference 1，对应条内索引2）
//!
//! 调用方提供一个288×96的浮层父容器（track），本模块在上面放置完整图像，
//! 并返回3个透明可点击区域供调用方绑定短点击事件。
//!
//! # 参数说明
//! - `flush`: 刷新 CPU 数据缓存的回调，在像素数据被 GPU 使用前必须调用
//! - `images`: LVGL 图像后端，用于创建 lv_image 对象
use super::{Backend, ImageBackend, ALIGN_TOP_LEFT};
use core::ffi::c_void;
type Object = *mut c_void;

// ── 旧版 Chaos 像素资产 ──────────────────────────────────────────────────────
// 每个文件编码一个 288×96 BGRA 图像，使用6字节RLE：u16计数 + 4字节BGRA像素。
// 顺序与旧版 supervisor/src/s541_launcher.rs 的 COMPRESSED 数组一致：
//   index 0 = selector-0.rle（格子选中）
//   index 1 = selector-2.rle（2×2选中）
//   index 2 = selector-1.rle（列表选中）
static COMPRESSED: [&[u8]; 3] = [
    include_bytes!("../assets/s541/selector-0.rle"),
    include_bytes!("../assets/s541/selector-2.rle"),
    include_bytes!("../assets/s541/selector-1.rle"),
];

// 解码后的像素缓冲区（各288×96×4 = 110592字节），按64字节对齐供GPU使用
#[repr(align(64))]
struct PixelBuf([u8; 110592]);
static mut PIXELS: [PixelBuf; 3] = [
    PixelBuf([0u8; 110592]),
    PixelBuf([0u8; 110592]),
    PixelBuf([0u8; 110592]),
];

// LVGL9 图像描述符（28字节，按64字节对齐避免缓存行共享）
// 格式: [cf_header, (h<<16)|w, stride_bytes, data_size, data_ptr, 0, 0]
// 0x1019 = LVGL9 CF_TRUE_COLOR_ALPHA（BGRA8888）
#[repr(align(64))]
struct Descriptor([u32; 7]);
static mut DESCS: [Descriptor; 3] = [
    Descriptor([0u32; 7]),
    Descriptor([0u32; 7]),
    Descriptor([0u32; 7]),
];
static mut READY: [bool; 3] = [false; 3];

/// RLE解码：每条记录6字节（u16计数 + 4字节BGRA），展开至output。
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

/// 在 `track`（288×96浮层）上渲染旧版 s541 控制条。
///
/// - `index`：当前选中的档位（0=格子, 1=2×2, 2=列表），用于选择对应RLE。
/// - `images`：LVGL 图像后端（lv_image_create + lv_image_set_src）。
/// - `flush`：CPU→GPU 缓存刷新函数，必须在发布描述符前调用。
///
/// 返回3个透明可点击区域（从左到右），供调用方绑定 SHORT_CLICKED 事件。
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

    // ── 1. 解码并缓存当前档位对应的 RLE 像素数据 ─────────────────────────
    if !READY[index] {
        if !unpack(COMPRESSED[index], &mut PIXELS[index].0) {
            return None;
        }
        // 像素数据写入后刷新 D-cache，确保 GPU 读到最新内容
        flush(PIXELS[index].0.as_ptr().cast(), 110592);
        // 构建 LVGL9 图像描述符
        // 0x11019 = 预乘 BGRA8888，与 s541 RLE 资产格式匹配（同 fan.rs）
        DESCS[index].0 = [
            0x11019,                                    // pre-multiplied BGRA8888
            (96u32 << 16) | 288u32,                    // height<<16 | width
            288u32 * 4,                                 // stride (bytes per row)
            288u32 * 96 * 4,                            // total data size
            PIXELS[index].0.as_ptr() as u32,           // pixel data pointer
            0,
            0,
        ];
        flush(
            DESCS[index].0.as_ptr().cast(),
            core::mem::size_of::<Descriptor>(),
        );
        READY[index] = true;
    }

    // ── 2. 在 track 上放置全宽图像（288×96，覆盖整个控制条） ───────────────
    let img = (images.create)(track, DESCS[index].0.as_ptr().cast());
    if img.is_null() {
        return None;
    }
    (b.object_align)(img, ALIGN_TOP_LEFT, 0, 0);
    // 图像本身不响应点击和滚动，事件由下方透明遮罩层处理
    (b.object_clear_flag)(img, 0x0002 | 0x0010 | 0x4000); // CLICKABLE|SCROLLABLE|EVENT_BUBBLE

    // ── 3. 创建3个透明可点击区域（83×83，依次排列在条内）─────────────────
    // 旧版布局：每格从 x = 6 + i*96 开始，y = 6，宽高各83px
    let mut cells = [core::ptr::null_mut::<c_void>(); 3];
    for (i, cell) in cells.iter_mut().enumerate() {
        let obj = (b.object_create)(track);
        if obj.is_null() {
            return None;
        }
        // 移除所有视觉样式（背景、边框、阴影），使其完全透明
        (b.object_flatten)(obj);
        (b.object_set_size)(obj, 83, 83);
        (b.object_align)(obj, ALIGN_TOP_LEFT, 6 + 96 * i as i32, 6);
        // 允许手势气泡传递（不阻断桌面滑动）
        (b.object_add_flag)(obj, 0x8000); // LV_OBJ_FLAG_GESTURE_BUBBLE
        *cell = obj;
    }
    Some(cells)
}
