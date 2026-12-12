use std::sync::Arc;

use capcut_core::account::AccountSummary;
use capcut_core::editor::{
    AppScreen, EditorLayoutMetrics, EditorPalette, EditorWorkspaceState,
};
use capcut_core::header::HeaderState;
use capcut_core::nav::SidebarNavItem;
use capcut_core::theme::{LayoutMetrics, Palette, Rgb};
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily, Frame, Margin,
    Pos2, Rect, ResizeDirection, Sense, Stroke, ViewportCommand,
};

use crate::{cleartype_text, editor, editor_icons, header, home, svg_icons};

/// Custom font family name for the top-left AlurStudio brand wordmark.
pub const BRAND_FONT_FAMILY: &str = "AlurStudioBrand";
/// Custom geometric sans font family name for hero headings like "Create project".
pub const HERO_FONT_FAMILY: &str = "AlurStudioHero";
/// Custom geometric sans medium font family name for UI labels and buttons.
pub const MEDIUM_FONT_FAMILY: &str = "AlurStudioMedium";
/// Custom geometric sans regular font family name for clean body/status copy.
pub const BODY_FONT_FAMILY: &str = "AlurStudioBody";

/// Converts a framework-agnostic RGB token into an opaque `egui::Color32`.
pub const fn rgb(color: Rgb) -> Color32 {
    Color32::from_rgb(color.r, color.g, color.b)
}

/// Top-level Rust + egui application state for AlurStudio.
pub struct AlurStudioApp {
    screen: AppScreen,
    header_state: HeaderState,
    account_summary: AccountSummary,
    active_nav: SidebarNavItem,
    more_tools_expanded: bool,
    spaces_expanded: bool,
    promo_slide: usize,
    home_state: home::HomeWorkspaceState,
    editor_state: EditorWorkspaceState,
    editor_ui: editor::EditorUiState,
    suite_textures: home::SuiteTextures,
    sidebar_icons: svg_icons::SidebarIconTextures,
    editor_icons: editor_icons::EditorIconTextures,
    cleartype_text: cleartype_text::ClearTypeTextCache,
    brand_mark: Option<egui::TextureHandle>,
    profile_avatar: Option<egui::TextureHandle>,
}

impl AlurStudioApp {
    /// Initializes dark teal visuals, Windows Segoe UI fonts, and shell state.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_fonts(&cc.egui_ctx);

