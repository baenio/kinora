//! Native window silhouette. On Windows 11 the DWM corner preference follows
//! the interface corner setting; elsewhere this is a no-op.

#[cfg(target_os = "windows")]
mod imp {
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: isize,
            attribute: u32,
            value: *const c_void,
            size: u32,
        ) -> i32;
    }

    const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
    const DWMWCP_DONOTROUND: i32 = 1;
    const DWMWCP_ROUND: i32 = 2;

    static HWND: AtomicIsize = AtomicIsize::new(0);
    static ROUNDED: AtomicBool = AtomicBool::new(true);

    pub fn set_hwnd(hwnd: isize) {
        HWND.store(hwnd, Ordering::Relaxed);
        apply();
    }

    pub fn set_rounded(round: bool) {
        ROUNDED.store(round, Ordering::Relaxed);
        apply();
    }

    fn apply() {
        let hwnd = HWND.load(Ordering::Relaxed);
        if hwnd == 0 {
            return;
        }
        let preference = if ROUNDED.load(Ordering::Relaxed) {
            DWMWCP_ROUND
        } else {
            DWMWCP_DONOTROUND
        };
        // Best effort: older Windows versions simply ignore the attribute.
        unsafe {
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &preference as *const i32 as *const c_void,
                std::mem::size_of::<i32>() as u32,
            );
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod imp {
    pub fn set_hwnd(_hwnd: isize) {}
    pub fn set_rounded(_round: bool) {}
}

pub use imp::{set_hwnd, set_rounded};
