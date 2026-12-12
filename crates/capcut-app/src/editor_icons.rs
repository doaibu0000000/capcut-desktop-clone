//! Pure-Rust supersampled SVG icon textures for the CapCut 9.9-matched Editor workspace.
//!
//! Every vector path is extracted directly from CapCut Desktop 9.9.0.4252 Qt RCC resources
//! via REA and rasterized 1:1 to physical pixels using `svg_icons::rasterize_linear_rect`.

use std::sync::Arc;

use eframe::egui::{self, Color32, TextureHandle, TextureOptions};

use crate::svg_icons::{rasterize_linear_rect, DrawOp};

const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    let pr = ((r as u16 * a as u16 + 127) / 255) as u8;
    let pg = ((g as u16 * a as u16 + 127) / 255) as u8;
    let pb = ((b as u16 * a as u16 + 127) / 255) as u8;
    Color32::from_rgba_premultiplied(pr, pg, pb, a)
}


/// Pre-rasterized physical-pixel icon textures for the AlurStudio Editor workspace.
pub struct EditorIconTextures {
    scale_key: u32,
    pub menu_arrow_down: TextureHandle,
    pub menu_arrow_up: TextureHandle,
    pub menu_sub_arrow: TextureHandle,
    pub layout_btn: TextureHandle,
    pub layout_btn_active: TextureHandle,
    pub layout_arrow_down: TextureHandle,
    pub layout_arrow_up: TextureHandle,
    pub menu_check_cyan: TextureHandle,
    pub shortcut_keyboard: TextureHandle,
    pub shortcut_clear: TextureHandle,
    pub shortcut_left_mouse: TextureHandle,
    pub shortcut_left: TextureHandle,
    pub shortcut_right: TextureHandle,
    pub shortcut_up: TextureHandle,
    pub shortcut_down: TextureHandle,
    pub shortcut_plus: TextureHandle,
    pub shortcut_minus: TextureHandle,
    pub shortcut_wave: TextureHandle,
    pub shortcut_alert: TextureHandle,
    pub pro_diamond: TextureHandle,
    pub credits_star: TextureHandle,
    pub share: TextureHandle,
    pub export: TextureHandle,
    pub tab_media: TextureHandle,
    pub tab_media_sel: TextureHandle,
    pub tab_audio: TextureHandle,
    pub tab_audio_sel: TextureHandle,
    pub tab_text: TextureHandle,
    pub tab_text_sel: TextureHandle,
    pub tab_stickers: TextureHandle,
    pub tab_stickers_sel: TextureHandle,
    pub tab_effects: TextureHandle,
    pub tab_effects_sel: TextureHandle,
    pub tab_transitions: TextureHandle,
    pub tab_transitions_sel: TextureHandle,
    pub tab_captions: TextureHandle,
    pub tab_captions_sel: TextureHandle,
    pub tab_filters: TextureHandle,
    pub tab_filters_sel: TextureHandle,
    pub tab_adjust: TextureHandle,
    pub tab_adjust_sel: TextureHandle,
    pub tab_templates: TextureHandle,
    pub tab_templates_sel: TextureHandle,
    pub tab_ai_avatar: TextureHandle,
    pub tab_ai_avatar_sel: TextureHandle,
    pub tab_scroll_right: TextureHandle,
    pub tab_scroll_left: TextureHandle,
    pub import_plus: TextureHandle,
    pub media_bar_import_plus: TextureHandle,
    pub import_from_device: TextureHandle,
    pub import_from_library: TextureHandle,
    pub favorites_empty_box: TextureHandle,
    pub presets_empty_icon: TextureHandle,
    pub brand_assets_empty_icon: TextureHandle,
    pub brand_refresh: TextureHandle,
    pub brand_settings: TextureHandle,
    pub filter_funnel_bars: TextureHandle,
    pub media_bar_search: TextureHandle,
    pub media_bar_search_btn: TextureHandle,
    pub media_bar_grid: TextureHandle,
    pub media_bar_list: TextureHandle,
    pub media_bar_sort: TextureHandle,
    pub media_bar_filter: TextureHandle,
    pub media_bar_filter_active: TextureHandle,
    pub media_bar_compose_down: TextureHandle,
    pub media_bar_compose_up: TextureHandle,
    pub media_bar_compose_down_cyan: TextureHandle,
    pub media_bar_compose_up_cyan: TextureHandle,
    pub media_handle_left: TextureHandle,
    pub media_handle_right: TextureHandle,
    pub media_card_add: TextureHandle,
    pub ai_clipper: TextureHandle,
    pub ai_generate: TextureHandle,
    pub ai_avatars: TextureHandle,
    pub record: TextureHandle,
    pub media_bar_record: TextureHandle,
    pub help_tip: TextureHandle,
    pub tl_add: TextureHandle,
    pub tl_select: TextureHandle,
    pub tl_mode_split: TextureHandle,
    pub tl_mode_select_left: TextureHandle,
    pub tl_mode_select_right: TextureHandle,
    pub tl_combo_arrow_down: TextureHandle,
    pub tl_combo_arrow_up: TextureHandle,
    pub tl_split_arrow_down: TextureHandle,
    pub tl_split_arrow_up: TextureHandle,
    pub tl_undo: TextureHandle,
    pub tl_redo: TextureHandle,
    pub tl_delete_left: TextureHandle,
    pub tl_delete_right: TextureHandle,
    pub tl_split: TextureHandle,
    pub tl_delete: TextureHandle,
    pub tl_marker: TextureHandle,
    pub tl_video_expand: TextureHandle,
    pub tl_ai_smart_edit: TextureHandle,
    pub tl_scroll_left: TextureHandle,
    pub tl_scroll_right: TextureHandle,
    pub tl_voiceover: TextureHandle,
    pub tl_magnet_on: TextureHandle,
    pub tl_magnet_off: TextureHandle,
    pub tl_snap_on: TextureHandle,
    pub tl_snap_off: TextureHandle,
    pub tl_linkage_on: TextureHandle,
    pub tl_linkage_off: TextureHandle,
    pub tl_preview_off: TextureHandle,
    pub tl_preview_on: TextureHandle,
    pub tl_zoom_fit: TextureHandle,
    pub tl_zoom_out: TextureHandle,
    pub tl_zoom_in: TextureHandle,
    pub tl_playhead: TextureHandle,
    pub tl_playhead_pressed: TextureHandle,
    pub player_menu: TextureHandle,
    pub player_play: TextureHandle,
    pub player_pause: TextureHandle,
    pub quick_edit_entry: TextureHandle,
    pub editpilot_logo: TextureHandle,
    pub tl_placeholder_film: TextureHandle,
    pub th_video: TextureHandle,
    pub th_lock_off: TextureHandle,
    pub th_lock_on: TextureHandle,
    pub th_hide_off: TextureHandle,
    pub th_hide_on: TextureHandle,
    pub th_mute_off: TextureHandle,
    pub th_mute_on: TextureHandle,
    pub th_more: TextureHandle,
    pub th_cover_edit: TextureHandle,
    pub insp_reset: TextureHandle,
    pub insp_align_left: TextureHandle,
    pub insp_align_hcenter: TextureHandle,
    pub insp_align_right: TextureHandle,
    pub insp_align_top: TextureHandle,
    pub insp_align_vcenter: TextureHandle,
    pub insp_align_bottom: TextureHandle,
    pub insp_dist_h: TextureHandle,
    pub insp_dist_v: TextureHandle,
    pub proj_analyze_star: TextureHandle,
    pub proj_vip_diamond: TextureHandle,
    pub proj_auto_adjust: TextureHandle,
    pub proj_color_match: TextureHandle,
    pub proj_loudness: TextureHandle,
    pub proj_enhance_voice: TextureHandle,
    pub proj_retouch: TextureHandle,
    pub proj_enhance_quality: TextureHandle,
    pub cursor_fold_close: egui::CustomCursorImage,
    pub cursor_fold_open: egui::CustomCursorImage,
    pub cursor_cut_left: egui::CustomCursorImage,
    pub cursor_cut_right: egui::CustomCursorImage,
    pub cursor_movable_horizontal: egui::CustomCursorImage,
    pub cursor_drag_copy: egui::CustomCursorImage,
}

fn scale_key(ppp: f32) -> u32 {
    (ppp.clamp(0.5, 4.0) * 100.0).round() as u32
}

fn phys(logical: usize, ppp: f32) -> usize {
    ((logical as f32) * ppp).round().max(logical as f32) as usize
}

impl EditorIconTextures {
    /// Rasterizes all editor icons at the display's current physical pixel ratio.
    pub fn load(ctx: &egui::Context) -> Self {
        let ppp = ctx.pixels_per_point().clamp(0.5, 4.0);
        Self::load_at_scale(ctx, ppp)
    }

    /// Re-rasterizes editor icons if the display DPI scale factor changes.
    pub fn ensure_scale(&mut self, ctx: &egui::Context) {
        let ppp = ctx.pixels_per_point().clamp(0.5, 4.0);
        if self.scale_key != scale_key(ppp) {
            *self = Self::load_at_scale(ctx, ppp);
        }
    }

    fn load_at_scale(ctx: &egui::Context, ppp: f32) -> Self {
        let upload = |id: &str, vb_w: f32, vb_h: f32, lw: usize, lh: usize, ops: &[DrawOp]| {
            let img = rasterize_linear_rect(vb_w, vb_h, phys(lw, ppp), phys(lh, ppp), ops);
            ctx.load_texture(id, img, TextureOptions::NEAREST)
        };
        Self {
            scale_key: scale_key(ppp),
            menu_arrow_down: upload("ed_menu_arrow_down", 12.0, 8.0, 12, 8, OPS_MENU_ARROW_DOWN),
            menu_arrow_up: upload("ed_menu_arrow_up", 12.0, 8.0, 12, 8, OPS_MENU_ARROW_UP),
            menu_sub_arrow: upload("ed_menu_sub_arrow", 8.0, 12.0, 8, 12, OPS_MENU_SUB_ARROW),
            layout_btn: upload("ed_layout_btn", 20.0, 20.0, 22, 22, OPS_LAYOUT_BTN),
            layout_btn_active: upload("ed_layout_btn_active", 20.0, 20.0, 22, 22, OPS_LAYOUT_BTN_ACTIVE),
            layout_arrow_down: upload("ed_layout_arrow_down", 14.0, 8.0, 12, 7, OPS_LAYOUT_ARROW_DOWN),
            layout_arrow_up: upload("ed_layout_arrow_up", 14.0, 8.0, 12, 7, OPS_LAYOUT_ARROW_UP),
            menu_check_cyan: upload("ed_menu_check_cyan", 28.0, 28.0, 28, 28, OPS_MENU_CHECK_CYAN),
            shortcut_keyboard: upload("ed_shortcut_keyboard", 20.0, 20.0, 22, 22, OPS_SHORTCUT_KEYBOARD),
            shortcut_clear: upload("ed_shortcut_clear", 18.0, 18.0, 18, 18, OPS_SHORTCUT_CLEAR),
            shortcut_left_mouse: upload("ed_shortcut_left_mouse", 24.0, 24.0, 24, 24, OPS_SHORTCUT_LEFT_MOUSE),
            shortcut_left: upload("ed_shortcut_left", 28.0, 28.0, 28, 28, OPS_SHORTCUT_LEFT),
            shortcut_right: upload("ed_shortcut_right", 28.0, 28.0, 28, 28, OPS_SHORTCUT_RIGHT),
            shortcut_up: upload("ed_shortcut_up", 28.0, 28.0, 28, 28, OPS_SHORTCUT_UP),
            shortcut_down: upload("ed_shortcut_down", 28.0, 28.0, 28, 28, OPS_SHORTCUT_DOWN),
            shortcut_plus: upload("ed_shortcut_plus", 28.0, 28.0, 28, 28, OPS_SHORTCUT_PLUS),
            shortcut_minus: upload("ed_shortcut_minus", 28.0, 28.0, 28, 28, OPS_SHORTCUT_MINUS),
            shortcut_wave: upload("ed_shortcut_wave", 28.0, 28.0, 28, 28, OPS_SHORTCUT_WAVE),
            shortcut_alert: upload("ed_shortcut_alert", 12.0, 12.0, 12, 12, OPS_SHORTCUT_ALERT),
            pro_diamond: upload("ed_pro_diamond", 34.0, 14.0, 34, 14, OPS_PRO_DIAMOND),
            credits_star: upload("ed_credits_star", 8.0, 8.0, 10, 10, OPS_CREDITS_STAR),
            share: upload("ed_share", 20.0, 20.0, 20, 20, OPS_SHARE),
            export: upload("ed_export", 20.0, 20.0, 20, 20, OPS_EXPORT),
            tab_media: upload("ed_tab_media", 20.0, 20.0, 20, 20, OPS_TAB_MEDIA),
            tab_media_sel: upload("ed_tab_media_sel", 20.0, 20.0, 20, 20, OPS_TAB_MEDIA_SEL),
            tab_audio: upload("ed_tab_audio", 21.0, 20.0, 20, 20, OPS_TAB_AUDIO),
            tab_audio_sel: upload("ed_tab_audio_sel", 21.0, 20.0, 20, 20, OPS_TAB_AUDIO_SEL),
            tab_text: upload("ed_tab_text", 21.0, 20.0, 20, 20, OPS_TAB_TEXT),
            tab_text_sel: upload("ed_tab_text_sel", 21.0, 20.0, 20, 20, OPS_TAB_TEXT_SEL),
            tab_stickers: upload("ed_tab_stickers", 21.0, 20.0, 20, 20, OPS_TAB_STICKERS),
            tab_stickers_sel: upload("ed_tab_stickers_sel", 21.0, 20.0, 20, 20, OPS_TAB_STICKERS_SEL),
            tab_effects: upload("ed_tab_effects", 21.0, 20.0, 20, 20, OPS_TAB_EFFECTS),
            tab_effects_sel: upload("ed_tab_effects_sel", 21.0, 20.0, 20, 20, OPS_TAB_EFFECTS_SEL),
            tab_transitions: upload("ed_tab_transitions", 20.0, 20.0, 20, 20, OPS_TAB_TRANSITIONS),
            tab_transitions_sel: upload("ed_tab_transitions_sel", 20.0, 20.0, 20, 20, OPS_TAB_TRANSITIONS_SEL),
            tab_captions: upload("ed_tab_captions", 21.0, 20.0, 20, 20, OPS_TAB_CAPTIONS),
            tab_captions_sel: upload("ed_tab_captions_sel", 21.0, 20.0, 20, 20, OPS_TAB_CAPTIONS_SEL),
            tab_filters: upload("ed_tab_filters", 21.0, 20.0, 20, 20, OPS_TAB_FILTERS),
            tab_filters_sel: upload("ed_tab_filters_sel", 21.0, 20.0, 20, 20, OPS_TAB_FILTERS_SEL),
            tab_adjust: upload("ed_tab_adjust", 21.0, 20.0, 20, 20, OPS_TAB_ADJUST),
            tab_adjust_sel: upload("ed_tab_adjust_sel", 21.0, 20.0, 20, 20, OPS_TAB_ADJUST_SEL),
            tab_templates: upload("ed_tab_templates", 21.0, 20.0, 20, 20, OPS_TAB_TEMPLATES),
            tab_templates_sel: upload("ed_tab_templates_sel", 20.0, 21.0, 20, 20, OPS_TAB_TEMPLATES_SEL),
            tab_ai_avatar: upload("ed_tab_ai_avatar", 20.0, 20.0, 20, 20, OPS_TAB_AI_AVATAR),
            tab_ai_avatar_sel: upload("ed_tab_ai_avatar_sel", 20.0, 20.0, 20, 20, OPS_TAB_AI_AVATAR_SEL),
            tab_scroll_right: upload("ed_tab_scroll_right", 24.0, 24.0, 24, 24, OPS_TAB_SCROLL_RIGHT),
            tab_scroll_left: upload("ed_tab_scroll_left", 24.0, 24.0, 24, 24, OPS_TAB_SCROLL_LEFT),
            import_plus: upload("ed_import_plus", 18.0, 18.0, 18, 18, OPS_IMPORT_PLUS),
            media_bar_import_plus: upload("ed_media_bar_import_plus", 18.0, 18.0, 12, 12, OPS_IMPORT_PLUS),
            import_from_device: upload("ed_import_from_device", 16.0, 16.0, 16, 16, OPS_IMPORT_FROM_DEVICE),
            import_from_library: upload("ed_import_from_library", 16.0, 16.0, 16, 16, OPS_IMPORT_FROM_LIBRARY),
            favorites_empty_box: upload("ed_favorites_empty_box", 36.0, 30.0, 36, 30, OPS_FAVORITES_EMPTY_BOX),
            presets_empty_icon: upload("ed_presets_empty_icon", 32.0, 32.0, 32, 32, OPS_PRESETS_EMPTY_ICON),
            brand_assets_empty_icon: upload("ed_brand_assets_empty_icon", 36.0, 32.0, 36, 32, OPS_BRAND_ASSETS_EMPTY_ICON),
            brand_refresh: upload("ed_brand_refresh", 16.0, 16.0, 16, 16, OPS_BRAND_REFRESH),
            brand_settings: upload("ed_brand_settings", 16.0, 16.0, 16, 16, OPS_BRAND_SETTINGS),
            filter_funnel_bars: upload("ed_filter_funnel_bars", 16.0, 16.0, 16, 16, OPS_FILTER_FUNNEL_BARS),
            media_bar_search: upload("ed_media_bar_search", 16.0, 16.0, 16, 16, OPS_MEDIA_BAR_SEARCH),
            media_bar_search_btn: upload("ed_media_bar_search_btn", 25.0, 25.0, 24, 24, OPS_MEDIA_BAR_SEARCH_BTN),
            media_bar_grid: upload("ed_media_bar_grid", 20.0, 20.0, 20, 20, OPS_MEDIA_BAR_GRID),
            media_bar_list: upload("ed_media_bar_list", 20.0, 20.0, 20, 20, OPS_MEDIA_BAR_LIST),
            media_bar_sort: upload("ed_media_bar_sort", 20.0, 20.0, 20, 20, OPS_MEDIA_BAR_SORT),
            media_bar_filter: upload("ed_media_bar_filter", 20.0, 20.0, 20, 20, OPS_MEDIA_BAR_FILTER),
            media_bar_filter_active: upload("ed_media_bar_filter_active", 20.0, 20.0, 20, 20, OPS_MEDIA_BAR_FILTER_ACTIVE),
            media_bar_compose_down: upload("ed_media_bar_compose_down", 8.0, 16.0, 8, 16, OPS_MEDIA_BAR_COMPOSE_DOWN),
            media_bar_compose_up: upload("ed_media_bar_compose_up", 8.0, 16.0, 8, 16, OPS_MEDIA_BAR_COMPOSE_UP),
            media_bar_compose_down_cyan: upload("ed_media_bar_compose_down_cyan", 8.0, 16.0, 8, 16, OPS_MEDIA_BAR_COMPOSE_DOWN_CYAN),
            media_bar_compose_up_cyan: upload("ed_media_bar_compose_up_cyan", 8.0, 16.0, 8, 16, OPS_MEDIA_BAR_COMPOSE_UP_CYAN),
            media_handle_left: upload("ed_media_handle_left", 3.0, 18.0, 3, 18, OPS_MEDIA_HANDLE_LEFT),
            media_handle_right: upload("ed_media_handle_right", 3.0, 18.0, 3, 18, OPS_MEDIA_HANDLE_RIGHT),
            media_card_add: upload("ed_media_card_add", 18.0, 18.0, 18, 18, OPS_MEDIA_CARD_ADD),
            ai_clipper: upload("ed_ai_clipper", 16.0, 16.0, 16, 16, OPS_AI_CLIPPER),
            ai_generate: upload("ed_ai_generate", 16.0, 16.0, 18, 18, OPS_AI_GENERATE),
            ai_avatars: upload("ed_ai_avatars", 16.0, 16.0, 18, 18, OPS_AI_AVATARS),
            record: upload("ed_record", 14.0, 14.0, 18, 18, OPS_RECORD),
            media_bar_record: upload("ed_media_bar_record", 14.0, 14.0, 14, 14, OPS_RECORD),
            help_tip: upload("ed_help_tip", 10.0, 10.0, 10, 10, OPS_HELP_TIP),
            tl_add: upload("ed_tl_add", 24.0, 24.0, 24, 24, OPS_TL_ADD),
            tl_select: upload("ed_tl_select", 24.0, 24.0, 24, 24, OPS_TL_SELECT),
            tl_mode_split: upload("ed_tl_mode_split", 24.0, 24.0, 24, 24, OPS_TL_MODE_SPLIT),
            tl_mode_select_left: upload("ed_tl_mode_select_left", 24.0, 24.0, 24, 24, OPS_TL_MODE_SELECT_LEFT),
            tl_mode_select_right: upload("ed_tl_mode_select_right", 24.0, 24.0, 24, 24, OPS_TL_MODE_SELECT_RIGHT),
            tl_combo_arrow_down: upload("ed_tl_combo_arrow_down", 14.0, 8.0, 14, 8, OPS_TL_COMBO_ARROW_DOWN),
            tl_combo_arrow_up: upload("ed_tl_combo_arrow_up", 14.0, 8.0, 14, 8, OPS_TL_COMBO_ARROW_UP),
            tl_split_arrow_down: upload("ed_tl_split_arrow_down", 12.0, 8.0, 12, 8, OPS_TL_SPLIT_ARROW_DOWN),
            tl_split_arrow_up: upload("ed_tl_split_arrow_up", 12.0, 8.0, 12, 8, OPS_TL_SPLIT_ARROW_UP),
            tl_undo: upload("ed_tl_undo", 24.0, 24.0, 24, 24, OPS_TL_UNDO),
            tl_redo: upload("ed_tl_redo", 24.0, 24.0, 24, 24, OPS_TL_REDO),
            tl_delete_left: upload("ed_tl_delete_left", 24.0, 24.0, 24, 24, OPS_TL_DELETE_LEFT),
            tl_delete_right: upload("ed_tl_delete_right", 24.0, 24.0, 24, 24, OPS_TL_DELETE_RIGHT),
            tl_split: upload("ed_tl_split", 24.0, 24.0, 24, 24, OPS_TL_SPLIT),
            tl_delete: upload("ed_tl_delete", 24.0, 24.0, 24, 24, OPS_TL_DELETE),
            tl_marker: upload("ed_tl_marker", 24.0, 24.0, 24, 24, OPS_TL_MARKER),
            tl_video_expand: upload("ed_tl_video_expand", 24.0, 24.0, 24, 24, OPS_TL_VIDEO_EXPAND),
            tl_ai_smart_edit: upload("ed_tl_ai_smart_edit", 24.0, 24.0, 24, 24, OPS_TL_AI_SMART_EDIT),
            tl_scroll_left: upload("ed_tl_scroll_left", 24.0, 24.0, 24, 24, OPS_TAB_SCROLL_LEFT),
            tl_scroll_right: upload("ed_tl_scroll_right", 24.0, 24.0, 24, 24, OPS_TL_SCROLL_RIGHT),
            tl_voiceover: upload("ed_tl_voiceover", 24.0, 24.0, 24, 24, OPS_TL_VOICEOVER),
            tl_magnet_on: upload("ed_tl_magnet_on", 24.0, 24.0, 24, 24, OPS_TL_MAGNET_ON),
            tl_magnet_off: upload("ed_tl_magnet_off", 24.0, 24.0, 24, 24, OPS_TL_MAGNET_OFF),
            tl_snap_on: upload("ed_tl_snap_on", 24.0, 24.0, 24, 24, OPS_TL_SNAP_ON),
            tl_snap_off: upload("ed_tl_snap_off", 24.0, 24.0, 24, 24, OPS_TL_SNAP_OFF),
            tl_linkage_on: upload("ed_tl_linkage_on", 24.0, 24.0, 24, 24, OPS_TL_LINKAGE_ON),
            tl_linkage_off: upload("ed_tl_linkage_off", 24.0, 24.0, 24, 24, OPS_TL_LINKAGE_OFF),
            tl_preview_off: upload("ed_tl_preview_off", 24.0, 24.0, 24, 24, OPS_TL_PREVIEW_OFF),
            tl_preview_on: upload("ed_tl_preview_on", 24.0, 24.0, 24, 24, OPS_TL_PREVIEW_ON),
            tl_zoom_fit: upload("ed_tl_zoom_fit", 24.0, 24.0, 24, 24, OPS_TL_ZOOM_FIT),
            tl_zoom_out: upload("ed_tl_zoom_out", 24.0, 24.0, 24, 24, OPS_TL_ZOOM_OUT),
            tl_zoom_in: upload("ed_tl_zoom_in", 24.0, 24.0, 24, 24, OPS_TL_ZOOM_IN),
            tl_playhead: upload("ed_tl_playhead", 14.0, 14.0, 14, 14, OPS_TL_PLAYHEAD),
            tl_playhead_pressed: upload("ed_tl_playhead_pressed", 14.0, 14.0, 14, 14, OPS_TL_PLAYHEAD_PRESSED),
            player_menu: upload("ed_player_menu", 28.0, 28.0, 30, 32, OPS_PLAYER_MENU),
            player_play: upload("ed_player_play", 28.0, 28.0, 28, 28, OPS_PLAYER_PLAY),
            player_pause: upload("ed_player_pause", 28.0, 28.0, 28, 28, OPS_PLAYER_PAUSE),
            quick_edit_entry: upload("ed_quick_edit_entry", 20.0, 20.0, 20, 20, OPS_QUICK_EDIT_ENTRY),
            editpilot_logo: upload("ed_editpilot_logo", 20.0, 20.0, 20, 20, OPS_EDITPILOT_LOGO),
            tl_placeholder_film: upload("ed_tl_placeholder_film", 32.0, 32.0, 32, 32, OPS_TL_PLACEHOLDER_FILM),
            th_video: upload("ed_th_video", 16.0, 16.0, 16, 16, OPS_TH_VIDEO),
            th_lock_off: upload("ed_th_lock_off", 16.0, 16.0, 16, 16, OPS_TH_LOCK_OFF),
            th_lock_on: upload("ed_th_lock_on", 16.0, 16.0, 16, 16, OPS_TH_LOCK_ON),
            th_hide_off: upload("ed_th_hide_off", 16.0, 16.0, 16, 16, OPS_TH_HIDE_OFF),
            th_hide_on: upload("ed_th_hide_on", 16.0, 16.0, 16, 16, OPS_TH_HIDE_ON),
            th_mute_off: upload("ed_th_mute_off", 16.0, 16.0, 16, 16, OPS_TH_MUTE_OFF),
            th_mute_on: upload("ed_th_mute_on", 16.0, 16.0, 16, 16, OPS_TH_MUTE_ON),
            th_more: upload("ed_th_more", 21.0, 20.0, 16, 16, OPS_TH_MORE),
            th_cover_edit: upload("ed_th_cover_edit", 18.0, 18.0, 14, 14, OPS_TH_COVER_EDIT),
            insp_reset: upload("ed_insp_reset", 23.0, 22.0, 18, 18, OPS_INSP_RESET),
            insp_align_left: upload("ed_insp_align_left", 26.0, 23.0, 26, 22, OPS_INSP_ALIGN_LEFT),
            insp_align_hcenter: upload("ed_insp_align_hcenter", 27.0, 23.0, 26, 22, OPS_INSP_ALIGN_HCENTER),
            insp_align_right: upload("ed_insp_align_right", 27.0, 23.0, 26, 22, OPS_INSP_ALIGN_RIGHT),
            insp_align_top: upload("ed_insp_align_top", 27.0, 23.0, 26, 22, OPS_INSP_ALIGN_TOP),
            insp_align_vcenter: upload("ed_insp_align_vcenter", 27.0, 23.0, 26, 22, OPS_INSP_ALIGN_VCENTER),
            insp_align_bottom: upload("ed_insp_align_bottom", 27.0, 23.0, 26, 22, OPS_INSP_ALIGN_BOTTOM),
            insp_dist_h: upload("ed_insp_dist_h", 26.0, 23.0, 26, 22, OPS_INSP_DIST_H),
            insp_dist_v: upload("ed_insp_dist_v", 26.0, 23.0, 26, 22, OPS_INSP_DIST_V),
            proj_analyze_star: upload("ed_proj_analyze_star", 16.0, 16.0, 16, 16, OPS_PROJ_ANALYZE_STAR),
            proj_vip_diamond: upload("ed_proj_vip_diamond", 14.0, 14.0, 14, 14, OPS_PROJ_VIP_DIAMOND),
            proj_auto_adjust: upload("ed_proj_auto_adjust", 24.0, 24.0, 24, 24, OPS_PROJ_AUTO_ADJUST),
            proj_color_match: upload("ed_proj_color_match", 24.0, 24.0, 24, 24, OPS_PROJ_COLOR_MATCH),
            proj_loudness: upload("ed_proj_loudness", 24.0, 24.0, 24, 24, OPS_PROJ_LOUDNESS),
            proj_enhance_voice: upload("ed_proj_enhance_voice", 24.0, 24.0, 24, 24, OPS_PROJ_ENHANCE_VOICE),
            proj_retouch: upload("ed_proj_retouch", 24.0, 24.0, 24, 24, OPS_PROJ_RETOUCH),
            proj_enhance_quality: upload("ed_proj_enhance_quality", 24.0, 24.0, 24, 24, OPS_PROJ_ENHANCE_QUALITY),
            cursor_fold_close: build_custom_cursor(24.0, 24.0, 24, 24, 15.0, 12.0, ppp, true, OPS_CURSOR_TRACK_HEADER_CLOSE),
            cursor_fold_open: build_custom_cursor(24.0, 24.0, 24, 24, 8.0, 12.0, ppp, true, OPS_CURSOR_TRACK_HEADER_OPEN),
            cursor_cut_left: build_custom_cursor(24.0, 24.0, 24, 24, 12.0, 12.0, ppp, true, OPS_CURSOR_CUT_LEFT),
            cursor_cut_right: build_custom_cursor(24.0, 24.0, 24, 24, 12.0, 12.0, ppp, true, OPS_CURSOR_CUT_RIGHT),
            // CapCut 9.9 REA `MainTimeLineCursorViewModel::setHoverCursor` (`0x1829c8d61`):
            // `QIcon(":/TimeLine/resources/Cursor/movable_cursor.svg").pixmap(QSize(21, 21))`,
            // rasterized via Qt SVG Tiny 1.2 (`QSvgRenderer` ignores `<filter>`, so zero drop shadow).
            cursor_movable_horizontal: build_custom_cursor(25.0, 25.0, 21, 21, 12.0, 12.0, ppp, false, OPS_CURSOR_MOVABLE_HORIZONTAL),
            // CapCut 9.9 / Qt `DragCopyCursor` (`VEDataItem.qml` `Drag.supportedActions: Qt.CopyAction`):
            // native Windows `IDC_ARROW` + crisp `9×9` white-filled black-bordered `[+]` copy badge
            // (because `winit` maps `CursorIcon::Copy` to plain `IDC_ARROW` on Windows).
            cursor_drag_copy: build_drag_copy_cursor(ppp),
        }
    }
}

