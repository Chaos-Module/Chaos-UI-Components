//! Native manual-target identity. Text and image data have static lifetime.
use super::{c_void, ALIGN_CENTER};
type Obj = *mut c_void;
pub struct IdentityBackend {
    pub image: unsafe extern "C" fn(Obj, *const u8) -> Obj,
    pub text: unsafe extern "C" fn(Obj, *const u8) -> Obj,
    pub align: unsafe extern "C" fn(Obj, u32, i32, i32),
}
/// The caller must provide a live page and matching backend on its UI thread.
pub unsafe fn identity_stack(
    b: &IdentityBackend,
    parent: Obj,
    path: &'static [u8],
    lines: [&'static [u8]; 3],
) {
    if parent.is_null() {
        return;
    }
    for (index, bytes) in [path, lines[0], lines[1], lines[2]].into_iter().enumerate() {
        if bytes.last() != Some(&0) {
            continue;
        }
        let create = if index == 0 { b.image } else { b.text };
        let obj = create(parent, bytes.as_ptr());
        if !obj.is_null() {
            (b.align)(obj, ALIGN_CENTER, 0, [-96, 0, 50, 100][index]);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use core::sync::atomic::{AtomicUsize, Ordering};
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    unsafe extern "C" fn create(parent: Obj, src: *const u8) -> Obj {
        assert!(!src.is_null());
        parent
    }
    unsafe extern "C" fn align(_: Obj, mode: u32, x: i32, y: i32) {
        let i = COUNT.fetch_add(1, Ordering::Relaxed);
        assert_eq!((mode, x, y), (ALIGN_CENTER, 0, [-96, 0, 50, 100][i]));
    }
    #[test]
    fn layout() {
        let backend = IdentityBackend {
            image: create,
            text: create,
            align,
        };
        unsafe {
            identity_stack(
                &backend,
                core::ptr::dangling_mut(),
                b"a\0",
                [b"b\0", b"c\0", b"d\0"],
            );
        }
        assert_eq!(COUNT.load(Ordering::Relaxed), 4);
    }
    #[test]
    fn insets() {
        let theme = super::super::THEME;
        assert_eq!(theme.screen_w, 2 * theme.card_x + theme.card_w);
        assert_eq!(theme.screen_w, 2 * theme.btn_x + theme.btn_w);
    }
}
