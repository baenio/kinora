use eframe::egui;

#[cfg(windows)]
fn enable_dpi_awareness() {
    #[link(name = "user32")]
    extern "system" {
        fn SetProcessDpiAwarenessContext(value: isize) -> i32;
    }
    // DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2
    const PER_MONITOR_AWARE_V2: isize = -4;
    unsafe {
        let _ = SetProcessDpiAwarenessContext(PER_MONITOR_AWARE_V2);
    }
}

fn main() -> eframe::Result {
    #[cfg(windows)]
    enable_dpi_awareness();
    let initial = std::env::args().nth(1);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([880.0, 560.0])
            .with_decorations(false)
            .with_icon(kinora_ui::brand::icon_data().unwrap_or_default())
            .with_title("Kinora"),
        centered: true,
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native(
        "Kinora",
        options,
        Box::new(move |cc| {
            #[cfg(target_os = "windows")]
            {
                use raw_window_handle::{HasWindowHandle, RawWindowHandle};
                if let Ok(handle) = cc.window_handle() {
                    if let RawWindowHandle::Win32(win) = handle.as_raw() {
                        kinora_ui::window_frame::set_hwnd(win.hwnd.get());
                    }
                }
            }
            Ok(Box::new(kinora_ui::KinoraApp::new(cc, initial.clone())))
        }),
    )
}