/// Rasterizes a vector cursor SVG into a straight-RGBA OS `CustomCursorImage`,
/// optionally applying CapCut's `filter0_d` (`dx=-0.1, dy=1, stdDeviation=1, alpha=0.42`) drop shadow.
#[allow(clippy::too_many_arguments)]
fn build_custom_cursor(
    vb_w: f32,
    vb_h: f32,
    lw: usize,
    lh: usize,
    hot_x_logical: f32,
    hot_y_logical: f32,
    ppp: f32,
    drop_shadow: bool,
    ops: &[DrawOp],
) -> egui::CustomCursorImage {
    let px_w = phys(lw, ppp).min(64);
    let px_h = phys(lh, ppp).min(64);
    let img = rasterize_linear_rect(vb_w, vb_h, px_w, px_h, ops);
    let mut rgba = Vec::with_capacity(px_w * px_h * 4);

    if !drop_shadow {
        for fg in img.pixels() {
            let fg_a = fg.a() as f32 / 255.0;
            if fg_a <= 1e-4 {
                rgba.extend_from_slice(&[0, 0, 0, 0]);
            } else {
                let r = ((fg.r() as f32 / fg_a).round()).clamp(0.0, 255.0) as u8;
                let g = ((fg.g() as f32 / fg_a).round()).clamp(0.0, 255.0) as u8;
                let b = ((fg.b() as f32 / fg_a).round()).clamp(0.0, 255.0) as u8;
                rgba.extend_from_slice(&[r, g, b, fg.a()]);
            }
        }
    } else {
        let scale = (px_w as f32 / vb_w).max(0.5);

        // Separable Gaussian blur of SourceAlpha matching `filter0_d` (`stdDeviation=1`, `alpha=0.42`).
        let alpha_buf: Vec<f32> = img.pixels().iter().map(|p| p.a() as f32 / 255.0).collect();
        let sigma = (1.0 * scale).max(0.5);
        let radius = (sigma * 3.0).ceil() as isize;
        let mut kernel = Vec::with_capacity((radius * 2 + 1) as usize);
        let mut k_sum = 0.0_f32;
        for k in -radius..=radius {
            let w = (-(k * k) as f32 / (2.0 * sigma * sigma)).exp();
            kernel.push(w);
            k_sum += w;
        }
        for w in &mut kernel {
            *w /= k_sum;
        }

        let mut horiz = vec![0.0_f32; px_w * px_h];
        for y in 0..px_h {
            for x in 0..px_w {
                let mut acc = 0.0_f32;
                for (ki, &kw) in kernel.iter().enumerate() {
                    let sx = x as isize + (ki as isize - radius);
                    if sx >= 0 && sx < px_w as isize {
                        acc += alpha_buf[y * px_w + sx as usize] * kw;
                    }
                }
                horiz[y * px_w + x] = acc;
            }
        }

        let mut blurred = vec![0.0_f32; px_w * px_h];
        for y in 0..px_h {
            for x in 0..px_w {
                let mut acc = 0.0_f32;
                for (ki, &kw) in kernel.iter().enumerate() {
                    let sy = y as isize + (ki as isize - radius);
                    if sy >= 0 && sy < px_h as isize {
                        acc += horiz[sy as usize * px_w + x] * kw;
                    }
                }
                blurred[y * px_w + x] = acc;
            }
        }

        let sample_blurred = |sx: f32, sy: f32| -> f32 {
            let x0 = sx.floor() as isize;
            let y0 = sy.floor() as isize;
            let fx = sx - x0 as f32;
            let fy = sy - y0 as f32;
            let at = |ix: isize, iy: isize| -> f32 {
                if ix >= 0 && ix < px_w as isize && iy >= 0 && iy < px_h as isize {
                    blurred[iy as usize * px_w + ix as usize]
                } else {
                    0.0
                }
            };
            let a00 = at(x0, y0);
            let a10 = at(x0 + 1, y0);
            let a01 = at(x0, y0 + 1);
            let a11 = at(x0 + 1, y0 + 1);
            (a00 * (1.0 - fx) + a10 * fx) * (1.0 - fy) + (a01 * (1.0 - fx) + a11 * fx) * fy
        };

        let dx = -0.1 * scale;
        let dy = 1.0 * scale;
        for y in 0..px_h {
            for x in 0..px_w {
                let fg = img.pixels()[y * px_w + x];
                let fg_a = fg.a() as f32 / 255.0;
                let shad_a = (sample_blurred(x as f32 - dx, y as f32 - dy) * 0.42).clamp(0.0, 1.0);
                let out_a = (fg_a + shad_a * (1.0 - fg_a)).clamp(0.0, 1.0);
                if out_a <= 1e-4 {
                    rgba.extend_from_slice(&[0, 0, 0, 0]);
                } else {
                    // `shadow` is pure black `(0, 0, 0)`, so premultiplied RGB equals `fg` RGB.
                    let r = ((fg.r() as f32 / out_a).round()).clamp(0.0, 255.0) as u8;
                    let g = ((fg.g() as f32 / out_a).round()).clamp(0.0, 255.0) as u8;
                    let b = ((fg.b() as f32 / out_a).round()).clamp(0.0, 255.0) as u8;
                    let a = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
                    rgba.extend_from_slice(&[r, g, b, a]);
                }
            }
        }
    }

    let hot_x = ((hot_x_logical * (px_w as f32 / vb_w)).round() as u16)
        .min(px_w.saturating_sub(1) as u16);
    let hot_y = ((hot_y_logical * (px_h as f32 / vb_h)).round() as u16)
        .min(px_h.saturating_sub(1) as u16);

    egui::CustomCursorImage {
        rgba: Arc::from(rgba),
        size: [px_w as u16, px_h as u16],
        hotspot: [hot_x, hot_y],
    }
}

/// Stamps the crisp Qt/Windows `DragCopyCursor` `[+]` square badge into an RGBA cursor buffer
/// at `(bx, by)` with exact 1px-scaled black outer frame, white interior, and centered black `+`.
fn stamp_drag_copy_plus_badge(rgba: &mut [u8], w: usize, h: usize, arrow_max_x: usize, arrow_max_y: usize) {
    let unit = (h as f32 / 32.0).max(1.0);
    let border = unit.round().max(1.0) as usize;
    let pad = border;
    let arm = (2.0 * unit).round().max(2.0) as usize;
    let thick = border;
    let box_sz = 2 * border + 2 * pad + 2 * arm + thick; // 9 at 32×32, 18 at 64×64
    if box_sz > w || box_sz > h {
        return;
    }
    let gap = border; // 1px transparent row between arrow bottom (y=18) and badge top (y=20)
    let bx = arrow_max_x.min(w - box_sz);
    let by = (arrow_max_y + 1 + gap).min(h - box_sz);
    let plus_min = border + pad;
    let plus_max = box_sz - border - pad;
    let bar_min = plus_min + arm;
    let bar_max = bar_min + thick;

    for ly in 0..box_sz {
        for lx in 0..box_sz {
            let is_border = lx < border || lx >= box_sz - border || ly < border || ly >= box_sz - border;
            let in_h_bar = lx >= plus_min && lx < plus_max && ly >= bar_min && ly < bar_max;
            let in_v_bar = ly >= plus_min && ly < plus_max && lx >= bar_min && lx < bar_max;
            let px = if is_border || in_h_bar || in_v_bar {
                [0x00, 0x00, 0x00, 0xFF]
            } else {
                [0xFF, 0xFF, 0xFF, 0xFF]
            };
            let off = ((by + ly) * w + (bx + lx)) * 4;
            rgba[off..off + 4].copy_from_slice(&px);
        }
    }
}

/// Builds the CapCut 9.9 / Qt `DragCopyCursor`: native Windows `IDC_ARROW` with the exact
/// `9×9` `[+]` copy badge directly beneath the arrow stem (falls back to pure-Rust vector).
fn build_drag_copy_cursor(ppp: f32) -> egui::CustomCursorImage {
    #[cfg(target_os = "windows")]
    if let Some(native) = build_windows_drag_copy_cursor() {
        return native;
    }
    build_custom_cursor(32.0, 32.0, 32, 32, 0.0, 0.0, ppp, false, OPS_CURSOR_DRAG_COPY)
}

#[cfg(target_os = "windows")]
fn build_windows_drag_copy_cursor() -> Option<egui::CustomCursorImage> {
    use std::ffi::c_void;

    #[repr(C)]
    struct IconInfo {
        f_icon: i32,
        x_hotspot: u32,
        y_hotspot: u32,
        hbm_mask: isize,
        hbm_color: isize,
    }

    #[repr(C)]
    struct Bitmap {
        bm_type: i32,
        bm_width: i32,
        bm_height: i32,
        bm_width_bytes: i32,
        bm_planes: u16,
        bm_bits_pixel: u16,
        bm_bits: *mut c_void,
    }

    #[repr(C)]
    struct BitmapInfoHeader {
        bi_size: u32,
        bi_width: i32,
        bi_height: i32,
        bi_planes: u16,
        bi_bit_count: u16,
        bi_compression: u32,
        bi_size_image: u32,
        bi_x_pels_per_meter: i32,
        bi_y_pels_per_meter: i32,
        bi_clr_used: u32,
        bi_clr_important: u32,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn LoadImageW(
            hinst: isize,
            name: *const u16,
            img_type: u32,
            cx: i32,
            cy: i32,
            fu_load: u32,
        ) -> isize;
        fn GetIconInfo(hicon: isize, piconinfo: *mut IconInfo) -> i32;
        fn GetDC(hwnd: isize) -> isize;
        fn ReleaseDC(hwnd: isize, hdc: isize) -> i32;
    }

    #[link(name = "gdi32")]
    unsafe extern "system" {
        fn GetObjectW(h: isize, c: i32, pv: *mut c_void) -> i32;
        fn GetDIBits(
            hdc: isize,
            hbm: isize,
            start: u32,
            c_lines: u32,
            lpv_bits: *mut c_void,
            lpbmi: *mut c_void,
            usage: u32,
        ) -> i32;
        fn DeleteObject(ho: isize) -> i32;
    }

    const IDC_ARROW: usize = 32512;
    const IMAGE_CURSOR: u32 = 2;
    const LR_SHARED: u32 = 0x8000;

    unsafe {
        let hcur = LoadImageW(0, IDC_ARROW as *const u16, IMAGE_CURSOR, 0, 0, LR_SHARED);
        if hcur == 0 {
            return None;
        }
        let mut ii = IconInfo {
            f_icon: 0,
            x_hotspot: 0,
            y_hotspot: 0,
            hbm_mask: 0,
            hbm_color: 0,
        };
        if GetIconInfo(hcur, &mut ii) == 0 {
            return None;
        }
        let mut result = None;
        if ii.hbm_color != 0 {
            let mut bm = std::mem::zeroed::<Bitmap>();
            if GetObjectW(
                ii.hbm_color,
                std::mem::size_of::<Bitmap>() as i32,
                (&mut bm as *mut Bitmap).cast(),
            ) > 0
                && bm.bm_width >= 16
                && bm.bm_height >= 16
                && bm.bm_width <= 64
                && bm.bm_height <= 64
            {
                let w = bm.bm_width as usize;
                let h = bm.bm_height as usize;
                let mut bmi = BitmapInfoHeader {
                    bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                    bi_width: bm.bm_width,
                    bi_height: -bm.bm_height,
                    bi_planes: 1,
                    bi_bit_count: 32,
                    bi_compression: 0,
                    bi_size_image: 0,
                    bi_x_pels_per_meter: 0,
                    bi_y_pels_per_meter: 0,
                    bi_clr_used: 0,
                    bi_clr_important: 0,
                };
                let mut rgba = vec![0u8; w * h * 4];
                let hdc = GetDC(0);
                if hdc != 0 {
                    let lines = GetDIBits(
                        hdc,
                        ii.hbm_color,
                        0,
                        h as u32,
                        rgba.as_mut_ptr().cast(),
                        (&mut bmi as *mut BitmapInfoHeader).cast(),
                        0,
                    );
                    ReleaseDC(0, hdc);
                    if lines > 0 {
                        let mut max_x = 0usize;
                        let mut max_y = 0usize;
                        for y in 0..h {
                            for x in 0..w {
                                let o = (y * w + x) * 4;
                                rgba.swap(o, o + 2); // BGRA -> RGBA
                                if rgba[o + 3] >= 40 {
                                    max_x = max_x.max(x);
                                    max_y = max_y.max(y);
                                }
                            }
                        }
                        if max_x > 0 && max_y > 0 {
                            stamp_drag_copy_plus_badge(&mut rgba, w, h, max_x, max_y);
                            let hx = (ii.x_hotspot as usize).min(w - 1) as u16;
                            let hy = (ii.y_hotspot as usize).min(h - 1) as u16;
                            result = Some(egui::CustomCursorImage {
                                rgba: Arc::from(rgba),
                                size: [w as u16, h as u16],
                                hotspot: [hx, hy],
                            });
                        }
                    }
                }
            }
        }
        if ii.hbm_color != 0 {
            DeleteObject(ii.hbm_color);
        }
        if ii.hbm_mask != 0 {
            DeleteObject(ii.hbm_mask);
        }
        result
    }
}

// CapCut 9.9 REA SVG: `icoRoll-down.svg` (viewBox `0 0 12 8`)
const OPS_MENU_ARROW_DOWN: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M5.8 6C5.6 6 5.5 5.9 5.3 5.8L2.5 3.6C2.1 3.3 2.1 2.7 2.4 2.4C2.7 2 3.2 1.9 3.6 2.2L5.8 4L8 2.2C8.4 1.9 9 2 9.3 2.4C9.6 2.8 9.5 3.3 9.2 3.6L6.4 5.8C6.2 5.9 6 6 5.8 6Z", color: Color32::from_rgb(0x97, 0x97, 0x97) },
];

// CapCut 9.9 REA SVG: `icoRoll-up.svg` (viewBox `0 0 12 8`)
const OPS_MENU_ARROW_UP: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M8.8 6C8.6 6 8.4 5.9 8.2 5.8L6 4L3.8 5.8C3.4 6.1 2.8 6 2.5 5.6C2.2 5.3 2.3 4.7 2.7 4.4L5.5 2.2C5.8 2 6.2 2 6.5 2.2L9.3 4.4C9.7 4.7 9.7 5.2 9.4 5.6C9.3 5.9 9 6 8.8 6Z", color: Color32::from_rgb(0x97, 0x97, 0x97) },
];

// CapCut 9.9 REA SVG: `/FusionUI/res/controls/arrow-right_1.svg` (viewBox `0 0 8 12`, submenu chevron)
const OPS_MENU_SUB_ARROW: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M1.95 9.465C1.598 9.113 1.598 8.543 1.95 8.192L4.14 6L1.95 3.808C1.598 3.457 1.598 2.887 1.95 2.535C2.302 2.184 2.871 2.184 3.223 2.535L6.052 5.364C6.403 5.716 6.403 6.285 6.052 6.637L3.222 9.465C2.871 9.816 2.301 9.816 1.95 9.465Z", color: Color32::from_rgb(0xCC, 0xCC, 0xCC) },
];

// CapCut 9.9 REA SVG: `layout_entry_btn.svg` (viewBox `0 0 20 20` rendered at `22×22` -> exact `18×14` visible)
const OPS_LAYOUT_BTN: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M3.25 11.65L3.25 14.75L12.35 14.75L12.35 11.65L3.25 11.65ZM2 11.65L2 10.35L2 5C2 4.448 2.448 4 3 4L17 4C17.552 4 18 4.448 18 5L18 10.35L18 11.65L18 15C18 15.552 17.552 16 17 16L13.65 16L12.35 16L3 16C2.448 16 2 15.552 2 15L2 11.65ZM16.75 10.35L16.75 5.25L3.25 5.25L3.25 10.35L16.75 10.35ZM16.75 11.65L16.75 14.75L13.65 14.75L13.65 11.65L16.75 11.65Z", color: Color32::from_rgb(0x94, 0x94, 0x94) },
];

// CapCut 9.9 REA SVG: `layout_entry_btn.svg` active `#E0E0E0` state when Layout menu is expanded
const OPS_LAYOUT_BTN_ACTIVE: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M3.25 11.65L3.25 14.75L12.35 14.75L12.35 11.65L3.25 11.65ZM2 11.65L2 10.35L2 5C2 4.448 2.448 4 3 4L17 4C17.552 4 18 4.448 18 5L18 10.35L18 11.65L18 15C18 15.552 17.552 16 17 16L13.65 16L12.35 16L3 16C2.448 16 2 15.552 2 15L2 11.65ZM16.75 10.35L16.75 5.25L3.25 5.25L3.25 10.35L16.75 10.35ZM16.75 11.65L16.75 14.75L13.65 14.75L13.65 11.65L16.75 11.65Z", color: Color32::from_rgb(0xE0, 0xE0, 0xE0) },
];

// CapCut 9.9 REA SVG: `/HomeScene/resources/arrow_down.svg` (viewBox `0 0 14 8`, `sourceSize: 12×7`, `#979797`, stroke `1.75`)
const OPS_LAYOUT_ARROW_DOWN: &[DrawOp] = &[
    DrawOp::Stroke { path: "M4.066 2.35L6.839 4.538L9.612 2.35", width: 1.750, color: Color32::from_rgb(0x97, 0x97, 0x97) },
];

// CapCut 9.9 REA SVG: `/HomeScene/resources/arrow_up.svg` (viewBox `0 0 14 8`, `sourceSize: 12×7`, `#979797` matching CapCut open Layout menu)
const OPS_LAYOUT_ARROW_UP: &[DrawOp] = &[
    DrawOp::Stroke { path: "M4.066 4.85L6.839 2.662L9.612 4.85", width: 1.750, color: Color32::from_rgb(0x97, 0x97, 0x97) },
];

// CapCut 9.9 REA SVG: `checkedMenuItem.svg` from `FusionUI.dll` (viewBox `0 0 28 28`, `#00C1CD`)
const OPS_MENU_CHECK_CYAN: &[DrawOp] = &[
    DrawOp::Stroke { path: "M17.712 11.652L12.939 16.425L10.288 13.773", width: 1.500, color: Color32::from_rgb(0x00, 0xC1, 0xCD) },
];

// CapCut 9.9 REA SVG: `btn_help.svg` (viewBox `0 0 20 20` rendered at `22×22` -> exact `18×14` visible)
const OPS_SHORTCUT_KEYBOARD: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M3.25 14.75L3.25 5.25L16.75 5.25L16.75 14.75L3.25 14.75ZM2 5C2 4.448 2.448 4 3 4L17 4C17.552 4 18 4.448 18 5L18 15C18 15.552 17.552 16 17 16L3 16C2.448 16 2 15.552 2 15L2 5ZM15 8.019L15 9.319L10.5 9.319L10.5 8.019L15 8.019ZM7.5 8.019L9 8.019L9 9.319L7.5 9.319L7.5 8.019ZM5 8.019L6.25 8.019L6.25 9.319L5 9.319L5 8.019ZM5 11.669L15 11.669L15 12.969L5 12.969L5 11.669Z", color: Color32::from_rgb(0x94, 0x94, 0x94) },
];

// CapCut 9.9 REA SVG: `svip_text_subscribed_tag.svg` (viewBox `0 0 34 14` — exact Pro diamond + checkmark + geometric "Pro" glyph lockup)
const OPS_PRO_DIAMOND: &[DrawOp] = &[
    DrawOp::FillMultiLinearGradient { path: "M10.578 2.625C10.7 2.625 10.812 2.688 10.876 2.791L12.541 5.478C12.627 5.617 12.606 5.796 12.49 5.911L12.47 5.931C12.441 5.96 12.406 5.983 12.369 6.003C12.353 6.012 12.336 6.021 12.32 6.03C11.048 6.788 10.017 7.672 9.3 8.371C9.178 8.491 8.987 8.508 8.847 8.409L8.346 8.054C7.873 7.719 7.228 7.774 6.818 8.183C6.375 8.626 6.35 9.336 6.762 9.809C6.914 9.983 7.138 10.242 7.388 10.537C7.506 10.675 7.496 10.881 7.368 11.009L7.247 11.129C7.11 11.265 6.889 11.265 6.753 11.129L1.509 5.911C1.394 5.796 1.373 5.617 1.459 5.478L3.124 2.791C3.188 2.688 3.3 2.625 3.421 2.625L10.578 2.625ZM8.54 9.264C8.718 9.389 8.739 9.644 8.585 9.797L8.346 10.036C8.277 10.104 8.164 10.099 8.101 10.025C7.966 9.865 7.838 9.715 7.723 9.582C7.629 9.472 7.543 9.373 7.471 9.29L7.422 9.234C7.312 9.108 7.319 8.92 7.436 8.802C7.545 8.694 7.715 8.68 7.84 8.768L8.54 9.264Z", x0: 10.934, y0: 2.502, x1: 6.507, y1: 14.305, stops: &[(0.0000, [0xA8, 0x75, 0xFF, 0xFF]), (1.0000, [0x6D, 0x8C, 0xFF, 0xFF])] },
    DrawOp::FillNonZero { path: "M7.551 5.192C8.52 5.192 9.494 6.184 9.494 7.107C9.494 6.189 10.47 5.192 11.419 5.192C10.47 5.192 9.494 4.218 9.494 3.257C9.494 4.218 8.53 5.192 7.551 5.192Z", color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
    DrawOp::FillNonZero { path: "M13.017 6.868C12.978 6.768 12.86 6.727 12.768 6.782C11.049 7.806 9.787 9.082 9.205 9.734L7.84 8.768C7.716 8.679 7.545 8.694 7.437 8.802C7.319 8.919 7.312 9.108 7.422 9.233C7.758 9.619 8.465 10.438 9.015 11.141C9.163 11.33 9.455 11.325 9.594 11.128C10.432 9.939 11.362 8.779 13.002 7.113C13.05 7.064 13.066 6.99 13.04 6.925L13.017 6.868Z", color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
    DrawOp::FillNonZero { path: "M25.768 4.8C26.094 4.614 26.465 4.521 26.882 4.521L26.882 6.266C26.882 6.266 24.978 6.111 24.978 7.714L24.978 10.895L23.41 10.895L23.41 4.522L24.978 4.522L24.978 5.571C25.18 5.244 25.443 4.987 25.768 4.801L25.768 4.8Z", color: Color32::from_rgb(0xFA, 0xFB, 0xFF) },
    DrawOp::FillNonZero { path: "M29.078 10.592C28.599 10.319 28.225 9.934 27.952 9.435C27.679 8.937 27.543 8.361 27.543 7.708C27.543 7.056 27.683 6.481 27.963 5.982C28.243 5.483 28.626 5.097 29.11 4.825C29.596 4.552 30.137 4.417 30.734 4.417C31.331 4.417 31.872 4.553 32.358 4.825C32.844 5.097 33.225 5.482 33.505 5.982C33.785 6.481 33.925 7.056 33.925 7.708C33.925 8.361 33.781 8.936 33.494 9.435C33.206 9.934 32.818 10.319 32.33 10.592C31.841 10.865 31.293 11 30.689 11C30.085 11 29.554 10.864 29.077 10.592L29.078 10.592ZM31.491 9.383C31.741 9.242 31.941 9.029 32.09 8.745C32.239 8.46 32.315 8.115 32.315 7.709C32.315 7.103 32.16 6.637 31.85 6.311C31.54 5.985 31.161 5.822 30.713 5.822C30.265 5.822 29.89 5.986 29.587 6.311C29.285 6.637 29.134 7.103 29.134 7.709C29.134 8.316 29.281 8.781 29.577 9.108C29.872 9.434 30.243 9.596 30.691 9.596C30.974 9.596 31.242 9.525 31.491 9.383Z", color: Color32::from_rgb(0xFA, 0xFB, 0xFF) },
    DrawOp::FillEvenOdd { path: "M19.986 3L16 3L16 10.895L17.673 10.895L17.673 7.93L19.986 7.93C21.346 7.93 22.451 6.825 22.451 5.465C22.451 4.106 21.346 3 19.986 3ZM19.671 6.567L17.673 6.567L17.673 4.364L19.671 4.364C20.279 4.364 20.773 4.858 20.773 5.465C20.773 6.072 20.279 6.567 19.671 6.567Z", color: Color32::from_rgb(0xFA, 0xFB, 0xFF) },
];

// CapCut 9.9 REA SVG: `svip_credits_white.svg` (viewBox `0 0 8 8` — pure crisp white star, no dark outline halo)
const OPS_CREDITS_STAR: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M3.801 1.139C3.869 0.954 4.131 0.954 4.199 1.139L4.511 1.982C4.77 2.68 5.32 3.23 6.018 3.489L6.861 3.801C7.046 3.869 7.046 4.131 6.861 4.199L6.018 4.511C5.32 4.77 4.77 5.32 4.511 6.018L4.199 6.861C4.131 7.046 3.869 7.046 3.801 6.861L3.489 6.018C3.23 5.32 2.68 4.77 1.982 4.511L1.139 4.199C0.954 4.131 0.954 3.869 1.139 3.801L1.982 3.489C2.68 3.23 3.23 2.68 3.489 1.982L3.801 1.139Z", color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
];

// CapCut 9.9 REA SVG: `icon_review_button.svg` (viewBox `0 0 20 20`)
const OPS_SHARE: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M3.25 5.25L3.25 14.75L9 14.75L9 16L3 16C2.448 16 2 15.552 2 15L2 5C2 4.448 2.448 4 3 4L17 4C17.552 4 18 4.448 18 5L18 9L16.75 9L16.75 5.25L3.25 5.25ZM11.8 9.521L9.731 8.084C9.422 7.87 9 8.09 9 8.466L9 11.34C9 11.716 9.422 11.937 9.731 11.722L11.8 10.285C12.067 10.1 12.067 9.706 11.8 9.521ZM18.109 11.54C18.363 11.794 18.363 12.206 18.109 12.46L14.47 16.099C14.348 16.221 14.182 16.289 14.01 16.289C13.838 16.289 13.672 16.221 13.55 16.099L11.54 14.089C11.287 13.835 11.287 13.424 11.54 13.17C11.794 12.916 12.206 12.916 12.46 13.17L14.01 14.72L17.189 11.54C17.443 11.287 17.855 11.287 18.109 11.54Z", color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
];

// CapCut 9.9 REA SVG: `btn_export.svg` (viewBox `0 0 20 20`)
const OPS_EXPORT: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M8.128 6.128L9.35 4.905L9.35 12.684C9.35 13.043 9.641 13.334 10 13.334C10.359 13.334 10.65 13.043 10.65 12.684L10.65 4.905L11.872 6.128L12.792 5.208L10.46 2.876C10.206 2.622 9.794 2.622 9.54 2.876L7.208 5.208L8.128 6.128ZM5 7L7 7L7 8.3L5.3 8.3L5.3 15.7L14.7 15.7L14.7 8.3L13 8.3L13 7L15 7C15.552 7 16 7.448 16 8L16 16C16 16.552 15.552 17 15 17L5 17C4.448 17 4 16.552 4 16L4 8C4 7.448 4.448 7 5 7Z", color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
];

// CapCut 9.9 REA SVG: `newTabVideo.svg` (viewBox `0 0 20 20`)
const OPS_TAB_MEDIA: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M3.333 4.583L16.667 4.583C16.897 4.583 17.083 4.77 17.083 5L17.083 15C17.083 15.23 16.897 15.417 16.667 15.417L3.333 15.417C3.103 15.417 2.917 15.23 2.917 15L2.917 5C2.917 4.77 3.103 4.583 3.333 4.583ZM1.667 5C1.667 4.08 2.413 3.333 3.333 3.333L16.667 3.333C17.587 3.333 18.333 4.08 18.333 5L18.333 15C18.333 15.921 17.587 16.667 16.667 16.667L3.333 16.667C2.413 16.667 1.667 15.921 1.667 15L1.667 5ZM12.453 10.514C12.846 10.284 12.846 9.716 12.453 9.486L9.228 7.605C8.831 7.374 8.333 7.66 8.333 8.119L8.333 11.881C8.333 12.34 8.831 12.626 9.228 12.395L12.453 10.514Z", color: Color32::from_rgb(0x09, 0x0C, 0x14) },
    DrawOp::FillEvenOdd { path: "M3.333 4.583L16.667 4.583C16.897 4.583 17.083 4.77 17.083 5L17.083 15C17.083 15.23 16.897 15.417 16.667 15.417L3.333 15.417C3.103 15.417 2.917 15.23 2.917 15L2.917 5C2.917 4.77 3.103 4.583 3.333 4.583ZM1.667 5C1.667 4.08 2.413 3.333 3.333 3.333L16.667 3.333C17.587 3.333 18.333 4.08 18.333 5L18.333 15C18.333 15.921 17.587 16.667 16.667 16.667L3.333 16.667C2.413 16.667 1.667 15.921 1.667 15L1.667 5ZM12.453 10.514C12.846 10.284 12.846 9.716 12.453 9.486L9.228 7.605C8.831 7.374 8.333 7.66 8.333 8.119L8.333 11.881C8.333 12.34 8.831 12.626 9.228 12.395L12.453 10.514Z", color: Color32::from_rgb(0xE5, 0xE5, 0xE5) },
];

// CapCut 9.9 REA SVG: `newTabVideo-selected.svg` (viewBox `0 0 20 20`)
const OPS_TAB_MEDIA_SEL: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M3.333 3.333C2.413 3.333 1.667 4.08 1.667 5L1.667 15C1.667 15.921 2.413 16.667 3.333 16.667L16.667 16.667C17.587 16.667 18.333 15.921 18.333 15L18.333 5C18.333 4.08 17.587 3.333 16.667 3.333L3.333 3.333ZM12.453 10.514C12.846 10.284 12.846 9.716 12.453 9.486L9.228 7.605C8.831 7.374 8.333 7.66 8.333 8.119L8.333 11.881C8.333 12.34 8.831 12.626 9.228 12.395L12.453 10.514Z", color: Color32::from_rgb(0x09, 0x0C, 0x14) },
    DrawOp::FillEvenOdd { path: "M3.333 3.333C2.413 3.333 1.667 4.08 1.667 5L1.667 15C1.667 15.921 2.413 16.667 3.333 16.667L16.666 16.667C17.587 16.667 18.333 15.921 18.333 15L18.333 5C18.333 4.08 17.587 3.333 16.666 3.333L3.333 3.333ZM12.453 10.514C12.846 10.284 12.846 9.716 12.453 9.486L9.228 7.605C8.831 7.374 8.333 7.66 8.333 8.119L8.333 11.881C8.333 12.34 8.831 12.626 9.228 12.395L12.453 10.514Z", color: Color32::from_rgb(0x00, 0xC1, 0xCD) },
];

// CapCut 9.9 REA SVG: `newTabAudio.svg` (viewBox `0 0 21 20`)
const OPS_TAB_AUDIO: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M2.2 10C2.2 5.582 5.782 2 10.2 2L10.2 3.25C6.472 3.25 3.45 6.272 3.45 10C3.45 13.728 6.472 16.75 10.2 16.75C13.928 16.75 16.95 13.728 16.95 10C16.95 8.949 16.71 7.955 16.282 7.068L17.367 6.442C17.9 7.513 18.2 8.722 18.2 10C18.2 14.418 14.618 18 10.2 18C5.782 18 2.2 14.418 2.2 10ZM16.514 5.087C15.362 3.609 13.704 2.547 11.8 2.16L11.8 3.265L11.8 3.265L11.8 7.702C11.346 7.385 10.795 7.2 10.2 7.2C8.654 7.2 7.4 8.454 7.4 10C7.4 11.546 8.654 12.8 10.2 12.8C11.746 12.8 13 11.546 13 10C13 9.99 13 9.979 13 9.969L13 3.856C13.943 4.287 14.769 4.928 15.419 5.719L16.514 5.087ZM10.2 11.55C11.056 11.55 11.75 10.856 11.75 10C11.75 9.144 11.056 8.45 10.2 8.45C9.344 8.45 8.65 9.144 8.65 10C8.65 10.856 9.344 11.55 10.2 11.55Z", color: Color32::from_rgb(0xE5, 0xE5, 0xE5) },
];

// CapCut 9.9 REA SVG: `newTabAudio-selected.svg` (viewBox `0 0 21 20`)
const OPS_TAB_AUDIO_SEL: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M15.586 7.356C15.979 8.154 16.2 9.053 16.2 10.003C16.2 13.319 13.513 16.006 10.2 16.006C6.887 16.006 4.2 13.319 4.2 10.003C4.2 6.687 6.887 4 10.2 4C10.236 4 10.271 4 10.307 4.001L10.307 2.001C10.271 2 10.236 2 10.2 2C5.782 2 2.2 5.583 2.2 10.003C2.2 11.661 2.704 13.2 3.566 14.478C4.388 15.694 5.535 16.673 6.883 17.288C7.893 17.749 9.017 18.006 10.2 18.006C14.618 18.006 18.2 14.423 18.2 10.003C18.2 8.88 17.969 7.811 17.551 6.841L17.551 6.841C17.48 6.676 17.403 6.513 17.322 6.354L15.586 7.356ZM11.807 2.161C13.708 2.549 15.364 3.612 16.514 5.088L14.76 6.101C14.282 5.543 13.704 5.073 13.053 4.721L13.053 9.72C13.054 9.741 13.054 9.762 13.054 9.784C13.054 9.805 13.054 9.827 13.053 9.848L13.053 10.003L13.045 10.003C12.933 11.306 11.841 12.329 10.51 12.329C9.105 12.329 7.966 11.189 7.966 9.784C7.966 8.378 9.105 7.239 10.51 7.239C10.983 7.239 11.426 7.368 11.805 7.593L11.805 3.284L11.807 3.284L11.807 2.161Z", color: Color32::from_rgb(0x00, 0xC1, 0xCD) },
];