        let mut visuals = egui::Visuals::dark();
        visuals.window_fill = rgb(Palette::BG_WINDOW);
        visuals.panel_fill = rgb(Palette::BG_WINDOW);
        visuals.extreme_bg_color = rgb(Palette::BG_WINDOW);
        visuals.override_text_color = Some(rgb(Palette::TEXT_PRIMARY));
        cc.egui_ctx.set_visuals(visuals);
        // Disable egui's global `Ctrl++`/`Ctrl+-` UI scaling so those shortcuts zoom the Timeline natively (CapCut parity).
        cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);

        let brand_mark = load_png_texture(
            &cc.egui_ctx,
            "alurstudio_brand_mark",
            include_bytes!("../assets/brand-mark.png"),
        );
        let profile_avatar = load_png_texture(
            &cc.egui_ctx,
            "alurstudio_profile_avatar",
            include_bytes!("../assets/profile-avatar.png"),
        );
        let suite_textures = home::SuiteTextures {
            promo_banners: [
                load_png_texture(
                    &cc.egui_ctx,
                    "alurstudio_promo_banner_1",
                    include_bytes!("../assets/promo-banner-1.png"),
                ),
                load_png_texture(
                    &cc.egui_ctx,
                    "alurstudio_promo_banner_2",
                    include_bytes!("../assets/promo-banner-2.png"),
                ),
            ],
            invite_pro_hero: load_png_texture(
                &cc.egui_ctx,
                "alurstudio_invite_pro_hero",
                include_bytes!("../assets/invite-pro-hero.png"),
            ),
        };

        let sidebar_icons = svg_icons::SidebarIconTextures::load(&cc.egui_ctx);
        let editor_icons = editor_icons::EditorIconTextures::load(&cc.egui_ctx);
        let editor_state =
            EditorWorkspaceState::new_project(default_draft_name(), default_projects_root());

        #[cfg(target_os = "windows")]
        configure_windows_surface(capcut_core::APP_NAME);

        Self {
            screen: AppScreen::Home,
            header_state: HeaderState::default(),
            account_summary: AccountSummary::default(),
            active_nav: SidebarNavItem::default(),
            more_tools_expanded: true,
            spaces_expanded: true,
            promo_slide: 0,
            home_state: home::HomeWorkspaceState::default(),
            editor_state,
            editor_ui: editor::EditorUiState::default(),
            suite_textures,
            sidebar_icons,
            editor_icons,
            cleartype_text: cleartype_text::ClearTypeTextCache::default(),
            brand_mark,
            profile_avatar,
        }
    }

    fn open_new_editor_project(&mut self, ui: &egui::Ui, is_maximized: bool) {
        self.editor_state =
            EditorWorkspaceState::new_project(default_draft_name(), default_projects_root());
        self.editor_ui = editor::EditorUiState::default();
        self.header_state.clear_utility();
        self.screen = AppScreen::Editor;

        let mut visuals = egui::Visuals::dark();
        visuals.window_fill = rgb(EditorPalette::PANEL_BG);
        visuals.panel_fill = rgb(EditorPalette::WINDOW_BG);
        visuals.extreme_bg_color = rgb(EditorPalette::WINDOW_BG);
        visuals.override_text_color = Some(rgb(EditorPalette::TEXT_PRIMARY));
        ui.ctx().set_visuals(visuals);

        #[cfg(target_os = "windows")]
        set_main_window_chrome(
            capcut_core::APP_NAME,
            MAIN_WINDOW_CORNER_PREFERENCE,
            EDITOR_WINDOW_BORDER_COLORREF,
            0x001C_1C1C,
        );

        ui.send_viewport_cmd(ViewportCommand::MinInnerSize(egui::Vec2::new(
            EditorLayoutMetrics::MIN_WINDOW_WIDTH,
            EditorLayoutMetrics::MIN_WINDOW_HEIGHT,
        )));
        if !is_maximized {
            let (w, h, pos) = editor_window_geometry();
            ui.send_viewport_cmd(ViewportCommand::InnerSize(egui::Vec2::new(w, h)));
            if let Some(p) = pos {
                ui.send_viewport_cmd(ViewportCommand::OuterPosition(Pos2::new(p[0], p[1])));
            }
        }
    }

    fn return_to_home(&mut self, ui: &egui::Ui, is_maximized: bool) {
        self.screen = AppScreen::Home;
        self.editor_ui = editor::EditorUiState::default();

        let mut visuals = egui::Visuals::dark();
        visuals.window_fill = rgb(Palette::BG_WINDOW);
        visuals.panel_fill = rgb(Palette::BG_WINDOW);
        visuals.extreme_bg_color = rgb(Palette::BG_WINDOW);
        visuals.override_text_color = Some(rgb(Palette::TEXT_PRIMARY));
        ui.ctx().set_visuals(visuals);

        #[cfg(target_os = "windows")]
        set_main_window_chrome(
            capcut_core::APP_NAME,
            MAIN_WINDOW_CORNER_PREFERENCE,
            MAIN_WINDOW_BORDER_COLORREF,
            0x001D_1900,
        );

        let (w, h, pos) = home_window_geometry();
        ui.send_viewport_cmd(ViewportCommand::MinInnerSize(egui::Vec2::new(w, h)));
        if !is_maximized {
            ui.send_viewport_cmd(ViewportCommand::InnerSize(egui::Vec2::new(w, h)));
            if let Some(p) = pos {
                ui.send_viewport_cmd(ViewportCommand::OuterPosition(Pos2::new(p[0], p[1])));
            }
        }
    }
}

/// Returns today's local `MMDD` draft name (matching CapCut's automatic `"1211"` naming).
fn default_draft_name() -> String {
    #[cfg(target_os = "windows")]
    {
        #[repr(C)]
        #[derive(Default)]
        struct SystemTime {
            year: u16,
            month: u16,
            day_of_week: u16,
            day: u16,
            hour: u16,
            minute: u16,
            second: u16,
            milliseconds: u16,
        }
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetLocalTime(lp_system_time: *mut SystemTime);
        }
        let mut st = SystemTime::default();
        // SAFETY: `st` is a valid stack-allocated Win32 SYSTEMTIME struct.
        unsafe { GetLocalTime(&mut st) };
        if (1..=12).contains(&st.month) && (1..=31).contains(&st.day) {
            return format!("{:02}{:02}", st.month, st.day);
        }
    }
    "0101".to_owned()
}

