#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod cleartype_text;
mod cloud_space;
mod editor;
mod editor_icons;
mod header;
mod home;
mod icons;
mod inspector_adjust;
mod inspector_ai;
mod inspector_animation;
mod inspector_audio;
mod inspector_speed;
mod media_import;
mod media_playback;
mod project_inspector;
mod shortcuts_dialog;
mod svg_icons;
mod video_inspector;
mod video_retouch;

use capcut_core::theme::LayoutMetrics;
use capcut_core::{APP_ID, APP_NAME};
use eframe::egui;

#[cfg(target_os = "windows")]
fn set_windows_app_user_model_id(app_id: &str) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SetCurrentProcessExplicitAppUserModelID(app_id: *const u16) -> i32;
    }

    let wide: Vec<u16> = OsStr::new(app_id)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    // SAFETY: `wide` is NUL-terminated UTF-16 alive for the duration of the Win32 API call.
    unsafe {
        let _ = SetCurrentProcessExplicitAppUserModelID(wide.as_ptr());
    }
}

#[cfg(target_os = "windows")]
fn windows_initial_window_geometry() -> (f32, f32, Option<[f32; 2]>) {
    #[repr(C)]
    #[derive(Default)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn SystemParametersInfoW(
            ui_action: u32,
            ui_param: u32,
            pv_param: *mut Rect,
            f_win_ini: u32,
        ) -> i32;
        fn GetDpiForSystem() -> u32;
    }

    const SPI_GETWORKAREA: u32 = 0x0030;
    let mut rect = Rect::default();
    // SAFETY: `rect` points to a stack-allocated Win32 RECT for the duration of the call.
    let ok = unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut rect, 0) };
    if ok == 0 {
        return (
            LayoutMetrics::DEFAULT_WINDOW_WIDTH,
            LayoutMetrics::DEFAULT_WINDOW_HEIGHT,
            None,
        );
    }

    // SAFETY: `GetDpiForSystem` takes no pointers and returns system DPI (96 at 100%).
    let dpi = unsafe { GetDpiForSystem() }.max(96) as f32;
    let scale = dpi / 96.0;
    let work_x = rect.left as f32 / scale;
    let work_y = rect.top as f32 / scale;
    let work_w = (rect.right - rect.left) as f32 / scale;
    let work_h = (rect.bottom - rect.top) as f32 / scale;
    let (w, h) = LayoutMetrics::window_size_for_work_area(work_w, work_h);
    let pos_x = (work_x + (work_w - w) * 0.5).round();
    let pos_y = (work_y + (work_h - h) * 0.5).round();
    (w, h, Some([pos_x, pos_y]))
}

fn main() -> eframe::Result {
    #[cfg(target_os = "windows")]
    set_windows_app_user_model_id(APP_ID);

    #[cfg(target_os = "windows")]
    let (win_w, win_h, win_pos) = windows_initial_window_geometry();
    #[cfg(not(target_os = "windows"))]
    let (win_w, win_h, win_pos): (f32, f32, Option<[f32; 2]>) = (
        LayoutMetrics::DEFAULT_WINDOW_WIDTH,
        LayoutMetrics::DEFAULT_WINDOW_HEIGHT,
        None,
    );

    let mut viewport = egui::ViewportBuilder::default()
        .with_title(APP_NAME)
        .with_app_id(APP_ID)
        .with_inner_size([win_w, win_h])
        .with_min_inner_size([win_w, win_h])
        .with_decorations(false)
        .with_transparent(false);

    if let Some(pos) = win_pos {
        viewport = viewport.with_position(pos);
    }

    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../../../docs/logo.png")) {
        viewport = viewport.with_icon(icon);
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        APP_NAME,
        native_options,
        Box::new(|cc| Ok(Box::new(app::AlurStudioApp::new(cc)))),
    )
}