// CapCut 9.9 REA SVG: `newTabText.svg` (viewBox `0 0 21 20`)
const OPS_TAB_TEXT: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M2.318 4.167C2.318 3.937 2.505 3.75 2.735 3.75L6.693 3.75L7.943 3.75L11.902 3.75C12.132 3.75 12.318 3.937 12.318 4.167L12.318 5.833C12.318 6.063 12.132 6.25 11.902 6.25L11.478 6.25C11.313 6.25 11.164 6.153 11.097 6.003L10.652 5L7.943 5L7.943 15L8.902 15C9.132 15 9.318 15.187 9.318 15.417L9.318 15.833C9.318 16.064 9.132 16.25 8.902 16.25L5.735 16.25C5.505 16.25 5.318 16.064 5.318 15.833L5.318 15.417C5.318 15.187 5.505 15 5.735 15L6.693 15L6.693 5L3.985 5L3.527 6.006C3.46 6.155 3.311 6.25 3.148 6.25L2.735 6.25C2.505 6.25 2.318 6.063 2.318 5.833L2.318 4.167ZM14.482 4.583C14.482 4.813 14.668 5 14.898 5L15.857 5L15.857 15L14.898 15C14.668 15 14.482 15.187 14.482 15.417L14.482 15.833C14.482 16.064 14.668 16.25 14.898 16.25L18.065 16.25C18.295 16.25 18.482 16.064 18.482 15.833L18.482 15.417C18.482 15.187 18.295 15 18.065 15L17.107 15L17.107 5L18.065 5C18.295 5 18.482 4.813 18.482 4.583L18.482 4.167C18.482 3.937 18.295 3.75 18.065 3.75L14.898 3.75C14.668 3.75 14.482 3.937 14.482 4.167L14.482 4.583Z", color: Color32::from_rgb(0xD9, 0xD9, 0xD9) },
];

// CapCut 9.9 REA SVG: `newTabText-selected.svg` (viewBox `0 0 21 20`)
const OPS_TAB_TEXT_SEL: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M1.95 3.417C1.95 3.187 2.137 3 2.367 3L6.2 3L8.4 3L12.232 3C12.462 3 12.649 3.187 12.649 3.417L12.649 5.583C12.649 5.813 12.462 6 12.232 6L11.697 6C11.55 6 11.414 5.923 11.339 5.797L10.866 5.003L8.4 5.003L8.4 15L9.383 15C9.613 15 9.8 15.187 9.8 15.417L9.8 16.583C9.8 16.814 9.613 17 9.383 17L5.216 17C4.986 17 4.8 16.814 4.8 16.583L4.8 15.417C4.8 15.187 4.986 15 5.216 15L6.2 15L6.2 5.003L3.733 5.003L3.246 5.8C3.171 5.924 3.036 6 2.891 6L2.367 6C2.137 6 1.95 5.813 1.95 5.583L1.95 3.417ZM14.349 4.625C14.349 4.855 14.536 5.042 14.766 5.042L15.599 5.042L15.599 15L14.766 15C14.536 15 14.349 15.187 14.349 15.417L14.349 16.583C14.349 16.813 14.536 17 14.766 17L18.432 17C18.663 17 18.849 16.813 18.849 16.583L18.849 15.417C18.849 15.187 18.663 15 18.432 15L17.599 15L17.599 5.042L18.433 5.042C18.663 5.042 18.849 4.855 18.849 4.625L18.849 3.458C18.849 3.228 18.663 3.042 18.433 3.042L14.766 3.042C14.536 3.042 14.349 3.228 14.349 3.458L14.349 4.625Z", color: Color32::from_rgb(0x00, 0xC1, 0xCD) },
];

// CapCut 9.9 REA SVG: `newTabSticker.svg` (viewBox `0 0 21 20`)
const OPS_TAB_STICKERS: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M17.176 8.504C16.747 8.663 16.284 8.75 15.8 8.75C13.618 8.75 11.85 6.982 11.85 4.8C11.85 4.316 11.937 3.853 12.096 3.424L17.176 8.504ZM11.393 2.039C11.393 2.039 11.393 2.039 11.393 2.039C11.857 2.085 12.31 2.17 12.748 2.292C12.746 2.295 12.743 2.298 12.741 2.301L18.299 7.859C18.302 7.857 18.305 7.854 18.308 7.852C18.43 8.289 18.515 8.742 18.561 9.207C18.561 9.207 18.561 9.207 18.561 9.207C18.587 9.468 18.6 9.732 18.6 10C18.6 14.418 15.018 18 10.6 18C6.182 18 2.6 14.418 2.6 10C2.6 5.582 6.182 2 10.6 2C10.867 2 11.132 2.013 11.393 2.039ZM10.834 3.254C10.682 3.742 10.6 4.262 10.6 4.8C10.6 7.672 12.928 10 15.8 10C16.338 10 16.858 9.918 17.346 9.766C17.349 9.844 17.35 9.922 17.35 10C17.35 13.728 14.328 16.75 10.6 16.75C6.872 16.75 3.85 13.728 3.85 10C3.85 6.272 6.872 3.25 10.6 3.25C10.678 3.25 10.756 3.251 10.834 3.254Z", color: Color32::from_rgb(0xE5, 0xE5, 0xE5) },
];

// CapCut 9.9 REA SVG: `newTabSticker-selected.svg` (viewBox `0 0 21 20`)
const OPS_TAB_STICKERS_SEL: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M18.314 7.875L18.314 7.875C18.5 8.551 18.6 9.264 18.6 10C18.6 14.418 15.018 18 10.6 18C6.182 18 2.6 14.418 2.6 10C2.6 5.582 6.182 2 10.6 2C10.867 2 11.132 2.013 11.393 2.039C10.89 2.839 10.6 3.786 10.6 4.8C10.6 7.672 12.928 10 15.8 10C16.814 10 17.761 9.709 18.561 9.207C18.516 8.751 18.433 8.305 18.314 7.875ZM18.299 7.859C17.618 8.416 16.748 8.75 15.8 8.75C13.618 8.75 11.85 6.981 11.85 4.8C11.85 3.852 12.184 2.982 12.741 2.301L18.299 7.859Z", color: Color32::from_rgb(0x00, 0xC1, 0xCD) },
];

// CapCut 9.9 REA SVG: `newTabEffect.svg` (viewBox `0 0 21 20`)
const OPS_TAB_EFFECTS: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M9.259 5.631L9.81 5.785L10.287 5.468L13.68 3.215L13.851 7.284L13.875 7.856L14.323 8.211L17.515 10.742L13.697 12.162L13.161 12.361L12.962 12.898L11.542 16.715L9.011 13.523L8.656 13.075L8.084 13.051L4.015 12.88L6.268 9.487L6.585 9.01L6.431 8.459L5.336 4.536L9.259 5.631ZM2.618 12.723L5.227 8.795L3.959 4.253C3.773 3.587 4.387 2.974 5.053 3.159L9.595 4.427L13.524 1.818C14.1 1.435 14.873 1.829 14.902 2.52L15.1 7.232L18.795 10.161C19.337 10.591 19.201 11.448 18.553 11.689L14.133 13.334L12.489 17.753C12.248 18.401 11.391 18.537 10.961 17.995L8.032 14.3L3.32 14.102C2.629 14.073 2.235 13.3 2.618 12.723ZM16.204 14.489C16.048 14.332 15.795 14.332 15.639 14.489L15.32 14.807C15.164 14.963 15.164 15.216 15.32 15.372L17.361 17.413C17.517 17.569 17.77 17.569 17.927 17.413L18.245 17.095C18.401 16.939 18.401 16.685 18.245 16.529L16.204 14.489Z", color: Color32::from_rgb(0xE5, 0xE5, 0xE5) },
];

// CapCut 9.9 REA SVG: `newTabEffect-selected.svg` (viewBox `0 0 21 20`)
const OPS_TAB_EFFECTS_SEL: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M2.618 12.723L5.227 8.795L3.959 4.253C3.773 3.587 4.387 2.974 5.053 3.159L9.595 4.427L13.523 1.818C14.099 1.435 14.873 1.829 14.902 2.52L15.1 7.232L18.795 10.161C19.337 10.591 19.201 11.448 18.553 11.689L14.133 13.334L12.489 17.753C12.248 18.401 11.391 18.537 10.961 17.995L8.031 14.3L3.32 14.102C2.629 14.073 2.235 13.3 2.618 12.723Z", color: Color32::from_rgb(0x00, 0xC1, 0xCD) },
    DrawOp::FillNonZero { path: "M15.638 14.489L15.32 14.807C15.164 14.963 15.164 15.216 15.32 15.372L17.361 17.413C17.517 17.569 17.77 17.569 17.926 17.413L18.245 17.095C18.401 16.939 18.401 16.685 18.245 16.529L16.204 14.489C16.048 14.332 15.795 14.332 15.638 14.489Z", color: Color32::from_rgb(0x00, 0xC1, 0xCD) },
];

// CapCut 9.9 REA SVG: `newTabTransition.svg` (viewBox `0 0 20 20`)
const OPS_TAB_TRANSITIONS: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M2.5 3.871C2.5 3.135 3.384 2.76 3.912 3.272L8.913 8.109L8.039 8.943L3.654 4.701L3.654 15.299L9.131 10L9.13 9.998L11.397 7.834L11.389 7.817L16.087 3.272C16.616 2.76 17.5 3.135 17.5 3.871L17.5 16.129C17.5 16.865 16.616 17.24 16.087 16.728L11.087 11.891L11.957 11.053L16.346 15.299L16.346 4.701L11.179 9.699L9.3 11.509L9.302 11.515L3.912 16.728C3.384 17.24 2.5 16.865 2.5 16.129L2.5 3.871Z", color: Color32::from_rgb(0xE5, 0xE5, 0xE5) },
];

// CapCut 9.9 REA SVG: `newTabTransition-selected.svg` (viewBox `0 0 20 20`)
const OPS_TAB_TRANSITIONS_SEL: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M3.912 3.272L9.043 8.234L3.857 13.23L3.857 15.073L9.998 9.158L10 9.16L11.018 8.176L11.275 7.928L11.274 7.927L16.087 3.272C16.616 2.76 17.5 3.135 17.5 3.871L17.5 16.129C17.5 16.865 16.616 17.24 16.087 16.728L10.952 11.761L16.143 6.761L16.143 4.918L9.3 11.509L9.302 11.515L3.912 16.728C3.384 17.24 2.5 16.865 2.5 16.129L2.5 3.871C2.5 3.135 3.384 2.76 3.912 3.272Z", color: Color32::from_rgb(0x00, 0xC1, 0xCD) },
];

// CapCut 9.9 REA SVG: `newTabCaption.svg` (viewBox `0 0 21 20`)
const OPS_TAB_CAPTIONS: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M3.116 4.583L3.116 15.417L17.283 15.417L17.283 4.583L3.116 4.583ZM2.7 3.333C2.239 3.333 1.866 3.706 1.866 4.167L1.866 15.833C1.866 16.294 2.239 16.667 2.7 16.667L17.7 16.667C18.16 16.667 18.533 16.294 18.533 15.833L18.533 4.167C18.533 3.706 18.16 3.333 17.7 3.333L2.7 3.333ZM6.136 12.536L4.376 12.536L4.376 13.745L16.023 13.745L16.023 12.536L7.353 12.536L7.353 13.745L6.136 13.745L6.136 12.536ZM16.023 10.117L14.207 10.117L14.207 11.326L12.989 11.326L12.989 10.117L4.376 10.117L4.376 11.326L16.023 11.326L16.023 10.117Z", color: Color32::from_rgb(0xE5, 0xE5, 0xE5) },
    DrawOp::FillNonZero { path: "M6.136 12.536L4.376 12.536L4.376 13.745L16.023 13.745L16.023 12.536L7.353 12.536L7.353 13.745L6.136 13.745L6.136 12.536Z", color: Color32::from_rgb(0xE5, 0xE5, 0xE5) },
    DrawOp::FillNonZero { path: "M16.023 10.117L14.207 10.117L14.207 11.326L12.989 11.326L12.989 10.117L4.376 10.117L4.376 11.326L16.023 11.326L16.023 10.117Z", color: Color32::from_rgb(0xE5, 0xE5, 0xE5) },
    DrawOp::FillEvenOdd { path: "M2.7 3.333C2.239 3.333 1.866 3.706 1.866 4.167L1.866 15.833C1.866 16.294 2.239 16.667 2.7 16.667L17.7 16.667C18.16 16.667 18.533 16.294 18.533 15.833L18.533 4.167C18.533 3.706 18.16 3.333 17.7 3.333L2.7 3.333ZM3.116 4.583L3.116 15.417L17.283 15.417L17.283 4.583L3.116 4.583Z", color: Color32::from_rgb(0xE5, 0xE5, 0xE5) },
];

// CapCut 9.9 REA SVG: `newTabCaption-selected.svg` (viewBox `0 0 21 20`)
const OPS_TAB_CAPTIONS_SEL: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M2.7 3.333C2.239 3.333 1.866 3.706 1.866 4.167L1.866 15.833C1.866 16.294 2.239 16.667 2.7 16.667L17.7 16.667C18.16 16.667 18.533 16.294 18.533 15.833L18.533 4.167C18.533 3.706 18.16 3.333 17.7 3.333L2.7 3.333ZM6.136 12.536L4.376 12.536L4.376 13.745L16.023 13.745L16.023 12.536L7.353 12.536L7.353 13.745L6.136 13.745L6.136 12.536ZM16.023 10.117L14.207 10.117L14.207 11.326L12.989 11.326L12.989 10.117L4.376 10.117L4.376 11.326L16.023 11.326L16.023 10.117Z", color: Color32::from_rgb(0x00, 0xC1, 0xCD) },
];

// CapCut 9.9 REA SVG: `newTabFilter.svg` (viewBox `0 0 21 20`)
const OPS_TAB_FILTERS: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M12.106 10.158C13.307 9.654 14.15 8.467 14.15 7.083C14.15 5.242 12.657 3.75 10.816 3.75C8.978 3.75 7.487 5.238 7.483 7.076L6.233 7.076C6.237 4.548 8.288 2.5 10.816 2.5C13.348 2.5 15.4 4.552 15.4 7.083C15.4 8.964 14.267 10.58 12.646 11.287L12.106 10.158ZM15.721 10.241C16.538 10.848 17.067 11.821 17.067 12.917C17.067 14.758 15.574 16.25 13.733 16.25C11.892 16.25 10.4 14.758 10.4 12.917C10.4 12.739 10.414 12.564 10.441 12.394L9.229 12.062C9.177 12.339 9.15 12.624 9.15 12.917C9.15 15.448 11.202 17.5 13.733 17.5C16.265 17.5 18.317 15.448 18.317 12.917C18.317 11.357 17.537 9.978 16.346 9.151L15.721 10.241ZM7.066 16.124C7.639 16.124 8.175 15.983 8.643 15.736L9.263 16.822C8.611 17.174 7.862 17.374 7.066 17.374C4.535 17.374 2.483 15.35 2.483 12.854C2.483 10.357 4.535 8.333 7.066 8.333C7.872 8.333 8.629 8.538 9.287 8.898L8.578 9.938C8.126 9.711 7.613 9.583 7.066 9.583C5.209 9.583 3.733 11.064 3.733 12.854C3.733 14.643 5.209 16.124 7.066 16.124Z", color: Color32::from_rgb(0xE5, 0xE5, 0xE5) },
    DrawOp::FillEvenOdd { path: "M12.106 10.158C13.307 9.654 14.15 8.467 14.15 7.083C14.15 5.242 12.657 3.75 10.816 3.75C8.978 3.75 7.487 5.238 7.483 7.076L6.233 7.076C6.237 4.548 8.288 2.5 10.816 2.5C13.348 2.5 15.4 4.552 15.4 7.083C15.4 8.964 14.267 10.58 12.646 11.287L12.106 10.158ZM15.721 10.241C16.538 10.848 17.067 11.821 17.067 12.917C17.067 14.758 15.574 16.25 13.733 16.25C11.892 16.25 10.4 14.758 10.4 12.917C10.4 12.739 10.414 12.564 10.441 12.394L9.229 12.062C9.177 12.339 9.15 12.624 9.15 12.917C9.15 15.448 11.202 17.5 13.733 17.5C16.265 17.5 18.317 15.448 18.317 12.917C18.317 11.357 17.537 9.978 16.346 9.151L15.721 10.241ZM7.066 16.124C7.639 16.124 8.175 15.983 8.643 15.736L9.263 16.822C8.611 17.174 7.862 17.374 7.066 17.374C4.535 17.374 2.483 15.35 2.483 12.854C2.483 10.357 4.535 8.333 7.066 8.333C7.872 8.333 8.629 8.538 9.287 8.898L8.578 9.938C8.126 9.711 7.613 9.583 7.066 9.583C5.209 9.583 3.733 11.064 3.733 12.854C3.733 14.643 5.209 16.124 7.066 16.124Z", color: Color32::from_rgb(0xE5, 0xE5, 0xE5) },
];

// CapCut 9.9 REA SVG: `newTabFilter-selected.svg` (viewBox `0 0 21 20`)
const OPS_TAB_FILTERS_SEL: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M12.462 11.362C14.18 10.701 15.4 9.034 15.4 7.083C15.4 4.552 13.348 2.5 10.816 2.5C8.285 2.5 6.233 4.552 6.233 7.083C6.233 7.121 6.233 7.158 6.234 7.195C7.222 7.026 8.401 7.192 9.532 7.732C11.258 8.557 12.375 10.015 12.462 11.362ZM9.293 11.775C11.209 13.03 13.8 12.66 15.275 10.846C15.721 10.299 16.017 9.678 16.169 9.033C17.459 9.844 18.316 11.28 18.316 12.917C18.316 15.448 16.264 17.5 13.733 17.5C11.202 17.5 9.15 15.448 9.15 12.917C9.15 12.523 9.199 12.14 9.293 11.775ZM7.907 12.854C7.907 11.213 8.52 9.777 9.438 8.985C8.746 8.571 7.934 8.333 7.066 8.333C4.535 8.333 2.483 10.357 2.483 12.854C2.483 15.35 4.535 17.374 7.066 17.374C7.934 17.374 8.746 17.136 9.438 16.723C8.52 15.93 7.907 14.494 7.907 12.854Z", color: Color32::from_rgb(0x00, 0xC1, 0xCD) },
];

// CapCut 9.9 REA SVG: `newTabAdjust.svg` (viewBox `0 0 21 20`)
const OPS_TAB_ADJUST: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M12.892 7.5C11.856 7.5 11.017 6.661 11.017 5.625C11.017 4.59 11.856 3.75 12.892 3.75C13.92 3.75 14.756 4.579 14.766 5.605L14.766 5.645C14.756 6.671 13.92 7.5 12.892 7.5ZM12.892 2.5C14.476 2.5 15.785 3.679 15.989 5.208L18.1 5.208L18.1 6.458L15.904 6.458C15.54 7.78 14.329 8.75 12.892 8.75C11.454 8.75 10.243 7.78 9.879 6.458L3.1 6.458L3.1 5.208L9.794 5.208C9.998 3.679 11.307 2.5 12.892 2.5ZM8.308 16.25C9.343 16.25 10.183 15.411 10.183 14.375C10.183 13.339 9.343 12.5 8.308 12.5C7.279 12.5 6.443 13.329 6.433 14.355L6.433 14.395C6.443 15.421 7.279 16.25 8.308 16.25ZM8.308 11.25C6.723 11.25 5.414 12.429 5.21 13.958L3.1 13.958L3.1 15.208L5.295 15.208C5.66 16.53 6.871 17.5 8.308 17.5C9.745 17.5 10.956 16.53 11.32 15.208L18.1 15.208L18.1 13.958L11.405 13.958C11.202 12.429 9.892 11.25 8.308 11.25Z", color: Color32::from_rgb(0xE5, 0xE5, 0xE5) },
];

// CapCut 9.9 REA SVG: `newTabAdjust-selected.svg` (viewBox `0 0 21 20`)
const OPS_TAB_ADJUST_SEL: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M9.766 5.617C9.766 7.228 11.072 8.533 12.683 8.533C14.004 8.533 15.12 7.655 15.479 6.45L18.1 6.45L18.1 5.2L15.57 5.2C15.368 3.787 14.152 2.7 12.683 2.7C11.072 2.7 9.766 4.006 9.766 5.617ZM3.1 6.45L9.002 6.45C8.957 6.179 8.933 5.901 8.933 5.617C8.933 5.476 8.939 5.337 8.95 5.2L3.1 5.2L3.1 6.45ZM11.433 14.367C11.433 15.977 10.127 17.283 8.516 17.283C7.195 17.283 6.079 16.405 5.72 15.2L3.1 15.2L3.1 13.95L5.629 13.95C5.831 12.537 7.047 11.45 8.516 11.45C10.127 11.45 11.433 12.756 11.433 14.367ZM18.1 15.2L12.197 15.2C12.243 14.929 12.266 14.651 12.266 14.367C12.266 14.226 12.261 14.087 12.249 13.95L18.1 13.95L18.1 15.2Z", color: Color32::from_rgb(0x00, 0xC1, 0xCD) },
];

// CapCut 9.9 REA SVG: `newTabComposition.svg` (viewBox `0 0 21 20`, Templates)
const OPS_TAB_TEMPLATES: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M16.323 8.487L17.472 8.487C17.929 8.487 18.3 8.863 18.3 9.326L18.3 16.661C18.3 17.124 17.929 17.499 17.472 17.499L4.127 17.499C3.67 17.499 3.3 17.124 3.3 16.661L3.3 6.632C3.3 6.169 3.67 5.794 4.127 5.794L7.566 5.794C7.867 5.794 8.145 5.96 8.291 6.227L9.286 8.054C9.431 8.321 9.709 8.487 10.011 8.487L10.924 8.487L11.282 7.226L10.159 5.404C10.042 5.213 10.034 4.973 10.139 4.774C10.245 4.575 10.447 4.447 10.669 4.44L12.775 4.372L14.127 2.728C14.27 2.555 14.493 2.472 14.712 2.51C14.931 2.548 15.112 2.703 15.188 2.915L15.906 4.937L17.865 5.74C18.071 5.824 18.215 6.013 18.245 6.236C18.276 6.458 18.186 6.681 18.011 6.819L16.347 8.135L16.323 8.487ZM15.079 8.487L15.127 7.773C15.139 7.594 15.226 7.428 15.366 7.318L16.401 6.499L15.181 5.998C15.018 5.932 14.891 5.798 14.831 5.63L14.385 4.376L13.548 5.393C13.434 5.532 13.267 5.615 13.089 5.621L11.785 5.663L12.482 6.794C12.575 6.944 12.6 7.129 12.551 7.3L12.214 8.487L15.079 8.487ZM10.011 9.745L17.058 9.745L17.058 16.241L4.541 16.241L4.541 7.052L7.321 7.052L8.198 8.662C8.563 9.33 9.257 9.745 10.011 9.745Z", color: Color32::from_rgb(0xE5, 0xE5, 0xE5) },
];

// CapCut 9.9 REA SVG: `newTabComposition-selected.svg` (viewBox `0 0 20 21`, Templates selected)
const OPS_TAB_TEMPLATES_SEL: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M15.524 8.881L16.672 8.881C17.129 8.881 17.5 9.257 17.5 9.72L17.5 17.055C17.5 17.518 17.129 17.893 16.672 17.893L3.328 17.893C2.871 17.893 2.5 17.518 2.5 17.055L2.5 7.027C2.5 6.563 2.871 6.188 3.328 6.188L6.766 6.188C7.068 6.188 7.345 6.354 7.491 6.621L8.486 8.448C8.632 8.715 8.909 8.881 9.211 8.881L10.124 8.881L10.227 8.517L10.482 7.62L9.36 5.798C9.242 5.607 9.235 5.367 9.34 5.168C9.445 4.969 9.647 4.842 9.869 4.834L11.976 4.766L13.328 3.122C13.47 2.949 13.693 2.866 13.912 2.904C14.131 2.943 14.313 3.097 14.388 3.309L15.107 5.331L17.066 6.134C17.271 6.218 17.416 6.407 17.446 6.63C17.476 6.852 17.387 7.075 17.212 7.213L15.547 8.529L15.524 8.881ZM14.28 8.881L14.327 8.167C14.339 7.988 14.426 7.822 14.566 7.712L15.602 6.893L14.381 6.393C14.218 6.326 14.091 6.192 14.032 6.025L13.586 4.77L12.749 5.788C12.635 5.926 12.468 6.009 12.29 6.015L10.986 6.057L11.682 7.188C11.775 7.339 11.8 7.523 11.752 7.694L11.421 8.861L11.415 8.881L14.28 8.881Z", color: Color32::from_rgb(0x00, 0xC1, 0xCD) },
];

// CapCut 9.9 REA SVG: `newTabAiAvatar.svg` (viewBox `0 0 20 20`, AI avatar)
const OPS_TAB_AI_AVATAR: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M4.166 3.75L15.833 3.75C16.063 3.75 16.25 3.937 16.25 4.167L16.25 10.722C16.302 10.72 16.355 10.719 16.409 10.719C16.787 10.719 17.153 10.771 17.5 10.87L17.5 4.167C17.5 3.246 16.753 2.5 15.833 2.5L4.166 2.5C3.246 2.5 2.5 3.246 2.5 4.167L2.5 15.833C2.5 16.754 3.246 17.5 4.166 17.5L5 17.5L5 17.5L6.25 17.5L13.534 17.5C13.187 17.141 12.906 16.718 12.712 16.25L6.25 16.25L6.25 15.417C6.25 14.266 7.182 13.333 8.333 13.333L11.666 13.333C11.995 13.333 12.307 13.41 12.584 13.546C12.708 13.14 12.895 12.762 13.133 12.423C12.691 12.205 12.193 12.083 11.666 12.083L8.333 12.083C6.492 12.083 5 13.576 5 15.417L5 16.25L4.166 16.25C3.936 16.25 3.75 16.063 3.75 15.833L3.75 4.167C3.75 3.937 3.936 3.75 4.166 3.75ZM10 10C10.92 10 11.666 9.254 11.666 8.333C11.666 7.413 10.92 6.667 10 6.667C9.079 6.667 8.333 7.413 8.333 8.333C8.333 9.254 9.079 10 10 10ZM10 11.25C11.61 11.25 12.916 9.944 12.916 8.333C12.916 6.723 11.61 5.417 10 5.417C8.389 5.417 7.083 6.723 7.083 8.333C7.083 9.944 8.389 11.25 10 11.25ZM16.586 12.176C16.525 12.011 16.293 12.011 16.232 12.176L15.954 12.925C15.725 13.546 15.236 14.035 14.615 14.264L13.866 14.542C13.701 14.603 13.701 14.835 13.866 14.896L14.615 15.174C15.236 15.403 15.725 15.892 15.954 16.513L16.232 17.262C16.293 17.427 16.525 17.427 16.586 17.262L16.863 16.513C17.093 15.892 17.582 15.403 18.203 15.174L18.952 14.896C19.117 14.835 19.117 14.603 18.952 14.542L18.203 14.264C17.582 14.035 17.093 13.546 16.863 12.925L16.586 12.176Z", color: Color32::from_rgb(0xE5, 0xE5, 0xE5) },
];

// CapCut 9.9 REA SVG: `newTabAiAvatar-selected.svg` (viewBox `0 0 20 20`, AI avatar selected)
const OPS_TAB_AI_AVATAR_SEL: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M4.17 2.5C3.247 2.5 2.5 3.248 2.5 4.17L2.5 15.83C2.5 16.752 3.247 17.5 4.17 17.5L13.534 17.5C13.187 17.141 12.906 16.717 12.712 16.248L5 16.248L5 15.417C5 13.576 6.492 12.083 8.333 12.083L11.666 12.083C12.193 12.083 12.691 12.205 13.133 12.423C13.857 11.392 15.054 10.719 16.409 10.719C16.787 10.719 17.153 10.771 17.5 10.87L17.5 4.17C17.5 3.248 16.752 2.5 15.829 2.5L4.17 2.5ZM10 11.25C11.61 11.25 12.916 9.944 12.916 8.333C12.916 6.723 11.61 5.417 10 5.417C8.389 5.417 7.083 6.723 7.083 8.333C7.083 9.944 8.389 11.25 10 11.25ZM16.586 12.176C16.525 12.011 16.293 12.011 16.232 12.176L15.954 12.925C15.725 13.546 15.236 14.035 14.615 14.264L13.866 14.542C13.701 14.603 13.701 14.835 13.866 14.896L14.615 15.174C15.236 15.403 15.725 15.892 15.954 16.513L16.232 17.262C16.293 17.427 16.525 17.427 16.586 17.262L16.863 16.513C17.093 15.892 17.582 15.403 18.203 15.174L18.952 14.896C19.117 14.835 19.117 14.603 18.952 14.542L18.203 14.264C17.582 14.035 17.093 13.546 16.863 12.925L16.586 12.176Z", color: Color32::from_rgb(0x00, 0xCA, 0xE0) },
];

// CapCut 9.9 REA SVG: `SwitchToRight_New.svg` (viewBox `0 0 24 24`)
const OPS_TAB_SCROLL_RIGHT: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M10 2L14 2C16.209 2 18 3.791 18 6L18 18C18 20.209 16.209 22 14 22L10 22C7.791 22 6 20.209 6 18L6 6C6 3.791 7.791 2 10 2Z", color: Color32::from_rgb(0x4F, 0x4F, 0x4F) },
    DrawOp::FillEvenOdd { path: "M14.331 12.44C14.572 12.196 14.572 11.804 14.331 11.561L10.973 8.162L10.084 9.041L13.008 12L10.084 14.959L10.973 15.838L14.331 12.44Z", color: Color32::from_rgb(0xCC, 0xCC, 0xCC) },
];

// CapCut 9.9 REA SVG: `SwitchToLeft_New.svg` (viewBox `0 0 24 24`)
const OPS_TAB_SCROLL_LEFT: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M10 2L14 2C16.209 2 18 3.791 18 6L18 18C18 20.209 16.209 22 14 22L10 22C7.791 22 6 20.209 6 18L6 6C6 3.791 7.791 2 10 2Z", color: Color32::from_rgb(0x4F, 0x4F, 0x4F) },
    DrawOp::FillEvenOdd { path: "M9.585 12.44C9.345 12.196 9.345 11.804 9.585 11.561L12.944 8.162L13.833 9.041L10.909 12L13.833 14.959L12.944 15.838L9.585 12.44Z", color: Color32::from_rgb(0xCC, 0xCC, 0xCC) },
];

// CapCut 9.9 REA SVG: `SwitchToRight_New.svg` (`FusionUI.dll`, viewBox `0 0 24 24`)
const OPS_TL_SCROLL_RIGHT: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M10 2L14 2C16.209 2 18 3.791 18 6L18 18C18 20.209 16.209 22 14 22L10 22C7.791 22 6 20.209 6 18L6 6C6 3.791 7.791 2 10 2Z", color: Color32::from_rgb(0x4F, 0x4F, 0x4F) },
    DrawOp::FillEvenOdd { path: "M14.331 12.44C14.572 12.196 14.572 11.804 14.331 11.561L10.973 8.162L10.084 9.041L13.008 12L10.084 14.959L10.973 15.838L14.331 12.44Z", color: Color32::from_rgb(0xCC, 0xCC, 0xCC) },
];

// CapCut 9.9 REA SVG: `addMedia.svg` (viewBox `0 0 18 18`)
const OPS_IMPORT_PLUS: &[DrawOp] = &[
    DrawOp::Stroke { path: "M5.4 9L12.6 9M9 12.6L9 5.4", width: 1.350, color: Color32::from_rgb(0xFA, 0xFA, 0xFA) },
];

// CapCut 9.9 Import popup icons (`From device` monitor & `From library` folder + 4-point star, viewBox `0 0 16 16`)
const OPS_IMPORT_FROM_DEVICE: &[DrawOp] = &[
    DrawOp::FillEvenOdd {
        path: "M3.2 2.6L12.8 2.6C13.63 2.6 14.3 3.27 14.3 4.1L14.3 9.7C14.3 10.53 13.63 11.2 12.8 11.2L3.2 11.2C2.37 11.2 1.7 10.53 1.7 9.7L1.7 4.1C1.7 3.27 2.37 2.6 3.2 2.6ZM3.1 3.95L3.1 9.85L12.9 9.85L12.9 3.95L3.1 3.95Z",
        color: Color32::from_rgb(0xE5, 0xE5, 0xE5),
    },
    DrawOp::FillNonZero {
        path: "M7.3 11.1L8.7 11.1L8.7 12.8L10.8 12.8L10.8 14.0L5.2 14.0L5.2 12.8L7.3 12.8Z",
        color: Color32::from_rgb(0xE5, 0xE5, 0xE5),
    },
];