/// Returns the user's forward-slash AlurStudio local drafts directory path.
fn default_projects_root() -> String {
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        let norm = local_app_data.replace('\\', "/");
        return format!("{norm}/AlurStudio/User Data/Projects/com.alurstudio.draft");
    }
    "C:/Users/User/AppData/Local/AlurStudio/User Data/Projects/com.alurstudio.draft".to_owned()
}

#[cfg(target_os = "windows")]
fn windows_work_area_logical() -> Option<(f32, f32, f32, f32)> {
    #[repr(C)]
    #[derive(Default)]
    struct WinRect {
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
            pv_param: *mut WinRect,
            f_win_ini: u32,
        ) -> i32;
        fn GetDpiForSystem() -> u32;
    }
    const SPI_GETWORKAREA: u32 = 0x0030;
    let mut rect = WinRect::default();
    // SAFETY: `rect` points to a valid stack-allocated Win32 RECT.
    if unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut rect, 0) } == 0 {
        return None;
    }
    // SAFETY: Pure Win32 DPI query with no pointer arguments.
    let scale = unsafe { GetDpiForSystem() }.max(96) as f32 / 96.0;
    Some((
        rect.left as f32 / scale,
        rect.top as f32 / scale,
        (rect.right - rect.left) as f32 / scale,
        (rect.bottom - rect.top) as f32 / scale,
    ))
}

fn editor_window_geometry() -> (f32, f32, Option<[f32; 2]>) {
    #[cfg(target_os = "windows")]
    if let Some((wx, wy, ww, wh)) = windows_work_area_logical() {
        let (w, h) = EditorLayoutMetrics::window_size_for_work_area(ww, wh);
        return (w, h, Some([(wx + (ww - w) * 0.5).round(), (wy + (wh - h) * 0.5).round()]));
    }
    (
        EditorLayoutMetrics::MIN_WINDOW_WIDTH,
        EditorLayoutMetrics::MIN_WINDOW_HEIGHT,
        None,
    )
}

fn home_window_geometry() -> (f32, f32, Option<[f32; 2]>) {
    #[cfg(target_os = "windows")]
    if let Some((wx, wy, ww, wh)) = windows_work_area_logical() {
        let (w, h) = LayoutMetrics::window_size_for_work_area(ww, wh);
        return (w, h, Some([(wx + (ww - w) * 0.5).round(), (wy + (wh - h) * 0.5).round()]));
    }
    (
        LayoutMetrics::DEFAULT_WINDOW_WIDTH,
        LayoutMetrics::DEFAULT_WINDOW_HEIGHT,
        None,
    )
}

fn load_png_texture(
    ctx: &egui::Context,
    texture_id: &str,
    bytes: &[u8],
) -> Option<egui::TextureHandle> {
    let icon = eframe::icon_data::from_png_bytes(bytes).ok()?;
    let color_image = egui::ColorImage::from_rgba_unmultiplied(
        [icon.width as usize, icon.height as usize],
        &icon.rgba,
    );
    Some(ctx.load_texture(texture_id, color_image, egui::TextureOptions::LINEAR))
}

fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    fonts.font_data.insert(
        "inter_semibold".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/Inter-SemiBold.ttf"
        ))),
    );
    fonts.families.insert(
        FontFamily::Name(HERO_FONT_FAMILY.into()),
        vec!["inter_semibold".to_owned()],
    );
    fonts.font_data.insert(
        "inter_medium".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/Inter-Medium.ttf"
        ))),
    );
    fonts.families.insert(
        FontFamily::Name(MEDIUM_FONT_FAMILY.into()),
        vec!["inter_medium".to_owned()],
    );
    fonts.font_data.insert(
        "inter_regular".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/Inter-Regular.ttf"
        ))),
    );
    fonts.families.insert(
        FontFamily::Name(BODY_FONT_FAMILY.into()),
        vec!["inter_regular".to_owned()],
    );

    #[cfg(target_os = "windows")]
    {
        if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
            fonts
                .font_data
                .insert("segoe_ui".to_owned(), Arc::new(FontData::from_owned(bytes)));
            if let Some(prop) = fonts.families.get_mut(&FontFamily::Proportional) {
                prop.insert(0, "segoe_ui".to_owned());
            }
        }
        if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\seguisb.ttf") {
            fonts.font_data.insert(
                "segoe_ui_semibold".to_owned(),
                Arc::new(FontData::from_owned(bytes)),
            );
            fonts.families.insert(
                FontFamily::Name(BRAND_FONT_FAMILY.into()),
                vec!["segoe_ui_semibold".to_owned()],
            );
        }
    }

    if !fonts
        .families
        .contains_key(&FontFamily::Name(BRAND_FONT_FAMILY.into()))
    {
        let fallback = fonts
            .families
            .get(&FontFamily::Proportional)
            .cloned()
            .unwrap_or_default();
        fonts
            .families
            .insert(FontFamily::Name(BRAND_FONT_FAMILY.into()), fallback);
    }

    ctx.set_fonts(fonts);
}

#[cfg(target_os = "windows")]
static ORIG_WNDPROC: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
#[cfg(target_os = "windows")]
static MODAL_ORIG_WNDPROC: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

#[cfg(target_os = "windows")]
unsafe extern "system" fn modal_nccalcsize_wndproc(
    hwnd: isize,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn CallWindowProcW(
            prev: isize,
            hwnd: isize,
            msg: u32,
            wparam: usize,
            lparam: isize,
        ) -> isize;
    }

    const WM_NCCALCSIZE: u32 = 0x0083;
    // Eliminate winit's 1px top non-client strip (`#202020`) on undecorated secondary windows so
    // Windows 11 DWM paints only a single crisp 1px `#2F2F2F` rounded border and 1:1 pixels.
    if msg == WM_NCCALCSIZE && wparam != 0 {
        return 0;
    }

    let orig = MODAL_ORIG_WNDPROC.load(std::sync::atomic::Ordering::Acquire);
    if orig != 0 {
        unsafe { CallWindowProcW(orig, hwnd, msg, wparam, lparam) }
    } else {
        0
    }
}

#[cfg(target_os = "windows")]
unsafe extern "system" fn crisp_nccalcsize_wndproc(
    hwnd: isize,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn IsZoomed(hwnd: isize) -> i32;
        fn CallWindowProcW(
            prev_wnd_func: isize,
            hwnd: isize,
            msg: u32,
            wparam: usize,
            lparam: isize,
        ) -> isize;
    }

    const WM_NCCALCSIZE: u32 = 0x0083;
    // Undo winit's `MARKER_UNDECORATED_SHADOW` hack (`top += 1; bottom += 1`), which leaves the
    // OpenGL backbuffer 648px tall inside a 647px DWM presentation rect and vertically blurs every
    // icon, text glyph, and 1px divider across the entire window.
    if msg == WM_NCCALCSIZE && wparam != 0 && unsafe { IsZoomed(hwnd) } == 0 {
        return 0;
    }

    let orig = ORIG_WNDPROC.load(std::sync::atomic::Ordering::Acquire);
    if orig != 0 {
        unsafe { CallWindowProcW(orig, hwnd, msg, wparam, lparam) }
    } else {
        0
    }
}

#[cfg(target_os = "windows")]
const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
#[cfg(target_os = "windows")]
const DWMWA_BORDER_COLOR: u32 = 34;
#[cfg(target_os = "windows")]
const DWMWCP_DONOTROUND: u32 = 1;
#[cfg(target_os = "windows")]
const DWMWCP_ROUND: u32 = 2;
/// CapCut Desktop main window (`HomePageX`): sharp 90° corners (`DWMWCP_DONOTROUND`) with subtle
/// dark teal-charcoal 1px edge (`#182024`, Win32 COLORREF `0x00BBGGRR = 0x0024_2018`).
#[cfg(target_os = "windows")]
const MAIN_WINDOW_CORNER_PREFERENCE: u32 = DWMWCP_DONOTROUND;
#[cfg(target_os = "windows")]
const MAIN_WINDOW_BORDER_COLORREF: u32 = 0x0024_2018;
/// CapCut Desktop Editor window (`MainWindow` / `LVWindow.qml`): sharp 90° corners + 1px `#2E2E2E` (`LVColor.White0A`) border.
#[cfg(target_os = "windows")]
const EDITOR_WINDOW_BORDER_COLORREF: u32 = 0x002E_2E2E;
/// CapCut Desktop floating modal (`HomePageSharedRecordX`): 8px rounded corners (`DWMWCP_ROUND`)
/// with a single crisp 1px `#2F2F2F` border (`0x002F_2F2F`) and no inner egui stroke.
#[cfg(target_os = "windows")]
const MODAL_WINDOW_CORNER_PREFERENCE: u32 = DWMWCP_ROUND;
#[cfg(target_os = "windows")]
const MODAL_WINDOW_BORDER_COLORREF: u32 = 0x002F_2F2F;