const OPS_IMPORT_FROM_LIBRARY: &[DrawOp] = &[
    DrawOp::Stroke {
        path: "M1.6 4.2C1.6 3.37 2.27 2.7 3.1 2.7L6.0 2.7L7.35 4.2L13.1 4.2C13.93 4.2 14.6 4.87 14.6 5.7L14.6 8.3M1.6 4.2L1.6 11.7C1.6 12.53 2.27 13.2 3.1 13.2L8.6 13.2",
        width: 1.45,
        color: Color32::from_rgb(0xE5, 0xE5, 0xE5),
    },
    DrawOp::FillNonZero {
        path: "M12.4 8.7L13.18 11.02L15.5 11.8L13.18 12.58L12.4 14.9L11.62 12.58L9.3 11.8L11.62 11.02Z",
        color: Color32::from_rgb(0xE5, 0xE5, 0xE5),
    },
];

// CapCut 9.9 Favorites empty box + 5-point star (viewBox `0 0 36 30`) and filter funnel + bars (`0 0 16 16`)
const OPS_FAVORITES_EMPTY_BOX: &[DrawOp] = &[
    DrawOp::Stroke {
        path: "M5.5 3.5L30.5 3.5C32.15 3.5 33.5 4.85 33.5 6.5L33.5 24.5C33.5 26.15 32.15 27.5 30.5 27.5L5.5 27.5C3.85 27.5 2.5 26.15 2.5 24.5L2.5 6.5C2.5 4.85 3.85 3.5 5.5 3.5ZM2.5 9.5L33.5 9.5",
        width: 2.0,
        color: Color32::from_rgb(0x55, 0x55, 0x5A),
    },
    DrawOp::FillNonZero {
        path: "M18.0 13.0L19.55 16.35L23.2 16.85L20.5 19.4L21.2 23.0L18.0 21.25L14.8 23.0L15.5 19.4L12.8 16.85L16.45 16.35Z",
        color: Color32::from_rgb(0x55, 0x55, 0x5A),
    },
];

// CapCut 9.9 My presets empty icon (person + small list lines, viewBox `0 0 32 32`)
const OPS_PRESETS_EMPTY_ICON: &[DrawOp] = &[
    DrawOp::Stroke {
        path: "M16.0 6.0C18.76 6.0 21.0 8.24 21.0 11.0C21.0 13.76 18.76 16.0 16.0 16.0C13.24 16.0 11.0 13.76 11.0 11.0C11.0 8.24 13.24 6.0 16.0 6.0ZM7.5 25.5C7.5 21.2 11.0 18.2 15.8 18.2C16.8 18.2 17.7 18.35 18.5 18.6M19.5 22.0L26.5 22.0M19.5 25.5L26.5 25.5",
        width: 2.1,
        color: Color32::from_rgb(0x55, 0x55, 0x5A),
    },
];

// CapCut 9.9 Brand assets empty icon (viewBox `0 0 36 32`) + header refresh/settings (`0 0 16 16`)
const OPS_BRAND_ASSETS_EMPTY_ICON: &[DrawOp] = &[
    DrawOp::Stroke {
        path: "M9.0 14.0L28.5 14.0C30.15 14.0 31.5 15.35 31.5 17.0L31.5 24.5C31.5 26.15 30.15 27.5 28.5 27.5L9.0 27.5C6.2 27.5 4.5 25.0 4.5 20.75C4.5 16.5 6.2 14.0 9.0 14.0ZM10.0 14.0L22.5 6.8C23.9 6.0 25.6 6.6 26.2 8.1L28.4 14.0M14.5 14.0L21.5 10.2",
        width: 2.0,
        color: Color32::from_rgb(0x55, 0x55, 0x5A),
    },
    DrawOp::FillNonZero {
        path: "M9.5 19.25C10.38 19.25 11.1 19.97 11.1 20.85C11.1 21.73 10.38 22.45 9.5 22.45C8.62 22.45 7.9 21.73 7.9 20.85C7.9 19.97 8.62 19.25 9.5 19.25Z",
        color: Color32::from_rgb(0x55, 0x55, 0x5A),
    },
];

const OPS_BRAND_REFRESH: &[DrawOp] = &[
    DrawOp::Stroke {
        path: "M3.2 7.5C3.5 4.8 5.8 3.0 8.5 3.2C10.2 3.3 11.7 4.2 12.5 5.6M12.8 8.5C12.5 11.2 10.2 13.0 7.5 12.8C5.8 12.7 4.3 11.8 3.5 10.4M10.2 5.6L12.7 5.7L12.6 3.2M5.8 10.4L3.3 10.3L3.4 12.8",
        width: 1.35,
        color: Color32::from_rgb(0xC8, 0xC8, 0xCE),
    },
];

const OPS_BRAND_SETTINGS: &[DrawOp] = &[
    DrawOp::Stroke {
        path: "M8.0 2.2L13.0 5.1L13.0 10.9L8.0 13.8L3.0 10.9L3.0 5.1ZM8.0 6.1C9.05 6.1 9.9 6.95 9.9 8.0C9.9 9.05 9.05 9.9 8.0 9.9C6.95 9.9 6.1 9.05 6.1 8.0C6.1 6.95 6.95 6.1 8.0 6.1Z",
        width: 1.35,
        color: Color32::from_rgb(0xC8, 0xC8, 0xCE),
    },
];

const OPS_FILTER_FUNNEL_BARS: &[DrawOp] = &[
    DrawOp::FillNonZero {
        path: "M1.5 3.0L8.8 3.0L6.0 7.2L6.0 13.0L4.3 11.7L4.3 7.2ZM9.4 5.5L14.8 5.5L14.8 6.8L9.4 6.8ZM9.4 8.5L13.4 8.5L13.4 9.8L9.4 9.8ZM9.4 11.5L12.0 11.5L12.0 12.8L9.4 12.8Z",
        color: Color32::from_rgb(0xC8, 0xC8, 0xCE),
    },
];

// CapCut 9.9 REA SVG: `Al_Media.svg` (viewBox `0 0 16 16`)
const OPS_AI_GENERATE: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M6.934 2.254C7.312 2.292 7.607 2.612 7.607 3C7.607 3.388 7.312 3.708 6.934 3.746L6.857 3.75L2 3.75C1.862 3.75 1.75 3.862 1.75 4L1.75 14C1.75 14.138 1.862 14.25 2 14.25L12 14.25C12.138 14.25 12.25 14.138 12.25 14L12.25 9.143C12.25 8.728 12.586 8.393 13 8.393C13.414 8.393 13.75 8.728 13.75 9.143L13.75 14C13.75 14.966 12.966 15.75 12 15.75L2 15.75C1.034 15.75 0.25 14.966 0.25 14L0.25 4C0.25 3.033 1.034 2.25 2 2.25L6.857 2.25L6.934 2.254ZM5.5 7.454C5.5 7.068 5.919 6.827 6.252 7.021L8.76 8.484C9.09 8.677 9.09 9.156 8.76 9.349L6.252 10.812C5.919 11.006 5.5 10.765 5.5 10.38L5.5 7.454ZM12.303 0.54C12.371 0.355 12.633 0.355 12.701 0.54L13.014 1.384C13.272 2.082 13.823 2.631 14.521 2.89L15.363 3.202C15.548 3.271 15.548 3.532 15.363 3.601L14.521 3.913C13.823 4.171 13.272 4.721 13.014 5.419L12.701 6.263C12.633 6.447 12.371 6.448 12.303 6.263L11.991 5.419C11.733 4.721 11.182 4.171 10.484 3.913L9.641 3.601C9.456 3.532 9.456 3.271 9.641 3.202L10.484 2.89C11.182 2.631 11.733 2.082 11.991 1.384L12.303 0.54Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 9.9 REA SVG: `Al_avatars.svg` (viewBox `0 0 16 16`)
const OPS_AI_AVATARS: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M6.934 2.254C7.312 2.293 7.607 2.612 7.607 3.001C7.607 3.389 7.312 3.708 6.934 3.747L6.857 3.751L2 3.751C1.862 3.751 1.75 3.862 1.75 4.001L1.75 14.001C1.75 14.138 1.862 14.251 2 14.251L3 14.251L3 14.001C3 12.62 4.119 11.501 5.5 11.501L8.5 11.501C9.881 11.501 11 12.62 11 14.001L11 14.251L12 14.251C12.138 14.251 12.25 14.138 12.25 14.001L12.25 9.143C12.25 8.729 12.586 8.393 13 8.393C13.414 8.393 13.75 8.729 13.75 9.143L13.75 14.001C13.75 14.967 12.966 15.751 12 15.751L2 15.751C1.034 15.751 0.25 14.967 0.25 14.001L0.25 4.001C0.25 3.034 1.034 2.251 2 2.251L6.857 2.251L6.934 2.254ZM5.5 13.001C4.948 13.001 4.5 13.448 4.5 14.001L4.5 14.251L9.5 14.251L9.5 14.001C9.5 13.448 9.052 13.001 8.5 13.001L5.5 13.001ZM7 5.251C8.519 5.251 9.75 6.482 9.75 8.001C9.75 9.519 8.519 10.751 7 10.751C5.481 10.751 4.25 9.519 4.25 8.001C4.25 6.482 5.481 5.251 7 5.251ZM7 6.751C6.31 6.751 5.75 7.31 5.75 8.001C5.75 8.691 6.31 9.251 7 9.251C7.69 9.251 8.25 8.691 8.25 8.001C8.25 7.31 7.69 6.751 7 6.751ZM12.337 0.461C12.405 0.276 12.667 0.276 12.735 0.461L13.047 1.303C13.305 2.001 13.856 2.552 14.554 2.81L15.398 3.123C15.582 3.191 15.582 3.453 15.398 3.521L14.554 3.833C13.856 4.091 13.305 4.641 13.047 5.339L12.735 6.183C12.667 6.368 12.405 6.368 12.337 6.183L12.024 5.339C11.766 4.642 11.216 4.091 10.519 3.833L9.675 3.521C9.49 3.453 9.49 3.191 9.675 3.123L10.519 2.81C11.216 2.552 11.766 2.001 12.024 1.303L12.337 0.461Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 9.9 REA SVG: `video_record_small.svg` (viewBox `0 0 14 14`)
const OPS_RECORD: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M2.917 3.5L8.75 3.5C9.072 3.5 9.333 3.761 9.333 4.083L9.333 6.266L9.333 7.734L9.333 9.917C9.333 10.239 9.072 10.5 8.75 10.5L2.917 10.5C2.594 10.5 2.333 10.239 2.333 9.917L2.333 4.083C2.333 3.761 2.594 3.5 2.917 3.5ZM10.5 9.417L10.5 9.917C10.5 10.883 9.716 11.667 8.75 11.667L2.917 11.667C1.95 11.667 1.167 10.883 1.167 9.917L1.167 4.083C1.167 3.117 1.95 2.333 2.917 2.333L8.75 2.333C9.716 2.333 10.5 3.117 10.5 4.083L10.5 4.583L11.671 3.914C12.449 3.47 13.416 4.031 13.416 4.927L13.416 9.073C13.416 9.969 12.449 10.53 11.671 10.086L10.5 9.417ZM10.5 7.734C10.5 7.944 10.612 8.137 10.794 8.241L12.25 9.073L12.25 4.927L10.794 5.759C10.612 5.863 10.5 6.056 10.5 6.266L10.5 7.734Z", color: Color32::from_rgb(0xD4, 0xD4, 0xD4) },
];

// CapCut 9.9 REA SVG: `helptip` (`question_mark.svg` geometry in muted `LVColor.Text_Placeholder` grey)
const OPS_HELP_TIP: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M5.005 10C7.74 10 10.005 7.735 10.005 5C10.005 2.265 7.735 0 5 0C2.265 0 0 2.265 0 5C0 7.735 2.27 10 5.005 10ZM5.005 9.112C2.724 9.112 0.898 7.281 0.898 5C0.898 2.719 2.719 0.888 5 0.888C7.281 0.888 9.112 2.719 9.118 5C9.123 7.281 7.286 9.112 5.005 9.112ZM4.897 5.996C5.15 5.996 5.31 5.846 5.315 5.65C5.315 5.63 5.315 5.609 5.315 5.588C5.32 5.325 5.485 5.155 5.815 4.933C6.29 4.623 6.62 4.334 6.62 3.762C6.62 2.946 5.893 2.503 5.052 2.503C4.216 2.503 3.658 2.895 3.514 3.344C3.488 3.426 3.473 3.509 3.473 3.591C3.473 3.818 3.648 3.942 3.834 3.942C4.112 3.942 4.164 3.798 4.319 3.617C4.479 3.359 4.701 3.204 5.015 3.204C5.444 3.204 5.717 3.447 5.717 3.803C5.717 4.123 5.511 4.283 5.088 4.577C4.742 4.819 4.484 5.077 4.484 5.542L4.484 5.599C4.484 5.867 4.634 5.996 4.897 5.996ZM4.886 7.466C5.181 7.466 5.428 7.245 5.428 6.95C5.428 6.656 5.186 6.434 4.886 6.434C4.592 6.434 4.345 6.662 4.345 6.95C4.345 7.239 4.598 7.466 4.886 7.466Z", color: Color32::from_rgb(0x6E, 0x6E, 0x74) },
];

// CapCut 9.9 REA SVG: `addTimeline.svg` (viewBox `0 0 24 24`)
const OPS_TL_ADD: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M12.75 11.25L12.75 6L11.25 6L11.25 11.25L6 11.25L6 12.75L11.25 12.75L11.25 18L12.75 18L12.75 12.75L18 12.75L18 11.25L12.75 11.25Z", color: Color32::from_rgb(0xE0, 0xE0, 0xE0) },
];

// CapCut 9.9 REA SVG: `select_split.svg` (viewBox `0 0 24 24`)
const OPS_TL_SELECT: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M7.213 5.41C7.457 5.266 7.761 5.271 8 5.424L16.812 11.103C17.032 11.245 17.161 11.491 17.155 11.752C17.148 12.014 17.006 12.253 16.779 12.383L14.506 13.689L15.926 16.143C16.133 16.501 16.01 16.96 15.652 17.167L13.192 18.591C13.02 18.691 12.815 18.718 12.623 18.667C12.431 18.616 12.267 18.49 12.167 18.318L10.747 15.861L8.662 17.064C8.438 17.193 8.162 17.198 7.934 17.076C7.705 16.954 7.556 16.722 7.539 16.464L6.846 6.104C6.827 5.821 6.969 5.552 7.213 5.408ZM8.955 15.163L10.647 14.189L10.715 14.154C11.066 13.997 11.479 14.131 11.671 14.464L13.089 16.918L14.25 16.245L12.832 13.789C12.732 13.617 12.705 13.412 12.757 13.22C12.809 13.027 12.935 12.863 13.107 12.764L14.963 11.697L8.442 7.494L8.955 15.164Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 9.9 REA SVG: `split-1.svg` (`IconComboBox` Split tool, viewBox `0 0 24 24`, 75% white)
const OPS_TL_MODE_SPLIT: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M17 6.25C17.966 6.25 18.75 7.034 18.75 8L18.75 9.89C18.75 9.975 18.735 10.06 18.707 10.14L18.675 10.218L17.459 12.716L18.601 14.24L18.665 14.343C18.721 14.45 18.75 14.569 18.75 14.69L18.75 16.5C18.75 17.19 18.19 17.75 17.5 17.75L6.5 17.75C5.81 17.75 5.25 17.19 5.25 16.5L5.25 14.66C5.25 14.477 5.317 14.3 5.438 14.163L6.736 12.695L5.35 10.273C5.285 10.16 5.25 10.031 5.25 9.9L5.25 8C5.25 7.034 6.034 6.25 7 6.25L17 6.25ZM12.75 16.25L17.25 16.25L17.25 14.94L15.984 13.25C15.816 13.025 15.787 12.725 15.91 12.472L16.747 10.75L12.75 10.75L12.75 16.25ZM8.306 12.417L8.356 12.525C8.454 12.785 8.4 13.079 8.216 13.287L6.75 14.943L6.75 16.25L11.25 16.25L11.25 10.75L7.35 10.75L8.306 12.417ZM7 7.75C6.862 7.75 6.75 7.862 6.75 8L6.75 9.25L17.25 9.25L17.25 8C17.25 7.862 17.138 7.75 17 7.75L7 7.75Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 9.9 REA SVG: `select_rightward.svg` (left-pointing double arrows for `Select leftward [`, viewBox `0 0 24 24`)
const OPS_TL_MODE_SELECT_LEFT: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M15.503 11.236C15.728 11.056 16.036 11.021 16.296 11.146C16.556 11.271 16.721 11.534 16.721 11.822L16.72 13.639L19.183 13.639C19.597 13.64 19.932 13.975 19.932 14.389L19.932 17.196C19.932 17.61 19.596 17.946 19.182 17.946L16.72 17.946L16.72 19.763C16.72 20.051 16.555 20.313 16.295 20.438C16.036 20.563 15.728 20.528 15.503 20.349L10.533 16.378C10.355 16.236 10.252 16.02 10.252 15.793C10.252 15.565 10.355 15.349 10.533 15.207L15.503 11.237ZM12.2 15.793L15.219 18.203L15.219 17.196C15.22 16.782 15.555 16.447 15.969 16.446L18.433 16.446L18.433 15.138L15.97 15.138C15.613 15.137 15.305 14.885 15.235 14.535L15.22 14.389L15.219 13.382L12.2 15.792ZM9.503 4.236C9.728 4.056 10.036 4.021 10.296 4.146C10.556 4.271 10.721 4.534 10.721 4.822L10.72 6.64L13.183 6.64C13.597 6.641 13.932 6.976 13.932 7.39L13.932 10.197C13.932 10.611 13.596 10.947 13.182 10.947L10.72 10.947L10.72 12.765C10.719 13.053 10.554 13.314 10.295 13.439C10.036 13.564 9.728 13.529 9.503 13.35L4.533 9.379C4.355 9.237 4.252 9.021 4.252 8.793C4.252 8.566 4.355 8.35 4.533 8.208L9.503 4.238ZM6.2 8.793L9.219 11.203L9.219 10.196C9.22 9.782 9.555 9.447 9.969 9.446L12.433 9.446L12.433 8.14L9.97 8.14C9.612 8.139 9.305 7.887 9.235 7.536L9.22 7.39L9.219 6.383L6.2 8.792Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 9.9 REA SVG: `select_leftward.svg` (right-pointing double arrows for `Select rightward ]`, viewBox `0 0 24 24`)
const OPS_TL_MODE_SELECT_RIGHT: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M8.29 11.146C8.55 11.021 8.858 11.056 9.083 11.236L14.053 15.206C14.231 15.348 14.335 15.564 14.335 15.792C14.335 16.02 14.231 16.236 14.053 16.378L9.083 20.349C8.858 20.529 8.55 20.564 8.29 20.439C8.031 20.314 7.865 20.052 7.865 19.764L7.866 17.946L5.403 17.946C4.989 17.945 4.654 17.61 4.654 17.196L4.654 14.388C4.654 13.974 4.99 13.638 5.404 13.638L7.866 13.638L7.866 11.822C7.866 11.534 8.031 11.271 8.29 11.146ZM9.366 14.388L9.351 14.535C9.281 14.886 8.974 15.139 8.616 15.139L6.153 15.139L6.153 16.446L8.616 16.446C9.03 16.447 9.365 16.782 9.366 17.196L9.367 18.204L12.386 15.793L9.367 13.382L9.367 14.389ZM13.29 4.146C13.55 4.021 13.858 4.056 14.083 4.236L19.053 8.206C19.231 8.348 19.335 8.564 19.335 8.792C19.335 9.02 19.231 9.236 19.053 9.378L14.083 13.349C13.858 13.529 13.55 13.564 13.29 13.439C13.031 13.314 12.865 13.052 12.865 12.764L12.866 10.946L10.403 10.946C9.989 10.945 9.654 10.61 9.654 10.196L9.654 7.39C9.654 6.976 9.99 6.64 10.404 6.64L12.866 6.64L12.866 4.822C12.866 4.534 13.031 4.271 13.29 4.146ZM14.366 7.389L14.351 7.535C14.281 7.886 13.974 8.139 13.616 8.139L11.153 8.139L11.153 9.446L13.616 9.446C14.03 9.447 14.365 9.782 14.366 10.196L14.367 11.204L17.386 8.793L14.367 6.382L14.367 7.389Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 9.9 Media imported top toolbar icons (`16×16`) + AI clipper icon (`16×16`).
const OPS_MEDIA_BAR_SEARCH: &[DrawOp] = &[
    DrawOp::Stroke {
        path: "M11.3 7.3C11.3 9.509 9.509 11.3 7.3 11.3C5.091 11.3 3.3 9.509 3.3 7.3C3.3 5.091 5.091 3.3 7.3 3.3C9.509 3.3 11.3 5.091 11.3 7.3Z",
        width: 1.3,
        color: Color32::from_rgb(0xCC, 0xCC, 0xD2),
    },
    DrawOp::Stroke {
        path: "M10.4 10.4L13.2 13.2",
        width: 1.35,
        color: Color32::from_rgb(0xCC, 0xCC, 0xD2),
    },
];

// Exact CapCut `view_mode_grid.svg` (`20×20`): filled top-left tile + 3 outlined tiles.
const OPS_MEDIA_BAR_GRID: &[DrawOp] = &[
    DrawOp::FillNonZero {
        path: "M4 5L8 5C8.55 5 9 5.45 9 6L9 8C9 8.55 8.55 9 8 9L4 9C3.45 9 3 8.55 3 8L3 6C3 5.45 3.45 5 4 5Z",
        color: Color32::from_rgb(0xD4, 0xD4, 0xD4),
    },
    DrawOp::Stroke {
        path: "M4.1 11.6L7.9 11.6C8.2 11.6 8.4 11.8 8.4 12.1L8.4 13.9C8.4 14.2 8.2 14.4 7.9 14.4L4.1 14.4C3.8 14.4 3.6 14.2 3.6 13.9L3.6 12.1C3.6 11.8 3.8 11.6 4.1 11.6Z M12.1 5.6L15.9 5.6C16.2 5.6 16.4 5.8 16.4 6.1L16.4 7.9C16.4 8.2 16.2 8.4 15.9 8.4L12.1 8.4C11.8 8.4 11.6 8.2 11.6 7.9L11.6 6.1C11.6 5.8 11.8 5.6 12.1 5.6Z M12.1 11.6L15.9 11.6C16.2 11.6 16.4 11.8 16.4 12.1L16.4 13.9C16.4 14.2 16.2 14.4 15.9 14.4L12.1 14.4C11.8 14.4 11.6 14.2 11.6 13.9L11.6 12.1C11.6 11.8 11.8 11.6 12.1 11.6Z",
        width: 1.2,
        color: Color32::from_rgb(0xD4, 0xD4, 0xD4),
    },
];

// Exact CapCut `view_mode_list.svg` (`20×20`): filled top bar + outlined bottom bar.
const OPS_MEDIA_BAR_LIST: &[DrawOp] = &[
    DrawOp::FillNonZero {
        path: "M4 5L16 5C16.55 5 17 5.45 17 6L17 8C17 8.55 16.55 9 16 9L4 9C3.45 9 3 8.55 3 8L3 6C3 5.45 3.45 5 4 5Z",
        color: Color32::from_rgb(0xD4, 0xD4, 0xD4),
    },
    DrawOp::Stroke {
        path: "M4.1 11.6L15.9 11.6C16.2 11.6 16.4 11.8 16.4 12.1L16.4 13.9C16.4 14.2 16.2 14.4 15.9 14.4L4.1 14.4C3.8 14.4 3.6 14.2 3.6 13.9L3.6 12.1C3.6 11.8 3.8 11.6 4.1 11.6Z",
        width: 1.25,
        color: Color32::from_rgb(0xD4, 0xD4, 0xD4),
    },
];

// Exact CapCut `material_order_left.svg` (`20×20`): 3 horizontal bars + down arrow.
const OPS_MEDIA_BAR_SORT: &[DrawOp] = &[
    DrawOp::Stroke {
        path: "M3.88 6L9.88 6 M3.88 10L9.88 10 M3.88 14L9.88 14 M13.04 4.87L13.04 15.13L16.12 12.12",
        width: 1.25,
        color: Color32::from_rgb(0xD4, 0xD4, 0xD4),
    },
];

// Exact CapCut 10.0 REA SVG: `HomeScene/resources/searchBtn.svg` (`25×25`, `#D4D4D4`).
const OPS_MEDIA_BAR_SEARCH_BTN: &[DrawOp] = &[
    DrawOp::Stroke {
        path: "M16.0381 12.291C16.0381 14.7763 14.0234 16.791 11.5381 16.791C9.0528 16.791 7.0381 14.7763 7.0381 12.291C7.0381 9.8057 9.0528 7.791 11.5381 7.791C14.0234 7.791 16.0381 9.8057 16.0381 12.291Z",
        width: 1.35,
        color: Color32::from_rgb(0xD4, 0xD4, 0xD4),
    },
    DrawOp::Stroke {
        path: "M15.0381 15.791L17.018 17.7709",
        width: 1.35,
        color: Color32::from_rgb(0xD4, 0xD4, 0xD4),
    },
];

// Exact CapCut 10.0 REA SVG: `MaterialPanel/resource/Base/filter_left.svg` (`20×20`, `#D4D4D4`).
const OPS_MEDIA_BAR_FILTER: &[DrawOp] = &[
    DrawOp::FillEvenOdd {
        path: "M11.3346 5.348C11.3834 5.282 11.3363 5.18848 11.2542 5.18848L3.19851 5.18848C3.11638 5.18848 3.06927 5.282 3.11816 5.348L6.17234 9.47141C6.23613 9.55752 6.27056 9.66185 6.27056 9.76901L6.27056 13.5609C6.27056 13.9704 6.52021 14.3385 6.90067 14.4899L7.90818 14.8911C8.03951 14.9433 8.18216 14.8466 8.18216 14.7052L8.18216 9.76901C8.18216 9.66185 8.21659 9.55752 8.28038 9.47141L11.3346 5.348Z",
        color: Color32::from_rgb(0xD4, 0xD4, 0xD4),
    },
    DrawOp::Stroke {
        path: "M16.4531 8.22119L11.4531 8.22119 M14.9531 10.9999L11.4531 10.981 M13.9531 13.7407L11.4531 13.7407",
        width: 1.25,
        color: Color32::from_rgb(0xD4, 0xD4, 0xD4),
    },
];

// Exact CapCut 10.0 REA SVG: `MaterialPanel/resource/Base/filter_color_left.svg` (`20×20`, `#00C1CD`).
const OPS_MEDIA_BAR_FILTER_ACTIVE: &[DrawOp] = &[
    DrawOp::FillEvenOdd {
        path: "M11.3346 5.348C11.3834 5.282 11.3363 5.18848 11.2542 5.18848L3.19851 5.18848C3.11638 5.18848 3.06927 5.282 3.11816 5.348L6.17234 9.47141C6.23613 9.55752 6.27056 9.66185 6.27056 9.76901L6.27056 13.5609C6.27056 13.9704 6.52021 14.3385 6.90067 14.4899L7.90818 14.8911C8.03951 14.9433 8.18216 14.8466 8.18216 14.7052L8.18216 9.76901C8.18216 9.66185 8.21659 9.55752 8.28038 9.47141L11.3346 5.348Z",
        color: Color32::from_rgb(0x00, 0xC1, 0xCD),
    },
    DrawOp::Stroke {
        path: "M16.4526 8.2207L11.4526 8.2207 M14.9526 10.9805L11.4526 10.9805 M13.9526 13.7402L11.4526 13.7402",
        width: 1.25,
        color: Color32::from_rgb(0x00, 0xC1, 0xCD),
    },
];

// Exact CapCut 10.0 REA SVGs: `compose_right_down.svg` / `compose_right_up.svg` (`8×16`).
const OPS_MEDIA_BAR_COMPOSE_DOWN: &[DrawOp] = &[
    DrawOp::Stroke {
        path: "M2 7L4 9L6 7",
        width: 1.25,
        color: Color32::from_rgb(0xD4, 0xD4, 0xD4),
    },
];
const OPS_MEDIA_BAR_COMPOSE_UP: &[DrawOp] = &[
    DrawOp::Stroke {
        path: "M2 9L4 7L6 9",
        width: 1.25,
        color: Color32::from_rgb(0xD4, 0xD4, 0xD4),
    },
];
const OPS_MEDIA_BAR_COMPOSE_DOWN_CYAN: &[DrawOp] = &[
    DrawOp::Stroke {
        path: "M2 7L4 9L6 7",
        width: 1.25,
        color: Color32::from_rgb(0x00, 0xC1, 0xCD),
    },
];
const OPS_MEDIA_BAR_COMPOSE_UP_CYAN: &[DrawOp] = &[
    DrawOp::Stroke {
        path: "M2 9L4 7L6 9",
        width: 1.25,
        color: Color32::from_rgb(0x00, 0xC1, 0xCD),
    },
];

const OPS_AI_CLIPPER: &[DrawOp] = &[
    DrawOp::Stroke {
        path: "M5.8 5.2C5.8 6.305 4.905 7.2 3.8 7.2C2.695 7.2 1.8 6.305 1.8 5.2C1.8 4.095 2.695 3.2 3.8 3.2C4.905 3.2 5.8 4.095 5.8 5.2Z",
        width: 1.2,
        color: Color32::from_rgb(0x00, 0xC1, 0xCD),
    },
    DrawOp::Stroke {
        path: "M5.8 11.2C5.8 12.305 4.905 13.2 3.8 13.2C2.695 13.2 1.8 12.305 1.8 11.2C1.8 10.095 2.695 9.2 3.8 9.2C4.905 9.2 5.8 10.095 5.8 11.2Z",
        width: 1.2,
        color: Color32::from_rgb(0x00, 0xC1, 0xCD),
    },
    DrawOp::Stroke {
        path: "M5.4 6.1L12.6 11.8 M5.4 10.3L12.6 4.6",
        width: 1.25,
        color: Color32::from_rgb(0x00, 0xC1, 0xCD),
    },
    DrawOp::FillNonZero {
        path: "M13.2 1.8L13.7 3.1L15.0 3.6L13.7 4.1L13.2 5.4L12.7 4.1L11.4 3.6L12.7 3.1Z",
        color: Color32::from_rgb(0x00, 0xC1, 0xCD),
    },
];

// CapCut 9.9 REA SVG: `/GeneralBizUI/resources/controls/combobox/new_color_table_downPull.svg` (`IconComboBox`, `14×8`)
const OPS_TL_COMBO_ARROW_DOWN: &[DrawOp] = &[
    DrawOp::Stroke { path: "M4.066 1.919L6.839 4.107L9.612 1.919", width: 1.750, color: Color32::from_rgb(0xEB, 0xEB, 0xEB) },
];

// CapCut 9.9 REA SVG: `/GeneralBizUI/resources/controls/combobox/new_color_table_upPull.svg` (`IconComboBox` open, `14×8`)
const OPS_TL_COMBO_ARROW_UP: &[DrawOp] = &[
    DrawOp::Stroke { path: "M4.066 5.419L6.839 3.232L9.612 5.419", width: 1.750, color: Color32::from_rgb(0xEB, 0xEB, 0xEB) },
];

// CapCut 9.9 REA SVG: `/GeneralBizUI/resources/controls/spinbox/new_color_table_downIcon.svg`
// (`VEAnimSwitchMenuButton.qml` `menuArrowBtn`, viewBox `0 0 12 8`, `#EBEBEB`)
const OPS_TL_SPLIT_ARROW_DOWN: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M5.8 6C5.6 6 5.5 5.9 5.3 5.8L2.5 3.6C2.1 3.3 2.1 2.7 2.4 2.4C2.7 2 3.2 1.9 3.6 2.2L5.8 4L8 2.2C8.4 1.9 9 2 9.3 2.4C9.6 2.8 9.5 3.3 9.2 3.6L6.4 5.8C6.2 5.9 6 6 5.8 6Z", color: Color32::from_rgb(0xEB, 0xEB, 0xEB) },
];

// CapCut 9.9 REA SVG: `/GeneralBizUI/resources/controls/spinbox/new_color_table_upIcon.svg`
// (`VEAnimSwitchMenuButton.qml` `menuArrowBtn` expanded state, viewBox `0 0 12 8`, `#EBEBEB`)
const OPS_TL_SPLIT_ARROW_UP: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M8.6 6.3C8.4 6.3 8.2 6.2 8.1 6.1L5.8 4.3L3.6 6.1C3.2 6.4 2.7 6.3 2.4 6C2.1 5.6 2.1 5 2.5 4.7L5.3 2.5C5.6 2.2 6.1 2.2 6.4 2.5L9.2 4.7C9.5 5 9.6 5.6 9.3 6C9.1 6.2 8.9 6.3 8.6 6.3Z", color: Color32::from_rgb(0xEB, 0xEB, 0xEB) },
];

// CapCut 9.9 REA SVG: `/TimeLine/resources/ToolBar/undo_1.svg` (viewBox `0 0 24 24`, 75% white)
const OPS_TL_UNDO: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M16.5 13C16.5 11.205 15.045 9.75 13.25 9.75L8.56 9.75L10.28 11.47L10.332 11.526C10.579 11.824 10.558 12.261 10.285 12.535C10.011 12.808 9.574 12.829 9.276 12.582L9.22 12.53L6.22 9.53C5.928 9.237 5.928 8.763 6.22 8.47L9.22 5.47C9.407 5.269 9.689 5.187 9.954 5.255C10.22 5.322 10.428 5.53 10.495 5.796C10.563 6.061 10.481 6.343 10.28 6.53L8.56 8.25L13.25 8.25C15.873 8.25 18 10.377 18 13C18 15.623 15.873 17.75 13.25 17.75L6.75 17.75C6.336 17.75 6 17.414 6 17C6 16.586 6.336 16.25 6.75 16.25L13.25 16.25C15.045 16.25 16.5 14.795 16.5 13Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 9.9 REA SVG: `/TimeLine/resources/ToolBar/reset.svg` (new toolbar Redo, viewBox `0 0 24 24`, 75% white)
const OPS_TL_REDO: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M7.5 13C7.5 11.205 8.955 9.75 10.75 9.75L15.44 9.75L13.72 11.47L13.668 11.526C13.421 11.824 13.442 12.261 13.715 12.535C13.989 12.808 14.426 12.829 14.724 12.582L14.78 12.53L17.78 9.53C18.072 9.237 18.072 8.763 17.78 8.47L14.78 5.47C14.593 5.269 14.311 5.187 14.046 5.255C13.78 5.322 13.572 5.53 13.505 5.796C13.437 6.061 13.519 6.343 13.72 6.53L15.44 8.25L10.75 8.25C8.127 8.25 6 10.377 6 13C6 15.623 8.127 17.75 10.75 17.75L17.25 17.75C17.664 17.75 18 17.414 18 17C18 16.586 17.664 16.25 17.25 16.25L10.75 16.25C8.955 16.25 7.5 14.795 7.5 13Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 9.9 REA SVG: `delete_left.svg` (viewBox `0 0 24 24`)
const OPS_TL_DELETE_LEFT: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M9.25 15.5C9.25 15.086 9.586 14.75 10 14.75C10.414 14.75 10.75 15.086 10.75 15.5L10.75 17C10.75 17.414 10.414 17.75 10 17.75L7 17.75C6.586 17.75 6.25 17.414 6.25 17C6.25 16.586 6.586 16.25 7 16.25L9.25 16.25L9.25 15.5ZM9.25 12.727L9.25 11.227C9.25 10.813 9.586 10.477 10 10.477C10.414 10.477 10.75 10.813 10.75 11.227L10.75 12.727C10.75 13.141 10.414 13.477 10 13.477C9.586 13.477 9.25 13.141 9.25 12.727ZM9.25 8.5L9.25 7.75L7 7.75C6.586 7.75 6.25 7.414 6.25 7C6.25 6.586 6.586 6.25 7 6.25L10 6.25L10.077 6.254C10.459 6.293 10.75 6.616 10.75 7L10.75 8.5C10.75 8.914 10.414 9.25 10 9.25C9.586 9.25 9.25 8.914 9.25 8.5Z", color: rgba(0xFF, 0xFF, 0xFF, 0x4C) },
    DrawOp::FillNonZero { path: "M14 6.25L13.923 6.254C13.541 6.293 13.25 6.616 13.25 7L13.25 17C13.25 17.414 13.586 17.75 14 17.75L17 17.75C17.414 17.75 17.75 17.414 17.75 17C17.75 16.586 17.414 16.25 17 16.25L14.75 16.25L14.75 7.75L17 7.75C17.414 7.75 17.75 7.414 17.75 7C17.75 6.586 17.414 6.25 17 6.25L14 6.25Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 9.9 REA SVG: `delete_right.svg` (viewBox `0 0 24 24`)
const OPS_TL_DELETE_RIGHT: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M14.75 15.5C14.75 15.086 14.414 14.75 14 14.75C13.586 14.75 13.25 15.086 13.25 15.5L13.25 17C13.25 17.414 13.586 17.75 14 17.75L17 17.75C17.414 17.75 17.75 17.414 17.75 17C17.75 16.586 17.414 16.25 17 16.25L14.75 16.25L14.75 15.5ZM14.75 12.744L14.75 11.244C14.75 10.83 14.414 10.494 14 10.494C13.586 10.494 13.25 10.83 13.25 11.244L13.25 12.744C13.25 13.158 13.586 13.494 14 13.494C14.414 13.494 14.75 13.158 14.75 12.744ZM14.75 8.5L14.75 7.75L17 7.75C17.414 7.75 17.75 7.414 17.75 7C17.75 6.586 17.414 6.25 17 6.25L14 6.25L13.923 6.254C13.541 6.293 13.25 6.616 13.25 7L13.25 8.5C13.25 8.914 13.586 9.25 14 9.25C14.414 9.25 14.75 8.914 14.75 8.5Z", color: rgba(0xFF, 0xFF, 0xFF, 0x4C) },
    DrawOp::FillNonZero { path: "M10 6.25L10.077 6.254C10.459 6.293 10.75 6.616 10.75 7L10.75 17C10.75 17.414 10.414 17.75 10 17.75L7 17.75C6.586 17.75 6.25 17.414 6.25 17C6.25 16.586 6.586 16.25 7 16.25L9.25 16.25L9.25 7.75L7 7.75C6.586 7.75 6.25 7.414 6.25 7C6.25 6.586 6.586 6.25 7 6.25L10 6.25Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 9.9 REA SVG: `split.svg` (viewBox `0 0 24 24`)
const OPS_TL_SPLIT: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M10.077 6.254C10.459 6.293 10.75 6.616 10.75 7L10.75 17C10.75 17.414 10.414 17.75 10 17.75L7 17.75C6.586 17.75 6.25 17.414 6.25 17C6.25 16.586 6.586 16.25 7 16.25L9.25 16.25L9.25 7.75L7 7.75C6.586 7.75 6.25 7.414 6.25 7C6.25 6.586 6.586 6.25 7 6.25L10 6.25L10.077 6.254ZM17 6.25C17.414 6.25 17.75 6.586 17.75 7C17.75 7.414 17.414 7.75 17 7.75L14.75 7.75L14.75 16.25L17 16.25C17.414 16.25 17.75 16.586 17.75 17C17.75 17.414 17.414 17.75 17 17.75L14 17.75C13.586 17.75 13.25 17.414 13.25 17L13.25 7C13.25 6.616 13.541 6.293 13.923 6.254L14 6.25L17 6.25Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 9.9 REA SVG: `delete.svg` (viewBox `0 0 24 24`)
const OPS_TL_DELETE: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M18 7.75C18.414 7.75 18.75 8.086 18.75 8.5C18.75 8.914 18.414 9.25 18 9.25L16.712 9.25L16.299 17.092C16.25 18.022 15.482 18.75 14.551 18.75L9.449 18.75C8.519 18.75 7.75 18.021 7.701 17.092L7.288 9.25L6 9.25C5.586 9.25 5.25 8.914 5.25 8.5C5.25 8.086 5.586 7.75 6 7.75L18 7.75ZM9.2 17.013C9.207 17.146 9.317 17.25 9.45 17.25L14.55 17.25C14.683 17.25 14.793 17.146 14.8 17.013L15.209 9.25L8.791 9.25L9.199 17.013ZM14 5.25C14.414 5.25 14.75 5.586 14.75 6C14.75 6.414 14.414 6.75 14 6.75L10 6.75C9.586 6.75 9.25 6.414 9.25 6C9.25 5.586 9.586 5.25 10 5.25L14 5.25Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 9.9 REA SVG: `add_marker.svg` (viewBox `0 0 24 24`)
const OPS_TL_MARKER: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M15.75 7C15.75 6.862 15.638 6.75 15.5 6.75L8.5 6.75C8.362 6.75 8.25 6.862 8.25 7L8.25 13.648L12 16.552L15.75 13.648L15.75 7ZM17.25 13.771C17.25 14.11 17.113 14.432 16.874 14.666L16.764 14.761L12.459 18.093C12.189 18.302 11.811 18.302 11.541 18.093L7.235 14.76C6.929 14.523 6.75 14.157 6.75 13.77L6.75 7C6.75 6.034 7.534 5.25 8.5 5.25L15.5 5.25C16.466 5.25 17.25 6.034 17.25 7L17.25 13.771Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 9.9 REA SVG: `/TimeLine/resources/ToolBar/video_expand.svg` (viewBox `0 0 24 24`)
const OPS_TL_VIDEO_EXPAND: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M8.326 16.255C8.326 15.796 8.698 15.424 9.158 15.424C9.617 15.424 9.989 15.796 9.989 16.255L9.989 17.919C9.989 18.378 9.617 18.75 9.158 18.75L5.832 18.75C5.372 18.75 5 18.378 5 17.919C5 17.459 5.372 17.087 5.832 17.087L8.326 17.087L8.326 16.255ZM8.326 13.181L8.326 10.518C8.326 10.059 8.699 9.686 9.158 9.686C9.617 9.686 9.989 10.059 9.989 10.518L9.989 13.181C9.989 13.64 9.617 14.012 9.158 14.012C8.698 14.012 8.326 13.64 8.326 13.181ZM8.326 7.495L8.326 6.663L5.832 6.663C5.372 6.663 5 6.291 5 5.832C5 5.372 5.372 5 5.832 5L9.158 5L9.243 5.004C9.662 5.047 9.989 5.401 9.989 5.832L9.989 7.495C9.989 7.954 9.617 8.326 9.158 8.326C8.698 8.326 8.326 7.954 8.326 7.495Z", color: rgba(0xFF, 0xFF, 0xFF, 0x4D) },
    DrawOp::FillNonZero { path: "M13.591 5L13.506 5.004C13.087 5.047 12.76 5.401 12.76 5.832L12.76 17.919C12.76 18.378 13.132 18.75 13.591 18.75L16.917 18.75C17.377 18.75 17.749 18.378 17.749 17.919C17.749 17.459 17.377 17.087 16.917 17.087L14.423 17.087L14.423 6.663L16.917 6.663C17.377 6.663 17.749 6.291 17.749 5.832C17.749 5.372 17.377 5 16.917 5L13.591 5Z", color: Color32::from_rgb(0xCA, 0xCA, 0xCA) },
    DrawOp::FillNonZero { path: "M18.75 9.139C18.819 8.954 19.08 8.954 19.148 9.139L19.46 9.982C19.718 10.68 20.269 11.23 20.967 11.488L21.811 11.801C21.995 11.869 21.995 12.131 21.811 12.199L20.967 12.512C20.269 12.77 19.718 13.32 19.46 14.018L19.148 14.861C19.08 15.046 18.819 15.046 18.75 14.861L18.438 14.018C18.179 13.32 17.629 12.77 16.932 12.512L16.088 12.199C15.903 12.131 15.903 11.869 16.088 11.801L16.932 11.488C17.629 11.23 18.179 10.68 18.438 9.982L18.75 9.139Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 9.9 REA SVG: `/TimeLine/resources/ToolBar/ai_smart_edit.svg` (viewBox `0 0 24 24`)
const OPS_TL_AI_SMART_EDIT: &[DrawOp] = &[
    DrawOp::Stroke { path: "M6.883 5.5L7.09 6.059C7.473 7.094 8.289 7.91 9.324 8.293L9.883 8.5L8.998 8.828C8.17 9.134 7.517 9.787 7.21 10.615L6.883 11.5L6.676 10.941C6.293 9.906 5.477 9.09 4.442 8.707L3.883 8.5L4.768 8.172C5.596 7.866 6.249 7.213 6.555 6.385L6.883 5.5Z", width: 1.200, color: Color32::from_rgb(0xD4, 0xD4, 0xD4) },
    DrawOp::FillEvenOdd { path: "M14.58 7.533C15.138 6.976 16.021 6.942 16.619 7.429L16.623 7.432L16.731 7.53L16.735 7.533L16.734 7.534L18.237 9.036L18.335 9.144L18.339 9.147C18.827 9.746 18.791 10.628 18.233 11.185L10.662 18.748L10.655 18.755L10.547 18.843L10.539 18.85L10.539 18.849C10.407 18.938 10.25 18.985 10.089 18.985L7.226 18.986L7.216 18.986L7.145 18.979L7.134 18.978L7.134 18.977C6.925 18.935 6.769 18.75 6.77 18.53L6.771 15.669C6.771 15.454 6.857 15.248 7.009 15.097L14.58 7.533ZM8.037 15.858L8.037 17.718L9.9 17.718L15.387 12.239L13.524 10.378L8.037 15.858ZM15.839 8.428C15.739 8.329 15.576 8.329 15.476 8.429L14.422 9.482L16.283 11.344L17.337 10.29L17.37 10.249C17.426 10.164 17.426 10.053 17.37 9.969L17.338 9.928L15.839 8.428Z", color: rgba(0xFF, 0xFF, 0xFF, 0xCC) },
];

// CapCut 9.9 REA SVG: `voiceover.svg` (viewBox `0 0 24 24`)
const OPS_TL_VOICEOVER: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M17 11.5C17.414 11.5 17.755 11.838 17.701 12.248C17.361 14.828 15.331 16.859 12.751 17.199L12.751 18.5C12.751 18.914 12.415 19.25 12.001 19.25C11.587 19.25 11.251 18.914 11.251 18.5L11.251 17.2C8.669 16.861 6.638 14.829 6.298 12.248C6.245 11.838 6.586 11.5 7 11.5C7.414 11.5 7.743 11.838 7.816 12.246C8.181 14.271 9.943 15.743 12.001 15.743C14.058 15.743 15.82 14.271 16.185 12.246C16.257 11.838 16.586 11.5 17 11.5Z", color: rgba(0xFF, 0xFF, 0xFF, 0xCC) },
    DrawOp::FillEvenOdd { path: "M12 5.25C13.519 5.25 14.75 6.481 14.75 8L14.75 11.5C14.75 13.019 13.519 14.25 12 14.25C10.481 14.25 9.25 13.019 9.25 11.5L9.25 8C9.25 6.481 10.481 5.25 12 5.25ZM12 6.75C11.31 6.75 10.75 7.31 10.75 8L10.75 11.5C10.75 12.19 11.31 12.75 12 12.75C12.69 12.75 13.25 12.19 13.25 11.5L13.25 8C13.25 7.31 12.69 6.75 12 6.75Z", color: rgba(0xFF, 0xFF, 0xFF, 0xCC) },
];

// CapCut 9.9 REA SVG: `main_track_magnet_on.svg` (viewBox `0 0 24 24`)
const OPS_TL_MAGNET_ON: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M4 0L20 0C22.209 0 24 1.791 24 4L24 20C24 22.209 22.209 24 20 24L4 24C1.791 24 0 22.209 0 20L0 4C0 1.791 1.791 0 4 0Z", color: Color32::from_rgb(0x1B, 0x1B, 0x1C) },
    DrawOp::FillNonZero { path: "M7 8.25C7.966 8.25 8.75 9.034 8.75 10L8.75 14C8.75 14.966 7.966 15.75 7 15.75L5 15.75C4.034 15.75 3.25 14.966 3.25 14L3.25 10C3.25 9.034 4.034 8.25 5 8.25L7 8.25ZM19.179 8.259C20.072 8.351 20.75 9.103 20.75 10L20.75 14C20.75 14.966 19.966 15.75 19 15.75L16 15.75C15.034 15.75 14.25 14.966 14.25 14L14.25 12.75L11.646 12.75L11.646 13.948C11.646 14.046 11.589 14.135 11.499 14.176C11.41 14.216 11.305 14.201 11.231 14.136L9.011 12.188C8.957 12.141 8.926 12.072 8.926 12C8.926 11.928 8.957 11.859 9.011 11.812L11.231 9.864C11.305 9.799 11.41 9.784 11.499 9.824C11.589 9.865 11.646 9.954 11.646 10.052L11.646 11.25L14.25 11.25L14.25 10C14.25 9.034 15.034 8.25 16 8.25L19 8.25L19.179 8.259ZM17.5 12.75C17.914 12.75 18.25 12.414 18.25 12C18.25 11.586 17.914 11.25 17.5 11.25L14.257 11.25L14.256 12.75L17.5 12.75Z", color: Color32::from_rgb(0x00, 0xC1, 0xCD) },
];

// CapCut 9.9 REA SVG: `main_track_magnet_off.svg` (viewBox `0 0 24 24`)
const OPS_TL_MAGNET_OFF: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M7 8.25C7.966 8.25 8.75 9.034 8.75 10L8.75 14C8.75 14.966 7.966 15.75 7 15.75L5 15.75C4.034 15.75 3.25 14.966 3.25 14L3.25 10C3.25 9.034 4.034 8.25 5 8.25L7 8.25ZM19.179 8.259C20.072 8.351 20.75 9.103 20.75 10L20.75 14C20.75 14.966 19.966 15.75 19 15.75L16 15.75C15.129 15.75 14.391 15.108 14.269 14.245L15.949 14.245C15.966 14.248 15.983 14.25 16 14.25L19 14.25C19.138 14.25 19.25 14.138 19.25 14L19.25 10C19.25 9.881 19.166 9.779 19.05 9.755L19 9.75L16 9.75C15.983 9.75 15.966 9.752 15.95 9.755L14.269 9.755C14.388 8.905 15.117 8.25 16 8.25L19 8.25L19.179 8.259ZM5 9.75C4.862 9.75 4.75 9.862 4.75 10L4.75 14C4.75 14.138 4.862 14.25 5 14.25L7 14.25C7.138 14.25 7.25 14.138 7.25 14L7.25 10C7.25 9.862 7.138 9.75 7 9.75L5 9.75ZM12.231 9.864C12.305 9.799 12.41 9.784 12.499 9.824C12.589 9.865 12.646 9.954 12.646 10.052L12.646 11.25L17 11.25C17.414 11.25 17.75 11.586 17.75 12C17.75 12.414 17.414 12.75 17 12.75L12.646 12.75L12.646 13.948C12.646 14.046 12.589 14.135 12.499 14.176C12.41 14.216 12.305 14.201 12.231 14.136L10.011 12.188C9.957 12.141 9.926 12.072 9.926 12C9.926 11.928 9.957 11.859 10.011 11.812L12.231 9.864Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 9.9 REA SVG: `auto_snapping_on.svg` (viewBox `0 0 24 24`)
const OPS_TL_SNAP_ON: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M4 0L20 0C22.209 0 24 1.791 24 4L24 20C24 22.209 22.209 24 20 24L4 24C1.791 24 0 22.209 0 20L0 4C0 1.791 1.791 0 4 0Z", color: Color32::from_rgb(0x1B, 0x1B, 0x1C) },
    DrawOp::FillNonZero { path: "M12 17.25C12.414 17.25 12.75 17.586 12.75 18L12.75 19.733C12.75 20.147 12.414 20.483 12 20.483C11.586 20.483 11.25 20.147 11.25 19.733L11.25 18C11.25 17.586 11.586 17.25 12 17.25ZM8.542 16.924C8.864 16.663 9.336 16.713 9.597 17.035C9.858 17.357 9.808 17.829 9.486 18.09L8.01 19.285C7.688 19.546 7.216 19.496 6.955 19.174C6.694 18.852 6.744 18.38 7.066 18.119L8.542 16.924ZM14.403 17.034C14.528 16.879 14.71 16.781 14.908 16.76C15.105 16.739 15.303 16.798 15.458 16.923L16.934 18.118C17.256 18.379 17.306 18.851 17.045 19.173C16.784 19.495 16.312 19.545 15.99 19.284L14.514 18.089C14.36 17.964 14.261 17.782 14.24 17.584C14.22 17.386 14.279 17.188 14.404 17.034ZM19 8.25C19.966 8.25 20.75 9.034 20.75 10L20.75 14C20.75 14.966 19.966 15.75 19 15.75L5 15.75C4.034 15.75 3.25 14.966 3.25 14L3.25 10C3.25 9.034 4.034 8.25 5 8.25L19 8.25ZM11.25 14.617L12.75 14.617L12.75 9.383L11.25 9.383L11.25 14.617ZM15.99 4.716C16.312 4.455 16.784 4.505 17.045 4.827C17.306 5.149 17.256 5.621 16.934 5.882L15.458 7.077C15.136 7.338 14.664 7.288 14.403 6.966C14.142 6.644 14.192 6.172 14.514 5.911L15.99 4.716ZM6.955 4.826C7.08 4.671 7.262 4.573 7.46 4.552C7.657 4.531 7.855 4.59 8.01 4.715L9.486 5.91C9.808 6.171 9.858 6.643 9.597 6.965C9.336 7.287 8.864 7.337 8.542 7.076L7.066 5.881C6.912 5.756 6.813 5.574 6.792 5.376C6.772 5.178 6.831 4.98 6.956 4.826ZM12 3.516C12.414 3.516 12.75 3.852 12.75 4.266L12.75 6C12.75 6.414 12.414 6.75 12 6.75C11.586 6.75 11.25 6.414 11.25 6L11.25 4.267C11.25 3.853 11.586 3.517 12 3.517Z", color: Color32::from_rgb(0x00, 0xC1, 0xCD) },
];

// CapCut 9.9 REA SVG: `auto_snapping_off.svg` (viewBox `0 0 24 24`)
const OPS_TL_SNAP_OFF: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M12 17.25C12.414 17.25 12.75 17.586 12.75 18L12.75 19.733C12.75 20.147 12.414 20.483 12 20.483C11.586 20.483 11.25 20.147 11.25 19.733L11.25 18C11.25 17.586 11.586 17.25 12 17.25ZM8.542 16.924C8.864 16.663 9.336 16.713 9.597 17.035C9.858 17.357 9.808 17.829 9.486 18.09L8.01 19.285C7.688 19.546 7.216 19.496 6.955 19.174C6.694 18.852 6.744 18.38 7.066 18.119L8.542 16.924ZM14.403 17.034C14.528 16.879 14.71 16.781 14.908 16.76C15.105 16.739 15.303 16.798 15.458 16.923L16.934 18.118C17.256 18.379 17.306 18.851 17.045 19.173C16.784 19.495 16.312 19.545 15.99 19.284L14.514 18.089C14.36 17.964 14.261 17.782 14.24 17.584C14.22 17.386 14.279 17.188 14.404 17.034ZM19 8.25C19.966 8.25 20.75 9.034 20.75 10L20.75 14C20.75 14.966 19.966 15.75 19 15.75L5 15.75C4.034 15.75 3.25 14.966 3.25 14L3.25 10C3.25 9.034 4.034 8.25 5 8.25L19 8.25ZM5 9.75C4.862 9.75 4.75 9.862 4.75 10L4.75 14C4.75 14.138 4.862 14.25 5 14.25L11.25 14.25L11.25 9.75L5 9.75ZM12.75 14.25L19 14.25C19.138 14.25 19.25 14.138 19.25 14L19.25 10C19.25 9.862 19.138 9.75 19 9.75L12.75 9.75L12.75 14.25ZM15.99 4.716C16.312 4.455 16.784 4.505 17.045 4.827C17.306 5.149 17.256 5.621 16.934 5.882L15.458 7.077C15.136 7.338 14.664 7.288 14.403 6.966C14.142 6.644 14.192 6.172 14.514 5.911L15.99 4.716ZM6.955 4.826C7.08 4.671 7.262 4.573 7.46 4.552C7.657 4.531 7.855 4.59 8.01 4.715L9.486 5.91C9.808 6.171 9.858 6.643 9.597 6.965C9.336 7.287 8.864 7.337 8.542 7.076L7.066 5.881C6.912 5.756 6.813 5.574 6.792 5.376C6.772 5.178 6.831 4.98 6.956 4.826ZM12 3.516C12.414 3.516 12.75 3.852 12.75 4.266L12.75 6C12.75 6.414 12.414 6.75 12 6.75C11.586 6.75 11.25 6.414 11.25 6L11.25 4.267C11.25 3.853 11.586 3.517 12 3.517Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 9.9 REA SVG: `linkage_on.svg` (viewBox `0 0 24 24`)
const OPS_TL_LINKAGE_ON: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M4 0L20 0C22.209 0 24 1.791 24 4L24 20C24 22.209 22.209 24 20 24L4 24C1.791 24 0 22.209 0 20L0 4C0 1.791 1.791 0 4 0Z", color: Color32::from_rgb(0x1B, 0x1B, 0x1C) },
    DrawOp::FillNonZero { path: "M9 8.25C9.966 8.25 10.75 9.034 10.75 10L8 10C7.448 10 7 10.448 7 11L7 13C7 13.552 7.448 14 8 14L10.75 14C10.75 14.966 9.966 15.75 9 15.75L5 15.75C4.034 15.75 3.25 14.966 3.25 14L3.25 10C3.25 9.034 4.034 8.25 5 8.25L9 8.25ZM19 8.25C19.966 8.25 20.75 9.034 20.75 10L20.75 14C20.75 14.966 19.966 15.75 19 15.75L15 15.75C14.034 15.75 13.25 14.966 13.25 14L16 14C16.552 14 17 13.552 17 13L17 11C17 10.448 16.552 10 16 10L13.25 10C13.25 9.034 14.034 8.25 15 8.25L19 8.25ZM15 11.25C15.414 11.25 15.75 11.586 15.75 12C15.75 12.414 15.414 12.75 15 12.75L9 12.75C8.586 12.75 8.25 12.414 8.25 12C8.25 11.586 8.586 11.25 9 11.25L15 11.25Z", color: Color32::from_rgb(0x00, 0xC1, 0xCD) },
];

// CapCut 9.9 REA SVG: `linkage_off.svg` (viewBox `0 0 24 24`)
const OPS_TL_LINKAGE_OFF: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M9 8.25C9.883 8.25 10.612 8.905 10.731 9.755L9.051 9.755C9.034 9.752 9.017 9.75 9 9.75L5 9.75C4.862 9.75 4.75 9.862 4.75 10L4.75 14C4.75 14.138 4.862 14.25 5 14.25L9 14.25C9.017 14.25 9.034 14.248 9.05 14.245L10.731 14.245C10.609 15.108 9.871 15.75 9 15.75L5 15.75C4.034 15.75 3.25 14.966 3.25 14L3.25 10C3.25 9.034 4.034 8.25 5 8.25L9 8.25ZM19 8.25C19.966 8.25 20.75 9.034 20.75 10L20.75 14C20.75 14.966 19.966 15.75 19 15.75L15 15.75C14.129 15.75 13.391 15.108 13.269 14.245L14.949 14.245C14.966 14.248 14.983 14.25 15 14.25L19 14.25C19.138 14.25 19.25 14.138 19.25 14L19.25 10C19.25 9.862 19.138 9.75 19 9.75L15 9.75C14.983 9.75 14.966 9.752 14.95 9.755L13.269 9.755C13.388 8.905 14.117 8.25 15 8.25L19 8.25ZM15 11.25C15.414 11.25 15.75 11.586 15.75 12C15.75 12.414 15.414 12.75 15 12.75L9 12.75C8.586 12.75 8.25 12.414 8.25 12C8.25 11.586 8.586 11.25 9 11.25L15 11.25Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 9.9 REA SVG: `preview_axis2_off.svg` (viewBox `0 0 24 24`)
const OPS_TL_PREVIEW_OFF: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M14.406 13.854C14.394 13.665 14.489 13.486 14.651 13.39C14.814 13.294 15.017 13.299 15.176 13.401L19.335 16.081C19.482 16.175 19.569 16.339 19.565 16.514C19.56 16.688 19.465 16.848 19.314 16.935L18.139 17.61L19.046 19.18C19.184 19.419 19.102 19.725 18.863 19.863L18.143 20.281C18.028 20.348 17.892 20.366 17.763 20.332C17.635 20.298 17.525 20.214 17.459 20.099L16.552 18.529L15.482 19.145C15.332 19.231 15.149 19.234 14.996 19.153C14.844 19.072 14.744 18.917 14.733 18.745L14.406 13.855ZM12 5.25C12.199 5.25 12.39 5.329 12.531 5.469C12.672 5.61 12.751 5.801 12.751 6L12.751 18C12.751 18.414 12.415 18.75 12.001 18.75C11.587 18.75 11.251 18.414 11.251 18L11.251 6C11.251 5.586 11.586 5.251 12 5.25ZM9.75 9.75L5 9.75C4.862 9.75 4.75 9.862 4.75 10L4.75 14C4.75 14.138 4.862 14.25 5 14.25L9.75 14.25L9.75 15.75L5 15.75C4.034 15.75 3.25 14.966 3.25 14L3.25 10C3.25 9.034 4.034 8.25 5 8.25L9.75 8.25L9.75 9.75ZM19 8.25C19.966 8.25 20.75 9.033 20.75 10L20.75 13C20.75 13.414 20.414 13.75 20 13.75C19.586 13.75 19.25 13.414 19.25 13L19.25 10C19.25 9.862 19.138 9.75 19 9.75L14.25 9.75L14.25 8.25L19 8.25Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 9.9 REA SVG: `preview_axis2_on.svg` (viewBox `0 0 24 24`)
const OPS_TL_PREVIEW_ON: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M4 0L20 0C22.209 0 24 1.791 24 4L24 20C24 22.209 22.209 24 20 24L4 24C1.791 24 0 22.209 0 20L0 4C0 1.791 1.791 0 4 0Z", color: Color32::from_rgb(0x1B, 0x1B, 0x1C) },
    DrawOp::FillNonZero { path: "M14.411 13.854C14.399 13.665 14.494 13.486 14.656 13.39C14.819 13.294 15.022 13.299 15.181 13.401L19.34 16.081C19.487 16.176 19.574 16.34 19.569 16.514C19.565 16.689 19.469 16.848 19.318 16.935L18.143 17.61L19.051 19.18C19.189 19.419 19.107 19.725 18.868 19.863L18.148 20.281C18.033 20.348 17.897 20.366 17.768 20.332C17.64 20.298 17.53 20.214 17.464 20.099L16.557 18.529L15.487 19.145C15.337 19.231 15.154 19.234 15.001 19.153C14.849 19.072 14.749 18.917 14.738 18.745L14.411 13.855ZM12 5.25C12.199 5.25 12.39 5.329 12.531 5.469C12.672 5.61 12.751 5.801 12.751 6L12.751 18C12.751 18.414 12.415 18.75 12.001 18.75C11.587 18.75 11.251 18.414 11.251 18L11.251 6C11.251 5.586 11.586 5.251 12 5.25ZM9.75 15.75L5 15.75C4.034 15.75 3.25 14.966 3.25 14L3.25 10C3.25 9.034 4.034 8.25 5 8.25L9.75 8.25L9.75 15.75ZM19 8.25C19.966 8.25 20.75 9.034 20.75 10L20.75 14C20.75 14.564 20.482 15.064 20.068 15.384L20.047 15.364L19.881 15.24L15.723 12.56L15.624 12.502C15.198 12.268 14.684 12.258 14.25 12.476L14.25 8.25L19 8.25Z", color: Color32::from_rgb(0x00, 0xC1, 0xCD) },
];