#[cfg(target_os = "windows")]
fn configure_windows_surface(app_title: &str) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::sync::atomic::Ordering;

    #[link(name = "gdi32")]
    unsafe extern "system" {
        fn CreateSolidBrush(color: u32) -> isize;
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetActiveWindow() -> isize;
        fn FindWindowW(class_name: *const u16, window_name: *const u16) -> isize;
        fn GetClassLongPtrW(hwnd: isize, index: i32) -> isize;
        fn SetClassLongPtrW(hwnd: isize, index: i32, new_long: isize) -> isize;
        fn SetWindowLongPtrW(hwnd: isize, index: i32, new_long: isize) -> isize;
        fn SetWindowPos(
            hwnd: isize,
            hwnd_insert_after: isize,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> i32;
    }

    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: isize,
            attribute: u32,
            pv_attribute: *const u32,
            cb_attribute: u32,
        ) -> i32;
    }

    let wide: Vec<u16> = OsStr::new(app_title)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    // SAFETY: `wide` is NUL-terminated UTF-16; Win32 handles stay valid on this UI thread.
    let hwnd = unsafe {
        let active = GetActiveWindow();
        if active != 0 {
            active
        } else {
            FindWindowW(std::ptr::null(), wide.as_ptr())
        }
    };
    if hwnd == 0 {
        return;
    }

    const GCL_STYLE: i32 = -26;
    const GCLP_HBRBACKGROUND: i32 = -10;
    const GWLP_WNDPROC: i32 = -4;
    const CS_VREDRAW: isize = 0x0001;
    const CS_HREDRAW: isize = 0x0002;
    const SWP_NOSIZE: u32 = 0x0001;
    const SWP_NOMOVE: u32 = 0x0002;
    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_NOACTIVATE: u32 = 0x0010;
    const SWP_FRAMECHANGED: u32 = 0x0020;
    // Win32 COLORREF is 0x00BBGGRR: #00191D => R=0x00, G=0x19, B=0x1D.
    const BG_COLORREF: u32 = 0x001D_1900;

    // SAFETY: `hwnd` is a valid top-level window handle; GDI/DWM handles are valid for process lifetime.
    unsafe {
        if ORIG_WNDPROC.load(Ordering::Acquire) == 0 {
            let prev = SetWindowLongPtrW(
                hwnd,
                GWLP_WNDPROC,
                crisp_nccalcsize_wndproc as *const () as isize,
            );
            if prev != 0 {
                ORIG_WNDPROC.store(prev, Ordering::Release);
            }
        }
        let style = GetClassLongPtrW(hwnd, GCL_STYLE);
        let new_style = style & !(CS_HREDRAW | CS_VREDRAW);
        if new_style != style {
            let _ = SetClassLongPtrW(hwnd, GCL_STYLE, new_style);
        }
        let brush = CreateSolidBrush(BG_COLORREF);
        if brush != 0 {
            let _ = SetClassLongPtrW(hwnd, GCLP_HBRBACKGROUND, brush);
        }
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &MAIN_WINDOW_CORNER_PREFERENCE,
            std::mem::size_of::<u32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            &MAIN_WINDOW_BORDER_COLORREF,
            std::mem::size_of::<u32>() as u32,
        );
        let _ = SetWindowPos(
            hwnd,
            0,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
}