// CapCut 9.9 REA SVG: `/TimeLine/resources/ToolBar/timeline.svg` (`quicklyAdjustZoomFit`, viewBox `0 0 24 24`, 75% white)
const OPS_TL_ZOOM_FIT: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M10.28 12.28C11.573 10.988 13.669 10.988 14.962 12.28C16.072 13.391 16.227 15.092 15.431 16.37L16.169 17.108C16.462 17.401 16.462 17.876 16.169 18.169C15.876 18.462 15.401 18.462 15.108 18.169L14.37 17.431C13.092 18.228 11.391 18.072 10.28 16.962C8.987 15.669 8.987 13.573 10.28 12.28ZM13.901 13.341C13.194 12.634 12.048 12.634 11.341 13.341C10.634 14.048 10.634 15.194 11.341 15.901C12.048 16.608 13.194 16.608 13.901 15.901C14.608 15.194 14.608 14.048 13.901 13.341ZM19 6.25C19.966 6.25 20.75 7.034 20.75 8L20.75 13C20.75 13.966 19.966 14.75 19 14.75L18.5 14.75C18.086 14.75 17.75 14.414 17.75 14C17.75 13.586 18.086 13.25 18.5 13.25L19 13.25C19.138 13.25 19.25 13.138 19.25 13L19.25 8C19.25 7.862 19.138 7.75 19 7.75L17.25 7.75L17.25 10C17.25 10.414 16.914 10.75 16.5 10.75C16.086 10.75 15.75 10.414 15.75 10L15.75 7.75L12.75 7.75L12.75 9C12.75 9.414 12.414 9.75 12 9.75C11.586 9.75 11.25 9.414 11.25 9L11.25 7.75L8.25 7.75L8.25 10.5C8.25 10.914 7.914 11.25 7.5 11.25C7.086 11.25 6.75 10.914 6.75 10.5L6.75 7.75L5 7.75C4.862 7.75 4.75 7.862 4.75 8L4.75 13C4.75 13.138 4.862 13.25 5 13.25L7 13.25C7.414 13.25 7.75 13.586 7.75 14C7.75 14.414 7.414 14.75 7 14.75L5 14.75C4.034 14.75 3.25 13.966 3.25 13L3.25 8C3.25 7.034 4.034 6.25 5 6.25L19 6.25Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 9.9 REA SVG: magnifying glass minus (`zoom_in.svg` in CapCut RCC = visual zoom out `-`)
const OPS_TL_ZOOM_OUT: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M14.077 11.228C14.455 11.267 14.749 11.586 14.75 11.974C14.75 12.362 14.455 12.681 14.077 12.72L14 12.724L10 12.724C9.586 12.724 9.25 12.388 9.25 11.974C9.25 11.56 9.586 11.224 10 11.224L14 11.224L14.077 11.228Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
    DrawOp::FillEvenOdd { path: "M7.1 7.1C9.806 4.394 14.194 4.394 16.9 7.1C19.427 9.627 19.593 13.619 17.401 16.34L18.541 17.48C18.834 17.773 18.834 18.247 18.541 18.54C18.248 18.833 17.773 18.833 17.48 18.54L16.34 17.401C13.618 19.593 9.627 19.426 7.1 16.9C4.394 14.194 4.394 9.806 7.1 7.1ZM15.839 8.161C13.719 6.04 10.281 6.04 8.161 8.161C6.04 10.281 6.04 13.719 8.161 15.839C10.281 17.959 13.719 17.96 15.839 15.839C17.96 13.719 17.96 10.281 15.839 8.161Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 9.9 REA SVG: magnifying glass plus (`zoom_out.svg` in CapCut RCC = visual zoom in `+`)
const OPS_TL_ZOOM_IN: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M7.1 7.101C9.807 4.395 14.194 4.395 16.9 7.101C19.427 9.628 19.593 13.62 17.401 16.341L18.541 17.481C18.834 17.774 18.834 18.248 18.541 18.541C18.248 18.834 17.773 18.834 17.48 18.541L16.34 17.402C13.619 19.593 9.627 19.427 7.1 16.901C4.394 14.194 4.394 9.807 7.1 7.101ZM15.84 8.161C13.719 6.041 10.281 6.041 8.161 8.161C6.041 10.282 6.041 13.72 8.161 15.84C10.281 17.96 13.719 17.96 15.84 15.84C17.96 13.72 17.96 10.282 15.84 8.161ZM11.979 9.252C12.393 9.252 12.729 9.588 12.729 10.002L12.729 11.225L14 11.225L14.077 11.229C14.455 11.268 14.75 11.587 14.75 11.975C14.75 12.363 14.455 12.682 14.077 12.721L14 12.725L12.729 12.725L12.729 13.999L12.726 14.075C12.687 14.454 12.368 14.749 11.979 14.749C11.591 14.749 11.272 14.454 11.233 14.075L11.229 13.999L11.229 12.725L10 12.725C9.586 12.725 9.25 12.389 9.25 11.975C9.25 11.561 9.586 11.225 10 11.225L11.229 11.225L11.229 10.002C11.229 9.588 11.565 9.252 11.979 9.252Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 9.9 REA SVG: `header_normal.svg` (viewBox `0 0 14 14`)
const OPS_TL_PLAYHEAD: &[DrawOp] = &[
    DrawOp::Stroke { path: "M10 1C10.3 1 10.5 1.1 10.7 1.3C10.9 1.5 11 1.7 11 2L11 2L11 9C11 10.1 10.6 11.1 9.8 11.8C9.1 12.6 8.1 13 7 13C5.9 13 4.9 12.6 4.2 11.8C3.4 11.1 3 10.1 3 9L3 9L3 2C3 1.7 3.1 1.5 3.3 1.3C3.5 1.1 3.7 1 4 1L4 1L10 1Z", width: 2.000, color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
];

// CapCut 9.9 REA SVG: `menu_icon.svg` (viewBox `0 0 28 28`)
const OPS_PLAYER_MENU: &[DrawOp] = &[
    DrawOp::Stroke { path: "M8 9.4L20 9.4", width: 1.200, color: Color32::from_rgb(0x67, 0x67, 0x70) },
    DrawOp::Stroke { path: "M8 13.4L20 13.4", width: 1.200, color: Color32::from_rgb(0x67, 0x67, 0x70) },
    DrawOp::Stroke { path: "M8 17.4L20 17.4", width: 1.200, color: Color32::from_rgb(0x67, 0x67, 0x70) },
];

// CapCut 9.9 REA SVG: `play.svg` (viewBox `0 0 28 28`)
const OPS_PLAYER_PLAY: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M18.395 14L10.345 19.27L10.345 8.73Z", color: Color32::from_rgb(0xCE, 0xCE, 0xCE) },
    DrawOp::Stroke { path: "M18.395 14L10.345 19.27L10.345 8.73Z", width: 1.274, color: Color32::from_rgb(0xCE, 0xCE, 0xCE) },
];

// CapCut 9.9 REA SVG: `pause.svg` (viewBox `0 0 28 28`)
const OPS_PLAYER_PAUSE: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M10.15 8.75L12.25 8.75L12.25 19.25L10.15 19.25ZM15.75 8.75L17.85 8.75L17.85 19.25L15.75 19.25Z", color: Color32::from_rgb(0xD4, 0xD4, 0xD4) },
];

// CapCut 9.9 REA SVG: `quick_edit_entry.svg` (viewBox `0 0 20 20`)
const OPS_QUICK_EDIT_ENTRY: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M7.775 9.341C7.484 8.408 8.323 7.531 9.251 7.751L9.341 7.775L17.595 10.355C18.669 10.69 18.788 12.163 17.782 12.666L13.978 14.567L12.668 17.625C12.211 18.692 10.673 18.614 10.326 17.506L7.775 9.341ZM11.58 15.932L12.568 13.63L12.599 13.564C12.68 13.413 12.806 13.29 12.961 13.213L16.112 11.637L9.603 9.603L11.58 15.932Z", color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
    DrawOp::FillNonZero { path: "M15 2.5C16.381 2.5 17.5 3.619 17.5 5L17.5 6.667C17.5 7.127 17.127 7.5 16.667 7.5C16.206 7.5 15.833 7.127 15.833 6.667L15.833 5C15.833 4.54 15.46 4.167 15 4.167L5 4.167C4.54 4.167 4.167 4.54 4.167 5L4.167 15C4.167 15.46 4.54 15.833 5 15.833L6.25 15.833C6.71 15.833 7.083 16.206 7.083 16.667C7.083 17.127 6.71 17.5 6.25 17.5L5 17.5C3.619 17.5 2.5 16.381 2.5 15L2.5 5C2.5 3.619 3.619 2.5 5 2.5L15 2.5Z", color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
];

// CapCut 9.9 REA SVG: `editpilot_logo.svg` (viewBox `0 0 20 20`)
const OPS_EDITPILOT_LOGO: &[DrawOp] = &[
    DrawOp::FillMultiLinearGradient { path: "M12.372 5.072C12.508 4.743 12.983 4.748 13.108 5.088L13.419 5.928L13.43 5.955C13.541 6.234 13.766 6.452 14.047 6.557L14.888 6.868C15.233 6.995 15.233 7.483 14.888 7.611L14.047 7.922C13.756 8.029 13.527 8.259 13.419 8.55L13.108 9.391C12.981 9.735 12.493 9.736 12.365 9.391L12.054 8.55C11.95 8.268 11.731 8.044 11.453 7.932L11.426 7.922L10.585 7.611C10.246 7.485 10.241 7.01 10.569 6.874L10.585 6.868L11.426 6.557L11.453 6.546C11.732 6.434 11.95 6.21 12.054 5.929L12.365 5.088L12.372 5.072Z", x0: 1.666, y0: 9.999, x1: 18.332, y1: 9.941, stops: &[(0.0000, [0x57, 0xD5, 0xFF, 0xFF]), (0.2500, [0x34, 0xDB, 0xFB, 0xFF]), (0.5000, [0x00, 0xE1, 0xEC, 0xFF]), (0.7500, [0x00, 0xE5, 0xDB, 0xFF]), (1.0000, [0x18, 0xE9, 0xC7, 0xFF])] },
    DrawOp::FillMultiLinearGradient { path: "M10.001 1.666C10.657 1.666 11.215 1.978 11.652 2.404C12.086 2.827 12.444 3.401 12.735 4.05L11.253 4.713C11.014 4.177 10.758 3.799 10.519 3.566C10.284 3.337 10.111 3.289 10.001 3.289C9.884 3.289 9.689 3.345 9.426 3.625C9.161 3.906 8.885 4.357 8.637 4.981C8.484 5.363 8.348 5.796 8.233 6.27C8.68 6.229 9.14 6.203 9.609 6.194L9.641 7.816C9.047 7.828 8.477 7.868 7.937 7.932C7.859 8.582 7.817 9.276 7.817 9.999C7.817 10.721 7.859 11.414 7.936 12.062C8.585 12.14 9.277 12.182 9.999 12.182C10.723 12.182 11.417 12.14 12.066 12.062C12.131 11.522 12.171 10.951 12.183 10.358L13.805 10.39C13.796 10.859 13.77 11.319 13.729 11.766C14.203 11.651 14.635 11.515 15.018 11.362C15.642 11.114 16.093 10.838 16.374 10.573C16.653 10.31 16.71 10.115 16.71 9.998C16.71 9.888 16.662 9.715 16.432 9.48C16.2 9.241 15.822 8.985 15.286 8.746L15.948 7.264C16.597 7.554 17.171 7.913 17.594 8.347C18.021 8.784 18.333 9.342 18.333 9.998C18.333 10.708 17.968 11.301 17.486 11.755C17.006 12.207 16.355 12.577 15.618 12.87C14.991 13.12 14.271 13.326 13.486 13.481C13.32 14.324 13.095 15.092 12.819 15.752C12.527 16.454 12.161 17.073 11.716 17.53C11.269 17.99 10.69 18.333 10.001 18.333C9.291 18.333 8.698 17.968 8.244 17.486C7.792 17.006 7.422 16.355 7.129 15.618C6.878 14.989 6.672 14.268 6.517 13.482C5.73 13.327 5.009 13.121 4.38 12.87C3.643 12.577 2.992 12.207 2.512 11.755C2.031 11.301 1.666 10.708 1.666 9.998C1.666 9.309 2.009 8.73 2.468 8.283C2.925 7.838 3.545 7.472 4.246 7.18C4.907 6.904 5.675 6.679 6.518 6.513C6.672 5.728 6.879 5.008 7.129 4.38C7.422 3.643 7.792 2.992 8.244 2.512C8.698 2.031 9.291 1.666 10.001 1.666ZM11.771 13.725C11.199 13.778 10.606 13.805 9.999 13.805C9.394 13.805 8.803 13.778 8.232 13.726C8.347 14.201 8.484 14.634 8.637 15.018C8.885 15.642 9.161 16.093 9.426 16.374C9.689 16.653 9.884 16.71 10.001 16.71C10.116 16.71 10.302 16.657 10.554 16.398C10.808 16.137 11.076 15.716 11.321 15.128C11.492 14.718 11.644 14.247 11.771 13.725ZM6.274 8.228C5.752 8.355 5.28 8.507 4.871 8.678C4.283 8.923 3.862 9.191 3.601 9.445C3.342 9.697 3.289 9.883 3.289 9.998C3.289 10.115 3.345 10.31 3.625 10.573C3.906 10.838 4.357 11.114 4.981 11.362C5.364 11.515 5.798 11.651 6.273 11.767C6.221 11.196 6.194 10.604 6.194 9.999C6.194 9.393 6.221 8.8 6.274 8.228Z", x0: 1.666, y0: 9.999, x1: 18.332, y1: 9.941, stops: &[(0.0000, [0x57, 0xD5, 0xFF, 0xFF]), (0.2500, [0x34, 0xDB, 0xFB, 0xFF]), (0.5000, [0x00, 0xE1, 0xEC, 0xFF]), (0.7500, [0x00, 0xE5, 0xDB, 0xFF]), (1.0000, [0x18, 0xE9, 0xC7, 0xFF])] },
];

// CapCut 9.9 REA asset: `/TimeLine/resources/Canvas/placeHolderIcon.png` (`32×32`, `#CECECE` horizontal filmstrip
// with 4 sprocket rungs per side and center frame bar, zero play triangle).
const OPS_TL_PLACEHOLDER_FILM: &[DrawOp] = &[
    // Outer rounded frame (`x = 8.75..23.25`, `y = 10.5..21.5`, `r = 1.25`).
    DrawOp::Stroke { path: "M10 10.5L22 10.5C22.69 10.5 23.25 11.06 23.25 11.75L23.25 20.25C23.25 20.94 22.69 21.5 22 21.5L10 21.5C9.31 21.5 8.75 20.94 8.75 20.25L8.75 11.75C8.75 11.06 9.31 10.5 10 10.5Z", width: 1.150, color: Color32::from_rgb(0xCE, 0xCE, 0xCE) },
    // Left & right sprocket column inner walls + center horizontal frame divider.
    DrawOp::Stroke { path: "M11.25 10.5L11.25 21.5M20.75 10.5L20.75 21.5M11.25 16L20.75 16", width: 1.050, color: Color32::from_rgb(0xCE, 0xCE, 0xCE) },
    // 4 horizontal sprocket rungs on left and right columns (`placeHolderIcon@2x.png` rows 25, 29, 34, 38).
    DrawOp::Stroke { path: "M8.75 12.75L11.25 12.75M8.75 14.75L11.25 14.75M8.75 17.25L11.25 17.25M8.75 19.25L11.25 19.25M20.75 12.75L23.25 12.75M20.75 14.75L23.25 14.75M20.75 17.25L23.25 17.25M20.75 19.25L23.25 19.25", width: 0.950, color: Color32::from_rgb(0xCE, 0xCE, 0xCE) },
];

// CapCut 9.9 REA SVG: `/TimeLine/resources/Cursor/trackHeaderClose.svg` (`24×24`, fold timeline header `<|`)
const OPS_CURSOR_TRACK_HEADER_CLOSE: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M17.5 10.006L17.5 4L13.519 4L13.519 10.005L12.461 10.005L12.461 6.527L6.5 11.988L12.461 17.461L12.461 13.994L13.519 13.994L13.519 20L17.48 20L17.5 20L17.5 13.995L17.5 10.006Z", color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
    DrawOp::FillNonZero { path: "M11.48 8.766L8.16 11.989L11.48 15.24L11.48 12.981L14.5 12.981L14.5 18.981L14.519 18.981L16.44 18.981L16.46 18.981L16.46 12.981L16.46 11.04L16.46 5.04L14.519 5.04L14.519 5.06L14.5 5.06L14.5 11.02L11.48 11.02L11.48 8.766Z", color: Color32::from_rgb(0x00, 0x00, 0x00) },
];

// CapCut 9.9 REA SVG: `/TimeLine/resources/Cursor/trackHeaderOpen.svg` (`24×24`, expand timeline header `|>`)
const OPS_CURSOR_TRACK_HEADER_OPEN: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M6.5 10.006L6.5 4L10.481 4L10.481 10.005L11.539 10.005L11.539 6.527L17.5 11.988L11.539 17.461L11.539 13.994L10.481 13.994L10.481 20L6.52 20L6.5 20L6.5 13.995L6.5 10.006Z", color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
    DrawOp::FillNonZero { path: "M12.52 8.766L15.84 11.989L12.52 15.24L12.52 12.981L9.5 12.981L9.5 18.981L9.481 18.981L7.56 18.981L7.54 18.981L7.54 12.981L7.54 11.04L7.54 5.04L9.481 5.04L9.481 5.06L9.5 5.06L9.5 11.02L12.52 11.02L12.52 8.766Z", color: Color32::from_rgb(0x00, 0x00, 0x00) },
];

// CapCut 9.9 REA SVG: `/TimeLine/resources/Canvas/L-S.svg` (`3×18` left rough-cut handle tab outside cyan border)
const OPS_MEDIA_HANDLE_LEFT: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M3 0C1.34315 0 0 1.34315 0 3L0 15C0 16.6569 1.34315 18 3 18L3 0Z", color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
    DrawOp::FillNonZero { path: "M1 5.5L2 5.5L2 6.5L1 6.5ZM1 7L2 7L2 8L1 8ZM1 8.5L2 8.5L2 9.5L1 9.5ZM1 10L2 10L2 11L1 11ZM1 11.5L2 11.5L2 12.5L1 12.5Z", color: Color32::from_rgb(0xB2, 0xB2, 0xB2) },
];

// CapCut 9.9 REA SVG: `/TimeLine/resources/Canvas/R-S.svg` (`3×18` right rough-cut handle tab outside cyan border)
const OPS_MEDIA_HANDLE_RIGHT: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M0 0C1.65685 0 3 1.34315 3 3L3 15C3 16.6569 1.65685 18 0 18L0 0Z", color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
    DrawOp::FillNonZero { path: "M1 5.5L2 5.5L2 6.5L1 6.5ZM1 7L2 7L2 8L1 8ZM1 8.5L2 8.5L2 9.5L1 9.5ZM1 10L2 10L2 11L1 11ZM1 11.5L2 11.5L2 12.5L1 12.5Z", color: Color32::from_rgb(0xB2, 0xB2, 0xB2) },
];

// CapCut 9.9 REA SVG: `/MaterialPanel/resource/Base/add.svg` (`18×18`, `#FFFFFF`, `stroke-width: 1.35`, `stroke-linecap: square`)
// Exact square-capped cross: horizontal `(4.725..13.275, 8.325..9.675)` + vertical `(8.325..9.675, 4.725..13.275)`.
const OPS_MEDIA_CARD_ADD: &[DrawOp] = &[
    DrawOp::FillNonZero {
        path: "M4.725 8.325L13.275 8.325L13.275 9.675L4.725 9.675ZM8.325 4.725L9.675 4.725L9.675 13.275L8.325 13.275Z",
        color: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    },
];

// CapCut 9.9 REA SVG: `/TimeLine/resources/Canvas/TrackHeader/video.svg` (`16×16`)
const OPS_TH_VIDEO: &[DrawOp] = &[
    DrawOp::Stroke {
        path: "M2.635 3.827L13.365 3.827L13.365 12.173L2.635 12.173Z",
        width: 0.955,
        color: Color32::from_rgb(0x80, 0x80, 0x80),
    },
    DrawOp::FillEvenOdd {
        path: "M9.687 8.000L6.739 9.960L6.739 6.040L9.687 8.000Z",
        color: Color32::from_rgb(0x80, 0x80, 0x80),
    },
];

// CapCut 9.9 REA SVG: `/TimeLine/resources/Canvas/TrackHeader/lockOff.svg` (`16×16`)
const OPS_TH_LOCK_OFF: &[DrawOp] = &[
    DrawOp::Stroke {
        path: "M4.819 7.490L11.181 7.490L11.181 11.280L4.819 11.280Z",
        width: 1.273,
        color: Color32::from_rgb(0xFA, 0xFA, 0xFA),
    },
    DrawOp::Stroke {
        path: "M9.909 6.250L9.909 5.992C9.909 4.938 9.054 4.083 8.000 4.083C6.946 4.083 6.091 4.938 6.091 5.992L6.091 7.250",
        width: 1.273,
        color: Color32::from_rgb(0xFA, 0xFA, 0xFA),
    },
];

// CapCut 9.9 REA SVG: `/TimeLine/resources/Canvas/TrackHeader/lockOn.svg` (`16×16`)
const OPS_TH_LOCK_ON: &[DrawOp] = &[
    DrawOp::FillNonZero {
        path: "M4.819 7.490L11.181 7.490L11.181 11.280L4.819 11.280Z",
        color: Color32::from_rgb(0x00, 0xC1, 0xCD),
    },
    DrawOp::Stroke {
        path: "M4.819 7.490L11.181 7.490L11.181 11.280L4.819 11.280Z",
        width: 1.273,
        color: Color32::from_rgb(0x00, 0xC1, 0xCD),
    },
    DrawOp::Stroke {
        path: "M9.909 7.250L9.909 5.992C9.909 4.938 9.054 4.083 8.000 4.083C6.946 4.083 6.091 4.938 6.091 5.992L6.091 7.250",
        width: 1.273,
        color: Color32::from_rgb(0x00, 0xC1, 0xCD),
    },
];

// CapCut 9.9 REA SVG: `/TimeLine/resources/Canvas/TrackHeader/hideOff.svg` (`16×16`)
const OPS_TH_HIDE_OFF: &[DrawOp] = &[
    DrawOp::FillEvenOdd {
        path: "M8 11.246C11.102 11.246 13.117 8.758 13.117 8C13.117 7.242 11.098 4.754 8 4.754C4.949 4.754 2.883 7.242 2.883 8C2.883 8.758 4.949 11.246 8 11.246ZM8 10.336C5.754 10.336 4.031 8.504 4.031 8C4.031 7.578 5.754 5.664 8 5.664C10.246 5.664 11.973 7.578 11.973 8C11.973 8.504 10.246 10.336 8 10.336ZM8.004 9.863C9.039 9.863 9.867 9.012 9.867 8C9.867 6.961 9.039 6.141 8.004 6.141C6.965 6.141 6.133 6.961 6.133 8C6.137 9.012 6.965 9.863 8.004 9.863ZM8 8.570C7.684 8.570 7.426 8.313 7.426 8C7.426 7.684 7.684 7.426 8 7.426C8.316 7.426 8.574 7.684 8.574 8C8.574 8.313 8.316 8.570 8 8.570Z",
        color: Color32::from_rgb(0xFA, 0xFA, 0xFA),
    },
];

// CapCut 9.9 REA SVG: `/TimeLine/resources/Canvas/TrackHeader/hideOn.svg` (`16×16`)
const OPS_TH_HIDE_ON: &[DrawOp] = &[
    DrawOp::FillNonZero {
        path: "M10.971 11.409C11.092 11.530 11.287 11.534 11.404 11.409C11.529 11.280 11.525 11.097 11.404 10.976L5.014 4.589C4.893 4.468 4.697 4.468 4.576 4.589C4.459 4.702 4.459 4.905 4.576 5.022L10.971 11.409ZM11.315 10.194C12.389 9.452 13.049 8.476 13.049 8.050C13.049 7.300 11.049 4.847 7.998 4.847C7.369 4.847 6.783 4.952 6.252 5.124L7.338 6.214C7.545 6.136 7.768 6.093 8.002 6.093C9.088 6.093 9.971 6.960 9.971 8.050C9.971 8.284 9.928 8.507 9.842 8.714L11.315 10.194ZM7.998 11.253C8.662 11.253 9.275 11.136 9.826 10.944L8.732 9.851C8.510 9.952 8.260 10.007 8.002 10.007C6.912 10.007 6.029 9.112 6.029 8.050C6.029 7.784 6.084 7.534 6.186 7.304L4.752 5.870C3.623 6.620 2.951 7.616 2.951 8.050C2.951 8.796 4.986 11.253 7.998 11.253ZM9.189 7.976C9.189 7.335 8.670 6.815 8.025 6.815C7.998 6.815 7.971 6.815 7.943 6.819L9.182 8.058C9.186 8.030 9.189 8.003 9.189 7.976ZM6.799 8.022C6.799 8.663 7.326 9.183 7.963 9.183C7.994 9.183 8.021 9.179 8.053 9.179L6.803 7.929C6.803 7.960 6.799 7.991 6.799 8.022Z",
        color: Color32::from_rgb(0x00, 0xC1, 0xCD),
    },
];

// CapCut 9.9 REA SVG: `/TimeLine/resources/Canvas/TrackHeader/muteOff.svg` (`16×16`)
const OPS_TH_MUTE_OFF: &[DrawOp] = &[
    DrawOp::FillEvenOdd {
        path: "M3.942 9.890L5.102 9.890C5.128 9.890 5.155 9.899 5.181 9.921L6.930 11.485C7.172 11.701 7.356 11.802 7.607 11.802C7.971 11.802 8.248 11.525 8.248 11.160L8.248 4.854C8.248 4.489 7.971 4.199 7.602 4.199C7.361 4.199 7.185 4.300 6.930 4.529L5.181 6.080C5.155 6.106 5.128 6.115 5.102 6.115L3.942 6.115C3.261 6.115 2.905 6.489 2.905 7.201L2.905 8.809C2.905 9.521 3.261 9.890 3.942 9.890ZM4.078 8.959C3.964 8.959 3.906 8.897 3.906 8.787L3.906 7.223C3.906 7.108 3.964 7.047 4.078 7.047L5.326 7.047C5.449 7.047 5.532 7.025 5.629 6.937L7.123 5.570C7.141 5.553 7.163 5.544 7.189 5.544C7.220 5.544 7.246 5.566 7.246 5.605L7.246 10.396C7.246 10.435 7.220 10.461 7.189 10.461C7.167 10.461 7.145 10.453 7.123 10.431L5.629 9.073C5.537 8.985 5.449 8.959 5.326 8.959L4.078 8.959ZM11.531 11.116C11.773 11.257 12.063 11.200 12.221 10.962C12.779 10.141 13.096 9.090 13.096 7.996C13.096 6.902 12.779 5.843 12.221 5.030C12.063 4.792 11.773 4.735 11.531 4.876C11.267 5.030 11.237 5.351 11.417 5.641C11.843 6.295 12.089 7.126 12.089 7.996C12.089 8.862 11.839 9.692 11.417 10.352C11.237 10.637 11.267 10.958 11.531 11.116ZM9.677 9.960C9.909 10.106 10.195 10.048 10.349 9.837C10.705 9.345 10.916 8.690 10.916 7.996C10.916 7.302 10.705 6.647 10.349 6.150C10.195 5.939 9.909 5.887 9.677 6.032C9.426 6.190 9.369 6.493 9.575 6.827C9.791 7.148 9.909 7.561 9.909 7.996C9.909 8.431 9.786 8.844 9.575 9.165C9.373 9.499 9.426 9.802 9.677 9.960Z",
        color: Color32::from_rgb(0xFA, 0xFA, 0xFA),
    },
];

// CapCut 9.9 REA SVG: `/TimeLine/resources/Canvas/TrackHeader/muteOn.svg` (`16×16`)
const OPS_TH_MUTE_ON: &[DrawOp] = &[
    DrawOp::FillNonZero {
        path: "M11.122 11.553C11.243 11.670 11.439 11.674 11.556 11.553C11.673 11.432 11.677 11.240 11.556 11.119L4.880 4.447C4.759 4.326 4.564 4.326 4.443 4.447C4.325 4.564 4.325 4.764 4.443 4.881L11.122 11.553ZM9.810 8.682L9.810 5.068C9.810 4.744 9.568 4.486 9.236 4.486C9.025 4.486 8.865 4.572 8.642 4.779L7.286 6.037C7.275 6.049 7.263 6.057 7.243 6.057L7.181 6.057L9.810 8.682ZM6.025 9.525L7.052 9.525C7.079 9.525 7.103 9.533 7.126 9.553L8.642 10.963C8.849 11.158 9.021 11.244 9.240 11.244C9.482 11.244 9.673 11.119 9.763 10.889L5.333 6.463C5.181 6.623 5.103 6.861 5.103 7.174L5.103 8.564C5.103 9.197 5.419 9.525 6.025 9.525Z",
        color: Color32::from_rgb(0x00, 0xC1, 0xCD),
    },
];

// CapCut 9.9 REA SVG: `/TextEditor/resources/more.svg` (`21×20`, 3 `#B2B2B2` dots)
const OPS_TH_MORE: &[DrawOp] = &[
    DrawOp::FillNonZero {
        path: "M5.771 8.636C6.524 8.636 7.134 9.247 7.134 10.000C7.134 10.753 6.524 11.364 5.771 11.364C5.018 11.364 4.407 10.753 4.407 10.000C4.407 9.247 5.018 8.636 5.771 8.636ZM10.316 8.636C11.069 8.636 11.680 9.247 11.680 10.000C11.680 10.753 11.069 11.364 10.316 11.364C9.563 11.364 8.952 10.753 8.952 10.000C8.952 9.247 9.563 8.636 10.316 8.636ZM14.862 8.636C15.615 8.636 16.225 9.247 16.225 10.000C16.225 10.753 15.615 11.364 14.862 11.364C14.108 11.364 13.498 10.753 13.498 10.000C13.498 9.247 14.108 8.636 14.862 8.636Z",
        color: Color32::from_rgb(0xB2, 0xB2, 0xB2),
    },
];

// CapCut 9.9 REA SVG: `/TimeLine/resources/Canvas/TrackHeader/btncoverEdit.svg` (`18×18`)
const OPS_TH_COVER_EDIT: &[DrawOp] = &[
    DrawOp::Stroke {
        path: "M10.849 2.841L13.917 5.896L7.444 12.336L4.178 12.533L4.376 9.281L10.849 2.841ZM3.139 15.727L14.289 15.727",
        width: 1.5,
        color: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    },
];

// CapCut 9.9 REA SVG: `/FunctionPanel/resources/reset.svg` (`23×22`)
const OPS_INSP_RESET: &[DrawOp] = &[
    DrawOp::Stroke {
        path: "M9.806 10.320L6.007 10.670C6.131 8.893 7.108 7.208 8.767 6.250C11.418 4.719 14.808 5.628 16.339 8.279C17.870 10.931 16.962 14.321 14.310 15.852C12.109 17.123 9.399 16.713 7.666 15.020",
        width: 1.3,
        color: Color32::from_rgb(0xB8, 0xB8, 0xBE),
    },
];

// CapCut 9.9 REA SVGs: `/FunctionPanel/resources/segAlign*.svg` (`26..27×23`)
const OPS_INSP_ALIGN_LEFT: &[DrawOp] = &[
    DrawOp::Stroke { path: "M9.5 9.805L19.5 9.805M9.5 13.805L15.5 13.805", width: 2.0, color: Color32::from_rgb(0xFA, 0xFA, 0xFA) },
    DrawOp::Stroke { path: "M7.5 5.805L7.5 17.805", width: 1.3, color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
];
const OPS_INSP_ALIGN_HCENTER: &[DrawOp] = &[
    DrawOp::Stroke { path: "M7.338 9.730L19.338 9.730M9.338 13.731L17.338 13.731", width: 2.0, color: Color32::from_rgb(0xFA, 0xFA, 0xFA) },
    DrawOp::Stroke { path: "M13.338 5.730L13.338 17.731", width: 1.3, color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
];
const OPS_INSP_ALIGN_RIGHT: &[DrawOp] = &[
    DrawOp::Stroke { path: "M17.175 9.805L7.175 9.805M17.175 13.805L11.175 13.805", width: 2.0, color: Color32::from_rgb(0xFA, 0xFA, 0xFA) },
    DrawOp::Stroke { path: "M19.175 5.805L19.175 17.805", width: 1.3, color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
];
const OPS_INSP_ALIGN_TOP: &[DrawOp] = &[
    DrawOp::Stroke { path: "M11.088 8.230L11.088 18.231M15.088 8.230L15.088 14.231", width: 2.0, color: Color32::from_rgb(0xFA, 0xFA, 0xFA) },
    DrawOp::Stroke { path: "M7.087 6.230L19.088 6.230", width: 1.3, color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
];
const OPS_INSP_ALIGN_VCENTER: &[DrawOp] = &[
    DrawOp::Stroke { path: "M11.350 17.731L11.350 5.730M15.350 15.731L15.350 7.730", width: 2.0, color: Color32::from_rgb(0xFA, 0xFA, 0xFA) },
    DrawOp::Stroke { path: "M7.350 11.731L19.350 11.731", width: 1.3, color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
];
const OPS_INSP_ALIGN_BOTTOM: &[DrawOp] = &[
    DrawOp::Stroke { path: "M12.125 15.731L12.125 5.730M16.125 15.731L16.125 9.730", width: 2.0, color: Color32::from_rgb(0xFA, 0xFA, 0xFA) },
    DrawOp::Stroke { path: "M8.125 17.731L20.125 17.731", width: 1.3, color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
];
const OPS_INSP_DIST_H: &[DrawOp] = &[
    DrawOp::Stroke { path: "M9.0 17.75L9.0 5.75M17.0 17.75L17.0 5.75", width: 1.3, color: Color32::from_rgb(0x50, 0x50, 0x57) },
    DrawOp::Stroke { path: "M13.0 14.375L13.0 8.375", width: 2.0, color: Color32::from_rgb(0x50, 0x50, 0x57) },
];
const OPS_INSP_DIST_V: &[DrawOp] = &[
    DrawOp::Stroke { path: "M7.0 7.75L19.0 7.75M7.0 15.75L19.0 15.75", width: 1.3, color: Color32::from_rgb(0x50, 0x50, 0x57) },
    DrawOp::Stroke { path: "M10.0 11.75L16.0 11.75", width: 2.0, color: Color32::from_rgb(0x50, 0x50, 0x57) },
];

// CapCut 9.9 REA SVG: `/TimeLine/resources/Cursor/cutLeft.svg` (`24×24`, rough-cut left trim cursor)
const OPS_CURSOR_CUT_LEFT: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M13.310 22.000L13.190 21.950C11.576 21.225 10.538 19.619 10.540 17.850L10.540 6.200C10.538 4.431 11.576 2.825 13.190 2.100L13.270 2.100L13.400 2.100C13.682 2.100 13.910 2.328 13.910 2.610L13.910 21.440C13.910 21.575 13.856 21.705 13.761 21.801C13.665 21.896 13.535 21.950 13.400 21.950ZM19.870 16.610C19.757 16.611 19.646 16.580 19.550 16.520L17.950 15.520C17.816 15.433 17.723 15.296 17.690 15.140C17.659 14.985 17.688 14.825 17.770 14.690L19.460 12.000L17.770 9.390C17.688 9.250 17.666 9.083 17.709 8.926C17.753 8.770 17.858 8.638 18.000 8.560L19.600 7.560C19.696 7.501 19.807 7.470 19.920 7.470C20.125 7.467 20.317 7.569 20.430 7.740L22.980 11.740C23.110 11.937 23.110 12.193 22.980 12.390L20.430 16.390C20.285 16.540 20.074 16.604 19.870 16.560ZM4.130 16.610C3.925 16.613 3.733 16.511 3.620 16.340L1.070 12.340C0.941 12.139 0.941 11.881 1.070 11.680L3.620 7.680C3.733 7.509 3.925 7.407 4.130 7.410C4.243 7.410 4.354 7.441 4.450 7.500L6.050 8.500C6.184 8.586 6.278 8.722 6.312 8.878C6.346 9.033 6.316 9.196 6.230 9.330L4.540 12.000L6.230 14.610C6.312 14.745 6.341 14.905 6.310 15.060C6.277 15.216 6.184 15.353 6.050 15.440L4.450 16.440C4.354 16.500 4.243 16.531 4.130 16.530Z", color: Color32::from_rgb(0x04, 0x00, 0x00) },
    DrawOp::FillEvenOdd { path: "M13.400 2.450C13.459 2.455 13.505 2.501 13.510 2.560L13.510 21.440C13.505 21.499 13.459 21.545 13.400 21.550L13.350 21.550C11.881 20.886 10.938 19.422 10.940 17.810L10.940 6.200C10.938 4.588 11.881 3.124 13.350 2.460L13.400 2.460ZM19.870 7.850C19.938 7.849 20.002 7.883 20.040 7.940L22.600 11.940C22.639 12.008 22.639 12.092 22.600 12.160L20.040 16.160C20.002 16.217 19.938 16.251 19.870 16.250C19.837 16.259 19.803 16.259 19.770 16.250L18.170 15.250C18.080 15.187 18.053 15.065 18.110 14.970L19.860 12.260C19.899 12.192 19.899 12.108 19.860 12.040L18.110 9.170C18.055 9.078 18.081 8.959 18.170 8.900L19.770 7.900C19.803 7.891 19.837 7.891 19.870 7.900ZM4.130 7.900C4.163 7.891 4.197 7.891 4.230 7.900L5.830 8.900C5.919 8.959 5.945 9.078 5.890 9.170L4.140 11.890C4.101 11.958 4.101 12.042 4.140 12.110L5.890 14.820C5.947 14.915 5.920 15.037 5.830 15.100L4.230 16.100C4.197 16.109 4.163 16.109 4.130 16.100C4.085 16.105 4.039 16.095 4.000 16.070L1.440 12.070C1.401 12.002 1.401 11.918 1.440 11.850L4.000 7.930C4.038 7.873 4.102 7.839 4.170 7.840ZM13.400 1.650L13.230 1.650L13.030 1.730C11.273 2.523 10.142 4.272 10.140 6.200L10.140 17.800C10.137 19.721 11.254 21.468 13.000 22.270L13.150 22.340L13.370 22.340C13.611 22.340 13.843 22.244 14.013 22.073C14.184 21.903 14.280 21.671 14.280 21.430L14.280 2.560C14.280 2.319 14.184 2.087 14.013 1.917C13.843 1.746 13.611 1.650 13.370 1.650ZM19.870 7.000C19.678 7.000 19.491 7.056 19.330 7.160L17.740 8.160C17.277 8.459 17.143 9.076 17.440 9.540L19.000 12.000L17.460 14.390C17.163 14.854 17.297 15.471 17.760 15.770L19.350 16.770C19.511 16.874 19.698 16.930 19.890 16.930C20.228 16.932 20.544 16.762 20.730 16.480L23.290 12.480C23.501 12.151 23.501 11.729 23.290 11.400L20.730 7.400C20.529 7.131 20.206 6.980 19.870 7.000ZM4.130 7.000C3.792 6.998 3.476 7.168 3.290 7.450L0.730 11.450C0.519 11.779 0.519 12.201 0.730 12.530L3.290 16.530C3.476 16.812 3.792 16.982 4.130 16.980C4.322 16.980 4.509 16.924 4.670 16.820L6.260 15.820C6.723 15.521 6.857 14.904 6.560 14.440L5.000 12.000L6.560 9.610C6.857 9.146 6.723 8.529 6.260 8.230L4.670 7.230C4.517 7.101 4.329 7.021 4.130 7.000Z", color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
];

// CapCut 9.9 REA SVG: `/TimeLine/resources/Cursor/cutRight.svg` (`24×24`, rough-cut right trim cursor)
const OPS_CURSOR_CUT_RIGHT: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M11.000 22.000C10.866 22.000 10.737 21.946 10.643 21.850C10.549 21.754 10.497 21.624 10.500 21.490L10.500 2.560C10.497 2.426 10.549 2.296 10.643 2.200C10.737 2.104 10.866 2.050 11.000 2.050L11.090 2.050L11.210 2.100C12.826 2.824 13.867 4.429 13.870 6.200L13.870 17.800C13.867 19.571 12.826 21.176 11.210 21.900L11.130 21.900ZM19.830 16.610C19.717 16.611 19.606 16.580 19.510 16.520L17.910 15.520C17.776 15.433 17.683 15.296 17.650 15.140C17.619 14.985 17.648 14.825 17.730 14.690L19.460 12.000L17.770 9.390C17.688 9.250 17.666 9.083 17.709 8.926C17.753 8.770 17.858 8.638 18.000 8.560L19.600 7.560C19.696 7.501 19.807 7.470 19.920 7.470C20.125 7.467 20.317 7.569 20.430 7.740L22.980 11.740C23.110 11.937 23.110 12.193 22.980 12.390L20.430 16.390C20.285 16.540 20.074 16.604 19.870 16.560ZM4.090 16.610C3.885 16.613 3.693 16.511 3.580 16.340L1.030 12.340C0.900 12.143 0.900 11.887 1.030 11.690L3.580 7.690C3.693 7.519 3.885 7.417 4.090 7.420C4.203 7.420 4.314 7.451 4.410 7.510L6.010 8.510C6.144 8.596 6.238 8.732 6.272 8.888C6.306 9.043 6.276 9.206 6.190 9.340L4.550 12.000L6.230 14.610C6.316 14.744 6.346 14.907 6.312 15.062C6.278 15.218 6.184 15.354 6.050 15.440L4.450 16.440C4.354 16.500 4.243 16.531 4.130 16.530Z", color: Color32::from_rgb(0x04, 0x00, 0x00) },
    DrawOp::FillEvenOdd { path: "M11.000 2.450L11.050 2.450C12.540 3.103 13.504 4.573 13.510 6.200L13.510 17.800C13.507 19.414 12.561 20.876 11.090 21.540L11.000 21.540C10.943 21.535 10.900 21.487 10.900 21.430L10.900 2.560C10.900 2.503 10.943 2.455 11.000 2.450ZM19.830 7.840C19.898 7.839 19.962 7.873 20.000 7.930L22.560 11.930C22.599 11.998 22.599 12.082 22.560 12.150L20.000 16.150C19.962 16.207 19.898 16.241 19.830 16.240C19.797 16.249 19.763 16.249 19.730 16.240L18.130 15.240C18.040 15.177 18.013 15.055 18.070 14.960L19.820 12.250C19.859 12.182 19.859 12.098 19.820 12.030L18.110 9.170C18.055 9.078 18.081 8.959 18.170 8.900L19.770 7.900C19.803 7.891 19.837 7.891 19.870 7.900ZM4.130 7.900C4.163 7.891 4.197 7.891 4.230 7.900L5.830 8.900C5.919 8.959 5.945 9.078 5.890 9.170L4.140 11.890C4.101 11.958 4.101 12.042 4.140 12.110L5.890 14.820C5.947 14.915 5.920 15.037 5.830 15.100L4.230 16.100C4.197 16.109 4.163 16.109 4.130 16.100C4.085 16.105 4.039 16.095 4.000 16.070L1.440 12.070C1.401 12.002 1.401 11.918 1.440 11.850L4.000 7.930C4.038 7.873 4.102 7.839 4.170 7.840ZM11.000 1.650C10.760 1.650 10.529 1.746 10.360 1.917C10.191 2.088 10.097 2.320 10.100 2.560L10.100 21.440C10.097 21.680 10.191 21.912 10.360 22.083C10.529 22.254 10.760 22.350 11.000 22.350L11.180 22.350L11.380 22.270C13.136 21.475 14.265 19.727 14.270 17.800L14.270 6.200C14.265 4.273 13.136 2.525 11.380 1.730L11.220 1.660ZM19.870 7.000C19.678 7.000 19.491 7.056 19.330 7.160L17.740 8.160C17.277 8.459 17.143 9.076 17.440 9.540L19.000 12.000L17.460 14.390C17.163 14.854 17.297 15.471 17.760 15.770L19.350 16.770C19.511 16.874 19.698 16.930 19.890 16.930C20.228 16.932 20.544 16.762 20.730 16.480L23.290 12.480C23.501 12.151 23.501 11.729 23.290 11.400L20.730 7.400C20.529 7.131 20.206 6.980 19.870 7.000ZM4.130 7.000C3.792 6.998 3.476 7.168 3.290 7.450L0.730 11.450C0.519 11.779 0.519 12.201 0.730 12.530L3.290 16.530C3.476 16.812 3.792 16.982 4.130 16.980C4.322 16.980 4.509 16.924 4.670 16.820L6.260 15.820C6.723 15.521 6.857 14.904 6.560 14.440L5.000 12.000L6.560 9.610C6.857 9.146 6.723 8.529 6.260 8.230L4.670 7.230C4.517 7.101 4.329 7.021 4.130 7.000Z", color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
];

// CapCut 9.9 REA SVG: `TimeLine\resources\Cursor\header_normal_pressed.svg` (`14×14`, solid white playhead cap)
const OPS_TL_PLAYHEAD_PRESSED: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M10 1C10.3 1 10.5 1.1 10.7 1.3C10.9 1.5 11 1.7 11 2L11 2L11 9C11 10.1 10.6 11.1 9.8 11.8C9.1 12.6 8.1 13 7 13C5.9 13 4.9 12.6 4.2 11.8C3.4 11.1 3 10.1 3 9L3 9L3 2C3 1.7 3.1 1.5 3.3 1.3C3.5 1.1 3.7 1 4 1L4 1L10 1Z", color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
    DrawOp::Stroke { path: "M10 1C10.3 1 10.5 1.1 10.7 1.3C10.9 1.5 11 1.7 11 2L11 2L11 9C11 10.1 10.6 11.1 9.8 11.8C9.1 12.6 8.1 13 7 13C5.9 13 4.9 12.6 4.2 11.8C3.4 11.1 3 10.1 3 9L3 9L3 2C3 1.7 3.1 1.5 3.3 1.3C3.5 1.1 3.7 1 4 1L4 1L10 1Z", width: 2.000, color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
];

// CapCut 9.9 REA SVG: `TimeLine\resources\Cursor\movable_cursor.svg` (`25×25`, horizontal scrub cursor)
const OPS_CURSOR_MOVABLE_HORIZONTAL: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M10.592 4.602L10.592 10.608L9.571 10.608L9.571 7.142L3.592 12.614L9.571 18.075L9.571 14.597L10.592 14.597L10.592 20.602L10.612 20.602L14.573 20.602L14.573 14.596L15.631 14.596L15.631 18.063L21.592 12.59L15.631 7.129L15.631 10.607L14.573 10.607L14.573 4.602L10.592 4.602Z", color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
    DrawOp::FillEvenOdd { path: "M19.932 12.59L16.612 9.367L16.612 11.621L13.592 11.621L13.592 5.661L13.573 5.661L13.573 5.641L11.632 5.641L11.632 11.641L8.572 11.641L8.572 9.361L5.252 12.612L8.572 15.836L8.572 13.582L11.632 13.582L11.632 19.582L11.652 19.582L13.573 19.582L13.592 19.582L13.592 13.582L16.612 13.582L16.612 15.841L19.932 12.59Z", color: Color32::from_rgb(0x00, 0x00, 0x00) },
];

// Fallback vector `DragCopyCursor` (`32×32`, standard arrow + exact `9×9` `[+]` square at `(11..20, 20..29)`).
const OPS_CURSOR_DRAG_COPY: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M0 0L0 16.5L4 12.8L6.8 18.5L9.5 17.2L6.8 11.8L11.8 11.8Z", color: Color32::from_rgb(0x00, 0x00, 0x00) },
    DrawOp::FillNonZero { path: "M1 2.2L1 14.3L4.2 11.4L7.1 17.2L8.3 16.6L5.5 10.9L9.8 10.9Z", color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
    DrawOp::FillNonZero { path: "M11 20L20 20L20 29L11 29Z", color: Color32::from_rgb(0x00, 0x00, 0x00) },
    DrawOp::FillNonZero { path: "M12 21L19 21L19 28L12 28Z", color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
    DrawOp::FillNonZero { path: "M15 22L16 22L16 27L15 27ZM13 24L18 24L18 25L13 25Z", color: Color32::from_rgb(0x00, 0x00, 0x00) },
];

// CapCut 9.9 REA SVG: `FunctionPanel\resources\function_assistant\AI-generated.svg` (`16×16`)
const OPS_PROJ_ANALYZE_STAR: &[DrawOp] = &[
    DrawOp::FillMultiLinearGradient { path: "M7.556 1.642C7.625 1.457 7.801 1.334 7.998 1.334C8.196 1.334 8.372 1.457 8.441 1.642L9.135 3.516C9.709 5.067 10.931 6.29 12.482 6.864L14.356 7.557C14.542 7.625 14.665 7.802 14.665 8C14.665 8.198 14.542 8.375 14.356 8.443L12.482 9.136C10.931 9.71 9.709 10.933 9.135 12.484L8.441 14.358C8.372 14.543 8.196 14.666 7.999 14.666C7.801 14.666 7.625 14.543 7.556 14.358L6.862 12.484C6.288 10.933 5.066 9.71 3.515 9.136L1.64 8.443C1.454 8.375 1.331 8.198 1.331 8C1.331 7.802 1.454 7.625 1.64 7.557L3.514 6.864C5.065 6.29 6.287 5.067 6.861 3.516L7.555 1.642ZM12.844 0.775C12.868 0.71 12.93 0.667 12.999 0.667C13.068 0.667 13.13 0.71 13.154 0.775L13.396 1.43C13.597 1.973 14.026 2.401 14.568 2.602L15.224 2.845C15.289 2.869 15.332 2.931 15.332 3C15.332 3.069 15.289 3.131 15.224 3.155L14.568 3.398C14.025 3.598 13.598 4.027 13.397 4.57L13.153 5.225C13.129 5.29 13.067 5.333 12.998 5.333C12.929 5.333 12.867 5.29 12.843 5.225L12.601 4.57C12.4 4.027 11.972 3.599 11.429 3.398L10.773 3.155C10.708 3.131 10.665 3.069 10.665 3C10.665 2.931 10.708 2.869 10.773 2.845L11.429 2.602C11.972 2.402 12.399 1.973 12.601 1.43L12.844 0.775Z", x0: 1.332, y0: 0.667, x1: 15.332, y1: 0.667, stops: &[(0.0000, [0x57, 0xD5, 0xFF, 0xFF]), (0.2500, [0x34, 0xDB, 0xF8, 0xFF]), (0.5000, [0x00, 0xE1, 0xEC, 0xFF]), (0.7500, [0x00, 0xE5, 0xDB, 0xFF]), (1.0000, [0x18, 0xE9, 0xC7, 0xFF])] },
];

// CapCut 9.9 REA SVG: `FunctionPanel\resources\function_assistant\vip.svg` (`14×14`)
const OPS_PROJ_VIP_DIAMOND: &[DrawOp] = &[
    DrawOp::FillMultiLinearGradient { path: "M10.876 2.791C10.812 2.688 10.7 2.625 10.579 2.625L3.421 2.625C3.3 2.625 3.188 2.688 3.124 2.791L1.459 5.478C1.373 5.617 1.394 5.796 1.51 5.911L6.753 11.129C6.89 11.265 7.11 11.265 7.247 11.129L12.491 5.911C12.606 5.796 12.627 5.617 12.541 5.478L10.876 2.791Z", x0: 11.000, y0: 2.500, x1: 6.500, y1: 14.500, stops: &[(0.0000, [0xA8, 0x75, 0xFF, 0xFF]), (1.0000, [0x6D, 0x8C, 0xFF, 0xFF])] },
    DrawOp::FillNonZero { path: "M6.754 5.554C7.936 5.554 9.124 6.764 9.124 7.89C9.124 6.77 10.316 5.554 11.473 5.554C10.316 5.554 9.124 4.365 9.124 3.192C9.124 4.366 7.949 5.554 6.754 5.554Z", color: Color32::from_rgb(0xFF, 0xFF, 0xFF) },
];

// CapCut 9.9 REA SVG: `TimeLine\resources\ToolBar\auto_adjust.svg` (`24×24`)
const OPS_PROJ_AUTO_ADJUST: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M16.367 14.285C16.391 14.223 16.45 14.182 16.517 14.182C16.583 14.182 16.642 14.223 16.666 14.285L16.9 14.918C17.094 15.441 17.507 15.854 18.03 16.048L18.663 16.282C18.726 16.305 18.767 16.365 18.767 16.432C18.767 16.499 18.726 16.559 18.663 16.582L18.03 16.815C17.507 17.009 17.094 17.422 16.9 17.945L16.666 18.578C16.643 18.641 16.583 18.682 16.516 18.682C16.449 18.682 16.389 18.641 16.366 18.578L16.132 17.945C15.938 17.421 15.526 17.009 15.002 16.815L14.37 16.581C14.308 16.557 14.267 16.498 14.267 16.431C14.267 16.365 14.308 16.306 14.37 16.282L15.003 16.048C15.526 15.854 15.939 15.441 16.133 14.918L16.367 14.285ZM13.222 7.134C13.55 6.806 13.995 6.621 14.46 6.621C14.924 6.621 15.369 6.806 15.697 7.134L16.742 8.18L16.862 8.313C17.428 9.009 17.376 10.02 16.742 10.654L9.374 18.024C9.046 18.352 8.601 18.537 8.137 18.537C7.672 18.537 7.227 18.352 6.899 18.024L5.853 16.977C5.17 16.294 5.17 15.186 5.853 14.503L13.223 7.133ZM6.914 15.564C6.817 15.662 6.817 15.819 6.914 15.917L7.96 16.963C8.058 17.06 8.215 17.06 8.313 16.963L12.495 12.779L11.096 11.381L6.914 15.563ZM14.636 8.195C14.538 8.098 14.381 8.098 14.283 8.195L12.157 10.32L13.555 11.719L15.681 9.594C15.766 9.51 15.779 9.378 15.714 9.279L15.681 9.24L14.636 8.195ZM6.202 3.613C6.233 3.53 6.312 3.474 6.401 3.474C6.49 3.474 6.569 3.53 6.6 3.613L6.912 4.457C7.171 5.155 7.721 5.705 8.419 5.963L9.262 6.275C9.345 6.306 9.4 6.386 9.4 6.475C9.4 6.563 9.345 6.643 9.262 6.674L8.419 6.986C7.721 7.244 7.171 7.794 6.912 8.492L6.6 9.336C6.569 9.419 6.49 9.475 6.401 9.475C6.312 9.475 6.233 9.419 6.202 9.336L5.889 8.492C5.631 7.794 5.081 7.244 4.383 6.986L3.54 6.674C3.456 6.644 3.4 6.564 3.4 6.475C3.4 6.385 3.456 6.305 3.54 6.275L4.383 5.963C5.081 5.705 5.631 5.155 5.89 4.457L6.203 3.613ZM18.371 3.567C18.392 3.512 18.445 3.475 18.504 3.475C18.563 3.475 18.616 3.512 18.637 3.567L18.847 4.132C19.019 4.599 19.387 4.967 19.854 5.14L20.419 5.349C20.474 5.37 20.511 5.423 20.511 5.482C20.511 5.541 20.474 5.594 20.419 5.615L19.854 5.825C19.387 5.997 19.019 6.365 18.846 6.832L18.637 7.396C18.616 7.451 18.563 7.488 18.504 7.488C18.445 7.488 18.392 7.451 18.371 7.396L18.161 6.832C17.988 6.365 17.621 5.997 17.154 5.824L16.589 5.615C16.534 5.594 16.497 5.541 16.497 5.482C16.497 5.423 16.534 5.37 16.589 5.349L17.154 5.139C17.621 4.967 17.989 4.599 18.162 4.132L18.371 3.567Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 9.9 REA SVG: `TimeLine\resources\ToolBar\color_match.svg` (`24×24`)
const OPS_PROJ_COLOR_MATCH: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M18.553 5.705C18.908 6.06 18.908 6.635 18.553 6.99L17.887 7.655L18.807 8.575L18.858 8.632C19.1 8.93 19.078 9.363 18.806 9.635C18.534 9.907 18.101 9.929 17.803 9.687L17.746 9.635L17.357 9.246L14.141 12.462C14 12.603 13.81 12.682 13.611 12.682L12.079 12.682C11.665 12.682 11.329 12.346 11.329 11.932L11.329 10.4C11.329 10.201 11.409 10.01 11.549 9.87L14.765 6.654L14.376 6.265C14.101 5.969 14.109 5.509 14.394 5.223C14.68 4.938 15.14 4.93 15.436 5.205L16.356 6.124L17.021 5.459C17.376 5.105 17.951 5.105 18.306 5.459L18.553 5.705ZM12.829 10.711L12.829 11.181L13.3 11.181L16.296 8.186L15.826 7.715L12.829 10.711ZM10.613 7.797C10.189 7.947 9.795 8.159 9.442 8.425L7.563 6.546C8.443 5.81 9.49 5.303 10.613 5.068L10.613 7.797Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
    DrawOp::FillNonZero { path: "M17.432 16.414C18.163 15.54 18.67 14.501 18.907 13.386L16.203 13.386C16.053 13.81 15.84 14.204 15.575 14.556L17.432 16.414Z", color: rgba(0xFF, 0xFF, 0xFF, 0x13) },
    DrawOp::FillNonZero { path: "M12.601 18.91C14.106 18.794 15.533 18.194 16.667 17.198L14.812 15.343C14.192 15.842 13.432 16.173 12.602 16.273L12.602 18.91Z", color: rgba(0xFF, 0xFF, 0xFF, 0x26) },
    DrawOp::FillNonZero { path: "M11.506 16.268C10.671 16.16 9.886 15.813 9.244 15.268L7.374 17.14C8.518 18.17 9.971 18.792 11.506 18.91L11.506 16.268Z", color: rgba(0xFF, 0xFF, 0xFF, 0x4D) },
    DrawOp::FillNonZero { path: "M8.503 14.462C8.084 13.873 7.818 13.19 7.729 12.473L5.069 12.473C5.178 13.892 5.718 15.244 6.618 16.347L8.503 14.462Z", color: rgba(0xFF, 0xFF, 0xFF, 0x73) },
    DrawOp::FillNonZero { path: "M7.729 11.378C7.829 10.576 8.15 9.817 8.656 9.187L6.781 7.312C5.785 8.446 5.184 9.873 5.068 11.378L7.728 11.378Z", color: rgba(0xFF, 0xFF, 0xFF, 0x99) },
];

// CapCut 9.9 REA SVG: `TimeLine\resources\ToolBar\normalize_loudness2.svg` (`24×24`)
const OPS_PROJ_LOUDNESS: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M12 14.76C12.414 14.76 12.75 15.096 12.75 15.51L12.75 17.259L12.746 17.335C12.706 17.717 12.384 18.008 12 18.008C11.616 18.008 11.294 17.717 11.254 17.335L11.25 17.259L11.25 15.509C11.25 15.095 11.586 14.759 12 14.759ZM7 12.25C7.414 12.25 7.75 12.586 7.75 13L7.75 17.253L7.746 17.33C7.706 17.712 7.384 18.003 7 18.003C6.616 18.003 6.294 17.712 6.254 17.33L6.25 17.253L6.25 13C6.25 12.586 6.586 12.25 7 12.25ZM17 12.25C17.414 12.25 17.75 12.586 17.75 13L17.75 17.253L17.746 17.33C17.706 17.712 17.384 18.003 17 18.003C16.616 18.003 16.294 17.712 16.254 17.33L16.25 17.253L16.25 13C16.25 12.586 16.586 12.25 17 12.25ZM12 6.067C12.414 6.067 12.75 6.403 12.75 6.817L12.75 11.75L13.444 11.75C13.858 11.75 14.194 12.086 14.194 12.5C14.194 12.914 13.858 13.25 13.444 13.25L10.557 13.25C10.143 13.25 9.807 12.914 9.807 12.5C9.807 12.086 10.143 11.75 10.557 11.75L11.25 11.75L11.25 6.817C11.25 6.403 11.586 6.067 12 6.067ZM7 5.931C7.414 5.931 7.75 6.267 7.75 6.681L7.75 8.75L8.293 8.75C8.707 8.75 9.043 9.086 9.043 9.5C9.043 9.914 8.707 10.25 8.293 10.25L5.707 10.25C5.293 10.25 4.957 9.914 4.957 9.5C4.957 9.086 5.293 8.75 5.707 8.75L6.25 8.75L6.25 6.68C6.25 6.266 6.586 5.93 7 5.93ZM17 5.931C17.414 5.931 17.75 6.267 17.75 6.681L17.75 8.75L18.204 8.75C18.618 8.75 18.954 9.086 18.954 9.5C18.954 9.914 18.618 10.25 18.204 10.25L15.796 10.25C15.382 10.25 15.046 9.914 15.046 9.5C15.046 9.086 15.382 8.75 15.796 8.75L16.25 8.75L16.25 6.68C16.25 6.266 16.586 5.93 17 5.93Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 9.9 REA SVG: `TimeLine\resources\ToolBar\enhance_audio_menu.svg` (`24×24`)
const OPS_PROJ_ENHANCE_VOICE: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M11.98 5.25C12.394 5.25 12.73 5.586 12.73 6L12.73 18C12.73 18.414 12.394 18.75 11.98 18.75C11.566 18.75 11.23 18.414 11.23 18L11.23 6C11.23 5.586 11.566 5.25 11.98 5.25ZM8.98 8.25C9.394 8.25 9.73 8.586 9.73 9L9.73 15C9.73 15.414 9.394 15.75 8.98 15.75C8.566 15.75 8.23 15.414 8.23 15L8.23 9C8.23 8.586 8.566 8.25 8.98 8.25ZM14.98 9.783C15.394 9.783 15.73 10.119 15.73 10.533L15.73 15C15.73 15.414 15.394 15.75 14.98 15.75C14.566 15.75 14.23 15.414 14.23 15L14.23 10.533C14.23 10.119 14.566 9.783 14.98 9.783ZM5.98 10.75C6.394 10.75 6.73 11.086 6.73 11.5L6.73 12.5C6.73 12.914 6.394 13.25 5.98 13.25C5.566 13.25 5.23 12.914 5.23 12.5L5.23 11.5C5.23 11.086 5.566 10.75 5.98 10.75ZM17.98 10.75C18.394 10.75 18.73 11.086 18.73 11.5L18.73 12.5C18.73 12.914 18.394 13.25 17.98 13.25C17.566 13.25 17.23 12.914 17.23 12.5L17.23 11.5C17.23 11.086 17.566 10.75 17.98 10.75ZM17.377 3.57C17.407 3.489 17.485 3.435 17.571 3.435C17.657 3.435 17.735 3.489 17.765 3.57L18.068 4.39C18.319 5.068 18.854 5.603 19.532 5.854L20.352 6.157C20.532 6.224 20.532 6.478 20.352 6.545L19.532 6.849C18.854 7.1 18.319 7.635 18.068 8.313L17.765 9.133C17.735 9.214 17.657 9.268 17.571 9.268C17.485 9.268 17.407 9.214 17.377 9.133L17.073 8.313C16.822 7.635 16.288 7.101 15.61 6.85L14.79 6.546C14.709 6.516 14.655 6.438 14.655 6.352C14.655 6.266 14.709 6.188 14.79 6.158L15.61 5.855C16.288 5.604 16.823 5.069 17.074 4.391L17.378 3.571Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 9.9 REA SVG: `TimeLine\resources\ToolBar\retouch.svg` (`24×24`)
const OPS_PROJ_RETOUCH: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M14.75 11.25C15.302 11.25 15.75 11.698 15.75 12.25L15.75 15.221C15.75 17.292 14.071 18.971 12 18.971C9.929 18.971 8.25 17.292 8.25 15.221L8.25 12.249C8.251 11.697 8.697 11.251 9.249 11.25L14.751 11.25ZM12 5.245C12.406 5.245 12.805 5.282 13.193 5.351C13.589 5.435 13.848 5.818 13.776 6.216C13.705 6.615 13.331 6.885 12.93 6.827C11.4 6.551 9.827 6.969 8.634 7.966C7.442 8.963 6.753 10.437 6.753 11.992L6.753 17C6.753 17.414 6.417 17.75 6.003 17.75C5.589 17.75 5.253 17.414 5.253 17L5.253 11.992C5.253 10.203 5.964 8.486 7.229 7.221C8.494 5.956 10.211 5.245 12 5.245ZM17.75 10.128C18.128 10.055 18.5 10.281 18.61 10.65L18.628 10.725L18.68 11.035C18.724 11.348 18.747 11.668 18.747 11.992L18.747 17C18.747 17.414 18.411 17.75 17.997 17.75C17.583 17.75 17.247 17.414 17.247 17L17.247 11.992C17.247 11.739 17.229 11.49 17.194 11.246L17.154 11.006L17.144 10.929C17.112 10.546 17.374 10.201 17.751 10.129ZM9.75 15.221C9.75 16.464 10.757 17.471 12 17.471C13.243 17.471 14.25 16.464 14.25 15.221L14.25 12.751L9.75 12.751L9.75 15.221ZM17.337 3.461C17.368 3.378 17.447 3.322 17.536 3.322C17.625 3.322 17.704 3.378 17.735 3.461L18.048 4.304C18.306 5.002 18.856 5.552 19.554 5.81L20.397 6.122C20.481 6.152 20.537 6.232 20.537 6.322C20.537 6.411 20.481 6.491 20.397 6.521L19.554 6.833C18.856 7.091 18.306 7.641 18.048 8.339L17.735 9.183C17.704 9.266 17.625 9.322 17.536 9.322C17.447 9.322 17.368 9.266 17.337 9.183L17.024 8.339C16.766 7.641 16.216 7.091 15.518 6.833L14.675 6.521C14.591 6.491 14.535 6.411 14.535 6.322C14.535 6.232 14.591 6.152 14.675 6.122L15.518 5.81C16.216 5.552 16.766 5.002 17.024 4.304L17.337 3.46Z", color: Color32::from_rgb(0xE0, 0xE0, 0xE0) },
];

// CapCut 9.9 REA SVG: `TimeLine\resources\ToolBar\enhance_quality.svg` (`24×24`)
const OPS_PROJ_ENHANCE_QUALITY: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M10.099 6.982C10.536 6.982 10.889 7.337 10.889 7.773L10.889 16.226L10.886 16.306C10.845 16.71 10.505 17.018 10.099 17.018C9.693 17.018 9.353 16.71 9.312 16.306L9.308 16.226L9.308 12.79L6.57 12.79L6.57 16.226L6.566 16.306C6.523 16.708 6.184 17.013 5.78 17.013C5.375 17.013 5.036 16.708 4.993 16.306L4.988 16.226L4.988 7.773C4.988 7.336 5.342 6.982 5.779 6.982C6.216 6.982 6.57 7.336 6.57 7.773L6.57 11.209L9.308 11.209L9.308 7.773C9.308 7.337 9.662 6.983 10.098 6.983ZM14.227 6.982C16.998 6.982 19.244 9.228 19.244 11.998C19.245 14.769 16.999 17.016 14.228 17.016L13.415 17.016C12.979 17.016 12.625 16.662 12.624 16.226L12.624 7.773C12.625 7.337 12.978 6.984 13.414 6.983L14.227 6.983ZM14.207 15.435L14.228 15.435C16.093 15.39 17.581 13.865 17.581 12C17.581 10.135 16.093 8.61 14.228 8.565L14.206 8.565L14.206 15.435Z", color: rgba(0xFF, 0xFF, 0xFF, 0xBF) },
];

// CapCut 10.0 REA SVG: `GeneralBiz/help_dialog/Shortcut/Resources/Clear.svg` (`18×18`, tintable white)
const OPS_SHORTCUT_CLEAR: &[DrawOp] = &[
    DrawOp::Stroke { path: "M5.68359 5.68359L12.3165 12.3165", width: 1.4, color: Color32::WHITE },
    DrawOp::Stroke { path: "M12.3165 5.68359L5.68359 12.3165", width: 1.4, color: Color32::WHITE },
];

// CapCut 10.0 REA SVG: `GeneralBiz/help_dialog/Shortcut/Resources/left_mouse_button.svg` (`24×24`, `#FAFAFA`)
const OPS_SHORTCUT_LEFT_MOUSE: &[DrawOp] = &[
    DrawOp::Stroke { path: "M7.35986 6.00879L16.6399 11.9888L13.5599 13.7588L15.4499 17.0288L12.8599 18.5288L10.9699 15.2588L8.08986 16.9188L7.35986 6.00879Z", width: 1.3, color: Color32::from_rgb(0xFA, 0xFA, 0xFA) },
];

// CapCut 10.0 REA SVG: `GeneralBiz/help_dialog/Shortcut/Resources/Left.svg` (`28×28`, `#E5E5E5`)
const OPS_SHORTCUT_LEFT: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M5.38661 13.8897L10.7857 9.65553C10.8513 9.60406 10.9474 9.65082 10.9474 9.73422V13.397H21.69V14.697H10.9474V18.3599C10.9474 18.4433 10.8513 18.49 10.7857 18.4385L5.38661 14.2044C5.2845 14.1243 5.2845 13.9697 5.38661 13.8897Z", color: Color32::from_rgb(0xE5, 0xE5, 0xE5) },
];

// CapCut 10.0 REA SVG: `GeneralBiz/help_dialog/Shortcut/Resources/Right.svg` (`28×28`, `#E5E5E5`)
const OPS_SHORTCUT_RIGHT: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M22.6134 13.8897L17.2143 9.65553C17.1487 9.60406 17.0526 9.65082 17.0526 9.73422V13.397H6.31003V14.697H17.0526V18.3599C17.0526 18.4433 17.1487 18.49 17.2143 18.4385L22.6134 14.2044C22.7155 14.1243 22.7155 13.9697 22.6134 13.8897Z", color: Color32::from_rgb(0xE5, 0xE5, 0xE5) },
];

// CapCut 10.0 REA SVG: `GeneralBiz/help_dialog/Shortcut/Resources/Up.svg` (`28×28`, `#E5E5E5`)
const OPS_SHORTCUT_UP: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M13.6574 5.93364L17.8915 11.3327C17.943 11.3983 17.8962 11.4944 17.8128 11.4944L14.15 11.4944L14.15 22.237H12.85L12.85 11.4944H9.18719C9.10379 11.4944 9.05704 11.3983 9.1085 11.3327L13.3426 5.93364C13.4227 5.83153 13.5773 5.83153 13.6574 5.93364Z", color: Color32::from_rgb(0xE5, 0xE5, 0xE5) },
];