/// Applies CapCut's exact Windows 11 DWM rounded corners (`DWMWCP_ROUND`) and single 1px `#2F2F2F`
/// border to secondary floating modal windows (such as `Share history`), returning the configured
/// `HWND` so repeated frames skip redundant DWM calls until a new modal window is created.
#[cfg(target_os = "windows")]
pub(crate) fn configure_modal_windows_surface(window_title: &str, last_hwnd: isize) -> isize {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn FindWindowW(class_name: *const u16, window_name: *const u16) -> isize;
        fn SetWindowLongPtrW(hwnd: isize, index: i32, new_long: isize) -> isize;
        fn SetWindowPos(
            hwnd: isize,
            hwnd_insert_after: isize,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> i32;
    }

    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: isize,
            attribute: u32,
            pv_attribute: *const u32,
            cb_attribute: u32,
        ) -> i32;
    }

    let wide: Vec<u16> = OsStr::new(window_title)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    // SAFETY: `wide` is NUL-terminated UTF-16; `hwnd` is checked for non-zero before DWM calls.
    let hwnd = unsafe { FindWindowW(std::ptr::null(), wide.as_ptr()) };
    if hwnd == 0 || hwnd == last_hwnd {
        return hwnd;
    }

    const GWLP_WNDPROC: i32 = -4;
    const SWP_NOSIZE: u32 = 0x0001;
    const SWP_NOMOVE: u32 = 0x0002;
    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_NOACTIVATE: u32 = 0x0010;
    const SWP_FRAMECHANGED: u32 = 0x0020;

    // SAFETY: `hwnd` is a valid top-level secondary window owned by this process.
    unsafe {
        let hook_ptr = modal_nccalcsize_wndproc as *const () as isize;
        let prev = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, hook_ptr);
        if prev != 0 && prev != hook_ptr {
            MODAL_ORIG_WNDPROC.store(prev, std::sync::atomic::Ordering::Release);
        }
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &MODAL_WINDOW_CORNER_PREFERENCE,
            std::mem::size_of::<u32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            &MODAL_WINDOW_BORDER_COLORREF,
            std::mem::size_of::<u32>() as u32,
        );
        let _ = SetWindowPos(
            hwnd,
            0,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
    hwnd
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn configure_modal_windows_surface(_window_title: &str, last_hwnd: isize) -> isize {
    last_hwnd
}

#[cfg(target_os = "windows")]
static CUSTOM_BG_BRUSH: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

#[cfg(target_os = "windows")]
fn set_main_window_chrome(
    app_title: &str,
    corner_preference: u32,
    border_colorref: u32,
    bg_colorref: u32,
) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "gdi32")]
    unsafe extern "system" {
        fn CreateSolidBrush(color: u32) -> isize;
        fn DeleteObject(obj: isize) -> i32;
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetActiveWindow() -> isize;
        fn FindWindowW(class_name: *const u16, window_name: *const u16) -> isize;
        fn SetClassLongPtrW(hwnd: isize, index: i32, new_long: isize) -> isize;
    }
    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: isize,
            attribute: u32,
            pv_attribute: *const u32,
            cb_attribute: u32,
        ) -> i32;
    }

    let wide: Vec<u16> = OsStr::new(app_title)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    // SAFETY: `wide` is NUL-terminated UTF-16 alive for the Win32 call.
    let hwnd = unsafe {
        let active = GetActiveWindow();
        if active != 0 {
            active
        } else {
            FindWindowW(std::ptr::null(), wide.as_ptr())
        }
    };
    if hwnd == 0 {
        return;
    }
    const GCLP_HBRBACKGROUND: i32 = -10;
    // SAFETY: `hwnd` is a valid top-level window owned by this process.
    unsafe {
        let brush = CreateSolidBrush(bg_colorref);
        if brush != 0 {
            let _ = SetClassLongPtrW(hwnd, GCLP_HBRBACKGROUND, brush);
            let old = CUSTOM_BG_BRUSH.swap(brush, std::sync::atomic::Ordering::AcqRel);
            if old != 0 {
                let _ = DeleteObject(old);
            }
        }
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner_preference,
            std::mem::size_of::<u32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            &border_colorref,
            std::mem::size_of::<u32>() as u32,
        );
    }
}