// CapCut 10.0 REA SVG: `GeneralBiz/help_dialog/Shortcut/Resources/Down.svg` (`28×28`, `#E5E5E5`)
const OPS_SHORTCUT_DOWN: &[DrawOp] = &[
    DrawOp::FillEvenOdd { path: "M13.6574 22.1604L17.8915 16.7614C17.943 16.6957 17.8962 16.5996 17.8128 16.5996H14.15L14.15 5.85706L12.85 5.85706L12.85 16.5996H9.18719C9.10379 16.5996 9.05704 16.6957 9.1085 16.7614L13.3426 22.1604C13.4227 22.2625 13.5773 22.2625 13.6574 22.1604Z", color: Color32::from_rgb(0xE5, 0xE5, 0xE5) },
];

// CapCut 10.0 REA SVG: `GeneralBiz/help_dialog/Shortcut/Resources/Plus.svg` (`28×28`, `#E5E5E5`)
const OPS_SHORTCUT_PLUS: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M9.25 13.59C9.42 13.42 9.62 13.34 9.86 13.34H13.35V9.86C13.35 9.62 13.43 9.42 13.6 9.25C13.76 9.08 13.96 9 14.21 9C14.45 9 14.65 9.08 14.82 9.25C14.99 9.42 15.07 9.62 15.07 9.86V13.34H18.55C18.79 13.34 18.99 13.42 19.16 13.59C19.33 13.76 19.41 13.96 19.41 14.2C19.41 14.44 19.32 14.64 19.16 14.81C19 14.98 18.78 15.07 18.54 15.07H15.07V18.55C15.07 18.79 14.99 18.99 14.82 19.16C14.65 19.33 14.45 19.41 14.21 19.41C13.97 19.41 13.77 19.33 13.6 19.16C13.43 18.98 13.35 18.78 13.35 18.55V15.07H9.86C9.62 15.07 9.42 14.99 9.25 14.82C9.08 14.64 9 14.44 9 14.2C9 13.96 9.08 13.76 9.25 13.59Z", color: Color32::from_rgb(0xE5, 0xE5, 0xE5) },
];

// CapCut 10.0 REA SVG: `GeneralBiz/help_dialog/Shortcut/Resources/Minus.svg` (`28×28`, `#E5E5E5`)
const OPS_SHORTCUT_MINUS: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M9.44 14.61C9.31 14.53 9.2 14.42 9.12 14.29C9.04 14.16 9 14.02 9 13.86C9 13.71 9.04 13.56 9.12 13.43C9.2 13.3 9.31 13.19 9.44 13.12C9.56 13.04 9.7 13 9.85 13H18.54C18.69 13 18.83 13.04 18.96 13.12C19.09 13.2 19.19 13.3 19.27 13.43C19.35 13.56 19.39 13.71 19.39 13.86C19.39 14.02 19.35 14.16 19.27 14.29C19.19 14.42 19.09 14.52 18.96 14.6C18.83 14.69 18.69 14.73 18.53 14.73H9.85C9.7 14.73 9.56 14.69 9.44 14.61Z", color: Color32::from_rgb(0xE5, 0xE5, 0xE5) },
];

// CapCut 10.0 REA SVG: `GeneralBiz/help_dialog/Shortcut/Resources/Wave.svg` (`28×28`, `#E5E5E5`)
const OPS_SHORTCUT_WAVE: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M17.9975 13.2142C18.0253 13.9358 17.8182 14.6455 17.4111 15.2233C17.2336 15.4704 17.0038 15.6695 16.7404 15.8044C16.477 15.9393 16.1874 16.0061 15.8952 15.9996C15.6004 16.0021 15.3083 15.9399 15.0371 15.8169C14.695 15.6309 14.3853 15.3837 14.1217 15.0863C13.8711 14.7861 13.5244 14.5962 13.1492 14.5536C13.0333 14.5547 12.9193 14.5857 12.8172 14.644C12.715 14.7023 12.6277 14.7863 12.5628 14.8885C12.4007 15.1439 12.3205 15.4481 12.334 15.756H11.0039C10.9691 15.0382 11.1659 14.3293 11.5617 13.7469C11.7423 13.5054 11.9734 13.3121 12.2366 13.1826C12.4998 13.0531 12.7879 12.9909 13.0777 13.0011C13.3882 12.9944 13.6961 13.062 13.9787 13.1989C14.3154 13.3879 14.6239 13.629 14.894 13.9143C15.1311 14.2059 15.4634 14.3909 15.8236 14.4318C15.943 14.4303 16.0603 14.3975 16.165 14.3365C16.2697 14.2755 16.3588 14.188 16.4243 14.0818C16.5862 13.8255 16.6709 13.5229 16.6674 13.2142H17.9975Z", color: Color32::from_rgb(0xE5, 0xE5, 0xE5) },
];

// CapCut 10.0 REA SVG: `GeneralBiz/help_dialog/Shortcut/Resources/Alert.svg` (`12×12`, `#D4A500`)
const OPS_SHORTCUT_ALERT: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M6 12C9.29188 12 12 9.29052 12 5.99699C12 2.70346 9.29188 0 6 0C2.70812 0 0 2.70346 0 5.99699C0 9.29052 2.70812 12 6 12ZM6 6.858C5.60883 6.858 5.38014 6.64124 5.36209 6.24385L5.27182 3.75113C5.24774 3.32965 5.54865 3.04666 5.99398 3.04666C6.43932 3.04666 6.74624 3.33567 6.72217 3.75715L6.6319 6.23783C6.61384 6.64124 6.38516 6.858 6 6.858ZM6 8.90517C5.55466 8.90517 5.20562 8.62218 5.20562 8.19468C5.20562 7.76718 5.55466 7.47817 6 7.47817C6.45135 7.47817 6.78836 7.76718 6.78836 8.19468C6.78836 8.62218 6.44534 8.90517 6 8.90517Z", color: Color32::from_rgb(0xD4, 0xA5, 0x00) },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_editor_icons_rasterize_non_empty() {
        let specs: &[(&str, f32, f32, usize, usize, &[DrawOp])] = &[
            ("menu_arrow_down", 12.0, 8.0, 12, 8, OPS_MENU_ARROW_DOWN),
            ("menu_arrow_up", 12.0, 8.0, 12, 8, OPS_MENU_ARROW_UP),
            ("menu_sub_arrow", 8.0, 12.0, 8, 12, OPS_MENU_SUB_ARROW),
            ("layout_btn", 20.0, 20.0, 22, 22, OPS_LAYOUT_BTN),
            ("layout_btn_active", 20.0, 20.0, 22, 22, OPS_LAYOUT_BTN_ACTIVE),
            ("layout_arrow_down", 14.0, 8.0, 12, 7, OPS_LAYOUT_ARROW_DOWN),
            ("layout_arrow_up", 14.0, 8.0, 12, 7, OPS_LAYOUT_ARROW_UP),
            ("menu_check_cyan", 28.0, 28.0, 28, 28, OPS_MENU_CHECK_CYAN),
            ("shortcut_keyboard", 20.0, 20.0, 22, 22, OPS_SHORTCUT_KEYBOARD),
            ("shortcut_clear", 18.0, 18.0, 18, 18, OPS_SHORTCUT_CLEAR),
            ("shortcut_left_mouse", 24.0, 24.0, 24, 24, OPS_SHORTCUT_LEFT_MOUSE),
            ("shortcut_left", 28.0, 28.0, 28, 28, OPS_SHORTCUT_LEFT),
            ("shortcut_right", 28.0, 28.0, 28, 28, OPS_SHORTCUT_RIGHT),
            ("shortcut_up", 28.0, 28.0, 28, 28, OPS_SHORTCUT_UP),
            ("shortcut_down", 28.0, 28.0, 28, 28, OPS_SHORTCUT_DOWN),
            ("shortcut_plus", 28.0, 28.0, 28, 28, OPS_SHORTCUT_PLUS),
            ("shortcut_minus", 28.0, 28.0, 28, 28, OPS_SHORTCUT_MINUS),
            ("shortcut_wave", 28.0, 28.0, 28, 28, OPS_SHORTCUT_WAVE),
            ("shortcut_alert", 12.0, 12.0, 12, 12, OPS_SHORTCUT_ALERT),
            ("pro_diamond", 34.0, 14.0, 34, 14, OPS_PRO_DIAMOND),
            ("credits_star", 8.0, 8.0, 10, 10, OPS_CREDITS_STAR),
            ("share", 20.0, 20.0, 20, 20, OPS_SHARE),
            ("export", 20.0, 20.0, 20, 20, OPS_EXPORT),
            ("tab_media", 20.0, 20.0, 20, 20, OPS_TAB_MEDIA),
            ("tab_media_sel", 20.0, 20.0, 20, 20, OPS_TAB_MEDIA_SEL),
            ("tab_audio", 21.0, 20.0, 20, 20, OPS_TAB_AUDIO),
            ("tab_audio_sel", 21.0, 20.0, 20, 20, OPS_TAB_AUDIO_SEL),
            ("tab_text", 21.0, 20.0, 20, 20, OPS_TAB_TEXT),
            ("tab_text_sel", 21.0, 20.0, 20, 20, OPS_TAB_TEXT_SEL),
            ("tab_stickers", 21.0, 20.0, 20, 20, OPS_TAB_STICKERS),
            ("tab_stickers_sel", 21.0, 20.0, 20, 20, OPS_TAB_STICKERS_SEL),
            ("tab_effects", 21.0, 20.0, 20, 20, OPS_TAB_EFFECTS),
            ("tab_effects_sel", 21.0, 20.0, 20, 20, OPS_TAB_EFFECTS_SEL),
            ("tab_transitions", 20.0, 20.0, 20, 20, OPS_TAB_TRANSITIONS),
            ("tab_transitions_sel", 20.0, 20.0, 20, 20, OPS_TAB_TRANSITIONS_SEL),
            ("tab_captions", 21.0, 20.0, 20, 20, OPS_TAB_CAPTIONS),
            ("tab_captions_sel", 21.0, 20.0, 20, 20, OPS_TAB_CAPTIONS_SEL),
            ("tab_filters", 21.0, 20.0, 20, 20, OPS_TAB_FILTERS),
            ("tab_filters_sel", 21.0, 20.0, 20, 20, OPS_TAB_FILTERS_SEL),
            ("tab_adjust", 21.0, 20.0, 20, 20, OPS_TAB_ADJUST),
            ("tab_adjust_sel", 21.0, 20.0, 20, 20, OPS_TAB_ADJUST_SEL),
            ("tab_templates", 21.0, 20.0, 20, 20, OPS_TAB_TEMPLATES),
            ("tab_templates_sel", 20.0, 21.0, 20, 20, OPS_TAB_TEMPLATES_SEL),
            ("tab_ai_avatar", 20.0, 20.0, 20, 20, OPS_TAB_AI_AVATAR),
            ("tab_ai_avatar_sel", 20.0, 20.0, 20, 20, OPS_TAB_AI_AVATAR_SEL),
            ("tab_scroll_right", 24.0, 24.0, 24, 24, OPS_TAB_SCROLL_RIGHT),
            ("tab_scroll_left", 24.0, 24.0, 24, 24, OPS_TAB_SCROLL_LEFT),
            ("import_plus", 18.0, 18.0, 18, 18, OPS_IMPORT_PLUS),
            ("media_bar_import_plus", 18.0, 18.0, 12, 12, OPS_IMPORT_PLUS),
            ("import_from_device", 16.0, 16.0, 16, 16, OPS_IMPORT_FROM_DEVICE),
            ("import_from_library", 16.0, 16.0, 16, 16, OPS_IMPORT_FROM_LIBRARY),
            ("favorites_empty_box", 36.0, 30.0, 36, 30, OPS_FAVORITES_EMPTY_BOX),
            ("presets_empty_icon", 32.0, 32.0, 32, 32, OPS_PRESETS_EMPTY_ICON),
            ("brand_assets_empty_icon", 36.0, 32.0, 36, 32, OPS_BRAND_ASSETS_EMPTY_ICON),
            ("brand_refresh", 16.0, 16.0, 16, 16, OPS_BRAND_REFRESH),
            ("brand_settings", 16.0, 16.0, 16, 16, OPS_BRAND_SETTINGS),
            ("filter_funnel_bars", 16.0, 16.0, 16, 16, OPS_FILTER_FUNNEL_BARS),
            ("ai_generate", 16.0, 16.0, 18, 18, OPS_AI_GENERATE),
            ("ai_avatars", 16.0, 16.0, 18, 18, OPS_AI_AVATARS),
            ("record", 14.0, 14.0, 18, 18, OPS_RECORD),
            ("media_bar_record", 14.0, 14.0, 14, 14, OPS_RECORD),
            ("help_tip", 10.0, 10.0, 10, 10, OPS_HELP_TIP),
            ("tl_add", 24.0, 24.0, 24, 24, OPS_TL_ADD),
            ("tl_select", 24.0, 24.0, 24, 24, OPS_TL_SELECT),
            ("tl_mode_split", 24.0, 24.0, 24, 24, OPS_TL_MODE_SPLIT),
            ("tl_mode_select_left", 24.0, 24.0, 24, 24, OPS_TL_MODE_SELECT_LEFT),
            ("tl_mode_select_right", 24.0, 24.0, 24, 24, OPS_TL_MODE_SELECT_RIGHT),
            ("tl_combo_arrow_down", 14.0, 8.0, 14, 8, OPS_TL_COMBO_ARROW_DOWN),
            ("tl_combo_arrow_up", 14.0, 8.0, 14, 8, OPS_TL_COMBO_ARROW_UP),
            ("tl_split_arrow_down", 12.0, 8.0, 12, 8, OPS_TL_SPLIT_ARROW_DOWN),
            ("tl_split_arrow_up", 12.0, 8.0, 12, 8, OPS_TL_SPLIT_ARROW_UP),
            ("tl_undo", 24.0, 24.0, 24, 24, OPS_TL_UNDO),
            ("tl_redo", 24.0, 24.0, 24, 24, OPS_TL_REDO),
            ("tl_delete_left", 24.0, 24.0, 24, 24, OPS_TL_DELETE_LEFT),
            ("tl_delete_right", 24.0, 24.0, 24, 24, OPS_TL_DELETE_RIGHT),
            ("tl_split", 24.0, 24.0, 24, 24, OPS_TL_SPLIT),
            ("tl_delete", 24.0, 24.0, 24, 24, OPS_TL_DELETE),
            ("tl_marker", 24.0, 24.0, 24, 24, OPS_TL_MARKER),
            ("tl_video_expand", 24.0, 24.0, 24, 24, OPS_TL_VIDEO_EXPAND),
            ("tl_ai_smart_edit", 24.0, 24.0, 24, 24, OPS_TL_AI_SMART_EDIT),
            ("tl_scroll_left", 24.0, 24.0, 24, 24, OPS_TAB_SCROLL_LEFT),
            ("tl_scroll_right", 24.0, 24.0, 24, 24, OPS_TL_SCROLL_RIGHT),
            ("tl_voiceover", 24.0, 24.0, 24, 24, OPS_TL_VOICEOVER),
            ("tl_magnet_on", 24.0, 24.0, 24, 24, OPS_TL_MAGNET_ON),
            ("tl_magnet_off", 24.0, 24.0, 24, 24, OPS_TL_MAGNET_OFF),
            ("tl_snap_on", 24.0, 24.0, 24, 24, OPS_TL_SNAP_ON),
            ("tl_snap_off", 24.0, 24.0, 24, 24, OPS_TL_SNAP_OFF),
            ("tl_linkage_on", 24.0, 24.0, 24, 24, OPS_TL_LINKAGE_ON),
            ("tl_linkage_off", 24.0, 24.0, 24, 24, OPS_TL_LINKAGE_OFF),
            ("tl_preview_off", 24.0, 24.0, 24, 24, OPS_TL_PREVIEW_OFF),
            ("tl_preview_on", 24.0, 24.0, 24, 24, OPS_TL_PREVIEW_ON),
            ("tl_zoom_fit", 24.0, 24.0, 24, 24, OPS_TL_ZOOM_FIT),
            ("tl_zoom_out", 24.0, 24.0, 24, 24, OPS_TL_ZOOM_OUT),
            ("tl_zoom_in", 24.0, 24.0, 24, 24, OPS_TL_ZOOM_IN),
            ("tl_playhead", 14.0, 14.0, 14, 14, OPS_TL_PLAYHEAD),
            ("player_menu", 28.0, 28.0, 30, 32, OPS_PLAYER_MENU),
            ("player_play", 28.0, 28.0, 28, 28, OPS_PLAYER_PLAY),
            ("player_pause", 28.0, 28.0, 28, 28, OPS_PLAYER_PAUSE),
            ("quick_edit_entry", 20.0, 20.0, 20, 20, OPS_QUICK_EDIT_ENTRY),
            ("editpilot_logo", 20.0, 20.0, 20, 20, OPS_EDITPILOT_LOGO),
            ("tl_placeholder_film", 32.0, 32.0, 32, 32, OPS_TL_PLACEHOLDER_FILM),
            ("tl_placeholder_film", 24.0, 24.0, 24, 24, OPS_TL_PLACEHOLDER_FILM),
            ("media_bar_search", 16.0, 16.0, 16, 16, OPS_MEDIA_BAR_SEARCH),
            ("media_bar_search_btn", 25.0, 25.0, 24, 24, OPS_MEDIA_BAR_SEARCH_BTN),
            ("media_bar_grid", 20.0, 20.0, 20, 20, OPS_MEDIA_BAR_GRID),
            ("media_bar_list", 20.0, 20.0, 20, 20, OPS_MEDIA_BAR_LIST),
            ("media_bar_sort", 20.0, 20.0, 20, 20, OPS_MEDIA_BAR_SORT),
            ("media_bar_filter", 20.0, 20.0, 20, 20, OPS_MEDIA_BAR_FILTER),
            ("media_bar_filter_active", 20.0, 20.0, 20, 20, OPS_MEDIA_BAR_FILTER_ACTIVE),
            ("media_bar_compose_down", 8.0, 16.0, 8, 16, OPS_MEDIA_BAR_COMPOSE_DOWN),
            ("media_bar_compose_up", 8.0, 16.0, 8, 16, OPS_MEDIA_BAR_COMPOSE_UP),
            ("media_bar_compose_down_cyan", 8.0, 16.0, 8, 16, OPS_MEDIA_BAR_COMPOSE_DOWN_CYAN),
            ("media_bar_compose_up_cyan", 8.0, 16.0, 8, 16, OPS_MEDIA_BAR_COMPOSE_UP_CYAN),
            ("media_handle_left", 3.0, 18.0, 3, 18, OPS_MEDIA_HANDLE_LEFT),
            ("media_handle_right", 3.0, 18.0, 3, 18, OPS_MEDIA_HANDLE_RIGHT),
            ("media_card_add", 18.0, 18.0, 18, 18, OPS_MEDIA_CARD_ADD),
            ("th_video", 16.0, 16.0, 16, 16, OPS_TH_VIDEO),
            ("th_lock_off", 16.0, 16.0, 16, 16, OPS_TH_LOCK_OFF),
            ("th_lock_on", 16.0, 16.0, 16, 16, OPS_TH_LOCK_ON),
            ("th_hide_off", 16.0, 16.0, 16, 16, OPS_TH_HIDE_OFF),
            ("th_hide_on", 16.0, 16.0, 16, 16, OPS_TH_HIDE_ON),
            ("th_mute_off", 16.0, 16.0, 16, 16, OPS_TH_MUTE_OFF),
            ("th_mute_on", 16.0, 16.0, 16, 16, OPS_TH_MUTE_ON),
            ("th_more", 21.0, 20.0, 16, 16, OPS_TH_MORE),
            ("th_cover_edit", 18.0, 18.0, 14, 14, OPS_TH_COVER_EDIT),
            ("insp_reset", 23.0, 22.0, 18, 18, OPS_INSP_RESET),
            ("insp_align_left", 26.0, 23.0, 26, 22, OPS_INSP_ALIGN_LEFT),
            ("insp_align_hcenter", 27.0, 23.0, 26, 22, OPS_INSP_ALIGN_HCENTER),
            ("insp_align_right", 27.0, 23.0, 26, 22, OPS_INSP_ALIGN_RIGHT),
            ("insp_align_top", 27.0, 23.0, 26, 22, OPS_INSP_ALIGN_TOP),
            ("insp_align_vcenter", 27.0, 23.0, 26, 22, OPS_INSP_ALIGN_VCENTER),
            ("insp_align_bottom", 27.0, 23.0, 26, 22, OPS_INSP_ALIGN_BOTTOM),
            ("insp_dist_h", 26.0, 23.0, 26, 22, OPS_INSP_DIST_H),
            ("insp_dist_v", 26.0, 23.0, 26, 22, OPS_INSP_DIST_V),
            ("ai_clipper", 16.0, 16.0, 16, 16, OPS_AI_CLIPPER),
            ("cursor_track_header_close", 24.0, 24.0, 24, 24, OPS_CURSOR_TRACK_HEADER_CLOSE),
            ("cursor_track_header_open", 24.0, 24.0, 24, 24, OPS_CURSOR_TRACK_HEADER_OPEN),
            ("cursor_cut_left", 24.0, 24.0, 24, 24, OPS_CURSOR_CUT_LEFT),
            ("cursor_cut_right", 24.0, 24.0, 24, 24, OPS_CURSOR_CUT_RIGHT),
            ("tl_playhead_pressed", 14.0, 14.0, 14, 14, OPS_TL_PLAYHEAD_PRESSED),
            ("cursor_movable_horizontal", 25.0, 25.0, 24, 24, OPS_CURSOR_MOVABLE_HORIZONTAL),
            ("cursor_drag_copy", 32.0, 32.0, 32, 32, OPS_CURSOR_DRAG_COPY),
            ("proj_analyze_star", 16.0, 16.0, 16, 16, OPS_PROJ_ANALYZE_STAR),
            ("proj_vip_diamond", 14.0, 14.0, 14, 14, OPS_PROJ_VIP_DIAMOND),
            ("proj_auto_adjust", 24.0, 24.0, 24, 24, OPS_PROJ_AUTO_ADJUST),
            ("proj_color_match", 24.0, 24.0, 24, 24, OPS_PROJ_COLOR_MATCH),
            ("proj_loudness", 24.0, 24.0, 24, 24, OPS_PROJ_LOUDNESS),
            ("proj_enhance_voice", 24.0, 24.0, 24, 24, OPS_PROJ_ENHANCE_VOICE),
            ("proj_retouch", 24.0, 24.0, 24, 24, OPS_PROJ_RETOUCH),
            ("proj_enhance_quality", 24.0, 24.0, 24, 24, OPS_PROJ_ENHANCE_QUALITY),
        ];
        for &(name, vb_w, vb_h, w, h, ops) in specs {
            let img = rasterize_linear_rect(vb_w, vb_h, w, h, ops);
            let alpha_sum: u64 = img.pixels().iter().map(|p| p.a() as u64).sum();
            assert!(alpha_sum > 200, "editor icon {name} rasterized empty (alpha_sum={alpha_sum})");
        }

        let close_cur = build_custom_cursor(24.0, 24.0, 24, 24, 15.0, 12.0, 1.0, true, OPS_CURSOR_TRACK_HEADER_CLOSE);
        let open_cur = build_custom_cursor(24.0, 24.0, 24, 24, 8.0, 12.0, 1.0, true, OPS_CURSOR_TRACK_HEADER_OPEN);
        let move_cur = build_custom_cursor(25.0, 25.0, 21, 21, 12.0, 12.0, 1.0, false, OPS_CURSOR_MOVABLE_HORIZONTAL);
        assert_eq!(close_cur.size, [24, 24]);
        assert_eq!(open_cur.size, [24, 24]);
        assert_eq!(close_cur.rgba.len(), 24 * 24 * 4);
        assert_eq!(open_cur.rgba.len(), 24 * 24 * 4);
        assert_eq!(close_cur.hotspot, [15, 12]);
        assert_eq!(open_cur.hotspot, [8, 12]);
        assert_eq!(move_cur.size, [21, 21]);
        assert_eq!(move_cur.hotspot, [10, 10]);
        assert_eq!(move_cur.rgba.len(), 21 * 21 * 4);
        // Zero drop shadow outside the 15x13 glyph, crisp solid black cross at center (10, 10).
        assert_eq!(&move_cur.rgba[0..4], &[0, 0, 0, 0]);
        let center_off = (10 * 21 + 10) * 4;
        assert_eq!(&move_cur.rgba[center_off..center_off + 4], &[0, 0, 0, 255]);

        // CapCut 9.9 / Qt `DragCopyCursor`: native Windows arrow (or fallback) + exact `9×9` `[+]` badge.
        let copy_cur = build_drag_copy_cursor(1.0);
        let cw = copy_cur.size[0] as usize;
        let ch = copy_cur.size[1] as usize;
        assert!(cw >= 32 && ch >= 32);
        assert_eq!(copy_cur.rgba.len(), cw * ch * 4);
        assert_eq!(copy_cur.hotspot, [0, 0]);
        // Verify stamped `[+]` badge directly at 32×32 (`x=11..=19, y=20..=28`).
        let mut badge_buf = vec![0u8; 32 * 32 * 4];
        stamp_drag_copy_plus_badge(&mut badge_buf, 32, 32, 11, 18);
        let px_at = |x: usize, y: usize| &badge_buf[(y * 32 + x) * 4..(y * 32 + x) * 4 + 4];
        assert_eq!(px_at(11, 19), &[0, 0, 0, 0]); // 1px transparent gap above badge
        assert_eq!(px_at(11, 20), &[0, 0, 0, 255]); // top-left black frame
        assert_eq!(px_at(12, 21), &[255, 255, 255, 255]); // white interior corner
        assert_eq!(px_at(15, 24), &[0, 0, 0, 255]); // center of `+`
        assert_eq!(px_at(13, 24), &[0, 0, 0, 255]); // left arm of `+`
        assert_eq!(px_at(17, 24), &[0, 0, 0, 255]); // right arm of `+`
        assert_eq!(px_at(15, 22), &[0, 0, 0, 255]); // top arm of `+`
        assert_eq!(px_at(15, 26), &[0, 0, 0, 255]); // bottom arm of `+`
        assert_eq!(px_at(12, 24), &[255, 255, 255, 255]); // 1px white margin left of `+`
        assert_eq!(px_at(19, 28), &[0, 0, 0, 255]); // bottom-right black frame
    }
}