impl eframe::App for AlurStudioApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        let c = match self.screen {
            AppScreen::Home => rgb(Palette::BG_WINDOW),
            AppScreen::Editor => rgb(EditorPalette::WINDOW_BG),
        };
        egui::Rgba::from(c).to_array()
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let is_maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        let outer_rect = ui.max_rect();

        match self.screen {
            AppScreen::Home => {
                // Windows 11 DWM handles the exact 90° square outer border (`#182024`); keep inner frame borderless.
                let container_frame = Frame::new()
                    .fill(Color32::from_rgb(9, 9, 9))
                    .corner_radius(CornerRadius::ZERO)
                    .stroke(Stroke::NONE)
                    .inner_margin(Margin::ZERO);

                let mut create_project_clicked = false;
                egui::CentralPanel::default()
                    .frame(container_frame)
                    .show(ui, |ui| {
                        let inner_corner = CornerRadius::ZERO;

                        paint_top_teal_gradient(ui.painter(), ui.max_rect());

                        self.sidebar_icons.ensure_scale(ui.ctx());

                        // Custom AlurStudio top bar (brand mark on the left, utility & window controls on the right).
                        header::show(
                            ui,
                            &mut self.header_state,
                            self.brand_mark.as_ref(),
                            &self.sidebar_icons,
                            &mut self.cleartype_text,
                            is_maximized,
                            inner_corner,
                        );

                        // Home workspace content: left sidebar profile card + "+ Create project" hero banner.
                        egui::CentralPanel::default()
                            .frame(Frame::NONE)
                            .show(ui, |ui| {
                                create_project_clicked = home::show_workspace(
                                    ui,
                                    &mut self.account_summary,
                                    &mut self.active_nav,
                                    &mut self.more_tools_expanded,
                                    &mut self.spaces_expanded,
                                    &mut self.promo_slide,
                                    &mut self.home_state,
                                    &self.suite_textures,
                                    &mut self.sidebar_icons,
                                    &mut self.cleartype_text,
                                    self.profile_avatar.as_ref(),
                                );
                            });
                    });

                if create_project_clicked {
                    self.open_new_editor_project(ui, is_maximized);
                }
            }
            AppScreen::Editor => {
                let container_frame = Frame::new()
                    .fill(rgb(EditorPalette::WINDOW_BG))
                    .corner_radius(CornerRadius::ZERO)
                    .stroke(Stroke::NONE)
                    .inner_margin(Margin::ZERO);

                let mut cmd = None;
                egui::CentralPanel::default()
                    .frame(container_frame)
                    .show(ui, |ui| {
                        self.sidebar_icons.ensure_scale(ui.ctx());
                        cmd = editor::show_editor_workspace(
                            ui,
                            &mut self.editor_state,
                            &mut self.editor_ui,
                            self.brand_mark.as_ref(),
                            &self.sidebar_icons,
                            &mut self.editor_icons,
                            &mut self.cleartype_text,
                            is_maximized,
                        );
                    });

                // Keyboard shortcuts matching `MainWindow.qml` (`Ctrl+W` -> Back to home, `Ctrl+N` -> New project).
                if !self.editor_ui.editing_title
                    && !self.editor_ui.modify_dialog_open
                    && !self.editor_ui.shortcuts_dialog_open
                {
                    if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::W)) {
                        cmd = Some(editor::EditorCommand::BackToHome);
                    } else if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::N)) {
                        cmd = Some(editor::EditorCommand::NewProject);
                    }
                }

                match cmd {
                    Some(editor::EditorCommand::BackToHome) => self.return_to_home(ui, is_maximized),
                    Some(editor::EditorCommand::NewProject) => {
                        self.open_new_editor_project(ui, is_maximized)
                    }
                    None => {}
                }
            }
        }

        if !is_maximized {
            handle_window_resize_edges(ui, outer_rect);
        }
    }
}

/// Paints CapCut's smooth vertical fade from top dark teal (`#00191D`) into dark charcoal (`#090909`).
fn paint_top_teal_gradient(painter: &egui::Painter, rect: Rect) {
    let top_y = rect.min.y + LayoutMetrics::HEADER_HEIGHT - 1.0;
    let fade_bottom_y = (rect.min.y + rect.height() * 0.59).max(top_y + 1.0);
    let fade_rect = Rect::from_min_max(
        Pos2::new(rect.min.x, top_y),
        Pos2::new(rect.max.x, fade_bottom_y),
    );
    let top_col = rgb(Palette::BG_WINDOW);
    let bot_col = Color32::from_rgb(9, 9, 9);

    let mut mesh = egui::Mesh::default();
    let idx = mesh.vertices.len() as u32;
    mesh.colored_vertex(fade_rect.left_top(), top_col);
    mesh.colored_vertex(fade_rect.right_top(), top_col);
    mesh.colored_vertex(fade_rect.right_bottom(), bot_col);
    mesh.colored_vertex(fade_rect.left_bottom(), bot_col);
    mesh.add_triangle(idx, idx + 1, idx + 2);
    mesh.add_triangle(idx, idx + 2, idx + 3);
    painter.add(egui::Shape::mesh(mesh));
}

/// Adds invisible edge and corner resize zones for the frameless desktop window.
fn handle_window_resize_edges(ui: &mut egui::Ui, rect: Rect) {
    let edge = LayoutMetrics::RESIZE_BORDER_WIDTH;
    let corner = edge * 2.0;

    let zones: [(&str, Rect, ResizeDirection, CursorIcon); 8] = [
        (
            "resize_nw",
            Rect::from_min_max(rect.min, Pos2::new(rect.min.x + corner, rect.min.y + edge)),
            ResizeDirection::NorthWest,
            CursorIcon::ResizeNorthWest,
        ),
        (
            "resize_ne",
            Rect::from_min_max(
                Pos2::new(rect.max.x - edge, rect.min.y),
                Pos2::new(rect.max.x, rect.min.y + edge),
            ),
            ResizeDirection::NorthEast,
            CursorIcon::ResizeNorthEast,
        ),
        (
            "resize_sw",
            Rect::from_min_max(
                Pos2::new(rect.min.x, rect.max.y - corner),
                Pos2::new(rect.min.x + corner, rect.max.y),
            ),
            ResizeDirection::SouthWest,
            CursorIcon::ResizeSouthWest,
        ),
        (
            "resize_se",
            Rect::from_min_max(
                Pos2::new(rect.max.x - corner, rect.max.y - corner),
                rect.max,
            ),
            ResizeDirection::SouthEast,
            CursorIcon::ResizeSouthEast,
        ),
        (
            "resize_n",
            Rect::from_min_max(
                Pos2::new(rect.min.x + corner, rect.min.y),
                Pos2::new(rect.max.x - edge, rect.min.y + 3.0),
            ),
            ResizeDirection::North,
            CursorIcon::ResizeNorth,
        ),
        (
            "resize_s",
            Rect::from_min_max(
                Pos2::new(rect.min.x + corner, rect.max.y - edge),
                Pos2::new(rect.max.x - corner, rect.max.y),
            ),
            ResizeDirection::South,
            CursorIcon::ResizeSouth,
        ),
        (
            "resize_w",
            Rect::from_min_max(
                Pos2::new(rect.min.x, rect.min.y + edge),
                Pos2::new(rect.min.x + edge, rect.max.y - corner),
            ),
            ResizeDirection::West,
            CursorIcon::ResizeHorizontal,
        ),
        (
            "resize_e",
            Rect::from_min_max(
                Pos2::new(rect.max.x - edge, rect.min.y + edge),
                Pos2::new(rect.max.x, rect.max.y - corner),
            ),
            ResizeDirection::East,
            CursorIcon::ResizeHorizontal,
        ),
    ];

    for (id_name, zone_rect, direction, cursor) in zones {
        if !zone_rect.is_positive() {
            continue;
        }
        let response = ui.interact(zone_rect, ui.scope_id().with(id_name), Sense::drag());
        if response.hovered() {
            ui.ctx().set_cursor_icon(cursor);
        }
        if response.drag_started_by(egui::PointerButton::Primary) {
            ui.send_viewport_cmd(ViewportCommand::BeginResize(direction));
        }
    }
}

#[cfg(all(test, target_os = "windows"))]
mod tests {
    use super::*;

    #[test]
    fn dwm_window_frame_constants_match_capcut_rea_measurements() {
        // Main window (`HomePageX`): sharp 90° square corners + subtle dark teal edge `#182024`
        assert_eq!(MAIN_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND);
        assert_eq!(MAIN_WINDOW_BORDER_COLORREF, 0x0024_2018);
        // Floating modal (`HomePageSharedRecordX`): rounded corners + single 1px `#2F2F2F` edge
        assert_eq!(MODAL_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND);
        assert_eq!(MODAL_WINDOW_BORDER_COLORREF, 0x002F_2F2F);
    }
}
