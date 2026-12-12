//! CapCut Desktop 9.9-matched Editor workspace UI (`MainWindow.qml`, `MainWindowStyleTitleBar.qml`,
//! `NewTabPanel.qml`, `LocalMediaImport2.qml`, `ProjectConfigView.qml`, `MainTimeLine.qml`,
//! `Player.qml`, and `CommonAgentCollapsedBubble.qml`).

use std::collections::HashMap;
use std::sync::mpsc;

use capcut_core::APP_NAME;
use capcut_core::editor::{
    AudioWaveformSize, EditorLayoutMetrics, EditorLayoutMode, EditorPalette, EditorWorkspaceState,
    ImportedMediaAsset, MediaAssetKind, MediaMainTab, MediaTreeChild, MediaTreeGroup,
    ProjectInspectorTab, TimelineClip, TimelineSelectTool, TrackHeightMode, VideoTransform,
};
use capcut_core::header::WindowControlAction;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Pos2, Rect, Sense, Shape,
    Stroke, StrokeKind, Vec2, ViewportCommand,
};

use crate::app::{BRAND_FONT_FAMILY, rgb};
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};
use crate::editor_icons::EditorIconTextures;
use crate::icons;
use crate::media_import::{self, MediaImportEvent};
use crate::media_playback::{
    self, ScrubCacheManager, SeekFrameWorker, SeekMode, VideoPlaybackEngine,
};
use crate::project_inspector;
use crate::svg_icons::SidebarIconTextures;
use crate::video_inspector;

/// Actions returned from the Editor workspace back to `AlurStudioApp`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorCommand {
    BackToHome,
    NewProject,
}

/// Ephemeral UI interaction state owned by the Editor shell (popups, scroll offsets, dialogs).
#[derive(Debug, Clone)]
pub struct ModifyDialogDraft {
    pub tab: usize,
    pub name: String,
    pub copy_media: bool,
    pub color_space: String,
    pub arrange_layers: bool,
    pub aspect_ratio: String,
    pub resolution: String,
    pub frame_rate: String,
    pub proxy_enabled: bool,
    pub proxy_resolution: String,
    pub open_combo: Option<&'static str>,
}

#[derive(Default)]
pub struct EditorUiState {
    pub menu_open: bool,
    pub main_menu_submenu: Option<usize>,
    pub main_menu_import_open: bool,
    pub layout_menu_open: bool,
    pub select_tool_menu_open: bool,
    pub select_tool_highlight_idx: usize,
    pub timeline_left_scrolled: bool,
    pub timeline_header_folded: bool,
    pub fold_line_drag_start_x: Option<f32>,
    pub linkage_menu_open: bool,
    pub preview_axis_menu_open: bool,
    pub preview_video_and_audio: bool,
    pub player_menu_open: bool,
    pub modify_dialog_open: bool,
    pub modify_draft: Option<ModifyDialogDraft>,
    pub shortcuts_dialog_open: bool,
    pub shortcuts_state: crate::shortcuts_dialog::ShortcutsState,
    pub shortcuts_draft: Option<crate::shortcuts_dialog::ShortcutsDialogDraft>,
    pub editing_title: bool,
    pub title_draft: String,
    pub media_tab_scroll_x: f32,
    pub media_tree_scroll_y: f32,
    pub media_grid_scroll_y: f32,
    pub media_import_menu_open: bool,
    pub media_list_mode: bool,
    pub media_sort_field: usize,
    pub media_sort_latest_first: bool,
    pub media_sort_menu_open: bool,
    pub media_filter_kind: usize,
    pub media_filter_menu_open: bool,
    pub media_search_open: bool,
    pub media_search_focus_req: bool,
    pub media_search_query: String,
    pub media_click_deselect_requested: bool,
    pub media_click_over_popup: bool,
    pub media_textures: HashMap<u64, egui::TextureHandle>,
    pub media_filmstrips: HashMap<u64, egui::TextureHandle>,
    pub media_trim_ranges: HashMap<u64, (f32, f32)>,
    pub player_live_texture: Option<(u64, egui::TextureHandle)>,
    pub player_target_phys_size: (u32, u32),
    /// Physical pixel bounds of the Player canvas (`canvas_rect * ppp`), updated every frame even when empty.
    pub player_canvas_phys_size: (u32, u32),
    pub player_still_req_key: Option<(u64, u32, u32)>,
    pub media_import_tx: Option<mpsc::Sender<MediaImportEvent>>,
    pub media_import_rx: Option<mpsc::Receiver<MediaImportEvent>>,
    /// Maps background `media_import` job IDs to registered `ImportedMediaAsset.id`s.
    pub media_import_jobs: HashMap<u64, u64>,
    /// Streaming per-video scrub frame cache (`0ms` realtime playhead scrubbing).
    pub scrub_cache: ScrubCacheManager,
    /// Single persistent latest-wins seek worker (CapCut `SeekTime` + `FlushSeekCmd`).
    pub seek_worker: SeekFrameWorker,
    /// Last scrub-cache `(asset_id, cache_gen, frame_idx)` uploaded to `player_live_texture`.
    pub last_scrub_frame_key: Option<(u64, u64, usize)>,
    /// Last `FastScrub` `(asset_id, frame_bucket)` submitted while cache is still warming.
    pub last_fast_scrub_key: Option<(u64, i64)>,
    /// Marks a direct Timeline jump so paused render swaps in the cached frame immediately.
    pub timeline_seek_dirty: bool,
    pub playback: Option<VideoPlaybackEngine>,
    pub audio_levels: [f32; 2],
    pub last_preview_tick: Option<f64>,
    pub favorites_filter_open: bool,
    pub favorites_filter_commercial: bool,
    pub details_scroll_y: f32,
    pub editpilot_offset: Vec2,
    pub status_toast: Option<(String, f64)>,
    pub tl_tip_text: Option<String>,
    pub tl_tip_since: f64,
    /// Real extracted PCM peak buckets per imported media (Timeline clip audio waveform strip).
    pub media_waveforms: HashMap<u64, Vec<f32>>,
    /// Pending Media card press that may become a drag-out (`VEDataItem.qml` drag threshold).
    pub media_drag_candidate: Option<MediaDragCandidate>,
    /// Media asset currently dragged out of the Media bin (`72×72` floating cover).
    pub dragging_media_id: Option<u64>,
    /// Computed CapCut timeline drop target (main-track placeholder vs above-track cyan insert line).
    pending_timeline_drop: Option<TimelineDragTarget>,
    /// Timeline clip id driving the active `VideoPlaybackEngine` (`None` = Media bin preview).
    pub playback_clip_id: Option<u64>,
    /// Last requested paused Timeline still decode `(clip_id, phys_w, phys_h, src_ms)`.
    pub timeline_still_key: Option<(u64, u32, u32, i64)>,
    pub video_inspector_scroll_y: f32,
    pub video_inspector_tab_scroll_x: f32,
    pub project_inspector_scroll_y: f32,
    pub track_more_menu_open: bool,
    pub track_more_submenu: Option<usize>,
    pub track_more_anchor: Pos2,
    pub track_fold_menu_open: bool,
    pub track_fold_anchor: Pos2,
    pub timeline_scroll_x: f32,
    pub timeline_scroll_y: f32,
    /// CapCut 9.9 `MainTimeLineCanvasModelImpl` `0xaa3` (inverted so `Default` enables follow):
    /// set `true` while the user manually scrolls during playback (`0x591`), cleared when the
    /// playhead re-enters the viewport (`0x1826a7461`) or playback stops/restarts (`0x1826a740d`).
    pub timeline_follow_suppressed: bool,
    /// Active left (`true`) or right (`false`) edge trim drag on a Timeline clip `(clip_id, is_left)`.
    pub trimming_clip: Option<(u64, bool)>,
    /// Active Timeline clip whose horizontal audio volume line (`SegmentKeyFrameAudioLine`) is being dragged.
    pub dragging_volume_clip_id: Option<u64>,
    /// Active intra-timeline clip body drag (horizontal slide + vertical track switch / overlay insert).
    dragging_timeline_clip: Option<TimelineClipDragState>,
    /// Persistent CapCut `cursor.pressed` state while holding/dragging the Timeline playhead cap, stem, or ruler.
    pub playhead_scrubbing: bool,
    pub playhead_scrub_last_x: Option<f32>,
}

/// A Media card press recorded in `show_media_panel` that turns into a drag-out once the pointer
/// moves `>= 6px` (unselected card / right button) or leaves the card (selected card scrubbing).
#[derive(Debug, Clone, Copy)]
pub struct MediaDragCandidate {
    pub media_id: u64,
    pub press_pos: Pos2,
}

/// Active intra-timeline clip drag state (horizontal slide + vertical track switch / overlay insert).
#[derive(Debug, Clone, Copy)]
struct TimelineClipDragState {
    clip_id: u64,
    grab_offset_x: f32,
    press_pos: Pos2,
    active: bool,
    undo_pushed: bool,
    pending_insert_track: Option<(usize, f32, f64)>,
    snap_line_x: Option<f32>,
}

impl EditorUiState {
    fn show_toast(&mut self, msg: impl Into<String>, now: f64) {
        self.status_toast = Some((msg.into(), now));
    }

    /// Immediately stops any running playback engine (killing `ffmpeg` pipes in `< 0.1ms`).
    fn stop_playback(&mut self) {
        if let Some(mut pb) = self.playback.take() {
            pb.stop_nonblocking();
        }
        self.playback_clip_id = None;
    }

    /// Uploads a decoded frame into `player_live_texture`, reusing the GPU texture handle for the same asset.
    fn upload_player_frame(&mut self, ctx: &egui::Context, asset_id: u64, frame_img: egui::ColorImage) {
        match self.player_live_texture {
            Some((id, ref mut tex)) if id == asset_id => {
                tex.set(frame_img, egui::TextureOptions::LINEAR);
            }
            _ => {
                let tex = ctx.load_texture(
                    format!("ed_player_live_{asset_id}"),
                    frame_img,
                    egui::TextureOptions::LINEAR,
                );
                self.player_live_texture = Some((asset_id, tex));
            }
        }
    }

    /// Ensures `asset` has a 1:1 physical-pixel Lanczos-3 scrub cache matching the Player canvas.
    fn ensure_asset_scrub_cache(&mut self, asset: &ImportedMediaAsset, ctx: egui::Context) {
        let target_phys = if self.player_canvas_phys_size.0 >= 2 && self.player_canvas_phys_size.1 >= 2 {
            media_playback::compute_viewport_playback_dimensions(
                asset.width,
                asset.height,
                self.player_canvas_phys_size.0,
                self.player_canvas_phys_size.1,
            )
        } else {
            self.player_target_phys_size
        };
        self.scrub_cache.ensure_cached(asset, target_phys, ctx);
    }

    /// Synchronously swaps in the nearest cached scrub frame for `asset_id` at `target_secs`.
    /// Returns `true` when covered by `ScrubCacheManager` (avoiding redundant GPU uploads for the same frame).
    fn apply_cached_scrub_frame(
        &mut self,
        ctx: &egui::Context,
        asset_id: u64,
        target_secs: f64,
        max_delta_secs: f64,
    ) -> bool {
        let Some((cache_gen, frame_idx)) = self
            .scrub_cache
            .lookup_nearest_key(asset_id, target_secs, max_delta_secs)
        else {
            return false;
        };
        let same_frame_loaded = self.last_scrub_frame_key == Some((asset_id, cache_gen, frame_idx))
            && self
                .player_live_texture
                .as_ref()
                .is_some_and(|(id, _)| *id == asset_id);
        if same_frame_loaded {
            return true;
        }
        if let Some(img) = self.scrub_cache.frame_image(asset_id, cache_gen, frame_idx) {
            self.upload_player_frame(ctx, asset_id, img);
            self.last_scrub_frame_key = Some((asset_id, cache_gen, frame_idx));
            return true;
        }
        false
    }

    /// Drops any running playback engine and cached Player frames so the Player re-decodes cleanly.
    fn reset_player_cache(&mut self) {
        self.stop_playback();
        self.seek_worker.flush_and_cancel();
        self.scrub_cache.set_playback_active(false);
        self.player_live_texture = None;
        self.player_still_req_key = None;
        self.timeline_still_key = None;
        self.last_scrub_frame_key = None;
        self.last_fast_scrub_key = None;
        self.timeline_seek_dirty = false;
        self.audio_levels = [0.0, 0.0];
    }

    /// Returns a sender into the persistent realtime media-import event channel.
    fn media_import_sender(&mut self) -> mpsc::Sender<MediaImportEvent> {
        if let Some(ref tx) = self.media_import_tx {
            return tx.clone();
        }
        let (tx, rx) = mpsc::channel();
        self.media_import_tx = Some(tx.clone());
        self.media_import_rx = Some(rx);
        tx
    }
}

/// Computed rectangles for the 4 docked editor panels inside `grid_rect`.
#[derive(Debug, Clone, Copy)]
pub struct EditorPanelRects {
    pub media: Rect,
    pub details: Rect,
    pub timeline: Rect,
    pub player: Rect,
    /// Interactive splitter gutters: `(horizontal_media_details, vertical_top_timeline, vertical_left_player)`.
    pub split_media_details: Rect,
    pub split_top_timeline: Rect,
    pub split_left_player: Rect,
}

/// Computes pixel-aligned docked panel rects matching CapCut `EditorLayout.qml`
/// (`layout_vertical.svg`, `layout_default.svg`, `layout_media.svg`, `layout_adjustment.svg`).
#[must_use]
pub fn compute_panel_rects(grid: Rect, state: &EditorWorkspaceState) -> EditorPanelRects {
    let gap = EditorLayoutMetrics::PANEL_GAP;
    let avail_h = (grid.height() - gap).max(240.0);
    let top_h = (avail_h * state.top_timeline_ratio.clamp(0.32, 0.72))
        .round()
        .clamp(220.0, (avail_h - 150.0).max(220.0));
    let top_max_y = grid.min.y + top_h;
    let timeline_min_y = top_max_y + gap;

    match state.layout_mode {
        EditorLayoutMode::Vertical => {
            let avail_w = (grid.width() - gap).max(300.0);
            let left_w = (avail_w * state.left_column_ratio.clamp(0.48, 0.78))
                .round()
                .clamp(420.0, (avail_w - 220.0).max(420.0));
            let left_max_x = grid.min.x + left_w;
            let player_min_x = left_max_x + gap;

            let top_avail_w = (left_w - gap).max(200.0);
            let media_w = (top_avail_w * state.media_details_ratio.clamp(0.32, 0.68))
                .round()
                .clamp(220.0, (top_avail_w - 200.0).max(220.0));
            let media_max_x = grid.min.x + media_w;
            let details_min_x = media_max_x + gap;

            EditorPanelRects {
                media: Rect::from_min_max(grid.min, Pos2::new(media_max_x, top_max_y)),
                details: Rect::from_min_max(
                    Pos2::new(details_min_x, grid.min.y),
                    Pos2::new(left_max_x, top_max_y),
                ),
                timeline: Rect::from_min_max(
                    Pos2::new(grid.min.x, timeline_min_y),
                    Pos2::new(left_max_x, grid.max.y),
                ),
                player: Rect::from_min_max(
                    Pos2::new(player_min_x, grid.min.y),
                    grid.max,
                ),
                split_media_details: Rect::from_min_max(
                    Pos2::new(media_max_x, grid.min.y),
                    Pos2::new(details_min_x, top_max_y),
                ),
                split_top_timeline: Rect::from_min_max(
                    Pos2::new(grid.min.x, top_max_y),
                    Pos2::new(left_max_x, timeline_min_y),
                ),
                split_left_player: Rect::from_min_max(
                    Pos2::new(left_max_x, grid.min.y),
                    Pos2::new(player_min_x, grid.max.y),
                ),
            }
        }
        EditorLayoutMode::Default | EditorLayoutMode::Generative => {
            let avail_w = (grid.width() - 2.0 * gap).max(360.0);
            let media_frac = if state.layout_mode == EditorLayoutMode::Generative {
                0.42
            } else {
                0.32
            };
            let details_frac = if state.layout_mode == EditorLayoutMode::Generative {
                0.24
            } else {
                0.28
            };
            let media_w = (avail_w * media_frac).round().max(220.0);
            let details_w = (avail_w * details_frac).round().max(210.0);
            let media_max_x = grid.min.x + media_w;
            let player_min_x = media_max_x + gap;
            let details_min_x = (grid.max.x - details_w).max(player_min_x + 180.0);
            let player_max_x = details_min_x - gap;

            EditorPanelRects {
                media: Rect::from_min_max(grid.min, Pos2::new(media_max_x, top_max_y)),
                player: Rect::from_min_max(
                    Pos2::new(player_min_x, grid.min.y),
                    Pos2::new(player_max_x, top_max_y),
                ),
                details: Rect::from_min_max(
                    Pos2::new(details_min_x, grid.min.y),
                    Pos2::new(grid.max.x, top_max_y),
                ),
                timeline: Rect::from_min_max(
                    Pos2::new(grid.min.x, timeline_min_y),
                    grid.max,
                ),
                split_media_details: Rect::from_min_max(
                    Pos2::new(media_max_x, grid.min.y),
                    Pos2::new(player_min_x, top_max_y),
                ),
                split_top_timeline: Rect::from_min_max(
                    Pos2::new(grid.min.x, top_max_y),
                    Pos2::new(grid.max.x, timeline_min_y),
                ),
                split_left_player: Rect::from_min_max(
                    Pos2::new(player_max_x, grid.min.y),
                    Pos2::new(details_min_x, top_max_y),
                ),
            }
        }
        EditorLayoutMode::Media => {
            // `layout_media.svg`: full-height Left Media; Top-Right Player | Details; Bottom-Right Timeline.
            let avail_w = (grid.width() - gap).max(300.0);
            let media_w = (avail_w * 0.34).round().clamp(260.0, (avail_w - 420.0).max(260.0));
            let media_max_x = grid.min.x + media_w;
            let right_min_x = media_max_x + gap;
            let right_w = (grid.max.x - right_min_x - gap).max(200.0);
            let player_w = (right_w * 0.52).round().max(180.0);
            let player_max_x = right_min_x + player_w;
            let details_min_x = player_max_x + gap;

            EditorPanelRects {
                media: Rect::from_min_max(grid.min, Pos2::new(media_max_x, grid.max.y)),
                player: Rect::from_min_max(
                    Pos2::new(right_min_x, grid.min.y),
                    Pos2::new(player_max_x, top_max_y),
                ),
                details: Rect::from_min_max(
                    Pos2::new(details_min_x, grid.min.y),
                    Pos2::new(grid.max.x, top_max_y),
                ),
                timeline: Rect::from_min_max(
                    Pos2::new(right_min_x, timeline_min_y),
                    grid.max,
                ),
                split_media_details: Rect::from_min_max(
                    Pos2::new(media_max_x, grid.min.y),
                    Pos2::new(right_min_x, grid.max.y),
                ),
                split_top_timeline: Rect::from_min_max(
                    Pos2::new(right_min_x, top_max_y),
                    Pos2::new(grid.max.x, timeline_min_y),
                ),
                split_left_player: Rect::from_min_max(
                    Pos2::new(player_max_x, grid.min.y),
                    Pos2::new(details_min_x, top_max_y),
                ),
            }
        }
        EditorLayoutMode::Attributes => {
            // `layout_adjustment.svg`: full-height Right Details; Top-Left Media | Player; Bottom-Left Timeline.
            let avail_w = (grid.width() - gap).max(300.0);
            let left_w = (avail_w * state.left_column_ratio.clamp(0.48, 0.78))
                .round()
                .clamp(420.0, (avail_w - 240.0).max(420.0));
            let left_max_x = grid.min.x + left_w;
            let details_min_x = left_max_x + gap;

            let top_avail_w = (left_w - gap).max(200.0);
            let media_w = (top_avail_w * state.media_details_ratio.clamp(0.32, 0.68))
                .round()
                .clamp(220.0, (top_avail_w - 200.0).max(220.0));
            let media_max_x = grid.min.x + media_w;
            let player_min_x = media_max_x + gap;

            EditorPanelRects {
                media: Rect::from_min_max(grid.min, Pos2::new(media_max_x, top_max_y)),
                player: Rect::from_min_max(
                    Pos2::new(player_min_x, grid.min.y),
                    Pos2::new(left_max_x, top_max_y),
                ),
                timeline: Rect::from_min_max(
                    Pos2::new(grid.min.x, timeline_min_y),
                    Pos2::new(left_max_x, grid.max.y),
                ),
                details: Rect::from_min_max(
                    Pos2::new(details_min_x, grid.min.y),
                    grid.max,
                ),
                split_media_details: Rect::from_min_max(
                    Pos2::new(media_max_x, grid.min.y),
                    Pos2::new(player_min_x, top_max_y),
                ),
                split_top_timeline: Rect::from_min_max(
                    Pos2::new(grid.min.x, top_max_y),
                    Pos2::new(left_max_x, timeline_min_y),
                ),
                split_left_player: Rect::from_min_max(
                    Pos2::new(left_max_x, grid.min.y),
                    Pos2::new(details_min_x, grid.max.y),
                ),
            }
        }
    }
}

/// Pure CapCut 9.9 REA classification of whether a pointer press clears the Media bin selection
/// (`VECollectionView.qml:217`, `LocalMediaImport2.qml:1843-1857,3214`, `MainTimeLine.qml:690`,
/// `VECreator.dll` `ResourceGlobalSelect::unselectResources` `0x2487940`).
///
/// - **Deselects**: blank area of the Media grid (left or right click outside cards/handles),
///   blank gap in the Media toolbar between `[Record]` and `[Search]`, and left-click in Timeline.
/// - **Keeps selection**: `Details` panel (`DraftInspectorProjectConfig.qml`), `Player` panel,
///   Title Bar, Media toolbar buttons, `AI clipper` bar, Media card/handles, left tree empty space,
///   and any floating popup/dialog (`Menu`, `Layout`, `Import`, `Sort`, `Filter`, `Modify`, `EditPilot`).
#[allow(clippy::too_many_arguments)]
fn classify_media_deselect_click(
    pos: Pos2,
    is_primary: bool,
    is_secondary: bool,
    media_grid_rect: Rect,
    media_toolbar_gap: Rect,
    timeline_rect: Rect,
    hit_any_media_card: bool,
    over_floating_popup: bool,
) -> bool {
    if over_floating_popup || (!is_primary && !is_secondary) {
        return false;
    }
    if media_grid_rect.contains(pos) && !hit_any_media_card {
        return true;
    }
    if is_primary && media_toolbar_gap.is_positive() && media_toolbar_gap.contains(pos) {
        return true;
    }
    if is_primary && timeline_rect.contains(pos) {
        return true;
    }
    false
}

/// CapCut 9.9 REA-verified Media card click/drag outcome
/// (`VEDataItem.qml` + `ResourceInfoView.qml` L622-630 + `MediaInfoViewModel::checkPreviewClicked`
/// `0x1820407a0` + `MediaInfoViewModel::clicked` `0x1820413e0` -> `vtable[0x288]` `0x18203d5c0`).
#[derive(Debug, Clone, Copy, PartialEq)]
enum MediaCardClickOutcome {
    /// Unselected card clicked: `checkPreviewClicked` early-returns (`!isSelected()`), then
    /// `clicked` selects the clip, seeks to `in_secs` (`0.0` if untrimmed), and starts auto-play
    /// (`feature_gray_config.enable_auto_play_for_preview == true`, `lambda_body_182039bc0`).
    SelectAndAutoPlay { target_secs: f64, auto_play: bool },
    /// Already-selected card clicked inside thumbnail: `checkPreviewClicked` seeks to clicked `x`,
    /// resets rough-cut range to `(0.0, 1.0)` if clicked outside `[in_ratio, out_ratio]`
    /// (`checkInRoughCut` `0x182040cb0`), and preserves playing state (`abtest_auto_play_enable_for_seek`).
    SeekSelected {
        target_secs: f64,
        reset_trim: bool,
        keep_playing: bool,
    },
    /// Already-selected card (or trim handle) dragged across thumbnail to scrub playhead.
    ScrubSelected { target_secs: f64, immediate: bool },
}

#[allow(clippy::too_many_arguments)]
fn resolve_media_card_interaction(
    was_selected: bool,
    was_playing: bool,
    is_photo: bool,
    duration_secs: f64,
    in_ratio: f32,
    out_ratio: f32,
    thumb_rect: Rect,
    pointer_pos: Option<Pos2>,
    clicked: bool,
    dragged: bool,
    drag_stopped: bool,
) -> Option<MediaCardClickOutcome> {
    if !was_selected {
        if clicked {
            let target_secs = if is_photo {
                0.0
            } else {
                (in_ratio.clamp(0.0, 1.0) as f64) * duration_secs.max(0.0)
            };
            return Some(MediaCardClickOutcome::SelectAndAutoPlay {
                target_secs,
                auto_play: !is_photo,
            });
        }
        return None;
    }

    if is_photo {
        return None;
    }

    if clicked {
        let p = pointer_pos?;
        if !thumb_rect.contains(p) {
            return None;
        }
        let raw_ratio = ((p.x - thumb_rect.min.x) / thumb_rect.width().max(1.0)).clamp(0.0, 1.0);
        let reset_trim =
            (in_ratio > 0.0 || out_ratio < 1.0) && (raw_ratio < in_ratio || raw_ratio > out_ratio);
        return Some(MediaCardClickOutcome::SeekSelected {
            target_secs: (raw_ratio as f64) * duration_secs.max(0.0),
            reset_trim,
            keep_playing: was_playing,
        });
    }

    // In CapCut 9.9 (`VEDataItem.qml` + `ResourceInfoView.qml`), dragging the card body starts
    // Drag-and-Drop (`Qt.CopyAction`) even on an already-selected card; rough-cut scrubbing happens
    // only on the left/right outside trim handles (`leftSliderArea` / `rightSliderArea`).
    let _ = (dragged, drag_stopped);
    None
}

/// Exact CapCut `ResourceInfoView.qml` L546-574 hover `+` (`importBtn`, `18×18`) button rect.
fn compute_media_add_btn_rect(thumb_rect: Rect, sel_rect: Rect, is_selected: bool) -> Rect {
    const SIZE: f32 = 18.0;
    const MARGIN: f32 = 4.0;
    const HANDLE_W: f32 = 3.0;
    let min_y = (thumb_rect.max.y - MARGIN - SIZE).round();
    let min_x = if !is_selected {
        (thumb_rect.max.x - MARGIN - SIZE).round()
    } else if sel_rect.width() >= SIZE + 2.0 * MARGIN {
        (sel_rect.max.x - MARGIN - SIZE).round()
    } else if (thumb_rect.max.x - sel_rect.max.x) > SIZE + 2.0 * MARGIN {
        (sel_rect.max.x + MARGIN).round()
    } else {
        (sel_rect.min.x - HANDLE_W - MARGIN - SIZE).round()
    };
    Rect::from_min_size(Pos2::new(min_x, min_y), Vec2::splat(SIZE))
}

/// Exact CapCut `ResourceInfoView.qml` L60-72 white vertical seek axle (`playLine`) x-coordinate.
fn compute_media_playline_x(
    thumb_rect: Rect,
    progress: f32,
    is_playing: bool,
    during_rough_cut: bool,
) -> Option<f32> {
    if during_rough_cut {
        return None;
    }
    if !((progress > 0.001 || is_playing) && progress < 0.999) {
        return None;
    }
    let raw_x = thumb_rect.min.x + progress.clamp(0.0, 1.0) * thumb_rect.width();
    Some(raw_x.clamp(thumb_rect.min.x + 2.0, thumb_rect.max.x - 2.0))
}

/// Renders the full CapCut 9.9-matched Editor workspace inside `ui` and returns any navigation command.
#[allow(clippy::too_many_arguments)]
pub fn show_editor_workspace(
    ui: &mut egui::Ui,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    brand_mark: Option<&egui::TextureHandle>,
    sidebar_icons: &SidebarIconTextures,
    editor_icons: &mut EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    is_maximized: bool,
) -> Option<EditorCommand> {
    editor_icons.ensure_scale(ui.ctx());
    ui.ctx().set_cursor_image(None);
    poll_media_imports_and_playback(ui, state, ui_state);
    let full = ui.max_rect();
    ui.painter().rect_filled(full, CornerRadius::ZERO, rgb(EditorPalette::WINDOW_BG));

    // Reset per-frame CapCut REA deselection tracking before rendering titlebar/popups/panels.
    ui_state.media_click_deselect_requested = false;
    ui_state.media_click_over_popup = ui_state.modify_dialog_open || ui_state.shortcuts_dialog_open;

    let mut command: Option<EditorCommand> = None;

    // 1. Custom 36px Editor Title Bar (`MainWindowStyleTitleBar.qml`).
    let titlebar_rect = Rect::from_min_size(
        full.min,
        Vec2::new(full.width(), EditorLayoutMetrics::TITLEBAR_HEIGHT),
    );
    show_title_bar(
        ui,
        titlebar_rect,
        state,
        ui_state,
        brand_mark,
        sidebar_icons,
        editor_icons,
        cleartype_text,
        is_maximized,
        &mut command,
    );

    // 2. Docked Panel Grid (`MainWindow.qml`: margins 8 left/right/bottom, top = 36).
    let m = EditorLayoutMetrics::OUTER_MARGIN;
    let grid = Rect::from_min_max(
        Pos2::new(full.min.x + m, titlebar_rect.max.y),
        Pos2::new((full.max.x - m).max(full.min.x + 320.0), (full.max.y - m).max(titlebar_rect.max.y + 200.0)),
    );
    let rects = compute_panel_rects(grid, state);

    // Interactive resize splitters in the 6px dark gaps.
    handle_panel_splitters(ui, grid, &rects, state);

    // CapCut `VEDataItem.qml` drag-out: promote a pending Media card press into a drag once the
    // pointer moves `>= 6px` (for both unselected and already-selected cards).
    update_media_drag_state(ui, ui_state);

    // 3. Render the 4 docked panels.
    show_media_panel(ui, rects.media, state, ui_state, editor_icons, cleartype_text);
    if state.selected_timeline_clip().is_some() {
        // `DraftInspectorVideo.qml` replaces `Details` while a Timeline video clip is selected.
        video_inspector::show_video_inspector_panel(
            ui,
            rects.details,
            state,
            &mut ui_state.video_inspector_scroll_y,
            &mut ui_state.video_inspector_tab_scroll_x,
            editor_icons,
            cleartype_text,
        );
    } else if !state.timeline_clips.is_empty() {
        // `FunctionAssistantIndependentView.qml`: `Project | Details` tabs once Timeline has clips.
        let mut proj_toast = None;
        if let Some(body_rect) = project_inspector::show_project_inspector_panel(
            ui,
            rects.details,
            state,
            &mut ui_state.project_inspector_scroll_y,
            editor_icons,
            cleartype_text,
            &mut proj_toast,
        ) {
            show_details_body(ui, body_rect, state, ui_state, editor_icons, cleartype_text);
        }
        if let Some(msg) = proj_toast {
            ui_state.show_toast(msg, ui.input(|i| i.time));
        }
    } else {
        show_details_panel(ui, rects.details, state, ui_state, editor_icons, cleartype_text);
    }
    show_timeline_panel(ui, rects.timeline, state, ui_state, editor_icons, cleartype_text);
    show_player_panel(ui, rects.player, state, ui_state, editor_icons, cleartype_text);

    // 4. Floating bottom-right `EditPilot` capsule (`CommonAgentCollapsedBubble.qml`).
    show_editpilot_pill(ui, full, ui_state, editor_icons, cleartype_text);

    // Media drag-out feedback + drop onto the Timeline (`VEDataItem.qml` `Qt.CopyAction` +
    // `MainTimeLineFollowSegments.qml`). Placed after all panels/overlays so nothing overrides
    // the native `DragCopyCursor` (`arrow + 9×9 [+]`) or paints above the floating drag cover.
    if let Some(drag_id) = ui_state.dragging_media_id {
        let timeline_drop = Rect::from_min_max(
            Pos2::new(
                rects.timeline.min.x,
                rects.timeline.min.y + EditorLayoutMetrics::TIMELINE_TOOLBAR_HEIGHT,
            ),
            rects.timeline.max,
        );
        let (pointer, released, cancel) = ui.input(|i| {
            (
                i.pointer.latest_pos(),
                !i.pointer.any_down(),
                i.key_pressed(egui::Key::Escape),
            )
        });
        let over_timeline = pointer.is_some_and(|p| timeline_drop.contains(p));
        let over_media = pointer.is_some_and(|p| rects.media.contains(p));
        if cancel {
            ui_state.dragging_media_id = None;
            ui_state.pending_timeline_drop = None;
        } else if released {
            ui_state.dragging_media_id = None;
            let drop_target = ui_state.pending_timeline_drop.take();
            if over_timeline {
                let (in_r, out_r) = ui_state
                    .media_trim_ranges
                    .get(&drag_id)
                    .copied()
                    .unwrap_or((0.0, 1.0));
                let saved_hms = media_import::local_time_hms();
                let prev_overlay_count = state.overlay_track_count();
                let added = match drop_target {
                    Some(TimelineDragTarget::InsertOverlayTrack {
                        insert_track_index,
                        start_secs,
                        ..
                    }) => state.add_media_to_timeline_on_track(
                        drag_id,
                        in_r,
                        out_r,
                        insert_track_index,
                        start_secs,
                        true,
                        saved_hms,
                    ),
                    Some(TimelineDragTarget::ExistingTrack {
                        track_index,
                        start_secs,
                        ..
                    }) => state.add_media_to_timeline_on_track(
                        drag_id,
                        in_r,
                        out_r,
                        track_index,
                        start_secs,
                        false,
                        saved_hms,
                    ),
                    None => state.add_media_to_timeline(drag_id, in_r, out_r, saved_hms),
                };
                if added.is_some() {
                    if matches!(
                        drop_target,
                        Some(TimelineDragTarget::InsertOverlayTrack {
                            insert_track_index,
                            ..
                        }) if insert_track_index > prev_overlay_count
                    ) {
                        ui_state.timeline_scroll_y = 0.0;
                    }
                    ui_state.reset_player_cache();
                    if let Some(asset) = state.media_by_id(drag_id) {
                        ui_state.ensure_asset_scrub_cache(asset, ui.ctx().clone());
                    }
                }
            }
        } else {
            if over_timeline || over_media {
                ui.ctx()
                    .set_cursor_image(Some(editor_icons.cursor_drag_copy.clone()));
            } else {
                ui.ctx().set_cursor_image(None);
                ui.ctx().set_cursor_icon(CursorIcon::NoDrop);
            }
            if let Some(p) = pointer {
                if !over_timeline {
                    paint_media_drag_preview(ui, p, drag_id, ui_state);
                }
            }
            ui.ctx().request_repaint();
        }
    }

    // 5. Optional Modify Project Settings & Shortcuts modal dialogs.
    if ui_state.modify_dialog_open {
        show_modify_dialog(ui, full, state, ui_state, editor_icons, cleartype_text);
    }
    if ui_state.shortcuts_dialog_open {
        let sc_now = ui.input(|i| i.time);
        crate::shortcuts_dialog::show_shortcuts_dialog(
            ui,
            full,
            ui_state,
            editor_icons,
            cleartype_text,
            sc_now,
        );
    }

    // CapCut 9.9 REA deselection rules (`VECreator.dll` `ResourceGlobalSelect::unselectResources`
    // + `VECollectionView.qml:217` + `LocalMediaImport2.qml:871,1843,3214` + `MainTimeLine.qml:690`):
    // - Clicking inside Timeline (`MainTimeLineCanvasModelImpl` / `MainTimeLineToolBarModelImpl`),
    // - Clicking blank Media grid or the empty gap between `[Record]` and `[Search]`,
    // - Or switching away from `Media > Import > Media` (`onVisibleChanged`)
    // clears selection and restores `"Player-Timeline 01"`.
    // Clicking `Details`, `Player`, Title Bar, Media toolbar buttons, `AI clipper`, or any popup
    // preserves selection exactly like CapCut.
    if ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| rects.timeline.contains(p))
    }) {
        ui_state.media_click_deselect_requested = true;
    }
    let media_grid_visible = state.active_media_tab == MediaMainTab::Media
        && state.selected_tree_child == MediaTreeChild::Media
        && !state.imported_media.is_empty();
    if state.selected_media_id.is_some()
        && (!media_grid_visible
            || (ui_state.media_click_deselect_requested && !ui_state.media_click_over_popup))
    {
        state.selected_media_id = None;
        state.is_playing = false;
        state.preview_time_secs = 0.0;
        ui_state.reset_player_cache();
    }

    // 6. Subtle non-blocking status toast (auto-fades after 2.4s).
    show_status_toast(ui, full, ui_state, cleartype_text);

    command
}

/// Promotes a recorded Media card press into an active drag-out (`VEDataItem.qml` + Qt DnD threshold).
fn update_media_drag_state(ui: &egui::Ui, ui_state: &mut EditorUiState) {
    let Some(c) = ui_state.media_drag_candidate else {
        return;
    };
    let (any_down, pos) = ui.input(|i| (i.pointer.any_down(), i.pointer.latest_pos()));
    if !any_down {
        ui_state.media_drag_candidate = None;
        return;
    }
    let Some(p) = pos else {
        return;
    };
    if should_start_media_drag(&c, p) {
        ui_state.dragging_media_id = Some(c.media_id);
        ui_state.media_drag_candidate = None;
    }
}

/// Pure drag-start rule (`VEDataItem.qml` `LongPressMouseArea` + Qt DnD drag distance):
/// starts Drag-and-Drop after `6px` movement on any card (unselected or already-selected).
fn should_start_media_drag(c: &MediaDragCandidate, pointer: Pos2) -> bool {
    pointer.distance(c.press_pos) >= 6.0
}

/// Exact CapCut 9.9 `grabDragger` floating drag cover rect (`70×70`, arrow tip at `+15,+51` so
/// the `9×9` `[+]` copy badge sits cleanly `1px` below the bottom cyan border).
fn compute_media_drag_preview_rect(pointer: Pos2) -> Rect {
    const SIZE: f32 = 70.0;
    let pos = Pos2::new((pointer.x - 15.0).round(), (pointer.y - 51.0).round());
    Rect::from_min_size(pos, Vec2::splat(SIZE))
}

/// Floating `70×70` drag cover (`r=8`, `2px #00C1CD` border, center-cropped thumbnail) following the cursor.
fn paint_media_drag_preview(ui: &egui::Ui, pointer: Pos2, media_id: u64, ui_state: &EditorUiState) {
    let target = compute_media_drag_preview_rect(pointer);
    egui::Area::new(egui::Id::NULL.with("ed_media_drag_preview"))
        .order(egui::Order::Tooltip)
        .fixed_pos(target.min)
        .interactable(false)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(target.size(), Sense::hover());
            ui.painter()
                .rect_filled(rect, CornerRadius::same(8), Color32::from_rgb(0x3B, 0x3B, 0x3B));
            if let Some(tex) = ui_state.media_textures.get(&media_id) {
                let ts = tex.resolution_vec2();
                if ts.x > 0.0 && ts.y > 0.0 {
                    let aspect = ts.x / ts.y;
                    let uv = if aspect > 1.0 {
                        let w = 1.0 / aspect;
                        Rect::from_min_max(Pos2::new(0.5 - w * 0.5, 0.0), Pos2::new(0.5 + w * 0.5, 1.0))
                    } else {
                        let h = aspect;
                        Rect::from_min_max(Pos2::new(0.0, 0.5 - h * 0.5), Pos2::new(1.0, 0.5 + h * 0.5))
                    };
                    egui::Image::from_texture((tex.id(), rect.size()))
                        .uv(uv)
                        .corner_radius(CornerRadius::same(8))
                        .paint_at(ui, rect);
                }
            }
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same(8),
                Stroke::new(2.0, Color32::from_rgb(0x00, 0xC1, 0xCD)),
                StrokeKind::Inside,
            );
        });
}

/// Polls background media imports (from `GetOpenFileNameW` or OS drag-and-drop), uploads decoded
/// preview frames as GPU textures, and advances the preview playhead when playing.
fn poll_media_imports_and_playback(
    ui: &egui::Ui,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
) {
    let mut events = Vec::new();
    if let Some(ref rx) = ui_state.media_import_rx {
        while let Ok(ev) = rx.try_recv() {
            events.push(ev);
        }
    }

    for ev in events {
        match ev {
            MediaImportEvent::Added(item) => {
                let job_id = item.job_id;
                let id = state.add_imported_media(
                    item.path,
                    item.file_name,
                    item.kind,
                    item.duration_secs,
                    item.width,
                    item.height,
                    item.fps,
                    item.saved_hms,
                );
                ui_state.media_import_jobs.insert(job_id, id);
                if let Some(img) = item.preview_image {
                    let tex = ui.ctx().load_texture(
                        format!("ed_media_thumb_{id}"),
                        img,
                        egui::TextureOptions::LINEAR,
                    );
                    ui_state.media_textures.insert(id, tex);
                }
                state.active_media_tab = MediaMainTab::Media;
                state.selected_tree_child = MediaTreeChild::Media;
                ui_state.media_import_menu_open = false;
                ui_state.reset_player_cache();
                if let Some(asset) = state.media_by_id(id) {
                    ui_state.ensure_asset_scrub_cache(asset, ui.ctx().clone());
                }
            }
            MediaImportEvent::Metadata {
                job_id,
                duration_secs,
                width,
                height,
                fps,
            } => {
                if let Some(&id) = ui_state.media_import_jobs.get(&job_id) {
                    state.update_imported_media_metadata(id, duration_secs, width, height, fps);
                    if state.selected_media_id == Some(id) {
                        ui_state.player_still_req_key = None;
                    }
                    if let Some(asset) = state.media_by_id(id) {
                        ui_state.ensure_asset_scrub_cache(asset, ui.ctx().clone());
                    }
                }
            }
            MediaImportEvent::PreviewFrame { job_id, image } => {
                if let Some(&id) = ui_state.media_import_jobs.get(&job_id) {
                    let tex = ui.ctx().load_texture(
                        format!("ed_media_thumb_{id}"),
                        image,
                        egui::TextureOptions::LINEAR,
                    );
                    ui_state.media_textures.insert(id, tex);
                }
            }
            MediaImportEvent::Filmstrip { job_id, image } => {
                if let Some(&id) = ui_state.media_import_jobs.get(&job_id) {
                    let tex = ui.ctx().load_texture(
                        format!("ed_media_strip_{id}"),
                        image,
                        egui::TextureOptions::LINEAR,
                    );
                    ui_state.media_filmstrips.insert(id, tex);
                }
            }
            MediaImportEvent::Waveform { job_id, peaks } => {
                if let Some(&id) = ui_state.media_import_jobs.get(&job_id) {
                    ui_state.media_waveforms.insert(id, peaks);
                }
            }
        }
    }

    // Also support dragging media files straight onto the Editor window (non-blocking realtime ingest).
    let dropped_paths: Vec<std::path::PathBuf> = ui.input(|i| {
        i.raw
            .dropped_files
            .iter()
            .map(|f| f.path().to_path_buf())
            .collect()
    });
    if !dropped_paths.is_empty() {
        let tx = ui_state.media_import_sender();
        media_import::load_media_paths_async(dropped_paths, tx, ui.ctx().clone());
    }

    // Spacebar Play/Pause + Timeline edit shortcuts when not editing a text field (CapCut Player/Timeline).
    if !ui_state.modify_dialog_open
        && !ui_state.shortcuts_dialog_open
        && !ui.ctx().egui_wants_keyboard_input()
    {
        let (space, del, undo, redo, split) = ui.input(|i| {
            let cmd = i.modifiers.command || i.modifiers.ctrl;
            (
                i.key_pressed(egui::Key::Space),
                i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace),
                cmd && !i.modifiers.shift && i.key_pressed(egui::Key::Z),
                cmd && i.modifiers.shift && i.key_pressed(egui::Key::Z),
                cmd && i.key_pressed(egui::Key::B),
            )
        });
        if space {
            if state.selected_media().is_some() {
                toggle_media_preview_playback(state, ui_state, ui.ctx());
            } else if !state.timeline_clips.is_empty() {
                toggle_timeline_playback(state, ui_state, ui.ctx());
            }
        }
        let sel_track_locked = state
            .selected_timeline_clip()
            .is_some_and(|c| state.is_track_locked(c.track_index));
        let mut edited = false;
        if del && state.selected_timeline_clip_id.is_some() && !sel_track_locked {
            edited |= state.delete_selected_timeline_clip();
        }
        if undo {
            edited |= state.undo_timeline();
        }
        if redo {
            edited |= state.redo_timeline();
        }
        if split && !sel_track_locked {
            edited |= state.split_selected_timeline_clip();
        }
        if edited {
            ui_state.reset_player_cache();
        }
    }

    // Poll coalesced single-worker seek decodes (CapCut `SeekTime` / `FlushSeekCmd`).
    if let Some(res) = ui_state.seek_worker.poll_result() {
        let accept_media = state.selected_media_id == Some(res.asset_id);
        let accept_timeline = state.selected_media_id.is_none()
            && state
                .active_timeline_clip_at(state.timeline_playhead_secs)
                .is_some_and(|(_, a)| a.id == res.asset_id);
        if !state.is_playing && (accept_media || accept_timeline) {
            let stale_fast_after_release = !ui_state.playhead_scrubbing
                && res.mode == SeekMode::FastScrub
                && ui_state.timeline_still_key.is_some();
            if !stale_fast_after_release {
                ui_state.upload_player_frame(ui.ctx(), res.asset_id, res.image);
                if res.mode == SeekMode::Exact {
                    ui_state.last_scrub_frame_key = None;
                }
            }
        }
    }

    // Drive real-time ffmpeg video + Win32 waveOut audio playback.
    ui_state.scrub_cache.set_playback_active(state.is_playing);
    let now = ui.input(|i| i.time);
    let dt = ui_state
        .last_preview_tick
        .map_or(0.016, |prev| (now - prev).clamp(0.0, 0.25));
    ui_state.last_preview_tick = Some(now);

    if state.is_playing {
        if let Some(asset) = state.selected_media().cloned() {
            let (in_r, out_r) = ui_state
                .media_trim_ranges
                .get(&asset.id)
                .copied()
                .unwrap_or((0.0, 1.0));
            let in_secs = (in_r as f64) * asset.duration_secs;
            let out_secs = (out_r as f64) * asset.duration_secs;
            if asset.kind == MediaAssetKind::Photo {
                ui_state.stop_playback();
                state.preview_time_secs += dt;
                if state.preview_time_secs >= out_secs {
                    state.preview_time_secs = in_secs;
                    state.is_playing = false;
                } else {
                    ui.ctx().request_repaint();
                }
            } else {
                let desired_phys = media_playback::compute_viewport_playback_dimensions(
                    asset.width,
                    asset.height,
                    ui_state.player_target_phys_size.0,
                    ui_state.player_target_phys_size.1,
                );
                let needs_start = ui_state.playback_clip_id.is_some()
                    || ui_state.playback.as_ref().is_none_or(|e| {
                        e.asset_id != asset.id
                            || (e.target_w as i32 - desired_phys.0 as i32).abs() > 16
                            || (e.target_h as i32 - desired_phys.1 as i32).abs() > 16
                    });
                if needs_start {
                    ui_state.seek_worker.flush_and_cancel();
                    ui_state.stop_playback();
                    if state.preview_time_secs < in_secs
                        || state.preview_time_secs >= (out_secs - 0.05).max(in_secs)
                    {
                        state.preview_time_secs = in_secs;
                    }
                    ui_state.playback = Some(VideoPlaybackEngine::start(
                        &asset,
                        state.preview_time_secs,
                        desired_phys,
                        ui.ctx().clone(),
                    ));
                }
                if let Some(upd) = ui_state.playback.as_ref().map(VideoPlaybackEngine::poll) {
                    state.preview_time_secs =
                        upd.current_time_secs.clamp(0.0, asset.duration_secs);
                    // CapCut `AudioIndicatorIcon.qml`: instant attack, smooth 500ms linear decline.
                    for ch in 0..2 {
                        let target = upd.audio_levels[ch];
                        if target >= ui_state.audio_levels[ch] {
                            ui_state.audio_levels[ch] = target;
                        } else {
                            ui_state.audio_levels[ch] =
                                (ui_state.audio_levels[ch] - (dt as f32) * 2.0).max(target);
                        }
                    }
                    if let Some(frame_img) = upd.frame {
                        ui_state.upload_player_frame(ui.ctx(), asset.id, frame_img);
                        ui_state.last_scrub_frame_key = None;
                    } else if upd.using_bridge {
                        let _ = ui_state.apply_cached_scrub_frame(
                            ui.ctx(),
                            asset.id,
                            state.preview_time_secs,
                            0.35,
                        );
                    }
                    if upd.finished || state.preview_time_secs >= out_secs {
                        ui_state.stop_playback();
                        state.is_playing = false;
                        state.preview_time_secs = in_secs;
                        ui_state.player_live_texture = None;
                        ui_state.player_still_req_key = None;
                        ui_state.last_scrub_frame_key = None;
                        ui_state.audio_levels = [0.0, 0.0];
                    } else {
                        ui.ctx().request_repaint();
                    }
                }
            }
        } else if !state.timeline_clips.is_empty() {
            drive_timeline_playback(ui, state, ui_state, dt);
        } else {
            state.is_playing = false;
            ui_state.stop_playback();
        }
    } else {
        if ui_state.playback.is_some() {
            ui_state.stop_playback();
        }
        // Smoothly decay stereo meter bars to zero when paused.
        let mut decaying = false;
        for ch in 0..2 {
            if ui_state.audio_levels[ch] > 0.001 {
                ui_state.audio_levels[ch] =
                    (ui_state.audio_levels[ch] - (dt as f32) * 2.5).max(0.0);
                decaying = true;
            } else {
                ui_state.audio_levels[ch] = 0.0;
            }
        }
        if decaying {
            ui.ctx().request_repaint();
        }
    }
}

/// Toggles Media-bin preview playback (`FlushSeekCmd` on start, instant child-kill on pause).
fn toggle_media_preview_playback(
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    ctx: &egui::Context,
) {
    if state.is_playing {
        state.is_playing = false;
        ui_state.stop_playback();
        ui_state.scrub_cache.set_playback_active(false);
        ctx.request_repaint();
        return;
    }
    let Some(asset) = state.selected_media().cloned() else {
        return;
    };
    ui_state.seek_worker.flush_and_cancel();
    state.is_playing = true;
    ui_state.scrub_cache.set_playback_active(true);
    if asset.kind != MediaAssetKind::Photo {
        let (in_r, out_r) = ui_state
            .media_trim_ranges
            .get(&asset.id)
            .copied()
            .unwrap_or((0.0, 1.0));
        let in_secs = (in_r as f64) * asset.duration_secs;
        let out_secs = (out_r as f64) * asset.duration_secs;
        if state.preview_time_secs < in_secs
            || state.preview_time_secs >= (out_secs - 0.05).max(in_secs)
        {
            state.preview_time_secs = in_secs;
        }
        let desired_phys = media_playback::compute_viewport_playback_dimensions(
            asset.width,
            asset.height,
            ui_state.player_target_phys_size.0,
            ui_state.player_target_phys_size.1,
        );
        ui_state.stop_playback();
        ui_state.playback = Some(VideoPlaybackEngine::start(
            &asset,
            state.preview_time_secs,
            desired_phys,
            ctx.clone(),
        ));
    }
    ctx.request_repaint();
}

/// Toggles Timeline playback (`Player-Timeline 01`); flushes pending scrub seeks immediately
/// (`FlushSeekCmd`), restarts from `00:00` when parked at the end, and starts the playback
/// decoder on the exact press/click frame for zero-stall Play-after-scrub.
fn toggle_timeline_playback(
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    ctx: &egui::Context,
) {
    if state.is_playing {
        state.is_playing = false;
        ui_state.timeline_follow_suppressed = false;
        ui_state.stop_playback();
        ui_state.scrub_cache.set_playback_active(false);
        ctx.request_repaint();
        return;
    }
    ui_state.timeline_follow_suppressed = false;
    ui_state.playhead_scrubbing = false;
    ui_state.playhead_scrub_last_x = None;
    ui_state.timeline_seek_dirty = false;
    ui_state.seek_worker.flush_and_cancel();
    let total = state.timeline_duration_secs();
    if state.timeline_playhead_secs >= total - 0.05 {
        state.timeline_playhead_secs = 0.0;
        ui_state.reset_player_cache();
    }
    state.is_playing = total > 0.0;
    if state.is_playing {
        ui_state.scrub_cache.set_playback_active(true);
        if let Some((clip, asset)) = state
            .active_timeline_clip_at(state.timeline_playhead_secs)
            .map(|(c, a)| (c.clone(), a.clone()))
        {
            if asset.kind != MediaAssetKind::Photo {
                let desired_phys = media_playback::compute_viewport_playback_dimensions(
                    asset.width,
                    asset.height,
                    ui_state.player_target_phys_size.0,
                    ui_state.player_target_phys_size.1,
                );
                let src = timeline_clip_source_secs(
                    clip.start_secs,
                    clip.trim_in_secs,
                    clip.trim_out_secs,
                    state.timeline_playhead_secs,
                );
                ui_state.stop_playback();
                let engine = VideoPlaybackEngine::start(
                    &asset,
                    src,
                    desired_phys,
                    ctx.clone(),
                );
                let live_gain = if state.is_track_muted(clip.track_index) {
                    0.0
                } else {
                    clip.volume_linear_gain()
                };
                engine.set_audio_gain(live_gain);
                ui_state.playback = Some(engine);
                ui_state.playback_clip_id = Some(clip.id);
            }
        }
        ctx.request_repaint();
    }
}

/// Maps a Timeline playhead onto the active clip's source timestamp.
fn timeline_clip_source_secs(clip_start: f64, trim_in: f64, trim_out: f64, playhead: f64) -> f64 {
    (trim_in + (playhead - clip_start).max(0.0)).clamp(trim_in, (trim_out - 0.001).max(trim_in))
}

/// Drives real-time ffmpeg + waveOut playback across the Timeline main-track clips.
fn drive_timeline_playback(
    ui: &egui::Ui,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    dt: f64,
) {
    let total = state.timeline_duration_secs();
    let Some((clip, asset)) = state
        .active_timeline_clip_at(state.timeline_playhead_secs)
        .map(|(c, a)| (c.clone(), a.clone()))
    else {
        state.is_playing = false;
        ui_state.stop_playback();
        return;
    };
    let muted = state.is_track_muted(clip.track_index);

    if asset.kind == MediaAssetKind::Photo {
        ui_state.stop_playback();
        ui_state.playback_clip_id = Some(clip.id);
        state.timeline_playhead_secs += dt;
    } else {
        let desired_phys = media_playback::compute_viewport_playback_dimensions(
            asset.width,
            asset.height,
            ui_state.player_target_phys_size.0,
            ui_state.player_target_phys_size.1,
        );
        let needs_start = ui_state.playback_clip_id != Some(clip.id)
            || ui_state.playback.as_ref().is_none_or(|e| {
                e.asset_id != asset.id
                    || (e.target_w as i32 - desired_phys.0 as i32).abs() > 16
                    || (e.target_h as i32 - desired_phys.1 as i32).abs() > 16
            });
        if needs_start {
            ui_state.seek_worker.flush_and_cancel();
            ui_state.stop_playback();
            let src = timeline_clip_source_secs(
                clip.start_secs,
                clip.trim_in_secs,
                clip.trim_out_secs,
                state.timeline_playhead_secs,
            );
            let engine = VideoPlaybackEngine::start(
                &asset,
                src,
                desired_phys,
                ui.ctx().clone(),
            );
            let live_gain = if muted { 0.0 } else { clip.volume_linear_gain() };
            engine.set_audio_gain(live_gain);
            ui_state.playback = Some(engine);
            ui_state.playback_clip_id = Some(clip.id);
        } else if let Some(engine) = ui_state.playback.as_ref() {
            let live_gain = if muted { 0.0 } else { clip.volume_linear_gain() };
            engine.set_audio_gain(live_gain);
        }
        if let Some(upd) = ui_state.playback.as_ref().map(VideoPlaybackEngine::poll) {
            state.timeline_playhead_secs =
                clip.start_secs + (upd.current_time_secs - clip.trim_in_secs).max(0.0);
            for ch in 0..2 {
                let target = if muted { 0.0 } else { upd.audio_levels[ch] };
                if target >= ui_state.audio_levels[ch] {
                    ui_state.audio_levels[ch] = target;
                } else {
                    ui_state.audio_levels[ch] =
                        (ui_state.audio_levels[ch] - (dt as f32) * 2.0).max(target);
                }
            }
            if let Some(frame_img) = upd.frame {
                ui_state.upload_player_frame(ui.ctx(), asset.id, frame_img);
                ui_state.last_scrub_frame_key = None;
            } else if upd.using_bridge {
                let _ = ui_state.apply_cached_scrub_frame(
                    ui.ctx(),
                    asset.id,
                    upd.current_time_secs,
                    0.35,
                );
            }
            if upd.finished || upd.current_time_secs >= clip.trim_out_secs - 0.02 {
                // Advance onto the next main-track clip (or park at the end of the Timeline).
                state.timeline_playhead_secs = clip.end_secs();
                ui_state.stop_playback();
            }
        }
    }

    if state.timeline_playhead_secs >= total - 0.02 {
        state.timeline_playhead_secs = total;
        state.is_playing = false;
        ui_state.stop_playback();
        ui_state.scrub_cache.set_playback_active(false);
        ui_state.timeline_still_key = None;
    } else {
        ui.ctx().request_repaint();
    }
}

/// Renders the `"From device"` / `"From library"` popup anchored below either the empty dropzone
/// or the compact `+ Import` toolbar pill.
#[allow(clippy::too_many_arguments)]
fn show_media_import_popup(
    ui: &mut egui::Ui,
    anchor_rect: Rect,
    pop_pos: Pos2,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    uv: Rect,
) {
    let pop_w = 154.0;
    let pop_h = 72.0;
    let pop_rect = Rect::from_min_size(pop_pos, Vec2::new(pop_w, pop_h));
    if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| pop_rect.contains(p))) {
        ui_state.media_click_over_popup = true;
    }
    let mut close_menu = ui.input(|i| i.key_pressed(egui::Key::Escape));
    egui::Area::new(egui::Id::NULL.with("ed_media_import_popup"))
        .order(egui::Order::Tooltip)
        .fixed_pos(pop_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(pop_w, pop_h), Sense::hover());
            let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
            paint_lv_menu_surface(ui.painter(), rect, 6);
            for (idx, label) in ["From device", "From library"].into_iter().enumerate() {
                let row = Rect::from_min_size(
                    Pos2::new(rect.min.x + 6.0, rect.min.y + 8.0 + (idx as f32) * 28.0),
                    Vec2::new(rect.width() - 12.0, 28.0),
                );
                let resp = ui.interact(row, egui::Id::NULL.with(("ed_imp_opt", idx)), Sense::click());
                let rbg = if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                    ui.painter().rect_filled(row, CornerRadius::same(4), h);
                    h
                } else {
                    menu_bg
                };
                let fg = rgb(EditorPalette::TEXT_PRIMARY);
                let ic_cy = row.center().y.round();
                let ic_rect = Rect::from_min_size(
                    Pos2::new((row.min.x + 10.0).round(), (ic_cy - 8.0).round()),
                    Vec2::splat(16.0),
                );
                let ic_tex = if idx == 0 {
                    editor_icons.import_from_device.id()
                } else {
                    editor_icons.import_from_library.id()
                };
                ui.painter().image(ic_tex, ic_rect, uv, Color32::WHITE);
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new((row.min.x + 31.0).round(), ic_cy),
                    label,
                    11.5,
                    CtWeight::Regular,
                    fg,
                    rbg,
                );
                if resp.clicked() {
                    if idx == 0 {
                        let tx = ui_state.media_import_sender();
                        media_import::open_media_file_dialog_async(tx, ui.ctx().clone());
                    } else {
                        if !state.is_group_expanded(MediaTreeGroup::Library) {
                            state.toggle_group(MediaTreeGroup::Library);
                        }
                        state.selected_tree_child = MediaTreeChild::Trending;
                    }
                    close_menu = true;
                }
            }
        });
    let click_away = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !pop_rect.contains(p) && !anchor_rect.contains(p))
    });
    if close_menu || click_away {
        ui_state.media_import_menu_open = false;
    }
}

/// Middle-elides long media filenames (e.g. `"bahasa_pe...1080p.mp4"`) to fit within `max_w`.
fn elide_middle_filename(
    ui: &egui::Ui,
    cleartype_text: &mut ClearTypeTextCache,
    name: &str,
    font_size: f32,
    max_w: f32,
    fg: Color32,
    bg: Color32,
) -> String {
    if cleartype_text.measure_width(ui, name, font_size, CtWeight::Regular, fg, bg) <= max_w {
        return name.to_owned();
    }
    let chars: Vec<char> = name.chars().collect();
    if chars.len() <= 8 {
        return name.to_owned();
    }
    let mut keep_tail = 9.min(chars.len() / 2);
    let mut keep_head = 9.min(chars.len().saturating_sub(keep_tail));
    loop {
        let candidate = format!(
            "{}...{}",
            chars[..keep_head].iter().collect::<String>(),
            chars[chars.len() - keep_tail..].iter().collect::<String>()
        );
        if cleartype_text.measure_width(ui, &candidate, font_size, CtWeight::Regular, fg, bg)
            <= max_w
            || (keep_head <= 3 && keep_tail <= 4)
        {
            return candidate;
        }
        if keep_head > keep_tail {
            keep_head -= 1;
        } else {
            keep_tail -= 1;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn show_title_bar(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    brand_mark: Option<&egui::TextureHandle>,
    sidebar_icons: &SidebarIconTextures,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    is_maximized: bool,
    command: &mut Option<EditorCommand>,
) {
    let bg = rgb(EditorPalette::WINDOW_BG);
    let cy = rect.center().y.round();
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let now = ui.input(|i| i.time);

    // Background drag strip for moving / double-click maximizing the frameless window.
    let drag_resp = ui.interact(
        rect,
        egui::Id::NULL.with("editor_titlebar_drag"),
        Sense::click_and_drag(),
    );
    if drag_resp.double_clicked() {
        ui.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized));
    } else if drag_resp.drag_started_by(egui::PointerButton::Primary) {
        ui.send_viewport_cmd(ViewportCommand::StartDrag);
    }

    // --- LEFT CLUSTER: AlurStudio logo + wordmark + `Menu v` button ---
    let left_x = (rect.min.x + 12.0).round();
    let logo_size = Vec2::new(16.0, 15.0);
    let logo_rect = Rect::from_min_size(
        Pos2::new(left_x, (cy - logo_size.y * 0.5).round()),
        logo_size,
    );
    let brand_fg = rgb(EditorPalette::TEXT_PRIMARY);
    if let Some(tex) = brand_mark {
        ui.painter().image(tex.id(), logo_rect, uv, brand_fg);
    } else {
        icons::draw_fallback_brand_mark(ui.painter(), logo_rect, brand_fg);
    }
    let wordmark_x = (logo_rect.max.x + 5.0).round();
    let wordmark_galley = ui.painter().layout_no_wrap(
        APP_NAME.to_owned(),
        FontId::new(12.5, FontFamily::Name(BRAND_FONT_FAMILY.into())),
        brand_fg,
    );
    let wordmark_w = wordmark_galley.size().x;
    ui.painter().text(
        Pos2::new(wordmark_x, cy),
        Align2::LEFT_CENTER,
        APP_NAME,
        FontId::new(12.5, FontFamily::Name(BRAND_FONT_FAMILY.into())),
        brand_fg,
    );

    // `Menu v` button (`MainWindowStyleTitleBar.qml`: height 22, min width 56, radius 4, fill `#333336`).
    let menu_x = (wordmark_x + wordmark_w + 14.0).round();
    let menu_rect = Rect::from_min_size(
        Pos2::new(menu_x, (cy - 11.0).round()),
        Vec2::new(56.0, 22.0),
    );
    let menu_resp = ui.interact(menu_rect, egui::Id::NULL.with("ed_menu_btn"), Sense::click());
    let menu_bg = if ui_state.menu_open || menu_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        rgb(EditorPalette::BUTTON_HOVER)
    } else {
        rgb(EditorPalette::BUTTON_BG)
    };
    ui.painter().rect_filled(menu_rect, CornerRadius::same(4), menu_bg);
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((menu_rect.min.x + 8.0).round(), cy),
        "Menu",
        11.0,
        CtWeight::SemiBold,
        rgb(EditorPalette::TEXT_PRIMARY),
        menu_bg,
    );
    let menu_arrow_tex = if ui_state.menu_open {
        &editor_icons.menu_arrow_up
    } else {
        &editor_icons.menu_arrow_down
    };
    ui.painter().image(
        menu_arrow_tex.id(),
        Rect::from_min_size(
            Pos2::new((menu_rect.max.x - 15.0).round(), (cy - 3.5).round()),
            Vec2::new(10.0, 7.0),
        ),
        uv,
        Color32::from_rgb(0xC8, 0xC8, 0xCE),
    );
    if menu_resp.clicked() {
        ui_state.menu_open = !ui_state.menu_open;
        ui_state.main_menu_submenu = None;
        ui_state.layout_menu_open = false;
    }

    // Auto-saved indicator (`Auto saved: HH:MM:SS`) next to `Menu v` after importing media.
    if let Some(ref saved_hms) = state.auto_saved_time {
        let chk_center = Pos2::new((menu_rect.max.x + 18.0).round(), cy);
        ui.painter()
            .circle_filled(chk_center, 6.0, rgb(EditorPalette::BRAND_CYAN));
        ui.painter().line_segment(
            [
                Pos2::new(chk_center.x - 2.6, chk_center.y + 0.1),
                Pos2::new(chk_center.x - 0.7, chk_center.y + 2.1),
            ],
            Stroke::new(1.3, Color32::from_rgb(0x18, 0x1A, 0x1D)),
        );
        ui.painter().line_segment(
            [
                Pos2::new(chk_center.x - 0.7, chk_center.y + 2.1),
                Pos2::new(chk_center.x + 2.9, chk_center.y - 2.0),
            ],
            Stroke::new(1.3, Color32::from_rgb(0x18, 0x1A, 0x1D)),
        );
        let saved_label = format!("Auto saved: {saved_hms}");
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new((chk_center.x + 10.0).round(), cy),
            &saved_label,
            10.5,
            CtWeight::Regular,
            Color32::from_rgb(0x8A, 0x8C, 0x92),
            bg,
        );
    }

    // --- CENTER AREA: Editable project title (`1211`) ---
    let center_x = rect.center().x.round();
    if ui_state.editing_title {
        let edit_w = 140.0;
        let edit_rect = Rect::from_center_size(Pos2::new(center_x, cy), Vec2::new(edit_w, 22.0));
        ui.painter().rect(
            edit_rect,
            CornerRadius::same(4),
            Color32::from_rgb(0x2B, 0x2B, 0x2F),
            Stroke::new(1.0, rgb(EditorPalette::BRAND_CYAN)),
            StrokeKind::Inside,
        );
        let mut child_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(edit_rect.shrink2(Vec2::new(6.0, 2.0))),
        );
        let te = egui::TextEdit::singleline(&mut ui_state.title_draft)
            .frame(egui::Frame::NONE)
            .align(egui::Align2::CENTER_CENTER)
            .font(FontId::new(11.5, FontFamily::Proportional))
            .text_color(Color32::WHITE);
        let resp = child_ui.add(te);
        if !resp.has_focus() {
            resp.request_focus();
        }
        let commit = ui.input(|i| i.key_pressed(egui::Key::Enter))
            || (ui.input(|i| i.pointer.primary_pressed())
                && ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| !edit_rect.contains(p)));
        let cancel = ui.input(|i| i.key_pressed(egui::Key::Escape));
        if commit {
            state.rename_project(&ui_state.title_draft);
            ui_state.editing_title = false;
        } else if cancel {
            ui_state.editing_title = false;
        }
    } else {
        let title_w = cleartype_text
            .measure_width(
                ui,
                &state.details.name,
                11.5,
                CtWeight::SemiBold,
                rgb(EditorPalette::TEXT_PRIMARY),
                bg,
            )
            .clamp(24.0, 160.0);
        let title_rect = Rect::from_center_size(Pos2::new(center_x, cy), Vec2::new(title_w + 14.0, 22.0));
        let title_resp = ui.interact(title_rect, egui::Id::NULL.with("ed_title_label"), Sense::click());
        let title_fg = if title_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::Text);
            Color32::WHITE
        } else {
            rgb(EditorPalette::TEXT_PRIMARY)
        };
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(center_x, cy),
            &state.details.name,
            11.5,
            CtWeight::SemiBold,
            title_fg,
            bg,
        );
        if title_resp.clicked() {
            ui_state.editing_title = true;
            ui_state.title_draft = state.details.name.clone();
        }
    }

    // --- RIGHT CLUSTER: [Layout v] [Shortcuts] [Pro] [+ 500] [Share] [Export] | [-] [□] [×] ---
    // `WinTitleBarButtons.qml` + `LVWindow.qml`: `32×32`, `spacing: 0`, `radius: 6`, `rightMargin: 2` (1px inside border).
    let mut cursor_x = (rect.max.x - 2.0).round();

    // 1. Windows controls (`32×32`, `spacing: 0`, exact CapCut `WinTitleBarButtons.qml`).
    let win_btn_sz = 32.0;
    let win_top = (cy - win_btn_sz * 0.5).round();
    for (idx, control) in [
        WindowControlAction::Close,
        WindowControlAction::ToggleMaximize,
        WindowControlAction::Minimize,
    ]
    .into_iter()
    .enumerate()
    {
        let btn_rect = Rect::from_min_size(
            Pos2::new(cursor_x - win_btn_sz, win_top),
            Vec2::splat(win_btn_sz),
        );
        cursor_x = btn_rect.min.x;

        let resp = ui.interact(
            btn_rect,
            egui::Id::NULL.with(("ed_win_ctrl", idx)),
            Sense::click(),
        );
        let is_close = matches!(control, WindowControlAction::Close);
        if resp.is_pointer_button_down_on() {
            let fill = if is_close {
                Color32::from_rgb(0x45, 0x0B, 0x0B)
            } else {
                Color32::from_rgba_unmultiplied(0, 0, 0, 230)
            };
            ui.painter().rect_filled(btn_rect, CornerRadius::same(6), fill);
        } else if resp.hovered() {
            let fill = if is_close {
                Color32::from_rgb(0xAE, 0x1C, 0x1C)
            } else {
                // `LVColor.Alpha9W` (`rgba(255,255,255,0.09)`) over `#1C1C1C` => `#303030`.
                Color32::from_rgba_unmultiplied(255, 255, 255, 23)
            };
            ui.painter().rect_filled(btn_rect, CornerRadius::same(6), fill);
        }
        let tex = match control {
            WindowControlAction::Minimize => &sidebar_icons.header_win_minimize,
            WindowControlAction::ToggleMaximize if is_maximized => &sidebar_icons.header_win_restore,
            WindowControlAction::ToggleMaximize => &sidebar_icons.header_win_maximize,
            WindowControlAction::Close => &sidebar_icons.header_win_close,
        };
        ui.painter().image(tex.id(), btn_rect, uv, Color32::WHITE);
        if resp.clicked() {
            match control {
                WindowControlAction::Minimize => ui.send_viewport_cmd(ViewportCommand::Minimized(true)),
                WindowControlAction::ToggleMaximize => {
                    ui.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized))
                }
                WindowControlAction::Close => ui.send_viewport_cmd(ViewportCommand::Close),
            }
        }
    }

    // Subtle 1×12 vertical `SplitLine` (`MainWindowStyleTitleBar.qml` L1411, L2029) `16px` left of Minimize (`titleBarRightEdge` + margins).
    cursor_x -= 16.0;
    ui.painter().rect_filled(
        Rect::from_min_size(Pos2::new(cursor_x, (cy - 6.0).round()), Vec2::new(1.0, 12.0)),
        CornerRadius::ZERO,
        Color32::from_rgb(0x38, 0x38, 0x3C),
    );
    cursor_x -= 8.0;

    // 2. Cyan `Export` button (`VEShellButton_primary`: `66×22`, `radius: 4`, `#00C1CD`, `20×20` icon).
    let export_w = 66.0;
    let export_rect = Rect::from_min_size(
        Pos2::new(cursor_x - export_w, (cy - 11.0).round()),
        Vec2::new(export_w, 22.0),
    );
    cursor_x = export_rect.min.x - 8.0;
    let export_resp = ui.interact(export_rect, egui::Id::NULL.with("ed_export_btn"), Sense::click());
    let export_bg = if export_resp.is_pointer_button_down_on() {
        rgb(EditorPalette::BRAND_CYAN_PRESSED)
    } else if export_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        rgb(EditorPalette::BRAND_CYAN_HOVER)
    } else {
        rgb(EditorPalette::BRAND_CYAN)
    };
    ui.painter().rect_filled(export_rect, CornerRadius::same(4), export_bg);
    ui.painter().image(
        editor_icons.export.id(),
        Rect::from_min_size(
            Pos2::new((export_rect.min.x + 4.0).round(), (cy - 10.0).round()),
            Vec2::splat(20.0),
        ),
        uv,
        Color32::WHITE,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((export_rect.min.x + 26.0).round(), (cy - 1.0).round()),
        "Export",
        11.0,
        CtWeight::SemiBold,
        Color32::WHITE,
        export_bg,
    );
    if export_resp.clicked() {
        ui_state.show_toast("Export requires media on the timeline", now);
    }

    // 3. `Share` button (`CCReviewShareButton`: `62×22`, `radius: 4`, `Fill_Button_Level3` `#4F4F4F`, `20×20` icon).
    let share_w = 62.0;
    let share_rect = Rect::from_min_size(
        Pos2::new(cursor_x - share_w, (cy - 11.0).round()),
        Vec2::new(share_w, 22.0),
    );
    cursor_x = share_rect.min.x - 8.0;
    let share_resp = ui.interact(share_rect, egui::Id::NULL.with("ed_share_btn"), Sense::click());
    let share_bg = if share_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        rgb(EditorPalette::TITLEBAR_PILL_HOVER)
    } else {
        rgb(EditorPalette::TITLEBAR_PILL_BG)
    };
    ui.painter().rect_filled(share_rect, CornerRadius::same(4), share_bg);
    ui.painter().image(
        editor_icons.share.id(),
        Rect::from_min_size(
            Pos2::new((share_rect.min.x + 4.0).round(), (cy - 10.0).round()),
            Vec2::splat(20.0),
        ),
        uv,
        Color32::WHITE,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((share_rect.min.x + 26.0).round(), (cy - 1.0).round()),
        "Share",
        11.0,
        CtWeight::Medium,
        Color32::WHITE,
        share_bg,
    );
    if share_resp.clicked() {
        ui_state.show_toast("Share for review ready", now);
    }

    // 4. `+ 500` credits pill (`CreditsIconButton`: `49×22`, `radius: 6`, `Fill_Button_Level3` `#4F4F4F`).
    let credits_text = state.credits_balance.to_string();
    let credits_tw = cleartype_text.measure_width(
        ui,
        &credits_text,
        12.0,
        CtWeight::Medium,
        Color32::WHITE,
        rgb(EditorPalette::TITLEBAR_PILL_BG),
    );
    let credits_w = (12.0 + 12.0 + 3.0 + credits_tw).round().max(49.0);
    let credits_rect = Rect::from_min_size(
        Pos2::new(cursor_x - credits_w, (cy - 11.0).round()),
        Vec2::new(credits_w, 22.0),
    );
    cursor_x = credits_rect.min.x - 8.0;
    let credits_resp = ui.interact(credits_rect, egui::Id::NULL.with("ed_credits_btn"), Sense::click());
    let credits_bg = if credits_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        rgb(EditorPalette::TITLEBAR_PILL_HOVER)
    } else {
        rgb(EditorPalette::TITLEBAR_PILL_BG)
    };
    ui.painter().rect_filled(credits_rect, CornerRadius::same(6), credits_bg);
    ui.painter().image(
        editor_icons.credits_star.id(),
        Rect::from_min_size(
            Pos2::new((credits_rect.min.x + 7.0).round(), (cy - 5.0).round()),
            Vec2::splat(10.0),
        ),
        uv,
        Color32::WHITE,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((credits_rect.min.x + 20.0).round(), cy),
        &credits_text,
        12.0,
        CtWeight::Medium,
        Color32::WHITE,
        credits_bg,
    );
    if credits_resp.clicked() {
        ui_state.show_toast(format!("Remaining credits: {}", state.credits_balance), now);
    }

    // 5. `Pro` subscribed pill (`MainTitleSubscribeView.qml` + `svip_text_subscribed_tag.svg`: `50×22`, `r=6`, `#4F4F4F`, `8 + 34 + 8`).
    let pro_w = 50.0;
    let pro_rect = Rect::from_min_size(
        Pos2::new(cursor_x - pro_w, (cy - 11.0).round()),
        Vec2::new(pro_w, 22.0),
    );
    cursor_x = pro_rect.min.x - 8.0;
    let pro_resp = ui.interact(pro_rect, egui::Id::NULL.with("ed_pro_btn"), Sense::click());
    let pro_bg = if pro_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        rgb(EditorPalette::TITLEBAR_PILL_HOVER)
    } else {
        rgb(EditorPalette::TITLEBAR_PILL_BG)
    };
    ui.painter().rect_filled(pro_rect, CornerRadius::same(6), pro_bg);
    ui.painter().image(
        editor_icons.pro_diamond.id(),
        Rect::from_min_size(
            Pos2::new((pro_rect.min.x + 8.0).round(), (cy - 7.0).round()),
            Vec2::new(34.0, 14.0),
        ),
        uv,
        Color32::WHITE,
    );

    // 6. Keyboard shortcuts icon (`ShortCutButton` in `MainWindowStyleTitleBar.qml` L2035: `btn_help.svg` `22×22` -> `18×14` visible).
    let sc_rect = Rect::from_min_size(
        Pos2::new(cursor_x - 22.0, (cy - 11.0).round()),
        Vec2::splat(22.0),
    );
    cursor_x = sc_rect.min.x - 8.0;
    let sc_resp = ui.interact(sc_rect, egui::Id::NULL.with("ed_shortcut_btn"), Sense::click());
    let sc_tint = if sc_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        ui.painter().rect_filled(
            sc_rect,
            CornerRadius::same(4),
            Color32::from_rgba_unmultiplied(255, 255, 255, 18),
        );
        Color32::from_rgb(0xE8, 0xE8, 0xEC)
    } else {
        Color32::WHITE
    };
    ui.painter().image(
        editor_icons.shortcut_keyboard.id(),
        sc_rect,
        uv,
        sc_tint,
    );
    if sc_resp.hovered() {
        sc_resp.clone().on_hover_text("Shortcuts");
    }
    if sc_resp.clicked() {
        ui_state.shortcuts_draft = None;
        ui_state.shortcuts_dialog_open = true;
    }

    // 7. Layout switcher icon + dropdown chevron (`LayoutItem` in `MainWindowStyleTitleBar.qml` L1732, L1787, L1822):
    //    `Layout.preferredWidth: 30` (8px left of `ShortCutButton`), `layout_entry_btn.svg` `22×22` + `2px` + `arrow_down.svg` `12×7`.
    let layout_origin_x = (cursor_x - 30.0).round();
    let layout_rect = Rect::from_min_size(
        Pos2::new(layout_origin_x, (cy - 11.0).round()),
        Vec2::new(36.0, 22.0),
    );
    let layout_resp = ui.interact(layout_rect, egui::Id::NULL.with("ed_layout_btn"), Sense::click());
    if layout_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        if !ui_state.layout_menu_open {
            ui.painter().rect_filled(
                layout_rect,
                CornerRadius::same(4),
                Color32::from_rgba_unmultiplied(255, 255, 255, 16),
            );
        }
    }
    // CapCut 9.9 keeps `layout_entry_btn.svg` in neutral `#949494` while the Layout menu is open,
    // brightening only on direct pointer hover; the chevron flips to `arrow_up.svg` (`#979797`).
    let layout_icon_tex = if layout_resp.hovered() && !ui_state.layout_menu_open {
        &editor_icons.layout_btn_active
    } else {
        &editor_icons.layout_btn
    };
    let layout_arrow_tex = if ui_state.layout_menu_open {
        &editor_icons.layout_arrow_up
    } else {
        &editor_icons.layout_arrow_down
    };
    ui.painter().image(
        layout_icon_tex.id(),
        Rect::from_min_size(
            Pos2::new(layout_origin_x, (cy - 11.0).round()),
            Vec2::splat(22.0),
        ),
        uv,
        Color32::WHITE,
    );
    ui.painter().image(
        layout_arrow_tex.id(),
        Rect::from_min_size(
            Pos2::new(layout_origin_x + 24.0, (cy - 3.5).round()),
            Vec2::new(12.0, 7.0),
        ),
        uv,
        Color32::WHITE,
    );
    if layout_resp.clicked() {
        ui_state.layout_menu_open = !ui_state.layout_menu_open;
        ui_state.menu_open = false;
    }

    // Popups anchored to titlebar buttons.
    if ui_state.menu_open {
        show_main_menu_popup(ui, menu_rect, state, ui_state, editor_icons, cleartype_text, command);
    }
    if ui_state.layout_menu_open {
        show_layout_menu_popup(ui, rect, layout_rect, state, ui_state, editor_icons, cleartype_text);
    }
}

fn show_main_menu_popup(
    ui: &egui::Ui,
    anchor: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    command: &mut Option<EditorCommand>,
) {
    const MENU_W: f32 = 150.0;
    const ROW_H: f32 = 27.0;
    const ITEMS: &[(&str, bool)] = &[
        ("File", true),
        ("Edit", true),
        ("Layout", true),
        ("More", true),
        ("Help", true),
        ("Account", true),
        ("Settings", false),
        ("Back to home page", false),
        ("Quit", false),
    ];
    let menu_h = 8.0 + (ITEMS.len() as f32) * ROW_H;
    let popup_pos = Pos2::new(anchor.min.x.round(), (anchor.max.y + 4.0).round());
    let popup_rect = Rect::from_min_size(popup_pos, Vec2::new(MENU_W, menu_h));
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let mut close = false;
    let mut submenu_rect: Option<Rect> = None;

    egui::Area::new(egui::Id::NULL.with("ed_main_menu_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(popup_rect.size(), Sense::hover());
            let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
            paint_lv_menu_surface(ui.painter(), rect, 8);

            let mut y = rect.min.y + 4.0;
            for (idx, &(label, has_sub)) in ITEMS.iter().enumerate() {
                let row = Rect::from_min_size(
                    Pos2::new(rect.min.x + 4.0, y),
                    Vec2::new(rect.width() - 8.0, ROW_H),
                );
                let resp = ui.interact(row, egui::Id::NULL.with(("ed_mm_row", idx)), Sense::click());
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    if ui_state.main_menu_submenu != Some(idx) {
                        ui_state.main_menu_import_open = false;
                    }
                    ui_state.main_menu_submenu = has_sub.then_some(idx);
                }
                let active_sub = has_sub && ui_state.main_menu_submenu == Some(idx);
                let rbg = if resp.hovered() || active_sub {
                    let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                    ui.painter().rect_filled(row, CornerRadius::same(4), h);
                    h
                } else {
                    menu_bg
                };
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(row.min.x + 8.0, row.center().y.round()),
                    label,
                    11.5,
                    CtWeight::Regular,
                    rgb(EditorPalette::TEXT_PRIMARY),
                    rbg,
                );
                if has_sub {
                    ui.painter().image(
                        editor_icons.menu_sub_arrow.id(),
                        Rect::from_min_size(
                            Pos2::new((row.max.x - 14.0).round(), (row.center().y - 6.0).round()),
                            Vec2::new(8.0, 12.0),
                        ),
                        uv,
                        Color32::from_rgb(0xCC, 0xCC, 0xCC),
                    );
                }
                if resp.clicked() && !has_sub {
                    match label {
                        "Settings" => ui_state.modify_dialog_open = true,
                        "Back to home page" => *command = Some(EditorCommand::BackToHome),
                        "Quit" => ui.send_viewport_cmd(ViewportCommand::Close),
                        _ => {}
                    }
                    close = true;
                }
                y += ROW_H;
            }
        });

    let mut import_rect: Option<Rect> = None;
    if let Some(sub_idx) = ui_state.main_menu_submenu {
        // `(label, shortcut, has_nested_submenu)`
        let sub_items: &[(&str, &str, bool)] = match sub_idx {
            0 => &[
                ("New project", "", false),
                ("New timeline", "", false),
                ("Import", "", true),
                ("Export", "", false),
            ],
            1 => &[
                ("Undo", "", false),
                ("Recovery", "", false),
                ("Copy", "", false),
                ("Cut", "", false),
                ("Paste", "", false),
                ("Delete", "", false),
            ],
            2 => &[
                ("Default", "", false),
                ("Media", "", false),
                ("Generative", "", false),
                ("Attributes", "", false),
                ("Vertical", "", false),
                ("Reset current layout", "", false),
            ],
            3 => &[
                ("Terms of Service", "", false),
                ("Privacy Policy", "", false),
                ("Third-party copyright", "", false),
                ("Environment Testing", "", false),
                ("Version:9.9.0", "", false),
            ],
            4 => &[
                ("Feedback", "", false),
                ("Shortcuts", "", false),
                ("Walkthrough", "", false),
                ("About", "", false),
            ],
            5 => &[("Delete account", "", false)],
            _ => &[],
        };
        if !sub_items.is_empty() {
            let sub_w = match sub_idx {
                0 => 128.0,
                1 => 100.0,
                2 => 168.0,
                3 => 155.0,
                4 => 111.0,
                5 => 122.0,
                _ => 164.0,
            };
            let sub_h = if sub_idx == 2 {
                179.0
            } else {
                8.0 + (sub_items.len() as f32) * ROW_H
            };
            let sub_pos = Pos2::new(
                (popup_rect.max.x + 1.0).round(),
                (popup_rect.min.y + (sub_idx as f32) * ROW_H).round(),
            );
            let srect = Rect::from_min_size(sub_pos, Vec2::new(sub_w, sub_h));
            submenu_rect = Some(srect);
            egui::Area::new(egui::Id::NULL.with("ed_main_menu_submenu"))
                .order(egui::Order::Foreground)
                .fixed_pos(sub_pos)
                .interactable(true)
                .show(ui.ctx(), |ui| {
                    let (rect, _) = ui.allocate_exact_size(srect.size(), Sense::hover());
                    let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
                    paint_lv_menu_surface(ui.painter(), rect, 8);
                    let mut sy = rect.min.y + if sub_idx == 2 { 2.0 } else { 4.0 };
                    for (s_idx, &(s_label, s_short, s_has_sub)) in sub_items.iter().enumerate() {
                        if sub_idx == 2 && s_idx == 4 {
                            ui.painter().rect_filled(
                                Rect::from_min_size(
                                    Pos2::new(rect.min.x + 8.0, (sy + 3.0).round()),
                                    Vec2::new(rect.width() - 16.0, 1.0),
                                ),
                                CornerRadius::ZERO,
                                Color32::from_rgb(0x3D, 0x3D, 0x42),
                            );
                            sy += 7.0;
                        }
                        let row_h = if sub_idx == 2 { 28.0 } else { ROW_H };
                        let s_enabled = !((sub_idx == 1 && s_idx > 0) || sub_idx == 5);
                        let srow = Rect::from_min_size(
                            Pos2::new(rect.min.x + 4.0, sy),
                            Vec2::new(rect.width() - 8.0, row_h),
                        );
                        let sresp = ui.interact(
                            srow,
                            egui::Id::NULL.with(("ed_mm_sub", sub_idx, s_idx)),
                            if s_enabled { Sense::click() } else { Sense::hover() },
                        );
                        if sresp.hovered() && s_enabled {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            if sub_idx == 0 {
                                ui_state.main_menu_import_open = s_has_sub;
                            }
                        }
                        let import_active = sub_idx == 0 && s_has_sub && ui_state.main_menu_import_open;
                        let rbg = if (sresp.hovered() && s_enabled) || import_active {
                            let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                            ui.painter().rect_filled(srow, CornerRadius::same(4), h);
                            h
                        } else {
                            menu_bg
                        };
                        if sub_idx == 2 {
                            let checked = matches!(
                                (s_idx, state.layout_mode),
                                (0, EditorLayoutMode::Default)
                                    | (1, EditorLayoutMode::Media)
                                    | (2, EditorLayoutMode::Generative)
                                    | (3, EditorLayoutMode::Attributes)
                                    | (4, EditorLayoutMode::Vertical)
                            );
                            if checked {
                                ui.painter().image(
                                    editor_icons.menu_check_cyan.id(),
                                    Rect::from_min_size(
                                        Pos2::new(rect.min.x + 4.0, (srow.center().y - 14.0).round()),
                                        Vec2::splat(28.0),
                                    ),
                                    uv,
                                    Color32::WHITE,
                                );
                            }
                        }
                        let label_fg = if s_enabled {
                            rgb(EditorPalette::TEXT_PRIMARY)
                        } else {
                            Color32::from_rgb(0x68, 0x68, 0x6C)
                        };
                        let text_x = if sub_idx == 2 {
                            rect.min.x + 34.0
                        } else {
                            srow.min.x + 8.0
                        };
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(text_x, srow.center().y.round()),
                            s_label,
                            11.5,
                            CtWeight::Regular,
                            label_fg,
                            rbg,
                        );
                        if s_has_sub {
                            ui.painter().image(
                                editor_icons.menu_sub_arrow.id(),
                                Rect::from_min_size(
                                    Pos2::new((srow.max.x - 14.0).round(), (srow.center().y - 6.0).round()),
                                    Vec2::new(8.0, 12.0),
                                ),
                                uv,
                                Color32::from_rgb(0xCC, 0xCC, 0xCC),
                            );
                        } else if !s_short.is_empty() {
                            let sw = cleartype_text.measure_width(
                                ui,
                                s_short,
                                10.5,
                                CtWeight::Regular,
                                rgb(EditorPalette::TEXT_MUTED),
                                rbg,
                            );
                            cleartype_text.paint_left_center_w(
                                ui,
                                Pos2::new((srow.max.x - 10.0 - sw).round(), srow.center().y.round()),
                                s_short,
                                10.5,
                                CtWeight::Regular,
                                rgb(EditorPalette::TEXT_MUTED),
                                rbg,
                            );
                        }
                        if sresp.clicked() && !s_has_sub {
                            match (sub_idx, s_label) {
                                (0, "New project") => *command = Some(EditorCommand::NewProject),
                                (2, "Default") => state.layout_mode = EditorLayoutMode::Default,
                                (2, "Media") => state.layout_mode = EditorLayoutMode::Media,
                                (2, "Generative") => state.layout_mode = EditorLayoutMode::Generative,
                                (2, "Attributes") => state.layout_mode = EditorLayoutMode::Attributes,
                                (2, "Vertical") | (2, "Reset current layout") => {
                                    state.layout_mode = EditorLayoutMode::Vertical;
                                }
                                (3, "Project settings") => ui_state.modify_dialog_open = true,
                                (4, "Shortcuts") => {
                                    ui_state.shortcuts_draft = None;
                                    ui_state.shortcuts_dialog_open = true;
                                }
                                _ => {}
                            }
                            close = true;
                        }
                        sy += row_h;
                    }
                });

            if sub_idx == 0 && ui_state.main_menu_import_open {
                let imp_items: &[&str] = &["Media", "Timeline"];
                let imp_pos = Pos2::new(
                    (srect.max.x + 1.0).round(),
                    (srect.min.y + 2.0 * ROW_H).round(),
                );
                let irect = Rect::from_min_size(
                    imp_pos,
                    Vec2::new(96.0, 8.0 + (imp_items.len() as f32) * ROW_H),
                );
                import_rect = Some(irect);
                egui::Area::new(egui::Id::NULL.with("ed_main_menu_import_sub"))
                    .order(egui::Order::Foreground)
                    .fixed_pos(imp_pos)
                    .interactable(true)
                    .show(ui.ctx(), |ui| {
                        let (rect, _) = ui.allocate_exact_size(irect.size(), Sense::hover());
                        let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
                        paint_lv_menu_surface(ui.painter(), rect, 8);
                        let mut iy = rect.min.y + 4.0;
                        for (i_idx, &i_label) in imp_items.iter().enumerate() {
                            let irow = Rect::from_min_size(
                                Pos2::new(rect.min.x + 4.0, iy),
                                Vec2::new(rect.width() - 8.0, ROW_H),
                            );
                            let iresp = ui.interact(
                                irow,
                                egui::Id::NULL.with(("ed_mm_imp", i_idx)),
                                Sense::click(),
                            );
                            let rbg = if iresp.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                                ui.painter().rect_filled(irow, CornerRadius::same(4), h);
                                h
                            } else {
                                menu_bg
                            };
                            cleartype_text.paint_left_center_w(
                                ui,
                                Pos2::new(irow.min.x + 8.0, irow.center().y.round()),
                                i_label,
                                11.5,
                                CtWeight::Regular,
                                rgb(EditorPalette::TEXT_PRIMARY),
                                rbg,
                            );
                            if iresp.clicked() {
                                if i_label == "Media" {
                                    let tx = ui_state.media_import_sender();
                                    media_import::open_media_file_dialog_async(
                                        tx,
                                        ui.ctx().clone(),
                                    );
                                }
                                close = true;
                            }
                            iy += ROW_H;
                        }
                    });
            }
        }
    }

    if ui.input(|i| {
        i.pointer.interact_pos().is_some_and(|p| {
            popup_rect.contains(p)
                || submenu_rect.is_some_and(|sr| sr.contains(p))
                || import_rect.is_some_and(|ir| ir.contains(p))
        })
    }) {
        ui_state.media_click_over_popup = true;
    }
    let clicked_out = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer.interact_pos().is_some_and(|p| {
                !popup_rect.contains(p)
                    && !anchor.contains(p)
                    && submenu_rect.is_none_or(|sr| !sr.contains(p))
                    && import_rect.is_none_or(|ir| !ir.contains(p))
            })
    });
    if close || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.menu_open = false;
        ui_state.main_menu_submenu = None;
        ui_state.main_menu_import_open = false;
    }
}

/// Paints CapCut 9.9's `LVMenu.qml` popup chrome: smooth GPU Gaussian `DropShadow`
/// (`verticalOffset: 30, radius: 50, Alpha50B`), `#303030` surface, crisp dark `#181818`
/// outer border (`Line_Level0`), and whisper-subtle inner `Line_Level3` rim.
pub(crate) fn paint_lv_menu_surface(painter: &egui::Painter, rect: Rect, radius: u8) {
    let corner = CornerRadius::same(radius);
    let shadow = egui::Shadow {
        offset: [0, 6],
        blur: 24,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(0, 0, 0, 75),
    };
    painter.add(shadow.as_shape(rect, corner));
    painter.rect(
        rect,
        corner,
        Color32::from_rgb(0x30, 0x30, 0x30),
        Stroke::new(0.5, Color32::from_rgba_unmultiplied(0x14, 0x14, 0x14, 150)),
        StrokeKind::Outside,
    );
    painter.rect_stroke(
        rect,
        corner,
        Stroke::new(0.5, Color32::from_rgba_unmultiplied(255, 255, 255, 8)),
        StrokeKind::Inside,
    );
}

/// CapCut 9.9 `Layout` dropdown menu (`LVMenu.qml` + `LVCheckableMenuItem.qml`):
/// `168×179`, `#303030`, `r=8`, `Default / Media / Generative / Attributes | ✓ Vertical / Reset current layout`.
fn show_layout_menu_popup(
    ui: &egui::Ui,
    titlebar_rect: Rect,
    anchor: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let popup_size = Vec2::new(168.0, 179.0);
    // Align the 34px text column directly underneath the left edge of the Layout icon (matches CapCut 9.9).
    let popup_x = (anchor.min.x - 34.0)
        .clamp(titlebar_rect.min.x + 6.0, (titlebar_rect.max.x - popup_size.x - 6.0).max(6.0))
        .round();
    let popup_pos = Pos2::new(popup_x, (titlebar_rect.max.y - 1.0).round());
    let popup_rect = Rect::from_min_size(popup_pos, popup_size);
    if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| popup_rect.contains(p))) {
        ui_state.media_click_over_popup = true;
    }
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let now = ui.input(|i| i.time);
    let mut close = false;

    egui::Area::new(egui::Id::NULL.with("ed_layout_menu_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(popup_size, Sense::hover());
            let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
            paint_lv_menu_surface(ui.painter(), rect, 8);

            let mut y = rect.min.y + 2.0;

            let paint_option = |ui: &mut egui::Ui,
                                ct: &mut ClearTypeTextCache,
                                id_salt: &str,
                                y: f32,
                                label: &str,
                                checked: bool| -> bool {
                let row = Rect::from_min_size(
                    Pos2::new(rect.min.x + 4.0, y),
                    Vec2::new(rect.width() - 8.0, 28.0),
                );
                let resp = ui.interact(row, egui::Id::NULL.with(id_salt), Sense::click());
                let rbg = if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    let h = Color32::from_rgb(0x3E, 0x3E, 0x42);
                    ui.painter().rect_filled(row, CornerRadius::same(4), h);
                    h
                } else {
                    menu_bg
                };
                if checked {
                    ui.painter().image(
                        editor_icons.menu_check_cyan.id(),
                        Rect::from_min_size(
                            Pos2::new(rect.min.x + 4.0, (row.center().y - 14.0).round()),
                            Vec2::splat(28.0),
                        ),
                        uv,
                        Color32::WHITE,
                    );
                }
                ct.paint_left_center_w(
                    ui,
                    Pos2::new(rect.min.x + 34.0, row.center().y.round()),
                    label,
                    12.0,
                    CtWeight::Regular,
                    rgb(EditorPalette::TEXT_PRIMARY),
                    rbg,
                );
                resp.clicked()
            };

            // Top 4 presets: Default, Media, Generative, Attributes.
            for mode in EditorLayoutMode::TOP_GROUP {
                if paint_option(
                    ui,
                    cleartype_text,
                    mode.label(),
                    y,
                    mode.label(),
                    state.layout_mode == mode,
                ) {
                    state.layout_mode = mode;
                    if mode == EditorLayoutMode::Generative {
                        state.expanded_groups[MediaTreeGroup::Generate as usize] = true;
                    }
                    close = true;
                }
                y += 28.0;
            }

            // 1px horizontal divider (`#404040` at y = top + 117px, inset 6px).
            ui.painter().rect_filled(
                Rect::from_min_size(
                    Pos2::new(rect.min.x + 6.0, (y + 2.0).round()),
                    Vec2::new(rect.width() - 12.0, 1.0),
                ),
                CornerRadius::ZERO,
                Color32::from_rgb(0x40, 0x40, 0x40),
            );
            y += 5.0;

            // `Vertical` preset (checked with cyan `#00C1CD` checkmark by default).
            if paint_option(
                ui,
                cleartype_text,
                "Vertical",
                y,
                EditorLayoutMode::Vertical.label(),
                state.layout_mode == EditorLayoutMode::Vertical,
            ) {
                state.layout_mode = EditorLayoutMode::Vertical;
                close = true;
            }
            y += 28.0;

            // `Reset current layout` action.
            if paint_option(ui, cleartype_text, "Reset current layout", y, "Reset current layout", false) {
                state.reset_current_layout();
                ui_state.show_toast("Current layout reset", now);
                close = true;
            }
        });

    if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| popup_rect.contains(p))) {
        ui_state.media_click_over_popup = true;
    }
    let clicked_out = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !popup_rect.contains(p) && !anchor.contains(p))
    });
    if close || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.layout_menu_open = false;
    }
}

fn handle_panel_splitters(
    ui: &egui::Ui,
    grid: Rect,
    rects: &EditorPanelRects,
    state: &mut EditorWorkspaceState,
) {
    let gap = EditorLayoutMetrics::PANEL_GAP;
    // 1. Vertical dividers for right-column full-height layouts (`Vertical` and `Attributes`).
    if matches!(state.layout_mode, EditorLayoutMode::Vertical | EditorLayoutMode::Attributes) {
        let r1 = ui.interact(
            rects.split_media_details,
            egui::Id::NULL.with("ed_split_md"),
            Sense::drag(),
        );
        if r1.hovered() || r1.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
        }
        if r1.dragged() {
            let left_total = (rects.timeline.width() - gap).max(200.0);
            state.media_details_ratio =
                (state.media_details_ratio + r1.drag_delta().x / left_total).clamp(0.32, 0.68);
        }

        // 2. Vertical divider between Left Column and Player.
        let r3 = ui.interact(
            rects.split_left_player,
            egui::Id::NULL.with("ed_split_lp"),
            Sense::drag(),
        );
        if r3.hovered() || r3.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
        }
        if r3.dragged() {
            let total_w = (grid.width() - gap).max(300.0);
            state.left_column_ratio =
                (state.left_column_ratio + r3.drag_delta().x / total_w).clamp(0.48, 0.78);
        }
    }

    // 3. Horizontal divider between Top panels and Timeline.
    let r2 = ui.interact(
        rects.split_top_timeline,
        egui::Id::NULL.with("ed_split_tt"),
        Sense::drag(),
    );
    if r2.hovered() || r2.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
    }
    if r2.dragged() {
        let total_h = (grid.height() - gap).max(240.0);
        state.top_timeline_ratio =
            (state.top_timeline_ratio + r2.drag_delta().y / total_h).clamp(0.32, 0.72);
    }
}

/// Paints a panel container with 8px rounded corners and a 42px `#303030` rounded top header bar.
fn paint_panel_shell(
    painter: &egui::Painter,
    rect: Rect,
    header_height: f32,
) -> (Rect, Rect) {
    let r = EditorLayoutMetrics::PANEL_RADIUS;
    painter.rect_filled(rect, CornerRadius::same(r), rgb(EditorPalette::PANEL_BG));
    let header_rect = Rect::from_min_size(rect.min, Vec2::new(rect.width(), header_height));
    painter.rect_filled(
        header_rect,
        CornerRadius { nw: r, ne: r, sw: 0, se: 0 },
        rgb(EditorPalette::PANEL_HEADER_BG),
    );
    painter.rect_filled(
        Rect::from_min_size(
            Pos2::new(rect.min.x, (header_rect.max.y - 1.0).round()),
            Vec2::new(rect.width(), 1.0),
        ),
        CornerRadius::ZERO,
        rgb(EditorPalette::HAIRLINE_DARK),
    );
    let body_rect = Rect::from_min_max(
        Pos2::new(rect.min.x, header_rect.max.y),
        rect.max,
    );
    (header_rect, body_rect)
}

/// Renders CapCut 9.9's `QUITabControlPageBtn.qml`: `8px` horizontal alpha-fade gradient adjacent to
/// a solid `header_bg` `24px` backing (`radius: 8` on the outer corner) with a centered `24×24` pill icon.
fn paint_tab_scroll_page_btn(
    ui: &mut egui::Ui,
    btn_rect: Rect,
    is_right: bool,
    header_bg: Color32,
    tex: &egui::TextureHandle,
    uv: Rect,
    id_seed: &str,
) -> bool {
    let transparent = Color32::from_rgba_unmultiplied(header_bg.r(), header_bg.g(), header_bg.b(), 0);
    let grad_rect = if is_right {
        Rect::from_min_max(Pos2::new(btn_rect.min.x - 8.0, btn_rect.min.y), Pos2::new(btn_rect.min.x, btn_rect.max.y))
    } else {
        Rect::from_min_max(Pos2::new(btn_rect.max.x, btn_rect.min.y), Pos2::new(btn_rect.max.x + 8.0, btn_rect.max.y))
    };
    let (left_c, right_c) = if is_right {
        (transparent, header_bg)
    } else {
        (header_bg, transparent)
    };
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(grad_rect.left_top(), left_c);
    mesh.colored_vertex(grad_rect.right_top(), right_c);
    mesh.colored_vertex(grad_rect.right_bottom(), right_c);
    mesh.colored_vertex(grad_rect.left_bottom(), left_c);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));

    let corner = CornerRadius {
        nw: if is_right { 0 } else { 8 },
        ne: if is_right { 8 } else { 0 },
        sw: 0,
        se: 0,
    };
    ui.painter().rect_filled(btn_rect, corner, header_bg);

    let resp = ui.interact(btn_rect, egui::Id::NULL.with(id_seed), Sense::click());
    let tint = if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        Color32::WHITE
    } else {
        Color32::from_rgb(0xEE, 0xEE, 0xF0)
    };
    ui.painter().image(
        tex.id(),
        Rect::from_center_size(btn_rect.center().round(), Vec2::splat(24.0)),
        uv,
        tint,
    );
    resp.clicked()
}

/// Panel 1: Top-Left Media / Material Browser (`NewTabPanel.qml` + `NewMediaInspector.qml` + `LocalMediaImport2.qml`).
fn show_media_panel(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let (header_rect, body_rect) =
        paint_panel_shell(ui.painter(), rect, EditorLayoutMetrics::PANEL_HEADER_HEIGHT);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let header_bg = rgb(EditorPalette::PANEL_HEADER_BG);
    let now = ui.input(|i| i.time);

    // --- 1A. Top Horizontal Category Tab Strip (`NewTabPanel.qml`, `NewTabItem.qml`) ---
    let tab_specs: [(MediaMainTab, &egui::TextureHandle, &egui::TextureHandle); 11] = [
        (MediaMainTab::Media, &editor_icons.tab_media, &editor_icons.tab_media_sel),
        (MediaMainTab::Audio, &editor_icons.tab_audio, &editor_icons.tab_audio_sel),
        (MediaMainTab::Text, &editor_icons.tab_text, &editor_icons.tab_text_sel),
        (MediaMainTab::Stickers, &editor_icons.tab_stickers, &editor_icons.tab_stickers_sel),
        (MediaMainTab::Effects, &editor_icons.tab_effects, &editor_icons.tab_effects_sel),
        (MediaMainTab::Transitions, &editor_icons.tab_transitions, &editor_icons.tab_transitions_sel),
        (MediaMainTab::Captions, &editor_icons.tab_captions, &editor_icons.tab_captions_sel),
        (MediaMainTab::Filters, &editor_icons.tab_filters, &editor_icons.tab_filters_sel),
        (MediaMainTab::Adjustment, &editor_icons.tab_adjust, &editor_icons.tab_adjust_sel),
        (MediaMainTab::Templates, &editor_icons.tab_templates, &editor_icons.tab_templates_sel),
        (MediaMainTab::AiAvatar, &editor_icons.tab_ai_avatar, &editor_icons.tab_ai_avatar_sel),
    ];

    // Exact CapCut `NewTabItem.qml` (`width: Math.max(40, title.implicitWidth)`, `font: LVFont.SubtitleSemibold10`)
    // and `NewTabPanel.qml` (`leftPadding: 4`, `rightPadding: 4`, `spacing: 9`).
    let tab_font_size = 10.0;
    let tab_widths: Vec<f32> = tab_specs
        .iter()
        .map(|(tab, _, _)| {
            let tw = cleartype_text.measure_width(
                ui,
                tab.label(),
                tab_font_size,
                CtWeight::SemiBold,
                rgb(EditorPalette::TEXT_PRIMARY),
                header_bg,
            );
            tw.max(40.0)
        })
        .collect();
    let tab_spacing = 9.0;
    let total_tabs_w: f32 =
        8.0 + tab_widths.iter().sum::<f32>() + tab_spacing * (tab_widths.len().saturating_sub(1) as f32);
    let needs_scroll = total_tabs_w > header_rect.width();
    let max_scroll_x = (total_tabs_w - header_rect.width()).max(0.0);
    if needs_scroll && ui.input(|i| i.pointer.hover_pos().is_some_and(|p| header_rect.contains(p))) {
        let delta = ui.input(|i| {
            if i.smooth_scroll_delta.x.abs() > 0.1 {
                -i.smooth_scroll_delta.x
            } else if i.smooth_scroll_delta.y.abs() > 0.1 {
                -i.smooth_scroll_delta.y
            } else {
                0.0
            }
        });
        if delta.abs() > 0.1 {
            ui_state.media_tab_scroll_x += delta;
        }
    }
    ui_state.media_tab_scroll_x = ui_state.media_tab_scroll_x.clamp(0.0, max_scroll_x);

    let show_left_arrow = needs_scroll && ui_state.media_tab_scroll_x > 0.5;
    let show_right_arrow = needs_scroll && ui_state.media_tab_scroll_x < max_scroll_x - 0.5;
    let left_arrow_hit = Rect::from_min_max(
        header_rect.min,
        Pos2::new(header_rect.min.x + 24.0, header_rect.max.y - 1.0),
    );
    let right_arrow_hit = Rect::from_min_max(
        Pos2::new(header_rect.max.x - 24.0, header_rect.min.y),
        Pos2::new(header_rect.max.x, header_rect.max.y - 1.0),
    );

    let tab_clip = header_rect;
    ui.scope_builder(egui::UiBuilder::new().max_rect(tab_clip), |ui| {
        ui.set_clip_rect(tab_clip);
        let mut tx = (header_rect.min.x + 4.0 - ui_state.media_tab_scroll_x).round();
        for (idx, &(tab, norm_tex, sel_tex)) in tab_specs.iter().enumerate() {
            let tw = tab_widths[idx];
            let trect = Rect::from_min_size(Pos2::new(tx, header_rect.min.y), Vec2::new(tw, header_rect.height()));
            let mut hit = trect.intersect(tab_clip);
            if show_left_arrow && hit.intersects(left_arrow_hit) {
                hit.min.x = hit.min.x.max(left_arrow_hit.max.x);
            }
            if show_right_arrow && hit.intersects(right_arrow_hit) {
                hit.max.x = hit.max.x.min(right_arrow_hit.min.x);
            }
            let resp = if hit.is_positive() {
                ui.interact(hit, egui::Id::NULL.with(("ed_mtab", idx)), Sense::click())
            } else {
                ui.interact(Rect::NOTHING, egui::Id::NULL.with(("ed_mtab", idx)), Sense::hover())
            };
            let is_sel = state.active_media_tab == tab;
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                state.active_media_tab = tab;
            }
            let icon_tex = if is_sel { sel_tex } else { norm_tex };
            let icon_rect = Rect::from_min_size(
                Pos2::new((trect.center().x - 10.0).round(), (trect.min.y + 6.0).round()),
                Vec2::splat(20.0),
            );
            // SVGs already encode `#E5E5E5` / `#00C1CD`; keep full `#FFFFFF` tint so icons stay crisp.
            ui.painter().image(icon_tex.id(), icon_rect, uv, Color32::WHITE);
            let label_fg = if is_sel {
                rgb(EditorPalette::BRAND_CYAN)
            } else if resp.hovered() {
                Color32::WHITE
            } else {
                Color32::from_rgb(0xD5, 0xD5, 0xD8)
            };
            cleartype_text.paint_center_w(
                ui,
                Pos2::new(trect.center().x.round(), (trect.min.y + 31.0).round()),
                tab.label(),
                tab_font_size,
                CtWeight::SemiBold,
                label_fg,
                header_bg,
            );
            tx += tw + tab_spacing;
        }
    });

    if show_left_arrow
        && paint_tab_scroll_page_btn(
            ui,
            left_arrow_hit,
            false,
            header_bg,
            &editor_icons.tab_scroll_left,
            uv,
            "ed_mtab_scroll_left",
        )
    {
        ui_state.media_tab_scroll_x = (ui_state.media_tab_scroll_x - header_rect.width()).max(0.0);
    }

    if show_right_arrow
        && paint_tab_scroll_page_btn(
            ui,
            right_arrow_hit,
            true,
            header_bg,
            &editor_icons.tab_scroll_right,
            uv,
            "ed_mtab_scroll_right",
        )
    {
        ui_state.media_tab_scroll_x = (ui_state.media_tab_scroll_x + header_rect.width()).min(max_scroll_x);
    }

    // --- 1B. Body Split: Left Accordion Tree (`108px`) + Right Import/AI Content ---
    let tree_w = EditorLayoutMetrics::MEDIA_TREE_WIDTH
        .min((body_rect.width() * 0.32).round())
        .max(88.0);
    let tree_rect = Rect::from_min_max(
        body_rect.min,
        Pos2::new(body_rect.min.x + tree_w, body_rect.max.y),
    );
    let content_rect = Rect::from_min_max(
        Pos2::new(tree_rect.max.x, body_rect.min.y),
        body_rect.max,
    );

    // Hairline vertical divider between left tree and right content (`#0E0E10` measured from CapCut 9.9).
    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new(tree_rect.max.x, body_rect.min.y),
            Vec2::new(1.0, body_rect.height()),
        ),
        CornerRadius::ZERO,
        Color32::from_rgb(0x0E, 0x0E, 0x10),
    );

    // Left Tree Accordion (`Import ^` -> Media / Timeline / Subprojects; `Yours v`; `Generate v [AI]`; `Spaces v`; `Library v`; `Dreamina v`).
    let panel_bg = rgb(EditorPalette::PANEL_BG);
    let mut tree_content_h = 10.0;
    for g in MediaTreeGroup::ALL {
        tree_content_h += 28.0 + 6.0;
        if state.is_group_expanded(g) {
            tree_content_h += (g.children().len() as f32) * 26.0 + 4.0;
        }
    }
    let tree_max_scroll = (tree_content_h - tree_rect.height()).max(0.0);
    if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| tree_rect.contains(p))) {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.1 {
            ui_state.media_tree_scroll_y = (ui_state.media_tree_scroll_y - dy).clamp(0.0, tree_max_scroll);
        }
    } else {
        ui_state.media_tree_scroll_y = ui_state.media_tree_scroll_y.clamp(0.0, tree_max_scroll);
    }

    ui.scope_builder(egui::UiBuilder::new().max_rect(tree_rect), |ui| {
        ui.set_clip_rect(tree_rect);
        let mut y = (tree_rect.min.y + 8.0 - ui_state.media_tree_scroll_y).round();
        let row_x = (tree_rect.min.x + 8.0).round();
        let row_w = (tree_rect.width() - 16.0).max(40.0);

        for group in MediaTreeGroup::ALL {
            let expanded = state.is_group_expanded(group);
            let group_rect = Rect::from_min_size(Pos2::new(row_x, y), Vec2::new(row_w, 26.0));
            let hit = group_rect.intersect(tree_rect);
            let resp = if hit.is_positive() {
                ui.interact(hit, egui::Id::NULL.with(("ed_tgrp", group as usize)), Sense::click())
            } else {
                ui.interact(Rect::NOTHING, egui::Id::NULL.with(("ed_tgrp", group as usize)), Sense::hover())
            };
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                state.toggle_group(group);
                if state.is_group_expanded(group) {
                    if group == MediaTreeGroup::Dreamina {
                        state.selected_tree_child = MediaTreeChild::DreaminaAssets;
                    } else if !group.children().contains(&state.selected_tree_child) {
                        if let Some(&first) = group.children().first() {
                            state.selected_tree_child = first;
                        }
                    }
                }
            }
            let group_bg = if resp.hovered() {
                Color32::from_rgb(0x39, 0x39, 0x3E)
            } else {
                rgb(EditorPalette::TREE_GROUP_BG)
            };
            ui.painter().rect_filled(group_rect, CornerRadius::same(4), group_bg);
            let is_group_active = if group == MediaTreeGroup::Dreamina {
                state.selected_tree_child == MediaTreeChild::DreaminaAssets
            } else {
                group.children().contains(&state.selected_tree_child)
            };
            let text_fg = if is_group_active {
                rgb(EditorPalette::BRAND_CYAN)
            } else {
                rgb(EditorPalette::TEXT_PRIMARY)
            };
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(group_rect.min.x + 8.0, group_rect.center().y.round()),
                group.label(),
                11.0,
                if is_group_active { CtWeight::Medium } else { CtWeight::Regular },
                text_fg,
                group_bg,
            );
            // Tiny crisp chevron (`^` when expanded, `v` when collapsed).
            paint_small_chevron(
                ui.painter(),
                Pos2::new(group_rect.max.x - 11.0, group_rect.center().y.round()),
                expanded,
                if is_group_active {
                    rgb(EditorPalette::BRAND_CYAN)
                } else {
                    Color32::from_rgb(0x8E, 0x8E, 0x94)
                },
            );
            // Cyan `AI` corner badge on `Generate` (matching Image 2!).
            if group.has_ai_badge() {
                let badge = Rect::from_min_size(
                    Pos2::new((group_rect.max.x - 14.0).round(), (group_rect.min.y - 3.0).round()),
                    Vec2::new(15.0, 11.0),
                );
                let badge_bg = Color32::from_rgb(0x00, 0xD6, 0xE2);
                ui.painter().rect_filled(badge, CornerRadius::same(2), badge_bg);
                ui.painter().text(
                    badge.center(),
                    Align2::CENTER_CENTER,
                    "AI",
                    FontId::new(8.0, FontFamily::Proportional),
                    Color32::from_rgb(0x0B, 0x18, 0x1A),
                );
            }
            y += 30.0;

            if expanded {
                for &child in group.children() {
                    let child_rect = Rect::from_min_size(Pos2::new(row_x, y), Vec2::new(row_w, 24.0));
                    let chit = child_rect.intersect(tree_rect);
                    let cresp = if chit.is_positive() {
                        ui.interact(chit, egui::Id::NULL.with(("ed_tchild", child as usize)), Sense::click())
                    } else {
                        ui.interact(Rect::NOTHING, egui::Id::NULL.with(("ed_tchild", child as usize)), Sense::hover())
                    };
                    let selected = state.selected_tree_child == child;
                    if cresp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if cresp.clicked() {
                        state.selected_tree_child = child;
                    }
                    let cbg = if cresp.hovered() {
                        let c = Color32::from_rgb(0x2E, 0x2E, 0x32);
                        ui.painter().rect_filled(child_rect, CornerRadius::same(4), c);
                        c
                    } else {
                        panel_bg
                    };
                    let cfg = if selected {
                        rgb(EditorPalette::BRAND_CYAN)
                    } else {
                        rgb(EditorPalette::TEXT_SECONDARY)
                    };
                    let weight = if selected { CtWeight::Medium } else { CtWeight::Regular };
                    let max_lbl_w = (child_rect.width() - 14.0).max(24.0);
                    let raw_lbl = child.label();
                    let disp_lbl = if cleartype_text.measure_width(ui, raw_lbl, 11.0, weight, cfg, cbg) <= max_lbl_w {
                        raw_lbl.to_owned()
                    } else {
                        let mut s = String::new();
                        for ch in raw_lbl.chars() {
                            let cand = format!("{s}{ch}...");
                            if cleartype_text.measure_width(ui, &cand, 11.0, weight, cfg, cbg) > max_lbl_w {
                                break;
                            }
                            s.push(ch);
                        }
                        format!("{s}...")
                    };
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(child_rect.min.x + 8.0, child_rect.center().y.round()),
                        &disp_lbl,
                        11.0,
                        weight,
                        cfg,
                        cbg,
                    );
                    y += 26.0;
                }
                y += 4.0;
            } else {
                y += 2.0;
            }
        }
    });

    // --- 1C. Right Content Area (`LocalMediaImport2.qml`: Import dropzone + "No media?" + 3 cards) ---
    let pad_x = 13.0;
    let pad_top = 13.0;
    let pad_bot = 12.0;
    let inner = Rect::from_min_max(
        Pos2::new(content_rect.min.x + pad_x + 1.0, content_rect.min.y + pad_top),
        Pos2::new(content_rect.max.x - pad_x, content_rect.max.y - pad_bot),
    );
    if !inner.is_positive() {
        return;
    }

    if state.active_media_tab == MediaMainTab::Media
        && state.selected_tree_child == MediaTreeChild::Media
        && !state.imported_media.is_empty()
    {
        // CapCut 10.0 `LocalMediaImport.qml` populated toolbar:
        // Left: `+ Import` (`72×24`, `#3B3B3B`, dashed `[1,2]` -> `[2,1]` border, 12px cyan `+`, `5px` gap)
        //       + `8px` gap + `Record` (`64×24`, `#3B3B3B`, 14×14 camera, `#FFFFFF` label).
        // Right (`rightFunctionBar`, `width: 130`, `rightMargin: 12`):
        //       `Search` (`24×24`) `sep` (`1×8`) | `sep_ai` | `Grid/List` (`24×24`) | `Sort v` (`32×24`) | `Filter v` (`32×24`).
        let tb_layout = compute_media_toolbar_layout(content_rect);
        let top_y = tb_layout.top_y;
        let left_x = tb_layout.left_x;
        let btn_h = tb_layout.btn_h;
        let bar_cy = (top_y + btn_h * 0.5).round();

        // Rightmost `Filter v` button is present in both normal & search modes.
        let filter_rect = tb_layout.filter_btn;
        let imp_btn_rect = tb_layout.import_btn;
        let sort_btn_rect = tb_layout.sort_btn.unwrap_or(filter_rect);
        let toolbar_blank_gap = if ui_state.media_search_open {
            Rect::NOTHING
        } else {
            tb_layout.blank_gap
        };

        if ui_state.media_search_open {
            // CapCut `MaterialAISearchBar` (`Search media` + right `Filter v` button).
            let search_rect = Rect::from_min_max(
                Pos2::new(left_x, top_y),
                Pos2::new((filter_rect.min.x - 4.0).max(left_x + 80.0), top_y + btn_h),
            );
            let search_bg = Color32::from_rgb(0x14, 0x14, 0x14);
            ui.painter().rect(
                search_rect,
                CornerRadius::same(4),
                search_bg,
                Stroke::new(1.0, Color32::from_rgb(0x36, 0x36, 0x39)),
                StrokeKind::Inside,
            );
            ui.painter().image(
                editor_icons.media_bar_search.id(),
                Rect::from_center_size(
                    Pos2::new((search_rect.min.x + 12.0).round(), search_rect.center().y.round()),
                    Vec2::splat(13.0),
                ),
                uv,
                Color32::from_rgb(0x64, 0x64, 0x6A),
            );

            let is_empty = ui_state.media_search_query.is_empty();
            if is_empty {
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new((search_rect.min.x + 24.0).round(), search_rect.center().y.round()),
                    "Search media",
                    10.5,
                    CtWeight::Regular,
                    Color32::from_rgb(0x74, 0x76, 0x74),
                    search_bg,
                );
            }
            let edit_rect = Rect::from_min_max(
                Pos2::new((search_rect.min.x + 20.0).round(), (search_rect.min.y + 5.0).round()),
                Pos2::new(
                    (search_rect.max.x - if is_empty { 6.0 } else { 22.0 }).max(search_rect.min.x + 24.0),
                    (search_rect.max.y - 3.0).round(),
                ),
            );
            let mut has_focus = false;
            ui.scope_builder(egui::UiBuilder::new().max_rect(edit_rect), |ui| {
                let mut visuals = ui.style().visuals.clone();
                visuals.extreme_bg_color = Color32::TRANSPARENT;
                visuals.selection.stroke = Stroke::NONE;
                visuals.text_cursor.stroke = if is_empty {
                    Stroke::NONE
                } else {
                    Stroke::new(1.0, Color32::from_rgb(0xE5, 0xE5, 0xE5))
                };
                ui.style_mut().visuals = visuals;
                let edit = ui.add(
                    egui::TextEdit::singleline(&mut ui_state.media_search_query)
                        .id(egui::Id::NULL.with("ed_media_search_input"))
                        .frame(egui::Frame::NONE)
                        .margin(egui::Margin::ZERO)
                        .desired_width(edit_rect.width())
                        .font(FontId::new(10.5, FontFamily::Proportional))
                        .text_color(Color32::from_rgb(0xE0, 0xE0, 0xE0)),
                );
                if ui_state.media_search_focus_req {
                    edit.request_focus();
                    ui_state.media_search_focus_req = false;
                }
                has_focus = edit.has_focus();
                if has_focus && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    ui_state.media_search_query.clear();
                    ui_state.media_search_open = false;
                }
            });
            if is_empty && has_focus {
                let blink_on = ((now * 2.0).floor() as i64) % 2 == 0;
                if blink_on {
                    ui.painter().rect_filled(
                        Rect::from_min_size(
                            Pos2::new((search_rect.min.x + 20.0).round(), (search_rect.min.y + 6.0).round()),
                            Vec2::new(1.0, 12.0),
                        ),
                        CornerRadius::ZERO,
                        Color32::from_rgb(0xE5, 0xE5, 0xE5),
                    );
                }
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
            }
            if !is_empty {
                let clr_rect = Rect::from_center_size(
                    Pos2::new((search_rect.max.x - 10.0).round(), search_rect.center().y.round()),
                    Vec2::splat(14.0),
                );
                let clr_resp = ui.interact(clr_rect, egui::Id::NULL.with("ed_media_search_clr"), Sense::click());
                if clr_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                let cc = clr_rect.center();
                ui.painter().circle_filled(cc, 6.0, Color32::from_rgb(0x2D, 0x2D, 0x31));
                ui.painter().line_segment(
                    [Pos2::new(cc.x - 2.5, cc.y - 2.5), Pos2::new(cc.x + 2.5, cc.y + 2.5)],
                    Stroke::new(1.1, Color32::from_rgb(0xA0, 0xA0, 0xA6)),
                );
                ui.painter().line_segment(
                    [Pos2::new(cc.x + 2.5, cc.y - 2.5), Pos2::new(cc.x - 2.5, cc.y + 2.5)],
                    Stroke::new(1.1, Color32::from_rgb(0xA0, 0xA0, 0xA6)),
                );
                if clr_resp.clicked() {
                    ui_state.media_search_query.clear();
                    ui_state.media_search_open = false;
                }
            } else if ui.input(|i| {
                i.pointer.primary_pressed()
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|p| !search_rect.contains(p) && !filter_rect.contains(p))
            }) {
                ui_state.media_search_open = false;
            }
        } else {
            // Compact `[+ Import]` button (`72×24`, `LVColor.Fill_Button_Level2` `#3B3B3B`,
            // hover `#4F4F4F`, subtle dashed `White1A` border `[2, 1]` from `dashPattern: [1, 2]`).
            let imp_btn_resp = ui.interact(imp_btn_rect, egui::Id::NULL.with("ed_imp_bar_btn"), Sense::click());
            let imp_btn_bg = if imp_btn_resp.is_pointer_button_down_on() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x30, 0x30, 0x30)
            } else if imp_btn_resp.hovered() || ui_state.media_import_menu_open {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x4F, 0x4F, 0x4F)
            } else {
                Color32::from_rgb(0x3B, 0x3B, 0x3B)
            };
            ui.painter()
                .rect_filled(imp_btn_rect.shrink(0.5), CornerRadius::same(4), imp_btn_bg);
            paint_dashed_rounded_rect(
                ui.painter(),
                imp_btn_rect.shrink(0.5),
                3.5,
                1.0,
                Color32::from_rgba_unmultiplied(0xFA, 0xFA, 0xFA, 0x16),
                2.0,
                1.0,
            );
            let imp_label_w = cleartype_text.measure_width(
                ui,
                "Import",
                12.0,
                CtWeight::SemiBold,
                rgb(EditorPalette::TEXT_PRIMARY),
                imp_btn_bg,
            );
            let imp_row_w = (12.0 + 5.0 + imp_label_w).round();
            let imp_row_x = (imp_btn_rect.min.x + (imp_btn_rect.width() - imp_row_w) * 0.5).round();
            let imp_ic_c = Pos2::new((imp_row_x + 6.0).round(), bar_cy);
            ui.painter()
                .circle_filled(imp_ic_c, 6.0, rgb(EditorPalette::BRAND_CYAN));
            ui.painter().image(
                editor_icons.media_bar_import_plus.id(),
                Rect::from_center_size(imp_ic_c, Vec2::splat(12.0)),
                uv,
                Color32::WHITE,
            );
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new((imp_row_x + 12.0 + 5.0).round(), bar_cy),
                "Import",
                12.0,
                CtWeight::SemiBold,
                rgb(EditorPalette::TEXT_PRIMARY),
                imp_btn_bg,
            );
            if imp_btn_resp.clicked() {
                ui_state.media_import_menu_open = !ui_state.media_import_menu_open;
                ui_state.media_sort_menu_open = false;
                ui_state.media_filter_menu_open = false;
            }

            // Compact `[Record]` button (`64×24`, `VEShellButton` `LVColor.White0A_Btn_Level2` `#3B3B3B`).
            let rec_btn_rect = tb_layout.record_btn;
            let rec_btn_resp = ui.interact(rec_btn_rect, egui::Id::NULL.with("ed_rec_bar_btn"), Sense::click());
            let rec_btn_bg = if rec_btn_resp.is_pointer_button_down_on() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x30, 0x30, 0x30)
            } else if rec_btn_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x4F, 0x4F, 0x4F)
            } else {
                Color32::from_rgb(0x3B, 0x3B, 0x3B)
            };
            ui.painter().rect_filled(rec_btn_rect, CornerRadius::same(4), rec_btn_bg);
            ui.painter().image(
                editor_icons.media_bar_record.id(),
                Rect::from_center_size(
                    Pos2::new((rec_btn_rect.min.x + 11.0).round(), bar_cy),
                    Vec2::splat(14.0),
                ),
                uv,
                Color32::WHITE,
            );
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new((rec_btn_rect.min.x + 20.0).round(), bar_cy),
                "Record",
                12.0,
                CtWeight::SemiBold,
                Color32::WHITE,
                rec_btn_bg,
            );
            if rec_btn_resp.clicked() {
                ui_state.show_toast("Screen & camera recorder ready", now);
            }

            // Crisp `1×8` vertical dividers matching `LocalMediaImport.qml` (`sep` `White0A` `#373737`,
            // `MaterialIconSeparation` `rgba(255,255,255,0.12)` `#404040`).
            let paint_crisp_sep = |sep_rect: Option<Rect>, color: Color32| {
                if let Some(sr) = sep_rect {
                    let mut mesh = egui::Mesh::default();
                    push_crisp_quad(&mut mesh, sr, color);
                    ui.painter().add(egui::Shape::mesh(mesh));
                }
            };
            paint_crisp_sep(tb_layout.sep_search, Color32::from_rgb(0x37, 0x37, 0x37));
            paint_crisp_sep(tb_layout.sep_ai_leading, Color32::from_rgb(0x40, 0x40, 0x40));
            paint_crisp_sep(tb_layout.sep_view_sort, Color32::from_rgb(0x40, 0x40, 0x40));
            paint_crisp_sep(Some(tb_layout.sep_sort_filter), Color32::from_rgb(0x40, 0x40, 0x40));

            // Sort (`≡↓ v`) button (`32×24`: `material_order_left.svg` `20×20` + `compose_right_down.svg` `8×16`).
            if let Some(s_rect) = tb_layout.sort_btn {
                let sresp = ui.interact(s_rect, egui::Id::NULL.with("ed_mbar_sort"), Sense::click());
                if sresp.is_pointer_button_down_on() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter().rect_filled(
                        s_rect,
                        CornerRadius::same(4),
                        Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 0x1A),
                    );
                } else if sresp.hovered() || ui_state.media_sort_menu_open {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter().rect_filled(
                        s_rect,
                        CornerRadius::same(4),
                        if ui_state.media_sort_menu_open {
                            Color32::from_rgba_unmultiplied(0xFA, 0xFA, 0xFA, 0x26)
                        } else {
                            Color32::from_rgba_unmultiplied(0xFA, 0xFA, 0xFA, 0x1F)
                        },
                    );
                }
                ui.painter().image(
                    editor_icons.media_bar_sort.id(),
                    Rect::from_center_size(Pos2::new((s_rect.min.x + 12.0).round(), bar_cy), Vec2::splat(20.0)),
                    uv,
                    Color32::WHITE,
                );
                let sort_arrow = if ui_state.media_sort_menu_open {
                    editor_icons.media_bar_compose_up.id()
                } else {
                    editor_icons.media_bar_compose_down.id()
                };
                ui.painter().image(
                    sort_arrow,
                    Rect::from_center_size(Pos2::new((s_rect.min.x + 26.0).round(), bar_cy), Vec2::new(8.0, 16.0)),
                    uv,
                    Color32::WHITE,
                );
                if sresp.clicked() {
                    ui_state.media_sort_menu_open = !ui_state.media_sort_menu_open;
                    ui_state.media_filter_menu_open = false;
                    ui_state.media_import_menu_open = false;
                }
            }

            // Grid / List view toggle (`24×24`, `view_mode_grid.svg` / `view_mode_list.svg` `20×20`).
            if let Some(view_rect) = tb_layout.view_btn {
                let vresp = ui.interact(view_rect, egui::Id::NULL.with("ed_mbar_view"), Sense::click());
                if vresp.is_pointer_button_down_on() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter().rect_filled(
                        view_rect,
                        CornerRadius::same(4),
                        Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 0x1A),
                    );
                } else if vresp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter().rect_filled(
                        view_rect,
                        CornerRadius::same(4),
                        Color32::from_rgba_unmultiplied(0xFA, 0xFA, 0xFA, 0x1F),
                    );
                    let tip = if ui_state.media_list_mode { "List" } else { "Grid" };
                    let tip_bg = Color32::from_rgb(0x14, 0x14, 0x16);
                    let tip_w = cleartype_text.measure_width(ui, tip, 10.5, CtWeight::Regular, Color32::WHITE, tip_bg) + 14.0;
                    let tip_pos = Pos2::new((view_rect.center().x - tip_w * 0.5).round(), (view_rect.max.y + 6.0).round());
                    egui::Area::new(egui::Id::NULL.with("ed_mbar_view_tip"))
                        .order(egui::Order::Tooltip)
                        .fixed_pos(tip_pos)
                        .interactable(false)
                        .show(ui.ctx(), |ui| {
                            let (tr, _) = ui.allocate_exact_size(Vec2::new(tip_w, 22.0), Sense::hover());
                            ui.painter().rect(
                                tr,
                                CornerRadius::same(4),
                                tip_bg,
                                Stroke::new(1.0, Color32::from_rgb(0x2E, 0x2E, 0x32)),
                                StrokeKind::Inside,
                            );
                            cleartype_text.paint_center_w(ui, tr.center(), tip, 10.5, CtWeight::Regular, Color32::WHITE, tip_bg);
                        });
                }
                let vtex = if ui_state.media_list_mode {
                    editor_icons.media_bar_list.id()
                } else {
                    editor_icons.media_bar_grid.id()
                };
                ui.painter().image(
                    vtex,
                    Rect::from_center_size(view_rect.center(), Vec2::splat(20.0)),
                    uv,
                    Color32::WHITE,
                );
                if vresp.clicked() {
                    ui_state.media_list_mode = !ui_state.media_list_mode;
                }
            }

            // Search button (`24×24`, `HomeScene/resources/searchBtn.svg` `25×25`).
            if let Some(srch_rect) = tb_layout.search_btn {
                let qresp = ui.interact(srch_rect, egui::Id::NULL.with("ed_mbar_search"), Sense::click());
                if qresp.is_pointer_button_down_on() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter().rect_filled(
                        srch_rect,
                        CornerRadius::same(4),
                        Color32::from_rgb(0x1C, 0x1C, 0x1E),
                    );
                } else if qresp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter().rect_filled(
                        srch_rect,
                        CornerRadius::same(4),
                        Color32::from_rgba_unmultiplied(0xFA, 0xFA, 0xFA, 0x14),
                    );
                }
                ui.painter().image(
                    editor_icons.media_bar_search_btn.id(),
                    srch_rect,
                    uv,
                    Color32::WHITE,
                );
                if qresp.clicked() {
                    ui_state.media_search_open = true;
                    ui_state.media_search_focus_req = true;
                    ui_state.media_sort_menu_open = false;
                    ui_state.media_filter_menu_open = false;
                    ui_state.media_import_menu_open = false;
                }
            }
        }

        // Rightmost `Filter v` button (`MaterialCommonFilterButton`: `32×24`, `filter_left.svg` `20×20`
        // + `compose_right_down.svg` `8×16`, always rendered in both normal & search modes).
        let fresp = ui.interact(filter_rect, egui::Id::NULL.with("ed_mbar_filter"), Sense::click());
        if fresp.is_pointer_button_down_on() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            ui.painter().rect_filled(
                filter_rect,
                CornerRadius::same(4),
                Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 0x1A),
            );
        } else if fresp.hovered() || ui_state.media_filter_menu_open {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            ui.painter().rect_filled(
                filter_rect,
                CornerRadius::same(4),
                if ui_state.media_filter_menu_open {
                    Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0x26)
                } else {
                    Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0x1F)
                },
            );
        }
        let filter_active = ui_state.media_filter_kind != 0;
        let filter_tex = if filter_active {
            editor_icons.media_bar_filter_active.id()
        } else {
            editor_icons.media_bar_filter.id()
        };
        ui.painter().image(
            filter_tex,
            Rect::from_center_size(Pos2::new((filter_rect.min.x + 12.0).round(), bar_cy), Vec2::splat(20.0)),
            uv,
            Color32::WHITE,
        );
        let filter_arrow = match (filter_active, ui_state.media_filter_menu_open) {
            (false, false) => editor_icons.media_bar_compose_down.id(),
            (false, true) => editor_icons.media_bar_compose_up.id(),
            (true, false) => editor_icons.media_bar_compose_down_cyan.id(),
            (true, true) => editor_icons.media_bar_compose_up_cyan.id(),
        };
        ui.painter().image(
            filter_arrow,
            Rect::from_center_size(Pos2::new((filter_rect.min.x + 26.0).round(), bar_cy), Vec2::new(8.0, 16.0)),
            uv,
            Color32::WHITE,
        );
        if fresp.clicked() {
            ui_state.media_filter_menu_open = !ui_state.media_filter_menu_open;
            ui_state.media_sort_menu_open = false;
            ui_state.media_import_menu_open = false;
        }

        // Active filter breadcrumb (`All` / `Video` / `Audio` / `Image`, `Breadcrumb` `topMargin: 48, height: 16`).
        let filter_labels = ["All", "Video", "Audio", "Image"];
        let active_filter_label = filter_labels[ui_state.media_filter_kind.min(3)];
        let all_y = (content_rect.min.y + 48.0 + 8.0).round();
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(left_x, all_y),
            active_filter_label,
            11.0,
            CtWeight::Medium,
            rgb(EditorPalette::TEXT_PRIMARY),
            panel_bg,
        );

        // Bottom 41px `AI clipper` bar (`roughCutEnter`, `LocalMediaImport2.qml:964`).
        let clipper_h = 41.0;
        let clipper_rect = Rect::from_min_max(
            Pos2::new(content_rect.min.x, (content_rect.max.y - clipper_h).max(all_y + 20.0)),
            content_rect.max,
        );

        // Filter & sort visible media indices.
        let query_lc = ui_state.media_search_query.trim().to_ascii_lowercase();
        let mut visible_indices: Vec<usize> = state
            .imported_media
            .iter()
            .enumerate()
            .filter(|(_, a)| {
                let kind_ok = match ui_state.media_filter_kind {
                    1 => a.kind == MediaAssetKind::Video,
                    2 => a.kind == MediaAssetKind::Audio,
                    3 => a.kind == MediaAssetKind::Photo,
                    _ => true,
                };
                let query_ok =
                    query_lc.is_empty() || a.file_name.to_ascii_lowercase().contains(&query_lc);
                kind_ok && query_ok
            })
            .map(|(i, _)| i)
            .collect();
        visible_indices.sort_by(|&ai, &bi| {
            let a = &state.imported_media[ai];
            let b = &state.imported_media[bi];
            let ord = match ui_state.media_sort_field {
                2 => a.file_name.to_ascii_lowercase().cmp(&b.file_name.to_ascii_lowercase()),
                3 => (a.kind as u8).cmp(&(b.kind as u8)),
                4 => a
                    .duration_secs
                    .partial_cmp(&b.duration_secs)
                    .unwrap_or(std::cmp::Ordering::Equal),
                _ => a.id.cmp(&b.id),
            };
            if ui_state.media_sort_latest_first { ord.reverse() } else { ord }
        });

        // Scrollable media asset area matching `LocalMediaImport2.qml` + `MediaInfoView.qml`:
        // Grid mode (`120×80`, `r=8`, `col_gap=16`, `row_pitch=112`) OR Filmstrip List mode (`full_w × 52`, `r=4`).
        let grid_rect = Rect::from_min_max(
            Pos2::new(content_rect.min.x, all_y + 12.0),
            Pos2::new(content_rect.max.x, clipper_rect.min.y),
        );
        let usable_w = (grid_rect.width() - 24.0).max(120.0);
        let (card_w, thumb_h, thumb_radius, cols, col_gap, row_gap) = if ui_state.media_list_mode {
            (usable_w, 52.0, 4_u8, 1_usize, 0.0, 12.0)
        } else {
            let cw = 120.0;
            let cg = 16.0;
            let c = (((usable_w + cg) / (cw + cg)).floor() as usize).max(1);
            (cw, 80.0, 8_u8, c, cg, 14.0)
        };
        let card_h = thumb_h + 18.0;
        let rows = visible_indices.len().div_ceil(cols);
        let total_grid_h = 4.0 + (rows as f32) * (card_h + row_gap);
        let max_grid_scroll = (total_grid_h - grid_rect.height()).max(0.0);
        if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| grid_rect.contains(p))) {
            let dy = ui.input(|i| i.smooth_scroll_delta.y);
            if dy.abs() > 0.1 {
                ui_state.media_grid_scroll_y =
                    (ui_state.media_grid_scroll_y - dy).clamp(0.0, max_grid_scroll);
            }
        } else {
            ui_state.media_grid_scroll_y = ui_state.media_grid_scroll_y.clamp(0.0, max_grid_scroll);
        }

        // Deferred Media card selection/seek/autoplay event + hover tooltips.
        let mut media_action: Option<(u64, MediaCardClickOutcome)> = None;
        let mut rough_cut_tooltip: Option<(Pos2, String)> = None;
        let mut add_btn_tooltip: Option<Pos2> = None;
        let mut add_btn_add: Option<(u64, f32, f32)> = None;
        let mut drag_candidate: Option<MediaDragCandidate> = None;
        let dragging_media = ui_state.dragging_media_id.is_some();
        let mut hit_any_media_card = false;
        ui.scope_builder(egui::UiBuilder::new().max_rect(grid_rect), |ui| {
            ui.set_clip_rect(grid_rect);
            if visible_indices.is_empty() {
                cleartype_text.paint_center_w(
                    ui,
                    grid_rect.center(),
                    "No matching media",
                    11.0,
                    CtWeight::Regular,
                    rgb(EditorPalette::TEXT_MUTED),
                    panel_bg,
                );
            }
            for (v_idx, &asset_idx) in visible_indices.iter().enumerate() {
                let asset = &state.imported_media[asset_idx];
                let col = v_idx % cols;
                let row = v_idx / cols;
                let cx = (left_x + (col as f32) * (card_w + col_gap)).round();
                let cy = (grid_rect.min.y + 4.0 - ui_state.media_grid_scroll_y
                    + (row as f32) * (card_h + row_gap))
                    .round();
                let thumb_rect = Rect::from_min_size(Pos2::new(cx, cy), Vec2::new(card_w, thumb_h));
                let card_rect = Rect::from_min_size(Pos2::new(cx, cy), Vec2::new(card_w, card_h));
                let keep_rect = card_rect.expand2(Vec2::new(5.0, 0.0)).intersect(grid_rect);
                if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| keep_rect.contains(p))) {
                    hit_any_media_card = true;
                }

                let is_selected = state.selected_media_id == Some(asset.id);
                let is_dragging_this = ui_state.dragging_media_id == Some(asset.id);
                let show_selected_chrome = is_selected && !is_dragging_this;
                let (mut in_ratio, mut out_ratio) = ui_state
                    .media_trim_ranges
                    .get(&asset.id)
                    .copied()
                    .unwrap_or((0.0, 1.0));
                let sel_min_x = (thumb_rect.min.x + in_ratio * thumb_rect.width()).round();
                let sel_max_x = (thumb_rect.min.x + out_ratio * thumb_rect.width()).round();
                let mut sel_rect = Rect::from_min_max(
                    Pos2::new(sel_min_x, thumb_rect.min.y),
                    Pos2::new(sel_max_x, thumb_rect.max.y),
                );

                // Priority interactive rough-cut trim handles (`ResourceInfoView.qml` L126-484).
                let mut handle_active = false;
                let mut handle_dragging = false;
                if show_selected_chrome && asset.kind != MediaAssetKind::Photo {
                    let min_span = (10.0 / thumb_rect.width().max(1.0)).min(0.4);
                    let left_hit = Rect::from_min_max(
                        Pos2::new(sel_rect.min.x - 4.0, sel_rect.min.y),
                        Pos2::new(sel_rect.min.x + 3.0, sel_rect.max.y),
                    )
                    .intersect(grid_rect);
                    let right_hit = Rect::from_min_max(
                        Pos2::new(sel_rect.max.x - 3.0, sel_rect.min.y),
                        Pos2::new(sel_rect.max.x + 4.0, sel_rect.max.y),
                    )
                    .intersect(grid_rect);
                    let l_resp = ui.interact(
                        left_hit,
                        egui::Id::NULL.with(("ed_media_trim_l", asset.id)),
                        Sense::drag(),
                    );
                    let r_resp = ui.interact(
                        right_hit,
                        egui::Id::NULL.with(("ed_media_trim_r", asset.id)),
                        Sense::drag(),
                    );
                    if l_resp.hovered() || l_resp.dragged() {
                        ui.ctx()
                            .set_cursor_image(Some(editor_icons.cursor_cut_left.clone()));
                        handle_active = true;
                        hit_any_media_card = true;
                    } else if r_resp.hovered() || r_resp.dragged() {
                        ui.ctx()
                            .set_cursor_image(Some(editor_icons.cursor_cut_right.clone()));
                        handle_active = true;
                        hit_any_media_card = true;
                    }
                    handle_dragging = l_resp.dragged() || r_resp.dragged();
                    if l_resp.dragged() || l_resp.drag_stopped() {
                        if let Some(p) = l_resp.interact_pointer_pos() {
                            in_ratio = ((p.x - thumb_rect.min.x) / thumb_rect.width().max(1.0))
                                .clamp(0.0, (out_ratio - min_span).max(0.0));
                            ui_state.media_trim_ranges.insert(asset.id, (in_ratio, out_ratio));
                            let t = (in_ratio as f64) * asset.duration_secs;
                            media_action = Some((
                                asset.id,
                                MediaCardClickOutcome::ScrubSelected {
                                    target_secs: t,
                                    immediate: l_resp.drag_stopped(),
                                },
                            ));
                            if l_resp.dragged() {
                                rough_cut_tooltip = Some((
                                    Pos2::new(p.x, thumb_rect.min.y - 6.0),
                                    ImportedMediaAsset::format_timecode(t, asset.fps),
                                ));
                            }
                        }
                    } else if r_resp.dragged() || r_resp.drag_stopped() {
                        if let Some(p) = r_resp.interact_pointer_pos() {
                            out_ratio = ((p.x - thumb_rect.min.x) / thumb_rect.width().max(1.0))
                                .clamp((in_ratio + min_span).min(1.0), 1.0);
                            ui_state.media_trim_ranges.insert(asset.id, (in_ratio, out_ratio));
                            let t = (out_ratio as f64) * asset.duration_secs;
                            media_action = Some((
                                asset.id,
                                MediaCardClickOutcome::ScrubSelected {
                                    target_secs: t,
                                    immediate: r_resp.drag_stopped(),
                                },
                            ));
                            if r_resp.dragged() {
                                rough_cut_tooltip = Some((
                                    Pos2::new(p.x, thumb_rect.min.y - 6.0),
                                    ImportedMediaAsset::format_timecode(t, asset.fps),
                                ));
                            }
                        }
                    }
                    sel_rect = Rect::from_min_max(
                        Pos2::new((thumb_rect.min.x + in_ratio * thumb_rect.width()).round(), thumb_rect.min.y),
                        Pos2::new((thumb_rect.min.x + out_ratio * thumb_rect.width()).round(), thumb_rect.max.y),
                    );
                }

                // Priority hover `+` button (`ResourceInfoView.qml` L546-594 `importBtn`, `18×18` cyan circle).
                // CapCut keeps `Qt.ArrowCursor` (`CursorIcon::Default`) over both the card body and `importBtnArea`
                // (`MediaInfoView.qml` L751/L830/L879 & `ResourceInfoView.qml` L586).
                let add_btn_rect = compute_media_add_btn_rect(thumb_rect, sel_rect, show_selected_chrome);
                let thumb_hit = thumb_rect.intersect(grid_rect);
                let pointer_over_thumb = !handle_active
                    && !handle_dragging
                    && !dragging_media
                    && ui.input(|i| i.pointer.hover_pos().is_some_and(|p| thumb_hit.contains(p)));
                let mut add_btn_hovered = false;
                let mut add_btn_clicked = false;
                if pointer_over_thumb {
                    let add_hit = add_btn_rect.intersect(grid_rect);
                    if add_hit.is_positive() {
                        let add_resp = ui.interact(
                            add_hit,
                            egui::Id::NULL.with(("ed_media_add_btn", asset.id)),
                            Sense::click(),
                        );
                        if add_resp.hovered() {
                            add_btn_hovered = true;
                            hit_any_media_card = true;
                            add_btn_tooltip =
                                Some(Pos2::new(add_btn_rect.center().x, add_btn_rect.max.y + 4.0));
                        }
                        if add_resp.clicked() {
                            add_btn_clicked = true;
                            hit_any_media_card = true;
                            add_btn_add = Some((asset.id, in_ratio, out_ratio));
                        }
                    }
                }

                let hit_rect = card_rect.intersect(grid_rect);
                let resp = ui.interact(
                    hit_rect,
                    egui::Id::NULL.with(("ed_media_item", asset.id)),
                    Sense::click_and_drag(),
                );
                let card_hovered =
                    (pointer_over_thumb || add_btn_hovered) && !handle_active && !dragging_media;
                // Record a potential drag-out press (left or right button) on the card thumbnail (`VEDataItem.qml`).
                if !handle_active && !add_btn_hovered && !dragging_media {
                    let (prim, sec, press) = ui.input(|i| {
                        (
                            i.pointer.primary_pressed(),
                            i.pointer.secondary_pressed(),
                            i.pointer.interact_pos(),
                        )
                    });
                    if let Some(p) = press.filter(|p| (prim || sec) && thumb_hit.contains(*p)) {
                        drag_candidate = Some(MediaDragCandidate {
                            media_id: asset.id,
                            press_pos: p,
                        });
                    }
                }
                if !handle_active && !add_btn_clicked && !dragging_media {
                    if let Some(outcome) = resolve_media_card_interaction(
                        is_selected,
                        state.is_playing,
                        asset.kind == MediaAssetKind::Photo,
                        asset.duration_secs,
                        in_ratio,
                        out_ratio,
                        thumb_rect,
                        resp.interact_pointer_pos(),
                        resp.clicked(),
                        resp.dragged(),
                        resp.drag_stopped(),
                    ) {
                        hit_any_media_card = true;
                        media_action = Some((asset.id, outcome));
                    }
                }

                // Thumbnail container (`LVColor.Fill_Background_Level5` = `#3B3B3B`, `r=8` Grid / `r=4` List).
                let card_bg = Color32::from_rgb(0x3B, 0x3B, 0x3B);
                ui.painter()
                    .rect_filled(thumb_rect, CornerRadius::same(thumb_radius), card_bg);

                if ui_state.media_list_mode {
                    // Filmstrip row mode: rounded multi-frame contact strip (matching CapCut List view).
                    if let Some(strip) = ui_state.media_filmstrips.get(&asset.id) {
                        let ts = strip.resolution_vec2();
                        let scale = thumb_rect.height() / ts.y.max(1.0);
                        let draw_w = (ts.x * scale).max(1.0);
                        let u_max = (thumb_rect.width() / draw_w).min(1.0);
                        let strip_uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(u_max, 1.0));
                        egui::Image::from_texture((strip.id(), thumb_rect.size()))
                            .uv(strip_uv)
                            .corner_radius(CornerRadius::same(thumb_radius))
                            .paint_at(ui, thumb_rect);
                    } else if let Some(tex) = ui_state.media_textures.get(&asset.id) {
                        egui::Image::from_texture((tex.id(), thumb_rect.size()))
                            .corner_radius(CornerRadius::same(thumb_radius))
                            .paint_at(ui, thumb_rect);
                    }
                } else if let Some(tex) = ui_state.media_textures.get(&asset.id) {
                    let ts = tex.resolution_vec2();
                    if ts.x > 0.0 && ts.y > 0.0 {
                        let scale = (thumb_rect.width() / ts.x).min(thumb_rect.height() / ts.y);
                        let draw_sz = Vec2::new((ts.x * scale).round(), (ts.y * scale).round());
                        let draw_rect = Rect::from_center_size(thumb_rect.center(), draw_sz);
                        let touches_edge = (draw_sz.x >= thumb_rect.width() - 2.0)
                            && (draw_sz.y >= thumb_rect.height() - 2.0);
                        if touches_edge {
                            egui::Image::from_texture((tex.id(), draw_sz))
                                .corner_radius(CornerRadius::same(thumb_radius))
                                .paint_at(ui, draw_rect);
                        } else {
                            ui.painter().image(tex.id(), draw_rect, uv, Color32::WHITE);
                        }
                    }
                } else {
                    cleartype_text.paint_center_w(
                        ui,
                        thumb_rect.center(),
                        if asset.kind == MediaAssetKind::Audio { "Audio" } else { "Media" },
                        10.0,
                        CtWeight::Medium,
                        rgb(EditorPalette::TEXT_MUTED),
                        card_bg,
                    );
                }

                // Clean top-right duration label (`00:14`, `MediaInfoView.qml` L591-616: `rightMargin: 4, topMargin: 4`).
                if state.is_media_added_to_timeline(asset.id) {
                    // `ResourceInfoView.qml` `addedTag`: dark translucent `"Added"` pill at `leftMargin: 4, topMargin: 4`.
                    let tag_bg = Color32::from_rgba_unmultiplied(0, 0, 0, 175);
                    let tag_w = cleartype_text.measure_width(
                        ui,
                        "Added",
                        9.5,
                        CtWeight::Regular,
                        Color32::WHITE,
                        Color32::from_rgb(0x1E, 0x1E, 0x1E),
                    ) + 8.0;
                    let tag_rect = Rect::from_min_size(
                        Pos2::new(thumb_rect.min.x + 4.0, thumb_rect.min.y + 4.0),
                        Vec2::new(tag_w.round(), 16.0),
                    );
                    ui.painter().rect_filled(tag_rect, CornerRadius::same(3), tag_bg);
                    cleartype_text.paint_center_w(
                        ui,
                        tag_rect.center().round(),
                        "Added",
                        9.5,
                        CtWeight::Regular,
                        Color32::WHITE,
                        Color32::from_rgb(0x1E, 0x1E, 0x1E),
                    );
                }
                if asset.kind != MediaAssetKind::Photo {
                    let dur_str = asset.format_card_duration();
                    if ui_state.media_list_mode {
                        let dur_pos = Pos2::new((thumb_rect.max.x - 5.0).round(), (thumb_rect.min.y + 10.0).round());
                        let dur_font = FontId::new(10.0, FontFamily::Proportional);
                        ui.painter().text(
                            Pos2::new(dur_pos.x + 1.0, dur_pos.y + 1.0),
                            Align2::RIGHT_CENTER,
                            &dur_str,
                            dur_font.clone(),
                            Color32::from_rgba_unmultiplied(0, 0, 0, 175),
                        );
                        ui.painter().text(
                            dur_pos,
                            Align2::RIGHT_CENTER,
                            &dur_str,
                            dur_font,
                            Color32::from_rgb(0xF2, 0xF2, 0xF5),
                        );
                    } else {
                        let dur_w = cleartype_text.measure_width(
                            ui,
                            &dur_str,
                            10.0,
                            CtWeight::Regular,
                            Color32::from_rgb(0xE8, 0xE8, 0xEC),
                            card_bg,
                        );
                        let dur_x = (thumb_rect.max.x - dur_w - 5.0).round();
                        let dur_y = (thumb_rect.min.y + 10.5).round();
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(dur_x, dur_y),
                            &dur_str,
                            10.0,
                            CtWeight::Regular,
                            Color32::from_rgb(0xE8, 0xE8, 0xEC),
                            card_bg,
                        );
                    }
                }

                // Selected state (`ResourceInfoView.qml` L59-275, L486-506):
                // 1) Dim trimmed regions outside `[in_ratio, out_ratio]`,
                // 2) `#00C1CD` 2px cyan rounded border (`r=8` Grid / `r=4` List),
                // 3) `playLine` white vertical seek bar (`z: 3`, on top of border, clipped to rounded card),
                // 4) `L-S.svg` & `R-S.svg` (`3×18`) white pill tabs OUTSIDE the left & right cyan edges.
                // Hidden on the underlying card while that asset is actively being dragged (`grabDragger`).
                if show_selected_chrome {
                    let trim_dim = Color32::from_rgba_unmultiplied(0, 0, 0, 130);
                    if sel_rect.min.x > thumb_rect.min.x + 0.5 {
                        ui.painter().rect_filled(
                            Rect::from_min_max(thumb_rect.min, Pos2::new(sel_rect.min.x, thumb_rect.max.y)),
                            CornerRadius { nw: thumb_radius, sw: thumb_radius, ne: 0, se: 0 },
                            trim_dim,
                        );
                    }
                    if sel_rect.max.x < thumb_rect.max.x - 0.5 {
                        ui.painter().rect_filled(
                            Rect::from_min_max(Pos2::new(sel_rect.max.x, thumb_rect.min.y), thumb_rect.max),
                            CornerRadius { nw: 0, sw: 0, ne: thumb_radius, se: thumb_radius },
                            trim_dim,
                        );
                    }
                    ui.painter().rect_stroke(
                        sel_rect,
                        CornerRadius::same(thumb_radius),
                        Stroke::new(2.0, Color32::from_rgb(0x00, 0xC1, 0xCD)),
                        StrokeKind::Inside,
                    );

                    // White vertical seek axle (`ResourceInfoView.qml` `playLine`, `z: 3`).
                    if asset.kind != MediaAssetKind::Photo {
                        let (disp_time, disp_playing) = match media_action {
                            Some((id, MediaCardClickOutcome::SelectAndAutoPlay { target_secs, auto_play }))
                                if id == asset.id =>
                            {
                                (target_secs, auto_play)
                            }
                            Some((id, MediaCardClickOutcome::SeekSelected { target_secs, keep_playing, .. }))
                                if id == asset.id =>
                            {
                                (target_secs, keep_playing)
                            }
                            Some((id, MediaCardClickOutcome::ScrubSelected { target_secs, .. }))
                                if id == asset.id =>
                            {
                                (target_secs, state.is_playing)
                            }
                            _ => (state.preview_time_secs, state.is_playing),
                        };
                        let progress = (disp_time / asset.duration_secs.max(0.001)).clamp(0.0, 1.0) as f32;
                        if let Some(lx) = compute_media_playline_x(
                            thumb_rect,
                            progress,
                            disp_playing,
                            handle_dragging,
                        ) {
                            let r = thumb_radius as f32;
                            let inset_y = if lx < thumb_rect.min.x + r {
                                let dx = (thumb_rect.min.x + r) - lx;
                                r - (r * r - dx * dx).max(0.0).sqrt()
                            } else if lx > thumb_rect.max.x - r {
                                let dx = lx - (thumb_rect.max.x - r);
                                r - (r * r - dx * dx).max(0.0).sqrt()
                            } else {
                                0.0
                            };
                            ui.painter().vline(
                                lx,
                                (thumb_rect.min.y + inset_y)..=(thumb_rect.max.y - inset_y),
                                Stroke::new(1.5, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 215)),
                            );
                        }
                    }

                    // Outside `3×18` `L-S.svg` & `R-S.svg` rough-cut trim handles (`leftMargin: -3, rightMargin: -3`).
                    let handle_y = (sel_rect.center().y - 9.0).round();
                    let left_handle_rect = Rect::from_min_size(
                        Pos2::new((sel_rect.min.x - 3.0).round(), handle_y),
                        Vec2::new(3.0, 18.0),
                    );
                    let right_handle_rect = Rect::from_min_size(
                        Pos2::new(sel_rect.max.x.round(), handle_y),
                        Vec2::new(3.0, 18.0),
                    );
                    ui.painter().image(
                        editor_icons.media_handle_left.id(),
                        left_handle_rect,
                        uv,
                        Color32::WHITE,
                    );
                    ui.painter().image(
                        editor_icons.media_handle_right.id(),
                        right_handle_rect,
                        uv,
                        Color32::WHITE,
                    );
                } else if card_hovered {
                    ui.painter().rect_stroke(
                        thumb_rect,
                        CornerRadius::same(thumb_radius),
                        Stroke::new(1.0, Color32::from_rgb(0x5A, 0x5A, 0x60)),
                        StrokeKind::Inside,
                    );
                }

                // CapCut hover `18×18` cyan `+` circle (`ResourceInfoView.qml` L546-594 `importBtn` + `add.svg`).
                if card_hovered && !handle_dragging {
                    let btn_fill = if add_btn_hovered {
                        rgb(EditorPalette::BRAND_CYAN_HOVER)
                    } else {
                        rgb(EditorPalette::BRAND_CYAN)
                    };
                    ui.painter().circle_filled(add_btn_rect.center(), 9.0, btn_fill);
                    ui.painter().image(
                        editor_icons.media_card_add.id(),
                        add_btn_rect,
                        uv,
                        Color32::WHITE,
                    );
                }

                // Filename below thumbnail (`MediaInfoView.qml` L642, L808-819: `topMargin: 4, leftMargin: 4`, `OverlineRegular10`).
                let fname_fg = Color32::from_rgb(0x9E, 0x9E, 0xA4);
                let disp_name = elide_middle_filename(
                    ui,
                    cleartype_text,
                    &asset.file_name,
                    10.0,
                    (card_w - 8.0).max(40.0),
                    fname_fg,
                    panel_bg,
                );
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new((cx + 4.0).round(), (thumb_rect.max.y + 11.0).round()),
                    &disp_name,
                    10.0,
                    CtWeight::Regular,
                    fname_fg,
                    panel_bg,
                );
            }
        });
        if let Some((tip_anchor, tip_text)) = rough_cut_tooltip {
            let tip_bg = Color32::from_rgb(0x14, 0x14, 0x16);
            let tip_w = cleartype_text.measure_width(ui, &tip_text, 10.0, CtWeight::Regular, Color32::WHITE, tip_bg) + 12.0;
            let tip_pos = Pos2::new((tip_anchor.x - tip_w * 0.5).round(), (tip_anchor.y - 20.0).round());
            egui::Area::new(egui::Id::NULL.with("ed_media_roughcut_tip"))
                .order(egui::Order::Tooltip)
                .fixed_pos(tip_pos)
                .interactable(false)
                .show(ui.ctx(), |ui| {
                    let (tr, _) = ui.allocate_exact_size(Vec2::new(tip_w, 20.0), Sense::hover());
                    ui.painter().rect(
                        tr,
                        CornerRadius::same(4),
                        tip_bg,
                        Stroke::new(1.0, Color32::from_rgb(0x2E, 0x2E, 0x32)),
                        StrokeKind::Inside,
                    );
                    cleartype_text.paint_center_w(ui, tr.center(), &tip_text, 10.0, CtWeight::Regular, Color32::WHITE, tip_bg);
                });
        }
        if let Some(tip_anchor) = add_btn_tooltip {
            let tip_text = "Add to track";
            let tip_bg = Color32::from_rgb(0x14, 0x14, 0x16);
            let tip_w =
                cleartype_text.measure_width(ui, tip_text, 10.0, CtWeight::Regular, Color32::WHITE, tip_bg)
                    + 12.0;
            let tip_pos = Pos2::new((tip_anchor.x - tip_w * 0.5).round(), tip_anchor.y.round());
            egui::Area::new(egui::Id::NULL.with("ed_media_add_btn_tip"))
                .order(egui::Order::Tooltip)
                .fixed_pos(tip_pos)
                .interactable(false)
                .show(ui.ctx(), |ui| {
                    let (tr, _) = ui.allocate_exact_size(Vec2::new(tip_w, 20.0), Sense::hover());
                    ui.painter().rect(
                        tr,
                        CornerRadius::same(4),
                        tip_bg,
                        Stroke::new(1.0, Color32::from_rgb(0x2E, 0x2E, 0x32)),
                        StrokeKind::Inside,
                    );
                    cleartype_text.paint_center_w(
                        ui,
                        tr.center(),
                        tip_text,
                        10.0,
                        CtWeight::Regular,
                        Color32::WHITE,
                        tip_bg,
                    );
                });
        }
        if let Some((id, in_r, out_r)) = add_btn_add {
            if state
                .add_media_to_timeline(id, in_r, out_r, media_import::local_time_hms())
                .is_some()
            {
                ui_state.reset_player_cache();
                if let Some(asset) = state.media_by_id(id) {
                    ui_state.ensure_asset_scrub_cache(asset, ui.ctx().clone());
                }
                media_action = None;
            }
        }
        if drag_candidate.is_some() {
            ui_state.media_drag_candidate = drag_candidate;
        }
        if let Some((id, outcome)) = media_action {
            ui_state.playback_clip_id = None;
            match outcome {
                MediaCardClickOutcome::SelectAndAutoPlay {
                    target_secs,
                    auto_play,
                } => {
                    state.selected_media_id = Some(id);
                    state.selected_timeline_clip_id = None;
                    state.preview_time_secs = target_secs;
                    state.is_playing = auto_play;
                    ui_state.stop_playback();
                    ui_state.seek_worker.flush_and_cancel();
                    ui_state.scrub_cache.set_playback_active(state.is_playing);
                    ui_state.player_live_texture = None;
                    ui_state.player_still_req_key = None;
                    ui_state.last_scrub_frame_key = None;
                    ui_state.audio_levels = [0.0, 0.0];
                    if state.is_playing
                        && ui_state.player_target_phys_size.0 > 0
                        && ui_state.player_target_phys_size.1 > 0
                    {
                        if let Some(asset) = state.selected_media().cloned() {
                            if asset.kind != MediaAssetKind::Photo {
                                let desired_phys =
                                    media_playback::compute_viewport_playback_dimensions(
                                        asset.width,
                                        asset.height,
                                        ui_state.player_target_phys_size.0,
                                        ui_state.player_target_phys_size.1,
                                    );
                                ui_state.playback = Some(VideoPlaybackEngine::start(
                                    &asset,
                                    state.preview_time_secs,
                                    desired_phys,
                                    ui.ctx().clone(),
                                ));
                            }
                        }
                    }
                    ui.ctx().request_repaint();
                }
                MediaCardClickOutcome::SeekSelected {
                    target_secs,
                    reset_trim,
                    keep_playing,
                } => {
                    if reset_trim {
                        ui_state.media_trim_ranges.insert(id, (0.0, 1.0));
                    }
                    state.preview_time_secs = target_secs;
                    state.is_playing = keep_playing;
                    if let Some(asset) = state.selected_media().cloned() {
                        let desired_phys = media_playback::compute_viewport_playback_dimensions(
                            asset.width,
                            asset.height,
                            ui_state.player_target_phys_size.0,
                            ui_state.player_target_phys_size.1,
                        );
                        if state.is_playing && asset.kind != MediaAssetKind::Photo {
                            ui_state.seek_worker.flush_and_cancel();
                            ui_state.stop_playback();
                            ui_state.scrub_cache.set_playback_active(true);
                            ui_state.playback = Some(VideoPlaybackEngine::start(
                                &asset,
                                state.preview_time_secs,
                                desired_phys,
                                ui.ctx().clone(),
                            ));
                            ui.ctx().request_repaint();
                        } else if asset.kind == MediaAssetKind::Video {
                            ui_state.stop_playback();
                            ui_state.scrub_cache.set_playback_active(false);
                            ui_state.player_still_req_key =
                                Some((asset.id, desired_phys.0, desired_phys.1));
                            let _ = ui_state.apply_cached_scrub_frame(
                                ui.ctx(),
                                asset.id,
                                state.preview_time_secs,
                                0.35,
                            );
                            ui_state.seek_worker.request(
                                asset.id,
                                asset.path.clone(),
                                state.preview_time_secs,
                                desired_phys,
                                SeekMode::Exact,
                                ui.ctx().clone(),
                            );
                        }
                    }
                }
                MediaCardClickOutcome::ScrubSelected {
                    target_secs,
                    immediate,
                } => {
                    state.is_playing = false;
                    ui_state.stop_playback();
                    ui_state.scrub_cache.set_playback_active(false);
                    ui_state.audio_levels = [0.0, 0.0];
                    state.preview_time_secs = target_secs;
                    if let Some(asset) = state.selected_media().cloned() {
                        if asset.kind == MediaAssetKind::Video {
                            let desired_phys = media_playback::compute_viewport_playback_dimensions(
                                asset.width,
                                asset.height,
                                ui_state.player_target_phys_size.0,
                                ui_state.player_target_phys_size.1,
                            );
                            ui_state.player_still_req_key =
                                Some((asset.id, desired_phys.0, desired_phys.1));
                            let hit = ui_state.apply_cached_scrub_frame(
                                ui.ctx(),
                                asset.id,
                                state.preview_time_secs,
                                0.35,
                            );
                            if immediate {
                                ui_state.last_fast_scrub_key = None;
                                ui_state.seek_worker.request(
                                    asset.id,
                                    asset.path.clone(),
                                    state.preview_time_secs,
                                    desired_phys,
                                    SeekMode::Exact,
                                    ui.ctx().clone(),
                                );
                            } else if !hit {
                                let bucket = (state.preview_time_secs * 30.0).round() as i64;
                                if ui_state.last_fast_scrub_key != Some((asset.id, bucket)) {
                                    ui_state.last_fast_scrub_key = Some((asset.id, bucket));
                                    ui_state.seek_worker.request(
                                        asset.id,
                                        asset.path.clone(),
                                        state.preview_time_secs,
                                        desired_phys,
                                        SeekMode::FastScrub,
                                        ui.ctx().clone(),
                                    );
                                }
                            }
                            ui.ctx().request_repaint();
                        }
                    }
                }
            }
        }

        // CapCut `VECollectionView.qml:217` + `LocalMediaImport2.qml:1843-1857,3214`:
        // clicking blank Media grid space (left/right) or the toolbar blank gap deselects the clip.
        let (is_prim, is_sec, press_pos) = ui.input(|i| {
            (
                i.pointer.primary_pressed(),
                i.pointer.secondary_pressed(),
                i.pointer.interact_pos(),
            )
        });
        if let Some(pos) = press_pos {
            if classify_media_deselect_click(
                pos,
                is_prim,
                is_sec,
                grid_rect,
                toolbar_blank_gap,
                Rect::NOTHING,
                hit_any_media_card,
                false,
            ) {
                ui_state.media_click_deselect_requested = true;
            }
        }

        // Paint the 41px `AI clipper` footer bar (`roughCutEnter`).
        let clipper_bg = rgb(EditorPalette::PANEL_HEADER_BG);
        ui.painter().rect_filled(
            Rect::from_min_size(clipper_rect.min, Vec2::new(clipper_rect.width(), 1.0)),
            CornerRadius::ZERO,
            Color32::from_rgb(0x1C, 0x1C, 0x1E),
        );
        ui.painter().rect_filled(
            Rect::from_min_max(Pos2::new(clipper_rect.min.x, clipper_rect.min.y + 1.0), clipper_rect.max),
            CornerRadius { nw: 0, ne: 0, sw: 0, se: EditorLayoutMetrics::PANEL_RADIUS },
            clipper_bg,
        );
        let clip_cy = (clipper_rect.center().y + 1.0).round();
        ui.painter().image(
            editor_icons.ai_clipper.id(),
            Rect::from_center_size(Pos2::new((clipper_rect.min.x + 17.0).round(), clip_cy), Vec2::splat(14.0)),
            uv,
            Color32::WHITE,
        );
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new((clipper_rect.min.x + 28.0).round(), clip_cy),
            "AI clipper",
            11.0,
            CtWeight::Medium,
            rgb(EditorPalette::BRAND_CYAN),
            clipper_bg,
        );

        let start_btn_rect = Rect::from_min_size(
            Pos2::new((clipper_rect.max.x - 10.0 - 82.0).round(), (clip_cy - 12.0).round()),
            Vec2::new(82.0, 24.0),
        );
        let start_resp = ui.interact(start_btn_rect, egui::Id::NULL.with("ed_ai_clipper_start"), Sense::click());
        let start_bg = if start_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            rgb(EditorPalette::BRAND_CYAN_HOVER)
        } else {
            rgb(EditorPalette::BRAND_CYAN)
        };
        ui.painter().rect_filled(start_btn_rect, CornerRadius::same(4), start_bg);
        cleartype_text.paint_center_w(
            ui,
            start_btn_rect.center(),
            "Start clipping",
            10.5,
            CtWeight::SemiBold,
            Color32::from_rgb(0x12, 0x12, 0x14),
            start_bg,
        );
        let badge_rect = Rect::from_min_size(
            Pos2::new((start_btn_rect.max.x - 35.0).round(), (start_btn_rect.min.y - 5.0).round()),
            Vec2::new(36.0, 12.0),
        );
        let badge_bg = Color32::from_rgb(0xD8, 0x4A, 0x9B);
        ui.painter().rect_filled(badge_rect, CornerRadius::same(6), badge_bg);
        cleartype_text.paint_center_w(
            ui,
            badge_rect.center(),
            "Try free",
            7.5,
            CtWeight::SemiBold,
            Color32::WHITE,
            badge_bg,
        );
        if start_resp.clicked() {
            ui_state.show_toast("AI clipper ready for selected media", now);
        }

        // Middle prompt: `"1 items selected"` when selected, else `"Select media to get st..."`.
        let status_fg = rgb(EditorPalette::TEXT_MUTED);
        let avail_status_w = (start_btn_rect.min.x - 8.0 - (clipper_rect.min.x + 86.0)).max(20.0);
        let raw_status = if state.selected_media_id.is_some() {
            "1 items selected"
        } else {
            "Select media to get started"
        };
        let disp_status = if cleartype_text.measure_width(ui, raw_status, 10.0, CtWeight::Regular, status_fg, clipper_bg) <= avail_status_w {
            raw_status.to_owned()
        } else {
            let mut s = String::new();
            for ch in raw_status.chars() {
                let cand = format!("{s}{ch}...");
                if cleartype_text.measure_width(ui, &cand, 10.0, CtWeight::Regular, status_fg, clipper_bg) > avail_status_w {
                    break;
                }
                s.push(ch);
            }
            format!("{s}...")
        };
        let sw = cleartype_text.measure_width(ui, &disp_status, 10.0, CtWeight::Regular, status_fg, clipper_bg);
        let sx = (start_btn_rect.min.x - 10.0 - sw).max(clipper_rect.min.x + 86.0).round();
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(sx, clip_cy),
            &disp_status,
            10.0,
            CtWeight::Regular,
            status_fg,
            clipper_bg,
        );

        // Popups: `+ Import` (`From device` / `From library`), `Sort v`, and `Filter v`.
        if ui_state.media_import_menu_open && !ui_state.media_search_open {
            show_media_import_popup(
                ui,
                imp_btn_rect,
                Pos2::new(imp_btn_rect.min.x, (imp_btn_rect.max.y + 4.0).round()),
                state,
                ui_state,
                editor_icons,
                cleartype_text,
                uv,
            );
        }

        if ui_state.media_sort_menu_open && !ui_state.media_search_open {
            // CapCut `LocalMediaImport2.qml` `SortMenu`: `listItemHeight: 28`, `spacing: 4`, `padding: 6`, `radius: 8`.
            let pop_w = 160.0;
            let row_h = 28.0;
            let row_gap = 4.0;
            let pop_h = 12.0 + 5.0 * row_h + 4.0 * row_gap + 11.0 + 2.0 * row_h + row_gap;
            let pop_pos = Pos2::new(
                (sort_btn_rect.max.x - pop_w + 46.0)
                    .clamp(content_rect.min.x + 4.0, (content_rect.max.x - pop_w - 4.0).max(content_rect.min.x + 4.0))
                    .round(),
                (sort_btn_rect.max.y + 8.0).round(),
            );
            let pop_rect = Rect::from_min_size(pop_pos, Vec2::new(pop_w, pop_h));
            if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| pop_rect.contains(p))) {
                ui_state.media_click_over_popup = true;
            }
            let mut close_sort = ui.input(|i| i.key_pressed(egui::Key::Escape));
            egui::Area::new(egui::Id::NULL.with("ed_media_sort_popup"))
                .order(egui::Order::Tooltip)
                .fixed_pos(pop_pos)
                .interactable(true)
                .show(ui.ctx(), |ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(pop_w, pop_h), Sense::hover());
                    let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
                    paint_lv_menu_surface(ui.painter(), rect, 8);
                    let mut ry = rect.min.y + 6.0;
                    for (idx, label) in ["Time imported", "Time created", "Name", "Type", "Duration"].into_iter().enumerate() {
                        let row = Rect::from_min_size(Pos2::new(rect.min.x + 6.0, ry), Vec2::new(rect.width() - 12.0, row_h));
                        let resp = ui.interact(row, egui::Id::NULL.with(("ed_msort_f", idx)), Sense::click());
                        let rbg = if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                            ui.painter().rect_filled(row, CornerRadius::same(4), h);
                            h
                        } else {
                            menu_bg
                        };
                        if ui_state.media_sort_field == idx {
                            let c = Pos2::new((row.min.x + 17.0).round(), row.center().y.round());
                            let cyan = rgb(EditorPalette::BRAND_CYAN);
                            ui.painter().line_segment([Pos2::new(c.x - 3.8, c.y + 0.3), Pos2::new(c.x - 1.0, c.y + 3.2)], Stroke::new(1.6, cyan));
                            ui.painter().line_segment([Pos2::new(c.x - 1.0, c.y + 3.2), Pos2::new(c.x + 4.2, c.y - 2.8)], Stroke::new(1.6, cyan));
                        }
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new((row.min.x + 35.0).round(), row.center().y.round()),
                            label,
                            11.0,
                            CtWeight::SemiBold,
                            rgb(EditorPalette::TEXT_PRIMARY),
                            rbg,
                        );
                        if resp.clicked() {
                            ui_state.media_sort_field = idx;
                            close_sort = true;
                        }
                        ry += row_h + if idx < 4 { row_gap } else { 0.0 };
                    }
                    // Divider line between sort field & sort direction.
                    ui.painter().hline(
                        (rect.min.x + 8.0)..=(rect.max.x - 8.0),
                        (ry + 5.0).round(),
                        Stroke::new(1.0, Color32::from_rgb(0x3F, 0x3F, 0x43)),
                    );
                    ry += 11.0;
                    for (d_idx, (is_latest, label)) in [(true, "Latest to earliest"), (false, "Earliest to latest")].into_iter().enumerate() {
                        let row = Rect::from_min_size(Pos2::new(rect.min.x + 6.0, ry), Vec2::new(rect.width() - 12.0, row_h));
                        let resp = ui.interact(row, egui::Id::NULL.with(("ed_msort_d", is_latest)), Sense::click());
                        let rbg = if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                            ui.painter().rect_filled(row, CornerRadius::same(4), h);
                            h
                        } else {
                            menu_bg
                        };
                        if ui_state.media_sort_latest_first == is_latest {
                            let c = Pos2::new((row.min.x + 17.0).round(), row.center().y.round());
                            let cyan = rgb(EditorPalette::BRAND_CYAN);
                            ui.painter().line_segment([Pos2::new(c.x - 3.8, c.y + 0.3), Pos2::new(c.x - 1.0, c.y + 3.2)], Stroke::new(1.6, cyan));
                            ui.painter().line_segment([Pos2::new(c.x - 1.0, c.y + 3.2), Pos2::new(c.x + 4.2, c.y - 2.8)], Stroke::new(1.6, cyan));
                        }
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new((row.min.x + 35.0).round(), row.center().y.round()),
                            label,
                            11.0,
                            CtWeight::SemiBold,
                            rgb(EditorPalette::TEXT_PRIMARY),
                            rbg,
                        );
                        if resp.clicked() {
                            ui_state.media_sort_latest_first = is_latest;
                            close_sort = true;
                        }
                        ry += row_h + if d_idx == 0 { row_gap } else { 0.0 };
                    }
                });
            let click_away = ui.input(|i| {
                i.pointer.primary_pressed()
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|p| !pop_rect.contains(p) && !sort_btn_rect.contains(p))
            });
            if close_sort || click_away {
                ui_state.media_sort_menu_open = false;
            }
        }

        if ui_state.media_filter_menu_open {
            // CapCut `LocalMediaImport2.qml` `filterModeOptionMenu`: `listItemHeight: 28`, `spacing: 4`, `padding: 6`, `radius: 8`.
            let pop_w = 112.0;
            let row_h = 28.0;
            let row_gap = 4.0;
            let pop_h = 12.0 + 4.0 * row_h + 3.0 * row_gap;
            let pop_pos = Pos2::new(
                (filter_rect.max.x - pop_w + 10.0).round(),
                (filter_rect.max.y + 8.0).round(),
            );
            let pop_rect = Rect::from_min_size(pop_pos, Vec2::new(pop_w, pop_h));
            if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| pop_rect.contains(p))) {
                ui_state.media_click_over_popup = true;
            }
            let mut close_flt = ui.input(|i| i.key_pressed(egui::Key::Escape));
            egui::Area::new(egui::Id::NULL.with("ed_media_filter_popup"))
                .order(egui::Order::Tooltip)
                .fixed_pos(pop_pos)
                .interactable(true)
                .show(ui.ctx(), |ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(pop_w, pop_h), Sense::hover());
                    let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
                    paint_lv_menu_surface(ui.painter(), rect, 8);
                    for (idx, label) in ["All", "Video", "Audio", "Image"].into_iter().enumerate() {
                        let row = Rect::from_min_size(
                            Pos2::new(rect.min.x + 6.0, rect.min.y + 6.0 + (idx as f32) * (row_h + row_gap)),
                            Vec2::new(rect.width() - 12.0, row_h),
                        );
                        let resp = ui.interact(row, egui::Id::NULL.with(("ed_mflt_opt", idx)), Sense::click());
                        let rbg = if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                            ui.painter().rect_filled(row, CornerRadius::same(4), h);
                            h
                        } else {
                            menu_bg
                        };
                        if ui_state.media_filter_kind == idx {
                            let c = Pos2::new((row.min.x + 17.0).round(), row.center().y.round());
                            let cyan = rgb(EditorPalette::BRAND_CYAN);
                            ui.painter().line_segment([Pos2::new(c.x - 3.8, c.y + 0.3), Pos2::new(c.x - 1.0, c.y + 3.2)], Stroke::new(1.6, cyan));
                            ui.painter().line_segment([Pos2::new(c.x - 1.0, c.y + 3.2), Pos2::new(c.x + 4.2, c.y - 2.8)], Stroke::new(1.6, cyan));
                        }
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new((row.min.x + 35.0).round(), row.center().y.round()),
                            label,
                            11.0,
                            CtWeight::SemiBold,
                            rgb(EditorPalette::TEXT_PRIMARY),
                            rbg,
                        );
                        if resp.clicked() {
                            ui_state.media_filter_kind = idx;
                            close_flt = true;
                        }
                    }
                });
            let click_away = ui.input(|i| {
                i.pointer.primary_pressed()
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|p| !pop_rect.contains(p) && !filter_rect.contains(p))
            });
            if close_flt || click_away {
                ui_state.media_filter_menu_open = false;
            }
        }
    } else if state.active_media_tab == MediaMainTab::Media
        && state.selected_tree_child == MediaTreeChild::Media
    {
        // Bottom 3 AI tool cards (`GenAiButton.qml`: height 80, spacing 7, bottomMargin 12).
        let card_h = 80.0_f32.min((inner.height() * 0.35).max(58.0)).round();
        let cards_top = (inner.max.y - card_h).round();
        let divider_h = 24.0;
        let divider_top = (cards_top - divider_h - 8.0).round();
        let import_rect = Rect::from_min_max(
            inner.min,
            Pos2::new(inner.max.x, (divider_top - 6.0).max(inner.min.y + 60.0)),
        );

        // Large Import dropzone (`LocalMediaImport2.qml`: radius 8, `#3B3B3B` fill + subtle dashed edge).
        let imp_resp = ui.interact(import_rect, egui::Id::NULL.with("ed_import_box"), Sense::click());
        let imp_bg = if imp_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            rgb(EditorPalette::IMPORT_BOX_HOVER)
        } else {
            rgb(EditorPalette::IMPORT_BOX_BG)
        };
        ui.painter().rect_filled(import_rect, CornerRadius::same(8), imp_bg);
        paint_dashed_rounded_rect(
            ui.painter(),
            import_rect.shrink(0.5),
            7.5,
            1.0,
            Color32::from_rgb(0x46, 0x46, 0x49),
            2.0,
            2.0,
        );

        let sub_fg = rgb(EditorPalette::TEXT_MUTED);
        let sub_single = "Drag and drop videos, photos, and audio files here";
        let sub_single_w = cleartype_text.measure_width(
            ui,
            sub_single,
            10.5,
            CtWeight::Regular,
            sub_fg,
            imp_bg,
        );
        let fits_single_line = sub_single_w <= (import_rect.width() - 16.0);

        // Center lockup: cyan 18×18 circle (`+`) + 8px gap + `Import` (13px SemiBold).
        let imp_label = "Import";
        let imp_tw = cleartype_text.measure_width(
            ui,
            imp_label,
            13.0,
            CtWeight::SemiBold,
            rgb(EditorPalette::TEXT_PRIMARY),
            imp_bg,
        );
        let row_w = 18.0 + 8.0 + imp_tw;
        let row_cy = (import_rect.center().y - if fits_single_line { 8.0 } else { 12.0 }).round();
        let circle_center = Pos2::new((import_rect.center().x - row_w * 0.5 + 9.0).round(), row_cy);
        ui.painter()
            .circle_filled(circle_center, 9.0, rgb(EditorPalette::BRAND_CYAN));
        ui.painter().image(
            editor_icons.import_plus.id(),
            Rect::from_center_size(circle_center, Vec2::splat(16.0)),
            uv,
            Color32::WHITE,
        );
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new((circle_center.x + 9.0 + 8.0).round(), row_cy),
            imp_label,
            13.0,
            CtWeight::SemiBold,
            rgb(EditorPalette::TEXT_PRIMARY),
            imp_bg,
        );

        // Subtitle below: single-line at CapCut's default 462px Media panel, wraps to 2 lines if narrowed.
        if fits_single_line {
            cleartype_text.paint_center_w(
                ui,
                Pos2::new(import_rect.center().x.round(), (row_cy + 20.0).round()),
                sub_single,
                10.5,
                CtWeight::Regular,
                sub_fg,
                imp_bg,
            );
        } else {
            cleartype_text.paint_center_w(
                ui,
                Pos2::new(import_rect.center().x.round(), (row_cy + 20.0).round()),
                "Drag and drop videos, photos, and",
                10.5,
                CtWeight::Regular,
                sub_fg,
                imp_bg,
            );
            cleartype_text.paint_center_w(
                ui,
                Pos2::new(import_rect.center().x.round(), (row_cy + 34.0).round()),
                "audio files here",
                10.5,
                CtWeight::Regular,
                sub_fg,
                imp_bg,
            );
        }
        if imp_resp.clicked() {
            ui_state.media_import_menu_open = !ui_state.media_import_menu_open;
        }
        if ui_state.media_import_menu_open {
            let pop_w = 154.0;
            show_media_import_popup(
                ui,
                import_rect,
                Pos2::new(
                    (import_rect.center().x - pop_w * 0.5).round(),
                    (row_cy + 15.0).round(),
                ),
                state,
                ui_state,
                editor_icons,
                cleartype_text,
                uv,
            );
        }

        // Divider row: `——— No media? Create with these tools ———`.
        let div_cy = (divider_top + divider_h * 0.5).round();
        let div_label = "No media? Create with these tools";
        let div_tw = cleartype_text.measure_width(
            ui,
            div_label,
            10.5,
            CtWeight::Regular,
            rgb(EditorPalette::TEXT_MUTED),
            panel_bg,
        );
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(inner.center().x.round(), div_cy),
            div_label,
            10.5,
            CtWeight::Regular,
            rgb(EditorPalette::TEXT_MUTED),
            panel_bg,
        );
        let line_gap = 8.0;
        let left_line_end = (inner.center().x - div_tw * 0.5 - line_gap).round();
        let right_line_start = (inner.center().x + div_tw * 0.5 + line_gap).round();
        if left_line_end > inner.min.x + 4.0 {
            ui.painter().rect_filled(
                Rect::from_min_max(
                    Pos2::new(inner.min.x, div_cy),
                    Pos2::new(left_line_end, div_cy + 1.0),
                ),
                CornerRadius::ZERO,
                rgb(EditorPalette::DIVIDER_LINE),
            );
        }
        if inner.max.x > right_line_start + 4.0 {
            ui.painter().rect_filled(
                Rect::from_min_max(
                    Pos2::new(right_line_start, div_cy),
                    Pos2::new(inner.max.x, div_cy + 1.0),
                ),
                CornerRadius::ZERO,
                rgb(EditorPalette::DIVIDER_LINE),
            );
        }

        // 3 Equal-width AI tool cards (`Generate`, `AI avatars`, `Record`).
        let cards: [(&str, &egui::TextureHandle); 3] = [
            ("Generate", &editor_icons.ai_generate),
            ("AI avatars", &editor_icons.ai_avatars),
            ("Record", &editor_icons.record),
        ];
        let card_gap = 7.0;
        let card_w = ((inner.width() - 2.0 * card_gap) / 3.0).max(40.0);
        for (i, &(label, tex)) in cards.iter().enumerate() {
            let cx0 = (inner.min.x + (i as f32) * (card_w + card_gap)).round();
            let crect = Rect::from_min_size(Pos2::new(cx0, cards_top), Vec2::new(card_w.round(), card_h));
            let cresp = ui.interact(crect, egui::Id::NULL.with(("ed_ai_card", i)), Sense::click());
            let cbg = if cresp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x36, 0x36, 0x3B)
            } else {
                rgb(EditorPalette::PANEL_HEADER_BG)
            };
            ui.painter().rect(
                crect,
                CornerRadius::same(8),
                cbg,
                Stroke::new(1.0, rgb(EditorPalette::CARD_BORDER)),
                StrokeKind::Inside,
            );
            let icon_y = (crect.min.y + 20.0_f32.min((card_h * 0.25).round())).round();
            ui.painter().image(
                tex.id(),
                Rect::from_min_size(
                    Pos2::new((crect.center().x - 9.0).round(), icon_y),
                    Vec2::splat(18.0),
                ),
                uv,
                Color32::WHITE,
            );
            cleartype_text.paint_center_w(
                ui,
                Pos2::new(crect.center().x.round(), (icon_y + 30.0).round()),
                label,
                12.0,
                CtWeight::Regular,
                rgb(EditorPalette::TEXT_SECONDARY),
                cbg,
            );
            if cresp.clicked() {
                ui_state.show_toast(format!("{label} tool selected"), now);
            }
        }
    } else if state.active_media_tab == MediaMainTab::Media
        && matches!(state.selected_tree_child, MediaTreeChild::Timeline | MediaTreeChild::Subprojects)
    {
        let is_subprojects = state.selected_tree_child == MediaTreeChild::Subprojects;
        let card_h = 80.0_f32.min((inner.height() * 0.35).max(58.0)).round();
        let cards_top = (inner.max.y - card_h).round();
        let divider_top = (cards_top - 24.0 - 8.0).round();
        let import_rect = Rect::from_min_max(
            inner.min,
            Pos2::new(inner.max.x, (divider_top - 6.0).max(inner.min.y + 60.0)),
        );
        let imp_resp = ui.interact(
            import_rect,
            egui::Id::NULL.with(("ed_import_cat_box", is_subprojects)),
            Sense::click(),
        );
        let imp_bg = if imp_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            rgb(EditorPalette::IMPORT_BOX_HOVER)
        } else {
            rgb(EditorPalette::IMPORT_BOX_BG)
        };
        ui.painter().rect_filled(import_rect, CornerRadius::same(8), imp_bg);

        let imp_label = "Import";
        let imp_tw = cleartype_text.measure_width(
            ui,
            imp_label,
            13.0,
            CtWeight::SemiBold,
            rgb(EditorPalette::TEXT_PRIMARY),
            imp_bg,
        );
        let row_w = 18.0 + 8.0 + imp_tw;
        let row_cy = (import_rect.center().y - 10.0).round();
        let circle_center = Pos2::new((import_rect.center().x - row_w * 0.5 + 9.0).round(), row_cy);
        ui.painter()
            .circle_filled(circle_center, 9.0, rgb(EditorPalette::BRAND_CYAN));
        ui.painter().image(
            editor_icons.import_plus.id(),
            Rect::from_center_size(circle_center, Vec2::splat(16.0)),
            uv,
            Color32::WHITE,
        );
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new((circle_center.x + 9.0 + 8.0).round(), row_cy),
            imp_label,
            13.0,
            CtWeight::SemiBold,
            rgb(EditorPalette::TEXT_PRIMARY),
            imp_bg,
        );
        let sub_y = (row_cy + 22.0).round();
        if is_subprojects {
            let prefix = "Import subprojects (compound clips). ";
            let link = "Learn more";
            let muted_fg = rgb(EditorPalette::TEXT_MUTED);
            let cyan_fg = rgb(EditorPalette::BRAND_CYAN);
            let pw = cleartype_text.measure_width(ui, prefix, 10.5, CtWeight::Regular, muted_fg, imp_bg);
            let lw = cleartype_text.measure_width(ui, link, 10.5, CtWeight::Regular, cyan_fg, imp_bg);
            let start_x = (import_rect.center().x - (pw + lw) * 0.5).round();
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(start_x, sub_y),
                prefix,
                10.5,
                CtWeight::Regular,
                muted_fg,
                imp_bg,
            );
            let link_rect = Rect::from_min_size(
                Pos2::new((start_x + pw).round(), (sub_y - 8.0).round()),
                Vec2::new(lw, 16.0),
            );
            let link_resp = ui.interact(link_rect, egui::Id::NULL.with("ed_subproj_learn"), Sense::click());
            if link_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new((start_x + pw).round(), sub_y),
                link,
                10.5,
                CtWeight::Regular,
                cyan_fg,
                imp_bg,
            );
            if link_resp.clicked() {
                ui_state.show_toast("Subprojects let you nest reusable compound clips", now);
            } else if imp_resp.clicked() {
                ui_state.show_toast("Subproject importer ready — select a draft to import", now);
            }
        } else {
            cleartype_text.paint_center_w(
                ui,
                Pos2::new(import_rect.center().x.round(), sub_y),
                "Drag and drop XML, FCPXML, AAF files here",
                10.5,
                CtWeight::Regular,
                rgb(EditorPalette::TEXT_MUTED),
                imp_bg,
            );
            if imp_resp.clicked() {
                ui_state.show_toast("Timeline importer ready — drag XML, FCPXML, or AAF files", now);
            }
        }
    } else if state.active_media_tab == MediaMainTab::Media && state.selected_tree_child == MediaTreeChild::Favorites {
        // Top-right filter dropdown button (`[funnel + bars] v`).
        let flt_rect = Rect::from_min_size(
            Pos2::new((inner.max.x - 32.0).round(), (inner.min.y + 4.0).round()),
            Vec2::new(30.0, 22.0),
        );
        let flt_resp = ui.interact(flt_rect, egui::Id::NULL.with("ed_fav_filter"), Sense::click());
        if flt_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if flt_resp.hovered() || ui_state.favorites_filter_open {
            ui.painter().rect_filled(flt_rect, CornerRadius::same(4), Color32::from_rgb(0x3B, 0x3B, 0x3F));
        }
        ui.painter().image(
            editor_icons.filter_funnel_bars.id(),
            Rect::from_min_size(Pos2::new(flt_rect.min.x + 3.0, flt_rect.center().y - 8.0), Vec2::splat(16.0)),
            uv,
            Color32::WHITE,
        );
        let flt_arrow_tex = if ui_state.favorites_filter_open {
            editor_icons.menu_arrow_up.id()
        } else {
            editor_icons.menu_arrow_down.id()
        };
        ui.painter().image(
            flt_arrow_tex,
            Rect::from_min_size(Pos2::new(flt_rect.max.x - 10.0, flt_rect.center().y - 2.5), Vec2::new(7.0, 5.0)),
            uv,
            Color32::from_rgb(0xB4, 0xB4, 0xBC),
        );
        if flt_resp.clicked() {
            ui_state.favorites_filter_open = !ui_state.favorites_filter_open;
        }
        if ui_state.favorites_filter_open {
            let pop_w = 116.0;
            let pop_h = 72.0;
            let pop_pos = Pos2::new((flt_rect.max.x - pop_w).round(), (flt_rect.max.y + 4.0).round());
            let pop_rect = Rect::from_min_size(pop_pos, Vec2::new(pop_w, pop_h));
            let mut close_flt = ui.input(|i| i.key_pressed(egui::Key::Escape));
            egui::Area::new(egui::Id::NULL.with("ed_fav_filter_popup"))
                .order(egui::Order::Tooltip)
                .fixed_pos(pop_pos)
                .interactable(true)
                .show(ui.ctx(), |ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(pop_w, pop_h), Sense::hover());
                    let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
                    paint_lv_menu_surface(ui.painter(), rect, 6);
                    for (idx, (label, is_comm)) in [("All", false), ("Commercial", true)].into_iter().enumerate() {
                        let row = Rect::from_min_size(
                            Pos2::new(rect.min.x + 4.0, rect.min.y + 8.0 + (idx as f32) * 28.0),
                            Vec2::new(rect.width() - 8.0, 28.0),
                        );
                        let resp = ui.interact(row, egui::Id::NULL.with(("ed_fav_flt_opt", idx)), Sense::click());
                        let rbg = if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                            ui.painter().rect_filled(row, CornerRadius::same(4), h);
                            h
                        } else {
                            menu_bg
                        };
                        if ui_state.favorites_filter_commercial == is_comm {
                            ui.painter().image(
                                editor_icons.menu_check_cyan.id(),
                                Rect::from_min_size(
                                    Pos2::new(rect.min.x + 4.0, (row.center().y - 14.0).round()),
                                    Vec2::splat(28.0),
                                ),
                                uv,
                                Color32::WHITE,
                            );
                        }
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new((row.min.x + 30.0).round(), row.center().y.round()),
                            label,
                            11.5,
                            CtWeight::Regular,
                            rgb(EditorPalette::TEXT_PRIMARY),
                            rbg,
                        );
                        if resp.clicked() {
                            ui_state.favorites_filter_commercial = is_comm;
                            close_flt = true;
                        }
                    }
                });
            let click_away = ui.input(|i| {
                i.pointer.primary_pressed()
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|p| !pop_rect.contains(p) && !flt_rect.contains(p))
            });
            if close_flt || click_away {
                ui_state.favorites_filter_open = false;
            }
        }

        // Centered empty state: star tray icon + `"Your favorite items will appear here. Go to Library"`.
        let cy = (inner.center().y + 12.0).round();
        ui.painter().image(
            editor_icons.favorites_empty_box.id(),
            Rect::from_center_size(Pos2::new(inner.center().x.round(), (cy - 22.0).round()), Vec2::new(36.0, 30.0)),
            uv,
            Color32::WHITE,
        );
        let prefix = "Your favorite items will appear here. ";
        let link = "Go to Library";
        let muted_fg = rgb(EditorPalette::TEXT_MUTED);
        let cyan_fg = rgb(EditorPalette::BRAND_CYAN);
        let pw = cleartype_text.measure_width(ui, prefix, 11.0, CtWeight::Regular, muted_fg, panel_bg);
        let lw = cleartype_text.measure_width(ui, link, 11.0, CtWeight::Regular, cyan_fg, panel_bg);
        let start_x = (inner.center().x - (pw + lw) * 0.5).round();
        let text_y = (cy + 14.0).round();
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(start_x, text_y),
            prefix,
            11.0,
            CtWeight::Regular,
            muted_fg,
            panel_bg,
        );
        let link_rect = Rect::from_min_size(
            Pos2::new((start_x + pw).round(), (text_y - 8.0).round()),
            Vec2::new(lw, 16.0),
        );
        let link_resp = ui.interact(link_rect, egui::Id::NULL.with("ed_fav_go_lib"), Sense::click());
        if link_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new((start_x + pw).round(), text_y),
            link,
            11.0,
            CtWeight::Regular,
            cyan_fg,
            panel_bg,
        );
        if link_resp.clicked() {
            if !state.is_group_expanded(MediaTreeGroup::Library) {
                state.toggle_group(MediaTreeGroup::Library);
            }
            state.selected_tree_child = MediaTreeChild::Trending;
        }
    } else if state.active_media_tab == MediaMainTab::Media && state.selected_tree_child == MediaTreeChild::Presets {
        let cy = (inner.center().y - 6.0).round();
        ui.painter().image(
            editor_icons.presets_empty_icon.id(),
            Rect::from_center_size(Pos2::new(inner.center().x.round(), (cy - 22.0).round()), Vec2::splat(32.0)),
            uv,
            Color32::WHITE,
        );
        let line1 = "Save your frequently used clips as presets for";
        let line2 = "quick use.";
        let link = "Learn how";
        let muted_fg = rgb(EditorPalette::TEXT_MUTED);
        let cyan_fg = rgb(EditorPalette::BRAND_CYAN);
        let l1_w = cleartype_text.measure_width(ui, line1, 11.0, CtWeight::Regular, muted_fg, panel_bg);
        let link_w = cleartype_text.measure_width(ui, link, 11.0, CtWeight::Regular, cyan_fg, panel_bg);
        let block_w = l1_w.min((inner.width() - 24.0).max(180.0));
        let start_x = (inner.center().x - block_w * 0.5).round();
        let y1 = (cy + 14.0).round();
        let y2 = (y1 + 16.0).round();
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(start_x, y1),
            line1,
            11.0,
            CtWeight::Regular,
            muted_fg,
            panel_bg,
        );
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(start_x, y2),
            line2,
            11.0,
            CtWeight::Regular,
            muted_fg,
            panel_bg,
        );
        let link_x = (start_x + block_w - link_w).round();
        let link_rect = Rect::from_min_size(
            Pos2::new(link_x, (y2 - 8.0).round()),
            Vec2::new(link_w, 16.0),
        );
        let link_resp = ui.interact(link_rect, egui::Id::NULL.with("ed_presets_learn"), Sense::click());
        if link_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(link_x, y2),
            link,
            11.0,
            CtWeight::Regular,
            cyan_fg,
            panel_bg,
        );
        if link_resp.clicked() {
            ui_state.show_toast("Right-click a timeline clip and choose Create preset", now);
        }
    } else if state.active_media_tab == MediaMainTab::Media && state.selected_tree_child == MediaTreeChild::BrandAssets {
        // Header row: space name on left + refresh & settings icons on right.
        let hdr_y = (inner.min.y + 12.0).round();
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(inner.min.x, hdr_y),
            "doa ibu778 ruang",
            11.5,
            CtWeight::Regular,
            rgb(EditorPalette::TEXT_PRIMARY),
            panel_bg,
        );
        let set_rect = Rect::from_center_size(Pos2::new((inner.max.x - 10.0).round(), hdr_y), Vec2::splat(22.0));
        let sep_x = (set_rect.min.x - 6.0).round();
        let ref_rect = Rect::from_center_size(Pos2::new((sep_x - 16.0).round(), hdr_y), Vec2::splat(22.0));
        ui.painter().vline(sep_x, (hdr_y - 6.0)..=(hdr_y + 6.0), Stroke::new(1.0, Color32::from_rgb(0x3B, 0x3B, 0x3F)));

        let ref_resp = ui.interact(ref_rect, egui::Id::NULL.with("ed_brand_refresh"), Sense::click());
        if ref_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            ui.painter().rect_filled(ref_rect, CornerRadius::same(4), Color32::from_rgb(0x2E, 0x2E, 0x32));
        }
        ui.painter().image(editor_icons.brand_refresh.id(), Rect::from_center_size(ref_rect.center(), Vec2::splat(16.0)), uv, Color32::WHITE);
        if ref_resp.clicked() {
            ui_state.show_toast("Brand assets synced", now);
        }

        let set_resp = ui.interact(set_rect, egui::Id::NULL.with("ed_brand_settings"), Sense::click());
        if set_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            ui.painter().rect_filled(set_rect, CornerRadius::same(4), Color32::from_rgb(0x2E, 0x2E, 0x32));
        }
        ui.painter().image(editor_icons.brand_settings.id(), Rect::from_center_size(set_rect.center(), Vec2::splat(16.0)), uv, Color32::WHITE);
        if set_resp.clicked() {
            ui_state.show_toast("Brand kit settings ready", now);
        }

        // Centered empty state: brand tag icon + 2-line message.
        let cy = (inner.center().y + 12.0).round();
        ui.painter().image(
            editor_icons.brand_assets_empty_icon.id(),
            Rect::from_center_size(Pos2::new(inner.center().x.round(), (cy - 22.0).round()), Vec2::new(36.0, 32.0)),
            uv,
            Color32::WHITE,
        );
        let line1 = "Your brand assets will appear here. Upload media in Brand";
        let line2 = "kit.";
        let muted_fg = rgb(EditorPalette::TEXT_MUTED);
        let l1_w = cleartype_text.measure_width(ui, line1, 11.0, CtWeight::Regular, muted_fg, panel_bg);
        let block_w = l1_w.min((inner.width() - 24.0).max(180.0));
        let start_x = (inner.center().x - block_w * 0.5).round();
        let y1 = (cy + 14.0).round();
        let y2 = (y1 + 16.0).round();
        cleartype_text.paint_left_center_w(ui, Pos2::new(start_x, y1), line1, 11.0, CtWeight::Regular, muted_fg, panel_bg);
        cleartype_text.paint_left_center_w(ui, Pos2::new(start_x, y2), line2, 11.0, CtWeight::Regular, muted_fg, panel_bg);
    } else if state.active_media_tab == MediaMainTab::Media && state.selected_tree_child == MediaTreeChild::DreaminaAssets {
        let box_h = (inner.height() * 0.58).clamp(118.0, 156.0).round();
        let dreamina_rect = Rect::from_min_size(inner.min, Vec2::new(inner.width(), box_h.min(inner.height())));
        let resp = ui.interact(dreamina_rect, egui::Id::NULL.with("ed_dreamina_sync_box"), Sense::click());
        let box_bg = if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            Color32::from_rgb(0x40, 0x40, 0x42)
        } else {
            Color32::from_rgb(0x38, 0x38, 0x38)
        };
        ui.painter().rect_filled(dreamina_rect, CornerRadius::same(8), box_bg);
        paint_dashed_rounded_rect(
            ui.painter(),
            dreamina_rect.shrink(0.5),
            7.5,
            1.0,
            Color32::from_rgb(0x4E, 0x4E, 0x52),
            1.0,
            3.0,
        );

        let label = "Sync from Dreamina";
        let tw = cleartype_text.measure_width(
            ui,
            label,
            12.5,
            CtWeight::Regular,
            rgb(EditorPalette::TEXT_PRIMARY),
            box_bg,
        );
        let row_w = 18.0 + 7.0 + tw;
        let row_cy = (dreamina_rect.center().y - 10.0).round();
        let circle_center = Pos2::new((dreamina_rect.center().x - row_w * 0.5 + 9.0).round(), row_cy);
        ui.painter().circle_filled(circle_center, 9.0, rgb(EditorPalette::BRAND_CYAN));
        ui.painter().image(
            editor_icons.import_plus.id(),
            Rect::from_center_size(circle_center, Vec2::splat(15.0)),
            uv,
            Color32::WHITE,
        );
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new((circle_center.x + 9.0 + 7.0).round(), row_cy),
            label,
            12.5,
            CtWeight::Regular,
            rgb(EditorPalette::TEXT_PRIMARY),
            box_bg,
        );
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(dreamina_rect.center().x.round(), (row_cy + 21.0).round()),
            "You can sync assets from your same account.",
            10.5,
            CtWeight::Regular,
            rgb(EditorPalette::TEXT_MUTED),
            box_bg,
        );
        if resp.clicked() {
            ui_state.show_toast("Syncing assets from Dreamina...", now);
        }
    } else {
        // Clean empty state when switching to Audio / Text / Stickers / Effects / Subprojects.
        let heading = format!(
            "{} · {}",
            state.active_media_tab.label(),
            state.selected_tree_child.label()
        );
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(inner.center().x.round(), (inner.center().y - 8.0).round()),
            &heading,
            12.5,
            CtWeight::SemiBold,
            rgb(EditorPalette::TEXT_SECONDARY),
            panel_bg,
        );
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(inner.center().x.round(), (inner.center().y + 12.0).round()),
            "No items in this category yet",
            11.0,
            CtWeight::Regular,
            rgb(EditorPalette::TEXT_MUTED),
            panel_bg,
        );
    }
}

/// Panel 2: Top-Center `Details` Inspector (`PanelSettingCommonView.qml` + `ProjectConfigView.qml`).
fn show_details_panel(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let (header_rect, body_rect) =
        paint_panel_shell(ui.painter(), rect, EditorLayoutMetrics::PANEL_HEADER_HEIGHT);

    // Header tab: cyan `"Details"` (`VESettingPanelMainTabControl.qml`: `SubtitleSemibold12`, `Brand_Primary_Default`).
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((header_rect.min.x + 12.0).round(), header_rect.center().y.round()),
        "Details",
        12.0,
        CtWeight::SemiBold,
        rgb(EditorPalette::BRAND_CYAN),
        rgb(EditorPalette::PANEL_HEADER_BG),
    );

    show_details_body(ui, body_rect, state, ui_state, editor_icons, cleartype_text);
}

/// Shared scrollable project metadata body + `Modify` footer (`ProjectConfigView.qml`),
/// used by both the empty-timeline `Details` panel and the `Project | Details` inspector tab.
fn show_details_body(
    ui: &mut egui::Ui,
    body_rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let r = EditorLayoutMetrics::PANEL_RADIUS;

    // Bottom footer (`ProjectConfigView.qml`: `controlItem.height: 36`, `Fill_Background_Level4`, bottom `r=8`).
    let footer_h = EditorLayoutMetrics::DETAILS_FOOTER_HEIGHT;
    let footer_rect = Rect::from_min_max(
        Pos2::new(body_rect.min.x, (body_rect.max.y - footer_h).max(body_rect.min.y)),
        body_rect.max,
    );
    let list_rect = Rect::from_min_max(body_rect.min, Pos2::new(body_rect.max.x, footer_rect.min.y));

    ui.painter().rect_filled(
        footer_rect,
        CornerRadius { nw: 0, ne: 0, sw: r, se: r },
        rgb(EditorPalette::PANEL_HEADER_BG),
    );

    // `Modify` button (`width: 72`, `height: 22`, `rightMargin: 12`, `VETextButton_secondary1`).
    let mod_rect = Rect::from_min_size(
        Pos2::new((footer_rect.max.x - 12.0 - 72.0).round(), (footer_rect.center().y - 11.0).round()),
        Vec2::new(72.0, 22.0),
    );
    let mod_resp = ui.interact(mod_rect, egui::Id::NULL.with("ed_details_modify"), Sense::click());
    let mod_bg = if mod_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        rgb(EditorPalette::MODIFY_BTN_HOVER)
    } else {
        rgb(EditorPalette::MODIFY_BTN_BG)
    };
    ui.painter().rect_filled(mod_rect, CornerRadius::same(4), mod_bg);
    cleartype_text.paint_center_w(
        ui,
        mod_rect.center().round(),
        "Modify",
        11.5,
        CtWeight::SemiBold,
        rgb(EditorPalette::TEXT_PRIMARY),
        mod_bg,
    );
    if mod_resp.clicked() {
        ui_state.modify_dialog_open = true;
    }

    // Scrollable project metadata key-value rows (`ProjectConfigView.qml`: firstColumnWidth 132, hmargin 12, vmargin 16, vSpacing 16).
    let full_path = state.details.full_path();
    let label_col_w = 132.0_f32.min((list_rect.width() * 0.38).max(96.0)).round();
    let val_x = (list_rect.min.x + 12.0 + label_col_w + 8.0).round();
    let val_max_w = (list_rect.max.x - 12.0 - val_x).max(60.0);
    let path_lines = wrap_text_lines(
        ui,
        cleartype_text,
        &full_path,
        11.5,
        val_max_w,
        rgb(EditorPalette::TEXT_SECONDARY),
        rgb(EditorPalette::PANEL_BG),
    );
    let total_rows_h = 16.0
        + 16.0 + 16.0 // Name
        + (path_lines.len().max(1) as f32 * 15.0) + 16.0 // Path
        + 16.0 + 16.0 // Imported media
        + 16.0 + 16.0 // Arrange layers
        + 16.0 + 16.0 // Proxy
        + 1.0 + 16.0  // Separator
        + 16.0 + 16.0 // Aspect ratio
        + 16.0 + 16.0 // Resolution
        + 16.0 + 8.0; // Frame rate

    let max_scroll = (total_rows_h - list_rect.height()).max(0.0);
    if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| list_rect.contains(p))) {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.1 {
            ui_state.details_scroll_y = (ui_state.details_scroll_y - dy).clamp(0.0, max_scroll);
        }
    } else {
        ui_state.details_scroll_y = ui_state.details_scroll_y.clamp(0.0, max_scroll);
    }

    let bg = rgb(EditorPalette::PANEL_BG);
    let key_fg = rgb(EditorPalette::TEXT_MUTED);
    let val_fg = rgb(EditorPalette::TEXT_SECONDARY);
    let left_x = (list_rect.min.x + 12.0).round();

    ui.scope_builder(egui::UiBuilder::new().max_rect(list_rect), |ui| {
        ui.set_clip_rect(list_rect);
        let mut y = (list_rect.min.y + 16.0 - ui_state.details_scroll_y).round();

        // Helper for single-line detail row with optional `?` tooltip icon.
        let paint_row = |ui: &mut egui::Ui,
                         ct: &mut ClearTypeTextCache,
                         key: &str,
                         val: &str,
                         help_tip: Option<&str>,
                         y: &mut f32| {
            let cy = (*y + 8.0).round();
            ct.paint_left_center_w(
                ui,
                Pos2::new(left_x, cy),
                key,
                11.5,
                CtWeight::Regular,
                key_fg,
                bg,
            );
            if let Some(tip) = help_tip {
                let kw = ct.measure_width(ui, key, 11.5, CtWeight::Regular, key_fg, bg);
                let icon_rect = Rect::from_min_size(
                    Pos2::new((left_x + kw + 5.0).round(), (cy - 5.0).round()),
                    Vec2::splat(10.0),
                );
                ui.painter()
                    .image(editor_icons.help_tip.id(), icon_rect, uv, Color32::WHITE);
                let hit = icon_rect.intersect(list_rect);
                if hit.is_positive() {
                    let resp = ui.interact(hit, egui::Id::NULL.with(("ed_det_tip", key)), Sense::hover());
                    if resp.hovered() {
                        paint_instant_lv_tooltip(
                            ui,
                            Pos2::new(icon_rect.center().x, icon_rect.max.y - 2.0),
                            ui.ctx().content_rect(),
                            tip,
                            ct,
                        );
                    }
                }
            }
            ct.paint_left_center_w(
                ui,
                Pos2::new(val_x, cy),
                val,
                11.5,
                CtWeight::Regular,
                val_fg,
                bg,
            );
            *y += 32.0;
        };

        paint_row(ui, cleartype_text, "Name:", &state.details.name, None, &mut y);

        // Multi-line wrapped `Path:` row.
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(left_x, (y + 8.0).round()),
            "Path:",
            11.5,
            CtWeight::Regular,
            key_fg,
            bg,
        );
        for (li, line) in path_lines.iter().enumerate() {
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(val_x, (y + 8.0 + (li as f32) * 15.0).round()),
                line,
                11.5,
                CtWeight::Regular,
                val_fg,
                bg,
            );
        }
        y += (path_lines.len().max(1) as f32) * 15.0 + 17.0;

        paint_row(ui, cleartype_text, "Imported media:", &state.details.imported_media, None, &mut y);
        paint_row(
            ui,
            cleartype_text,
            "Arrange layers",
            state.details.arrange_layers_label(),
            Some("Layers can be reordered in every new project by default."),
            &mut y,
        );
        paint_row(
            ui,
            cleartype_text,
            "Proxy:",
            state.details.proxy_label(),
            Some("Turn on proxy mode to improve editing fluidity without\naffecting the final exported video quality"),
            &mut y,
        );

        // `LVColor.Line_Level2` 1px separator (`ProjectConfigView.qml` line 105).
        ui.painter().rect_filled(
            Rect::from_min_size(
                Pos2::new(left_x, (y - 4.0).round()),
                Vec2::new((list_rect.width() - 24.0).max(10.0), 1.0),
            ),
            CornerRadius::ZERO,
            rgb(EditorPalette::DIVIDER_LINE),
        );
        y += 13.0;

        paint_row(ui, cleartype_text, "Aspect ratio:", &state.details.aspect_ratio, None, &mut y);
        paint_row(ui, cleartype_text, "Resolution:", &state.details.resolution, None, &mut y);
        paint_row(ui, cleartype_text, "Frame rate:", &state.details.frame_rate, None, &mut y);
    });
}

/// Panel 3: Bottom-Left+Center Timeline (`MainTimeLine.qml` + `MainTimeLineToolBar.qml`).
fn show_timeline_panel(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let r = EditorLayoutMetrics::PANEL_RADIUS;
    let panel_bg = rgb(EditorPalette::PANEL_BG);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let now = ui.input(|i| i.time);

    ui.painter().rect_filled(rect, CornerRadius::same(r), panel_bg);

    // --- 3A. Top 32px Timeline Toolbar (`MainTimeLineToolBar.qml`) ---
    let tb_h = EditorLayoutMetrics::TIMELINE_TOOLBAR_HEIGHT;
    let tb_rect = Rect::from_min_size(rect.min, Vec2::new(rect.width(), tb_h));
    ui.painter().rect_filled(
        tb_rect,
        CornerRadius { nw: r, ne: r, sw: 0, se: 0 },
        panel_bg,
    );
    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new(tb_rect.min.x, (tb_rect.max.y - 1.0).round()),
            Vec2::new(tb_rect.width(), 1.0),
        ),
        CornerRadius::ZERO,
        Color32::from_rgb(0x1E, 0x1E, 0x1F),
    );

    // Pre-compute exact right-toolbar and left-toolbar geometry (`MainTimeLineToolBar.qml`:
    // `toolHeaderButtons` `leftMargin: 4, spacing: 8`, `leftTabBar` `leftMargin: 8` + `spacing: 12`,
    // `leftSwitchBtn` `32×32`, and `toolRightButtons` `spacing: 12, rightMargin: 4`).
    let right_tb = compute_timeline_right_toolbar_layout(tb_rect);
    let left_tb = compute_timeline_left_toolbar_layout(
        tb_rect,
        right_tb.voiceover.min.x,
        ui_state.timeline_left_scrolled,
    );

    // Keyboard shortcuts for the Timeline select-mode `IconComboBox` (`A`, `B`, `[`, `]`)
    // when no text input has keyboard focus.
    if !ui_state.editing_title
        && !ui_state.modify_dialog_open
        && !ui_state.shortcuts_dialog_open
        && !ui.ctx().egui_wants_keyboard_input()
    {
        ui.input(|i| {
            if !i.modifiers.ctrl && !i.modifiers.alt && !i.modifiers.command {
                if i.key_pressed(egui::Key::A) {
                    state.timeline.select_tool = TimelineSelectTool::Select;
                } else if i.key_pressed(egui::Key::B) {
                    state.timeline.select_tool = TimelineSelectTool::Split;
                } else if i.key_pressed(egui::Key::OpenBracket) {
                    state.timeline.select_tool = TimelineSelectTool::SelectLeftward;
                } else if i.key_pressed(egui::Key::CloseBracket) {
                    state.timeline.select_tool = TimelineSelectTool::SelectRightward;
                }
            }
        });
    }

    let mut tl_hovered_tip: Option<(Pos2, &'static str)> = None;

    // --- Left Header Buttons (`MainTimeLineToolBar.qml` `toolHeaderButtons`: `leftMargin: 4, spacing: 8`) ---
    // 1. Add timeline (`+`, `addTimeline.svg`, native 24×24).
    let add_resp = ui.interact(left_tb.add_btn, egui::Id::NULL.with("tl_add"), Sense::click());
    if add_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        ui.painter().rect_filled(
            left_tb.add_btn,
            CornerRadius::same(4),
            Color32::from_rgb(0x3B, 0x3B, 0x3B),
        );
    }
    ui.painter().image(editor_icons.tl_add.id(), left_tb.add_btn, uv, Color32::WHITE);
    if add_resp.hovered() {
        tl_hovered_tip = Some((Pos2::new(left_tb.add_btn.center().x, left_tb.add_btn.max.y - 8.0), "New timeline"));
    }
    if add_resp.clicked() {
        ui_state.show_toast("Main timeline active", now);
    }

    // 2. Vertical separator (`1×16`, vertically centered, `#3B3B3B`).
    ui.painter().rect_filled(
        left_tb.sep_1,
        CornerRadius::ZERO,
        Color32::from_rgb(0x3B, 0x3B, 0x3B),
    );

    // 3. `IconComboBox` (`statusSwitchBtn`, `44×24`, active tool `24×24` + `new_color_table_downPull/upPull.svg` `14×8`).
    let sel_rect = left_tb.select_combo;
    let sel_resp = ui.interact(sel_rect, egui::Id::NULL.with("tl_select_mode"), Sense::click());
    if sel_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let active_tool_tex = select_tool_icon(editor_icons, state.timeline.select_tool);
    let combo_icon_rect = Rect::from_min_size(sel_rect.min, Vec2::splat(24.0));
    ui.painter().image(active_tool_tex.id(), combo_icon_rect, uv, Color32::WHITE);
    let (combo_arrow_tex, arrow_y_off) = if ui_state.select_tool_menu_open {
        (&editor_icons.tl_combo_arrow_up, 9.0)
    } else {
        (&editor_icons.tl_combo_arrow_down, 10.0)
    };
    let combo_arrow_rect = Rect::from_min_size(
        Pos2::new((sel_rect.max.x - 2.0 - 14.0).round(), (sel_rect.min.y + arrow_y_off).round()),
        Vec2::new(14.0, 8.0),
    );
    ui.painter().image(combo_arrow_tex.id(), combo_arrow_rect, uv, Color32::WHITE);
    if sel_resp.hovered() && !ui_state.select_tool_menu_open {
        tl_hovered_tip = Some((
            Pos2::new(sel_rect.center().x, sel_rect.max.y - 8.0),
            "Select or split",
        ));
    }
    if sel_resp.clicked() {
        ui_state.select_tool_menu_open = !ui_state.select_tool_menu_open;
        if ui_state.select_tool_menu_open {
            ui_state.select_tool_highlight_idx = TimelineSelectTool::ALL
                .iter()
                .position(|&t| t == state.timeline.select_tool)
                .unwrap_or(0);
        }
        ui_state.linkage_menu_open = false;
        ui_state.preview_axis_menu_open = false;
    }

    // 4. Second vertical separator (`seqLine`, `1×16`, vertically centered, `#3B3B3B`).
    ui.painter().rect_filled(
        left_tb.sep_2,
        CornerRadius::ZERO,
        Color32::from_rgb(0x3B, 0x3B, 0x3B),
    );

    // --- Scrollable `leftTabBar` (`MainTimeLineToolBar.qml` L298-377: `spacing: 12`, 9 native 24×24 tools) ---
    let has_sel_clip = state
        .selected_timeline_clip()
        .is_some_and(|c| !state.is_track_locked(c.track_index));
    let can_redo = !state.timeline_redo_stack.is_empty();
    let left_tools: [(&str, &egui::TextureHandle, bool, &str, &str); 9] = [
        ("tl_undo", &editor_icons.tl_undo, true, "Undo(Ctrl+Z)", ""),
        ("tl_redo", &editor_icons.tl_redo, can_redo, "Redo(Ctrl+Shift+Z)", ""),
        ("tl_split", &editor_icons.tl_split, has_sel_clip, "Split(Ctrl+B)", ""),
        ("tl_del_l", &editor_icons.tl_delete_left, has_sel_clip, "Delete left(Q)", ""),
        ("tl_del_r", &editor_icons.tl_delete_right, has_sel_clip, "Delete right(W)", ""),
        ("tl_delete", &editor_icons.tl_delete, true, "Delete(D)", ""),
        ("tl_marker", &editor_icons.tl_marker, true, "Add marker(M)", "Marker added at playhead"),
        ("tl_video_expand", &editor_icons.tl_video_expand, true, "AI extend\nDrag to extend your clip from either\nend.", "AI extend ready"),
        ("tl_ai_smart_edit", &editor_icons.tl_ai_smart_edit, true, "AI edit\nEdit images and videos just by\ndescribing what you want", "AI edit ready"),
    ];
    let disabled_bg = Color32::from_rgb(0x27, 0x27, 0x28);
    let disabled_tint = Color32::from_rgba_unmultiplied(255, 255, 255, 72);
    let left_clip_painter = ui.painter().with_clip_rect(left_tb.viewport);
    let mut tool_clicked: Option<&str> = None;
    for (idx, (id, tex, enabled, tip, toast)) in left_tools.into_iter().enumerate() {
        let brect = left_tb.item_rects[idx];
        let hit = brect.intersect(left_tb.viewport);
        if !hit.is_positive() {
            continue;
        }
        if enabled {
            let resp = ui.interact(hit, egui::Id::NULL.with(id), Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                left_clip_painter.rect_filled(
                    brect,
                    CornerRadius::same(4),
                    Color32::from_rgb(0x3B, 0x3B, 0x3B),
                );
            }
            left_clip_painter.image(tex.id(), brect, uv, Color32::WHITE);
            if resp.hovered() && !tip.is_empty() {
                let ax = if tip.contains('\n') { brect.min.x } else { brect.center().x };
                tl_hovered_tip = Some((Pos2::new(ax, brect.max.y - 8.0), tip));
            }
            if resp.clicked() && !toast.is_empty() {
                ui_state.show_toast(toast, now);
            } else if resp.clicked() {
                tool_clicked = Some(id);
            }
        } else {
            // Disabled toolbar command (`MainTimeLineToolBarBtn.qml`: subtle `#272728` tile + muted glyph).
            left_clip_painter.rect_filled(brect, CornerRadius::same(4), disabled_bg);
            left_clip_painter.image(tex.id(), brect, uv, disabled_tint);
            let resp = ui.interact(hit, egui::Id::NULL.with(id), Sense::hover());
            if resp.hovered() && !tip.is_empty() {
                let ax = if tip.contains('\n') { brect.min.x } else { brect.center().x };
                tl_hovered_tip = Some((Pos2::new(ax, brect.max.y - 8.0), tip));
            }
        }
    }

    if let Some(tool) = tool_clicked {
        let edited = match tool {
            "tl_undo" => {
                let ok = state.undo_timeline();
                if !ok {
                    ui_state.show_toast("Nothing to undo", now);
                }
                ok
            }
            "tl_redo" => state.redo_timeline(),
            "tl_split" => state.split_selected_timeline_clip(),
            "tl_del_l" | "tl_del_r" => delete_side_of_playhead(state, tool == "tl_del_l"),
            "tl_delete" => {
                let sel_locked = state
                    .selected_timeline_clip()
                    .is_some_and(|c| state.is_track_locked(c.track_index));
                let ok = !sel_locked && state.delete_selected_timeline_clip();
                if !ok {
                    ui_state.show_toast("Select a clip to delete", now);
                }
                ok
            }
            _ => false,
        };
        if edited {
            ui_state.reset_player_cache();
        }
    }

    // --- Scroll toggle pill (`leftSwitchBtn`, `MainTimeLineToolBar.qml` L745-785: `32×32`, `24×24` `<` / `>`) ---
    if let Some(sw_rect) = left_tb.switch_btn {
        let sw_resp = ui.interact(sw_rect, egui::Id::NULL.with("tl_left_switch"), Sense::click());
        let sw_tint = if sw_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            Color32::WHITE
        } else {
            Color32::from_rgb(0xEB, 0xEB, 0xEB)
        };
        let sw_tex = if ui_state.timeline_left_scrolled {
            &editor_icons.tl_scroll_right
        } else {
            &editor_icons.tl_scroll_left
        };
        let sw_icon_rect = Rect::from_center_size(sw_rect.center().round(), Vec2::splat(24.0));
        ui.painter().image(sw_tex.id(), sw_icon_rect, uv, sw_tint);
        if sw_resp.clicked() {
            ui_state.timeline_left_scrolled = !ui_state.timeline_left_scrolled;
        }
    } else if ui_state.timeline_left_scrolled {
        ui_state.timeline_left_scrolled = false;
    }

    // --- Right Toolbar (`MainTimeLineToolBar.qml` `toolRightButtons`, `spacing: 12`, `rightMargin: 4`) ---
    // Native 24×24 icon button helper matching `MainTimeLineToolBarBtn.qml` (`radius: 4`, hover `#3B3B3B`).
    let mut draw_right_btn = |ui: &mut egui::Ui,
                              id: &str,
                              brect: Rect,
                              tex: &egui::TextureHandle,
                              checked: bool,
                              tip: &'static str| -> egui::Response {
        let resp = ui.interact(brect, egui::Id::NULL.with(id), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            if !checked {
                ui.painter().rect_filled(
                    brect,
                    CornerRadius::same(4),
                    Color32::from_rgb(0x3B, 0x3B, 0x3B),
                );
            }
        }
        ui.painter().image(tex.id(), brect, uv, Color32::WHITE);
        if resp.hovered() && checked {
            ui.painter().rect_filled(
                brect,
                CornerRadius::same(4),
                Color32::from_rgba_unmultiplied(255, 255, 255, 14),
            );
        }
        if resp.hovered() && !tip.is_empty() {
            tl_hovered_tip = Some((Pos2::new(brect.center().x, brect.max.y - 8.0), tip));
        }
        resp
    };

    // 1. Voiceover microphone (`audioRecord`, `voiceover.svg`, 24×24).
    if draw_right_btn(
        ui,
        "tl_voiceover",
        right_tb.voiceover,
        &editor_icons.tl_voiceover,
        false,
        "Voiceover",
    )
    .clicked()
    {
        ui_state.show_toast("Voiceover recorder ready", now);
    }

    // 2. Top-anchored vertical separator (`MainTimeLineToolBar.qml` L957-962: `1×16`, `#3B3B3B`, y = 0).
    ui.painter().rect_filled(
        right_tb.sep_left,
        CornerRadius::ZERO,
        Color32::from_rgb(0x3B, 0x3B, 0x3B),
    );

    // 3. Main track magnet (`mainTrackAdsorb`, `24×24`, cyan `#00C1CD` on `#1B1B1C` when ON).
    let mag_tex = if state.timeline.main_track_magnet {
        &editor_icons.tl_magnet_on
    } else {
        &editor_icons.tl_magnet_off
    };
    let mag_tip = if state.timeline.main_track_magnet {
        "Turn off main track magnet(P)"
    } else {
        "Turn on main track magnet(P)"
    };
    if draw_right_btn(
        ui,
        "tl_magnet",
        right_tb.magnet,
        mag_tex,
        state.timeline.main_track_magnet,
        mag_tip,
    )
    .clicked()
    {
        state.timeline.main_track_magnet = !state.timeline.main_track_magnet;
    }

    // 4. Auto snapping (`adsorb`, `24×24`, cyan `#00C1CD` on `#1B1B1C` when ON).
    let snap_tex = if state.timeline.auto_snapping {
        &editor_icons.tl_snap_on
    } else {
        &editor_icons.tl_snap_off
    };
    let snap_tip = if state.timeline.auto_snapping {
        "Turn off auto snapping(N)"
    } else {
        "Turn on auto snapping(N)"
    };
    if draw_right_btn(
        ui,
        "tl_snap",
        right_tb.snapping,
        snap_tex,
        state.timeline.auto_snapping,
        snap_tip,
    )
    .clicked()
    {
        state.timeline.auto_snapping = !state.timeline.auto_snapping;
    }

    // 5. Linkage split button (`VEAnimSwitchMenuButton.qml`: `24×24` + `1px #262626` gap + `13×24` `#141414` chevron cap).
    let link_tip = if state.timeline.linkage {
        "Turn off linkage(~)"
    } else {
        "Turn on linkage(~)"
    };
    let (link_toggle, link_arrow, link_hov) = paint_timeline_split_switch(
        ui,
        "tl_linkage",
        right_tb.linkage_main,
        right_tb.linkage_arrow,
        state.timeline.linkage,
        ui_state.linkage_menu_open,
        &editor_icons.tl_linkage_on,
        &editor_icons.tl_linkage_off,
        &editor_icons.tl_split_arrow_down,
        &editor_icons.tl_split_arrow_up,
    );
    let mut split_hovered_tip: Option<(Pos2, &'static str)> = None;
    if link_hov {
        split_hovered_tip = Some((Pos2::new(right_tb.linkage_main.center().x, right_tb.linkage_main.max.y - 8.0), link_tip));
    }
    if link_toggle {
        state.timeline.linkage = !state.timeline.linkage;
    }
    if link_arrow {
        ui_state.linkage_menu_open = !ui_state.linkage_menu_open;
        ui_state.preview_axis_menu_open = false;
        ui_state.select_tool_menu_open = false;
    }

    // 6. Preview axis split button (`VEAnimSwitchMenuButton.qml`: `24×24` + `1px` gap + `13×24` chevron cap).
    let prev_tip = if state.timeline.preview_axis {
        "Turn off preview axis(S)"
    } else {
        "Turn on preview axis(S)"
    };
    let (prev_toggle, prev_arrow, prev_hov) = paint_timeline_split_switch(
        ui,
        "tl_preview_axis",
        right_tb.preview_main,
        right_tb.preview_arrow,
        state.timeline.preview_axis,
        ui_state.preview_axis_menu_open,
        &editor_icons.tl_preview_on,
        &editor_icons.tl_preview_off,
        &editor_icons.tl_split_arrow_down,
        &editor_icons.tl_split_arrow_up,
    );
    if prev_hov {
        split_hovered_tip = Some((Pos2::new(right_tb.preview_main.center().x, right_tb.preview_main.max.y - 8.0), prev_tip));
    }
    if prev_toggle {
        state.timeline.preview_axis = !state.timeline.preview_axis;
    }
    if prev_arrow {
        ui_state.preview_axis_menu_open = !ui_state.preview_axis_menu_open;
        ui_state.linkage_menu_open = false;
        ui_state.select_tool_menu_open = false;
    }

    // 7. Second top-anchored vertical separator (`MainTimeLineToolBar.qml` L1125-1129: `1×16`, `#3B3B3B`, y = 0).
    ui.painter().rect_filled(
        right_tb.sep_right,
        CornerRadius::ZERO,
        Color32::from_rgb(0x3B, 0x3B, 0x3B),
    );

    // 8. Zoom to fit timeline (`quicklyAdjustZoomFit`, `/TimeLine/resources/ToolBar/timeline.svg`, 24×24).
    // 9. Zoom out (`-`, `zoom_in.svg`, 24×24), 10. Optional `VESlider`, 11. Zoom in (`+`, `zoom_out.svg`).
    // All zoom inputs (`-`, slider, `+`, `Ctrl+-`/`Ctrl++`, `Ctrl+Wheel`/pinch) anchor to the playhead
    // matching CapCut 9.9 `MainTimeLineCanvasModelImpl::setPixelSize` (`0x182706eb9–0x182706f81`)
    // + `onPixelSizeChanged` (`0x1826a7576–0x1826a761a`).
    let zoom_before_tb = state.timeline.zoom_level;
    let mut did_zoom_fit = false;
    if draw_right_btn(
        ui,
        "tl_zoom_fit",
        right_tb.zoom_fit,
        &editor_icons.tl_zoom_fit,
        false,
        "Zoom to fit timeline(Shift+Z)",
    )
    .clicked()
    {
        state.timeline.zoom_fit();
        ui_state.timeline_scroll_x = 0.0;
        did_zoom_fit = true;
    }

    if draw_right_btn(
        ui,
        "tl_zoom_out",
        right_tb.zoom_out,
        &editor_icons.tl_zoom_out,
        false,
        "Zoom out(Ctrl+-)",
    )
    .clicked()
    {
        state.timeline.zoom_out();
    }

    // 10. Optional `VESlider` (`96px` wide, shown when Timeline width >= 944px matching `MainTimeLineToolBar.qml`).
    if let Some(slider_rect) = right_tb.zoom_slider {
        paint_timeline_zoom_slider(ui, slider_rect, &mut state.timeline.zoom_level);
    }

    // 11. Zoom in (`+`, `zoom_out.svg`, 24×24).
    if draw_right_btn(
        ui,
        "tl_zoom_in",
        right_tb.zoom_in,
        &editor_icons.tl_zoom_in,
        false,
        "Zoom in(Ctrl++)",
    )
    .clicked()
    {
        state.timeline.zoom_in();
    }

    // Keyboard zoom shortcuts (`Ctrl++`/`Ctrl+=`, `Ctrl+-`, `Shift+Z`) when not editing a text input.
    if !ui_state.modify_dialog_open
        && !ui_state.shortcuts_dialog_open
        && !ui.ctx().egui_wants_keyboard_input()
        && !state.timeline_clips.is_empty()
    {
        let (kb_zoom_in, kb_zoom_out, kb_zoom_fit) = ui.input(|i| {
            let cmd = i.modifiers.command || i.modifiers.ctrl;
            let no_alt = !i.modifiers.alt;
            (
                cmd && no_alt && (i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals)),
                cmd && no_alt && i.key_pressed(egui::Key::Minus),
                !cmd && no_alt && i.modifiers.shift && i.key_pressed(egui::Key::Z),
            )
        });
        if kb_zoom_fit {
            state.timeline.zoom_fit();
            ui_state.timeline_scroll_x = 0.0;
            did_zoom_fit = true;
        } else if kb_zoom_in {
            state.timeline.zoom_in();
        } else if kb_zoom_out {
            state.timeline.zoom_out();
        }
    }

    // Toolbar dropdown popups.
    if ui_state.select_tool_menu_open {
        show_select_tool_popup(ui, sel_rect, tb_rect.max.y, state, ui_state, editor_icons, cleartype_text);
    }
    if ui_state.linkage_menu_open {
        let anchor = right_tb.linkage_main.union(right_tb.linkage_arrow);
        show_linkage_menu_popup(ui, anchor, ui_state, cleartype_text, now);
    }
    if ui_state.preview_axis_menu_open {
        let anchor = right_tb.preview_main.union(right_tb.preview_arrow);
        show_preview_axis_menu_popup(
            ui,
            anchor,
            state.timeline.preview_axis,
            ui_state,
            editor_icons,
            cleartype_text,
            now,
        );
    }

    // --- 3B. Track-Header Divider, Empty Dropzone, Playhead Cursor & Bottom Scrollbar (`MainTimeLine.qml`) ---
    let dragging_media = ui_state.dragging_media_id;
    let tl_pointer = ui.input(|i| i.pointer.latest_pos());
    let canvas_area = Rect::from_min_max(Pos2::new(rect.min.x, tb_rect.max.y), rect.max);
    let dragging_over_timeline =
        dragging_media.is_some() && tl_pointer.is_some_and(|p| canvas_area.contains(p));
    let has_track_content = !state.timeline_clips.is_empty() || dragging_over_timeline;
    let show_ruler = !state.timeline_clips.is_empty() || dragging_media.is_some();
    let tl_canvas = compute_timeline_canvas_layout_ex(
        rect,
        tb_rect,
        state.timeline.playhead_fraction,
        ui_state.timeline_header_folded,
        has_track_content,
    );
    let viewport_w = (rect.max.x - 6.0 - tl_canvas.header_divider.max.x).max(60.0);
    let time_left_margin = (tl_canvas.playhead_min_x - tl_canvas.header_divider.max.x).max(0.0);
    if !did_zoom_fit
        && (state.timeline.zoom_level - zoom_before_tb).abs() > 1e-5
        && !state.timeline_clips.is_empty()
    {
        let old_pps = timeline_px_per_sec(zoom_before_tb);
        let new_pps = timeline_px_per_sec(state.timeline.zoom_level);
        ui_state.timeline_scroll_x = compute_playhead_anchored_scroll_x(
            state.timeline_playhead_secs,
            state.timeline_duration_secs(),
            old_pps,
            new_pps,
            ui_state.timeline_scroll_x,
            viewport_w,
            time_left_margin,
        );
    }
    let mut px_per_sec = timeline_px_per_sec(state.timeline.zoom_level);

    // `Ctrl + MouseWheel` / trackpad pinch zoom, `Alt`/`Shift`/horizontal wheel horizontal scroll,
    // and plain vertical mouse wheel vertical track scroll (`MainTimeLine.qml` L1045-1106).
    let mut manual_hscroll = false;
    if !state.timeline_clips.is_empty() {
        if tl_pointer.is_some_and(|p| canvas_area.contains(p)) {
            let (ctrl_held, alt_held, shift_held, scroll, zoom_delta) = ui.input(|i| {
                (
                    i.modifiers.ctrl || i.modifiers.command,
                    i.modifiers.alt,
                    i.modifiers.shift,
                    i.smooth_scroll_delta,
                    i.zoom_delta(),
                )
            });
            let is_zoom = (zoom_delta - 1.0).abs() > 1e-4 || (ctrl_held && scroll.y.abs() > 0.1);
            if is_zoom {
                let old_pps = px_per_sec;
                let dz = if (zoom_delta - 1.0).abs() > 1e-4 {
                    zoom_delta.ln() * 0.18
                } else {
                    (scroll.y / 120.0).clamp(-1.5, 1.5) * 0.045
                };
                state.timeline.zoom_level = (state.timeline.zoom_level + dz).clamp(0.0, 1.0);
                px_per_sec = timeline_px_per_sec(state.timeline.zoom_level);
                ui_state.timeline_scroll_x = compute_playhead_anchored_scroll_x(
                    state.timeline_playhead_secs,
                    state.timeline_duration_secs(),
                    old_pps,
                    px_per_sec,
                    ui_state.timeline_scroll_x,
                    viewport_w,
                    time_left_margin,
                );
            } else if scroll.x.abs() > 0.1 || ((alt_held || shift_held) && scroll.y.abs() > 0.1) {
                let dx = if scroll.x.abs() > 0.1 { scroll.x } else { scroll.y };
                ui_state.timeline_scroll_x -= dx;
                manual_hscroll = true;
            } else if scroll.y.abs() > 0.1 {
                ui_state.timeline_scroll_y =
                    (ui_state.timeline_scroll_y - scroll.y * 0.65).max(0.0);
            }
        }
    } else {
        ui_state.timeline_scroll_x = 0.0;
        ui_state.timeline_scroll_y = 0.0;
        ui_state.dragging_timeline_clip = None;
        ui_state.timeline_follow_suppressed = false;
        ui_state.track_more_menu_open = false;
        ui_state.track_fold_menu_open = false;
    }
    let (content_timeline_w, max_scroll_x) = compute_timeline_scroll_bounds(
        state.timeline_duration_secs(),
        px_per_sec,
        viewport_w,
        time_left_margin,
        !state.timeline_clips.is_empty(),
    );
    // CapCut 9.9 playback auto-page (`VECreator.dll` `0x1826a73ec–0x1826a747c` + `vtable+0x170` `0x1826ee840`):
    // when Timeline playback is active and the playhead leaves the visible viewport, immediately turn
    // the page so the playhead reappears at `viewport_w / 10.0` (`10%` from the left edge).
    let timeline_is_playing =
        state.is_playing && state.selected_media_id.is_none() && !state.timeline_clips.is_empty();
    let (followed_scroll_x, follow_suppressed) = compute_playback_playhead_follow_scroll(
        timeline_is_playing,
        manual_hscroll,
        state.timeline_playhead_secs,
        px_per_sec,
        ui_state.timeline_scroll_x,
        viewport_w,
        time_left_margin,
        max_scroll_x,
        ui_state.timeline_follow_suppressed,
    );
    ui_state.timeline_scroll_x = followed_scroll_x;
    ui_state.timeline_follow_suppressed = follow_suppressed;
    let origin_x = (tl_canvas.playhead_min_x - ui_state.timeline_scroll_x).round();

    // 1. Interactive left `timeLineHeader` vertical divider (`MainTimeLine.qml` `foldLine` + `foldLineMouseArea`):
    //    idle `#141414`, hover `#686868` (`Alpha30W_White_03`), instant `#141414` `"Hide panel"` / `"Expand panel"`
    //    `LVToolTip`, and click/drag toggle between unfolded (`124px` populated / `28px` empty) and folded (`28px` populated / `6px` empty).
    let fold_hit = tl_canvas.header_divider.expand2(Vec2::new(4.0, 0.0));
    let fold_resp = ui.interact(fold_hit, egui::Id::NULL.with("ed_tl_fold_line"), Sense::click_and_drag());
    let fold_hovered = fold_resp.hovered() || fold_resp.dragged();
    if fold_hovered {
        let cursor = if ui_state.timeline_header_folded {
            &editor_icons.cursor_fold_open
        } else {
            &editor_icons.cursor_fold_close
        };
        ui.ctx().set_cursor_image(Some(cursor.clone()));
    }
    if fold_resp.drag_started() {
        ui_state.fold_line_drag_start_x = ui.input(|i| i.pointer.interact_pos().map(|p| p.x));
    }
    if fold_resp.dragged() {
        if let (Some(start_x), Some(cur_x)) = (
            ui_state.fold_line_drag_start_x,
            ui.input(|i| i.pointer.interact_pos().map(|p| p.x)),
        ) {
            let dx = cur_x - start_x;
            if !ui_state.timeline_header_folded && dx < -6.0 {
                ui_state.timeline_header_folded = true;
                ui_state.track_more_menu_open = false;
                ui_state.fold_line_drag_start_x = None;
            } else if ui_state.timeline_header_folded && dx > 6.0 {
                ui_state.timeline_header_folded = false;
                ui_state.track_fold_menu_open = false;
                ui_state.fold_line_drag_start_x = None;
            }
        }
    }
    if fold_resp.drag_stopped() {
        ui_state.fold_line_drag_start_x = None;
    }
    if fold_resp.clicked() {
        ui_state.timeline_header_folded = !ui_state.timeline_header_folded;
        ui_state.track_more_menu_open = false;
        ui_state.track_fold_menu_open = false;
    }
    let fold_color = if fold_hovered {
        Color32::from_rgb(0x68, 0x68, 0x68)
    } else {
        Color32::from_rgb(0x14, 0x14, 0x14)
    };
    ui.painter()
        .rect_filled(tl_canvas.header_divider, CornerRadius::ZERO, fold_color);

    // 2. Dashed empty dropzone (`MainTimeLine.qml` `timeLinePlaceHolder`: `height: 70`, `radius: 8`,
    //    fill `#2A2A2A` (`Alpha2W_White_002`), border `dashPattern: [1, 3]` `#3A3A3A` (`Alpha10W_White_01`)).
    //    Hidden as soon as media is dragged over the Timeline or clips exist.
    if !has_track_content {
        let drop_fill = Color32::from_rgb(0x2A, 0x2A, 0x2A);
        ui.painter().rect_filled(tl_canvas.drop_rect, CornerRadius::same(8), drop_fill);
        paint_dashed_rounded_rect(
            ui.painter(),
            tl_canvas.drop_rect.shrink(0.5),
            7.5,
            1.0,
            Color32::from_rgb(0x3A, 0x3A, 0x3A),
            1.0,
            3.0,
        );

        // `placeHolderIcon.png` (`32×32`, `leftMargin: 16`, vertically centered) +
        // `"Drag material here and start to create"` (`leftMargin: 8`, `SubtitleRegular12`, `#D4D4D4`).
        ui.painter().image(
            editor_icons.tl_placeholder_film.id(),
            tl_canvas.placeholder_icon,
            uv,
            Color32::WHITE,
        );
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(
                (tl_canvas.placeholder_icon.max.x + 8.0).round(),
                tl_canvas.drop_rect.center().y.round(),
            ),
            "Drag material here and start to create",
            12.0,
            CtWeight::Regular,
            Color32::from_rgb(0xD4, 0xD4, 0xD4),
            drop_fill,
        );
    }

    let timeline_fps = active_timeline_fps(state);
    // 2b. Ruler + main track content (`TimelineRuler`, `TimeLineTrackHeader.qml`, `MainTimeLineSegmentVideo.qml`).
    let ruler_rect = Rect::from_min_max(
        Pos2::new(tl_canvas.header_divider.max.x, tb_rect.max.y),
        Pos2::new(rect.max.x - 4.0, tb_rect.max.y + RULER_HEIGHT_EXPANDED),
    );
    if show_ruler {
        paint_timeline_ruler(
            ui,
            &tl_canvas,
            rect,
            tb_rect,
            origin_x,
            px_per_sec,
            timeline_fps,
            cleartype_text,
        );
        let _ = ui.interact(ruler_rect, egui::Id::NULL.with("ed_tl_ruler"), Sense::click_and_drag());
    }
    let (over_any_clip, track_header_tip) = if has_track_content {
        show_main_track_content(
            ui,
            rect,
            &tl_canvas,
            origin_x,
            px_per_sec,
            state,
            ui_state,
            editor_icons,
            cleartype_text,
            dragging_media.filter(|_| dragging_over_timeline),
            tl_pointer,
        )
    } else {
        (false, None)
    };

    // 3. Playhead cursor handle & full-stem hover/press/scrub (`MainTimeLine.qml` `TimelineCursor`
    //    L1800-2004 + `VECTimelineCursor::paint` `0x1829ca774–0x1829ca8cb`):
    //    - Idle: hollow white U-cap (`header_normal.svg`) + translucent 2-phys-px white stem (`rgba(255,255,255,120)`).
    //    - Pressed (Primary OR Secondary mouse button on cap, vertical stem outside clips, or ruler):
    //      solid white U-cap (`header_normal_pressed.svg`) + locked `movable_cursor` (`←|→`) that
    //      stays active even when scrubbing across clips until mouse release.
    let ppp = ui.ctx().pixels_per_point();
    let cur_playhead_x = if show_ruler {
        (origin_x + (state.timeline_playhead_secs as f32) * px_per_sec).round()
    } else {
        tl_canvas.playhead_head.center().x.round()
    };
    let cur_head = Rect::from_min_size(
        Pos2::new(cur_playhead_x - 7.0, tl_canvas.playhead_head.min.y),
        Vec2::splat(14.0),
    );
    let cur_stem_hit = Rect::from_min_max(
        Pos2::new(cur_playhead_x - 7.0, cur_head.max.y),
        Pos2::new(cur_playhead_x + 7.0, tl_canvas.playhead_stem.max.y),
    );
    let (any_pressed, any_down, pointer_pos) = ui.input(|i| {
        (
            i.pointer.primary_pressed() || i.pointer.secondary_pressed(),
            i.pointer.primary_down() || i.pointer.secondary_down(),
            i.pointer.interact_pos().or_else(|| i.pointer.latest_pos()),
        )
    });
    let in_head = pointer_pos.is_some_and(|p| cur_head.expand(4.0).contains(p));
    let in_stem = show_ruler && !over_any_clip && pointer_pos.is_some_and(|p| cur_stem_hit.contains(p));
    let in_ruler = show_ruler && pointer_pos.is_some_and(|p| ruler_rect.contains(p));
    let scrub_blocked = ui_state.media_click_over_popup
        || fold_hovered
        || ui_state.trimming_clip.is_some()
        || ui_state.dragging_volume_clip_id.is_some()
        || ui_state.dragging_timeline_clip.is_some()
        || dragging_media.is_some();

    let was_scrubbing = ui_state.playhead_scrubbing;
    let step = resolve_playhead_scrub_step(
        was_scrubbing,
        ui_state.playhead_scrub_last_x,
        any_pressed,
        any_down,
        pointer_pos.map(|p| p.x),
        in_head,
        in_stem,
        in_ruler,
        scrub_blocked,
    );
    ui_state.playhead_scrubbing = step.scrubbing;
    ui_state.playhead_scrub_last_x = step.last_x;
    if !was_scrubbing && step.scrubbing && state.is_playing {
        // Grabbing the playhead cap immediately pauses playback so the playhead never runs away.
        state.is_playing = false;
        ui_state.stop_playback();
        ui_state.scrub_cache.set_playback_active(false);
        ui.ctx().request_repaint();
    }
    if let Some(sx) = step.seek_to_x {
        if show_ruler {
            if !state.timeline_clips.is_empty() {
                scrub_timeline_playhead(state, ui_state, origin_x, px_per_sec, sx, ui.ctx());
            }
        } else {
            let span = (tl_canvas.playhead_max_x - tl_canvas.playhead_min_x).max(1.0);
            state.timeline.playhead_fraction = ((sx - tl_canvas.playhead_min_x) / span).clamp(0.0, 1.0);
        }
    } else if was_scrubbing && !step.scrubbing {
        // Releasing the playhead settles onto ONE crisp 1:1 Lanczos-3 frame in `show_player_panel`.
        ui_state.timeline_still_key = None;
        ui.ctx().request_repaint();
    }

    // Recompute playhead geometry after any immediate press/scrub seek for zero-lag rendering.
    let (playhead_x, playhead_head, playhead_stem, playhead_visible) = if show_ruler {
        let x = (origin_x + (state.timeline_playhead_secs as f32) * px_per_sec).round();
        let vis = x >= tl_canvas.header_divider.max.x && x <= rect.max.x - 4.0;
        let head = Rect::from_min_size(Pos2::new(x - 7.0, tl_canvas.playhead_head.min.y), Vec2::splat(14.0));
        let stem = compute_playhead_stem_rect(x, head.max.y - 0.5, tl_canvas.playhead_stem.max.y, ppp);
        (x, head, stem, vis)
    } else {
        (
            tl_canvas.playhead_head.center().x.round(),
            tl_canvas.playhead_head,
            tl_canvas.playhead_stem,
            true,
        )
    };
    // CapCut 9.9 `MainTimeLine.qml` L1788–1795 single-frame ruler highlight rectangle:
    // visible whenever `zoomPixelSize > VECConstKeys.kRulerPixelSize1s` (`300 px/s`), spanning
    // `[playhead_x, playhead_x + frame_width]` across `timelineRuler.height` (`24px`) in `White1A`
    // (`#3F3F3F` over `#262626`), painted right beneath the playhead U-cap & stem.
    if show_ruler {
        let frame_clip = Rect::from_min_max(
            Pos2::new(tl_canvas.header_divider.max.x, tl_canvas.playhead_head.min.y),
            Pos2::new(rect.max.x - 4.0, tl_canvas.playhead_head.min.y + RULER_HEIGHT_EXPANDED),
        );
        if let Some(frame_box) = compute_playhead_frame_highlight_rect(
            playhead_x,
            tl_canvas.playhead_head.min.y,
            px_per_sec,
            timeline_fps,
            frame_clip,
        ) {
            ui.painter()
                .rect_filled(frame_box, CornerRadius::ZERO, RULER_FRAME_MASK_COLOR);
        }
    }
    if playhead_visible {
        let head_resp = ui.interact(
            playhead_head.expand(4.0),
            egui::Id::NULL.with("ed_tl_playhead"),
            Sense::click_and_drag(),
        );
        let stem_resp = if show_ruler && !over_any_clip && ui_state.trimming_clip.is_none() {
            let stem_hit = Rect::from_min_max(
                Pos2::new(playhead_stem.center().x - 7.0, playhead_head.max.y),
                Pos2::new(playhead_stem.center().x + 7.0, playhead_stem.max.y),
            );
            Some(ui.interact(
                stem_hit,
                egui::Id::NULL.with("ed_tl_playhead_stem"),
                Sense::drag(),
            ))
        } else {
            None
        };
        let playhead_hovered = head_resp.hovered()
            || stem_resp.as_ref().is_some_and(|r| r.hovered())
            || (!scrub_blocked && (in_head || in_stem));
        let playhead_pressed = ui_state.playhead_scrubbing;

        if !fold_hovered && (playhead_hovered || playhead_pressed) {
            if show_ruler {
                ui.ctx()
                    .set_cursor_image(Some(editor_icons.cursor_movable_horizontal.clone()));
            } else {
                ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
            }
        }
        let (head_tint, stem_color) = if show_ruler {
            (Color32::WHITE, PLAYHEAD_STEM_COLOR)
        } else if playhead_pressed {
            (Color32::WHITE, PLAYHEAD_STEM_COLOR)
        } else {
            (Color32::from_rgb(0x55, 0x55, 0x55), Color32::from_rgb(0x3B, 0x3B, 0x3F))
        };
        let head_tex = if show_ruler && playhead_pressed {
            &editor_icons.tl_playhead_pressed
        } else {
            &editor_icons.tl_playhead
        };
        ui.painter().rect_filled(playhead_stem, CornerRadius::ZERO, stem_color);
        ui.painter().image(head_tex.id(), playhead_head, uv, head_tint);
    }

    // 4. Bottom horizontal scrollbar (`MainTimeLine.qml` `ScrollBar.horizontal`: starts right after `timeLineHeader`
    //    divider, `6px` tall pill `radius: 3`, `#404040` (`Transparency_White_012`), hover `#5C5C5C`).
    //    Interactive draggable thumb whenever timeline content exceeds the visible width.
    let sb_track = tl_canvas.scrollbar_rect;
    let sb_thumb = if max_scroll_x > 0.5 {
        let ratio = (viewport_w / content_timeline_w.max(1.0)).clamp(0.08, 1.0);
        let thumb_w = (sb_track.width() * ratio).max(36.0).min(sb_track.width()).round();
        let travel = (sb_track.width() - thumb_w).max(1.0);
        let frac = (ui_state.timeline_scroll_x / max_scroll_x).clamp(0.0, 1.0);
        Rect::from_min_size(
            Pos2::new((sb_track.min.x + frac * travel).round(), sb_track.min.y),
            Vec2::new(thumb_w, sb_track.height()),
        )
    } else {
        sb_track
    };
    let sb_resp = ui.interact(
        sb_track.expand2(Vec2::new(0.0, 3.0)),
        egui::Id::NULL.with("ed_tl_hscroll"),
        if max_scroll_x > 0.5 { Sense::click_and_drag() } else { Sense::hover() },
    );
    if max_scroll_x > 0.5 && sb_resp.dragged() {
        let travel = (sb_track.width() - sb_thumb.width()).max(1.0);
        ui_state.timeline_scroll_x = (ui_state.timeline_scroll_x
            + sb_resp.drag_delta().x / travel * max_scroll_x)
            .clamp(0.0, max_scroll_x);
        if timeline_is_playing {
            ui_state.timeline_follow_suppressed = true;
        }
    } else if max_scroll_x > 0.5 && sb_resp.clicked() {
        if let Some(p) = sb_resp.interact_pointer_pos() {
            let travel = (sb_track.width() - sb_thumb.width()).max(1.0);
            let frac = ((p.x - sb_track.min.x - sb_thumb.width() * 0.5) / travel).clamp(0.0, 1.0);
            ui_state.timeline_scroll_x = frac * max_scroll_x;
            if timeline_is_playing {
                ui_state.timeline_follow_suppressed = true;
            }
        }
    }
    let sb_color = if sb_resp.hovered() || sb_resp.dragged() {
        Color32::from_rgb(0x5C, 0x5C, 0x5C)
    } else {
        Color32::from_rgb(0x40, 0x40, 0x40)
    };
    ui.painter().rect_filled(sb_thumb, CornerRadius::same(3), sb_color);

    // Track header context menus (`TimeLineTrackHeader.qml`: expanded `...` & folded `...`).
    if ui_state.track_more_menu_open {
        show_track_more_menu_popup(ui, state, ui_state, editor_icons, cleartype_text);
    }
    if ui_state.track_fold_menu_open {
        show_track_fold_menu_popup(ui, state, ui_state, cleartype_text);
    }

    // Instant `LVToolTip` (`LVToolTipWindow.qml`: `needDelayShow: false`, `#141414`, `r=4`, `4×2` padding,
    // `#C5C5C5` `11px` Regular) floating cleanly over toolbar buttons, track header icons, and `foldLine`.
    if let Some((tip_pos, tip_text)) = split_hovered_tip.or(tl_hovered_tip) {
        if ui_state.tl_tip_text.as_deref() != Some(tip_text) {
            ui_state.tl_tip_text = Some(tip_text.to_owned());
            ui_state.tl_tip_since = now;
        }
        let elapsed = now - ui_state.tl_tip_since;
        if elapsed >= 0.50 {
            if let Some((title, body)) = tip_text.split_once('\n') {
                paint_rich_feature_tooltip(ui, tip_pos, ui.ctx().content_rect(), title, body, cleartype_text);
            } else {
                paint_instant_lv_tooltip(ui, tip_pos, ui.ctx().content_rect(), tip_text, cleartype_text);
            }
        } else {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs_f64((0.50 - elapsed).max(0.01)));
        }
    } else {
        ui_state.tl_tip_text = None;
        if let Some((tip_pos, tip_text)) = track_header_tip {
            paint_instant_lv_tooltip(ui, tip_pos, ui.ctx().content_rect(), tip_text, cleartype_text);
        } else if fold_hovered {
            let tip_text = if ui_state.timeline_header_folded {
                "Expand panel"
            } else {
                "Hide panel"
            };
            let pointer_y = ui
                .input(|i| i.pointer.hover_pos().or_else(|| i.pointer.interact_pos()))
                .map_or(tl_canvas.header_divider.center().y, |p| p.y);
            paint_instant_lv_tooltip(
                ui,
                Pos2::new(tl_canvas.header_divider.center().x, pointer_y),
                rect,
                tip_text,
                cleartype_text,
            );
        }
    }
}

/// Renders CapCut 9.9's instant `LVToolTipWindow.qml` (`#141414`, `radius: 4`, `4px` horizontal / `2px` vertical
/// padding, `#C5C5C5` `11px` Regular) directly at the hovered control point with zero delay.
fn paint_rich_feature_tooltip(
    ui: &egui::Ui,
    anchor: Pos2,
    bounds: Rect,
    title: &str,
    body: &str,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let card_bg = Color32::from_rgb(0x2B, 0x2B, 0x2E);
    let title_fg = rgb(EditorPalette::TEXT_PRIMARY);
    let body_fg = Color32::from_rgb(0x9C, 0x9C, 0xA4);
    let lines: Vec<&str> = body.lines().collect();
    let max_body_w = lines
        .iter()
        .map(|l| cleartype_text.measure_width(ui, l, 11.0, CtWeight::Regular, body_fg, card_bg))
        .fold(0.0_f32, f32::max);
    let title_w = cleartype_text.measure_width(ui, title, 12.5, CtWeight::SemiBold, title_fg, card_bg);
    let card_w = (max_body_w.max(title_w) + 26.0).ceil();
    let card_h = 32.0 + (lines.len() as f32) * 15.0;
    let tip_x = anchor
        .x
        .clamp(bounds.min.x + 4.0, (bounds.max.x - card_w - 4.0).max(bounds.min.x + 4.0))
        .round();
    let tip_y = (anchor.y + 11.0)
        .clamp(bounds.min.y + 4.0, (bounds.max.y - card_h - 4.0).max(bounds.min.y + 4.0))
        .round();
    let tip_pos = Pos2::new(tip_x, tip_y);

    egui::Area::new(egui::Id::NULL.with("ed_lv_rich_tooltip"))
        .order(egui::Order::Tooltip)
        .fixed_pos(tip_pos)
        .interactable(false)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(card_w, card_h), Sense::hover());
            let corner = CornerRadius::same(3);
            ui.painter().rect_filled(rect, corner, card_bg);
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new((rect.min.x + 10.0).round(), (rect.min.y + 15.0).round()),
                title,
                12.5,
                CtWeight::SemiBold,
                title_fg,
                card_bg,
            );
            for (idx, line) in lines.iter().enumerate() {
                let ly = (rect.min.y + 33.0 + (idx as f32) * 15.0).round();
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new((rect.min.x + 10.0).round(), ly),
                    line,
                    11.0,
                    CtWeight::Regular,
                    body_fg,
                    card_bg,
                );
            }
        });
}

pub(crate) fn paint_instant_lv_tooltip(
    ui: &egui::Ui,
    anchor: Pos2,
    bounds: Rect,
    text: &str,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let tip_bg = Color32::from_rgb(0x14, 0x14, 0x14);
    let tip_fg = Color32::from_rgb(0xC5, 0xC5, 0xC5);
    let lines: Vec<&str> = text.lines().collect();
    let max_w = lines
        .iter()
        .map(|l| cleartype_text.measure_width(ui, l, 11.0, CtWeight::Regular, tip_fg, tip_bg))
        .fold(0.0_f32, f32::max);
    let tip_w = (max_w + 10.0).ceil().max(48.0);
    let line_h = 15.0;
    let tip_h = if lines.len() <= 1 {
        18.0
    } else {
        (lines.len() as f32) * line_h + 6.0
    };
    let tip_x = (anchor.x - tip_w * 0.5)
        .clamp(bounds.min.x - 1.0, (bounds.max.x - tip_w - 2.0).max(bounds.min.x))
        .round();
    let tip_y = (anchor.y + 11.0)
        .clamp(bounds.min.y + 4.0, (bounds.max.y - tip_h - 4.0).max(bounds.min.y + 4.0))
        .round();
    let tip_pos = Pos2::new(tip_x, tip_y);

    egui::Area::new(egui::Id::NULL.with("ed_lv_instant_tooltip"))
        .order(egui::Order::Tooltip)
        .fixed_pos(tip_pos)
        .interactable(false)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(tip_w, tip_h), Sense::hover());
            let corner = CornerRadius::same(4);
            let shadow = egui::Shadow {
                offset: [0, 2],
                blur: 8,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(0, 0, 0, 85),
            };
            ui.painter().add(shadow.as_shape(rect, corner));
            ui.painter().rect(
                rect,
                corner,
                tip_bg,
                Stroke::new(0.5, Color32::from_rgba_unmultiplied(0x2A, 0x2A, 0x2E, 180)),
                StrokeKind::Inside,
            );
            if lines.len() <= 1 {
                cleartype_text.paint_center_w(
                    ui,
                    Pos2::new(rect.center().x.round(), rect.center().y.round()),
                    lines.first().copied().unwrap_or(""),
                    11.0,
                    CtWeight::Regular,
                    tip_fg,
                    tip_bg,
                );
            } else {
                for (idx, line) in lines.iter().enumerate() {
                    let ly = (rect.min.y + 3.0 + (idx as f32) * line_h + line_h * 0.5).round();
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new((rect.min.x + 6.0).round(), ly),
                        line,
                        11.0,
                        CtWeight::Regular,
                        tip_fg,
                        tip_bg,
                    );
                }
            }
        });
}

/// Exact CapCut 9.9 Timeline canvas geometry (`MainTimeLine.qml`: `timeLineHeader`, `timeLinePlaceHolder`,
/// `TimelineCursor`, and `ScrollBar.horizontal`).
#[derive(Debug, Clone, Copy)]
struct TimelineCanvasLayout {
    header_divider: Rect,
    drop_rect: Rect,
    placeholder_icon: Rect,
    playhead_min_x: f32,
    playhead_max_x: f32,
    playhead_head: Rect,
    playhead_stem: Rect,
    scrollbar_rect: Rect,
}

/// Computes pixel-exact Timeline canvas rects matching `MainTimeLine.qml` and REA measurements:
/// - `timeLineHeader`: `foldWidth = 28px`, `1px` `#141414` border at `panel.min.x + 27` from `tb.max.y + 27` to `panel.max.y`
/// - `timeLinePlaceHolder`: `left = panel.min.x + 78` (`28 + 50`), `right = panel.max.x - 6`, `height = 70`, `32×32` icon at `leftMargin: 16`
/// - `TimelineCursor`: `14×14` handle flush at `y = tb.max.y`, `2px` stem ending `6px` above scrollbar
/// - `ScrollBar.horizontal`: `height = 6`, `2px` above panel bottom, starting `3px` right of `header_divider`.
#[cfg(test)]
fn compute_timeline_canvas_layout(
    panel_rect: Rect,
    tb_rect: Rect,
    playhead_fraction: f32,
    header_folded: bool,
) -> TimelineCanvasLayout {
    compute_timeline_canvas_layout_ex(panel_rect, tb_rect, playhead_fraction, header_folded, false)
}

/// Same as [`compute_timeline_canvas_layout`], but with `header_expanded = true` the `timeLineHeader`
/// widens to CapCut's populated `124px` track header (`TimeLineTrackHeader.qml`: video/lock/hide/mute/more).
fn compute_timeline_canvas_layout_ex(
    panel_rect: Rect,
    tb_rect: Rect,
    playhead_fraction: f32,
    header_folded: bool,
    header_expanded: bool,
) -> TimelineCanvasLayout {
    let header_w: f32 = match (header_expanded, header_folded) {
        (true, false) => 124.0, // Populated expanded (`TimeLineTrackHeader.qml`: 5 icons)
        (true, true) => 28.0,   // Populated folded (`MainTimeLine.qml`: `foldWidth = 28`, centered `...`)
        (false, false) => 28.0, // Empty unfolded (`foldWidth = 28`)
        (false, true) => 6.0,   // Empty folded slim edge
    };
    const RULER_H: f32 = 27.0;  // `timelineRuler.rulerHeightSpan`
    const TIME_LEFT_MARGIN: f32 = 50.0; // `VECContext.timelineOffset` -> `28 + 50 = 78px`
    const END_SHADOW_W: f32 = 6.0; // `timelineEndShadow.width`
    const SCROLLBAR_H: f32 = 6.0;
    const SCROLLBAR_BOTTOM_MARGIN: f32 = 2.0;

    let header_div_x = (panel_rect.min.x + header_w - 1.0).round();
    let header_divider = Rect::from_min_max(
        Pos2::new(header_div_x, (tb_rect.max.y + RULER_H).round()),
        Pos2::new(header_div_x + 1.0, panel_rect.max.y.round()),
    );

    let sb_max_y = (panel_rect.max.y - SCROLLBAR_BOTTOM_MARGIN).round();
    let sb_min_y = sb_max_y - SCROLLBAR_H;
    let scrollbar_rect = Rect::from_min_max(
        Pos2::new((header_div_x + 3.0).round(), sb_min_y),
        Pos2::new((panel_rect.max.x - END_SHADOW_W).max(header_div_x + 28.0).round(), sb_max_y),
    );

    let flicker_top = (tb_rect.max.y + RULER_H).round();
    let flicker_bottom = (sb_min_y - 4.0).max(flicker_top + 40.0).round();
    let drop_left = (header_div_x + 1.0 + TIME_LEFT_MARGIN).round();
    let drop_right = (panel_rect.max.x - END_SHADOW_W).max(drop_left + 120.0).round();
    let drop_h = 70.0_f32.min((flicker_bottom - flicker_top - 12.0).max(40.0)).round();
    let drop_top = ((flicker_top + flicker_bottom - drop_h) * 0.5).round();
    let drop_rect = Rect::from_min_size(
        Pos2::new(drop_left, drop_top),
        Vec2::new(drop_right - drop_left, drop_h),
    );

    let placeholder_icon = Rect::from_min_size(
        Pos2::new((drop_rect.min.x + 16.0).round(), (drop_rect.center().y - 16.0).round()),
        Vec2::splat(32.0),
    );

    let playhead_min_x = drop_left;
    let playhead_max_x = (drop_right - 14.0).max(playhead_min_x + 10.0).round();
    let playhead_x = (playhead_min_x
        + playhead_fraction.clamp(0.0, 1.0) * (playhead_max_x - playhead_min_x))
        .round();
    let playhead_head = Rect::from_min_size(
        Pos2::new((playhead_x - 7.0).round(), tb_rect.max.y.round()),
        Vec2::splat(14.0),
    );
    let stem_bottom = (sb_min_y - 6.0).max(playhead_head.max.y + 8.0).round();
    let playhead_stem = Rect::from_min_max(
        Pos2::new(playhead_x - 1.0, playhead_head.max.y),
        Pos2::new(playhead_x + 1.0, stem_bottom),
    );

    TimelineCanvasLayout {
        header_divider,
        drop_rect,
        placeholder_icon,
        playhead_min_x,
        playhead_max_x,
        playhead_head,
        playhead_stem,
        scrollbar_rect,
    }
}

/// Timeline horizontal scale: exactly `16 px/s` at CapCut's default zoom (`zoom_level = 0.35`,
/// `00:10` major ticks every `160px`), doubling / halving per `0.1` zoom step.
fn timeline_px_per_sec(zoom_level: f32) -> f32 {
    16.0 * 2.0_f32.powf((zoom_level.clamp(0.0, 1.0) - 0.35) * 10.0)
}

/// CapCut 9.9 REA (`VECreator.dll` `MainTimeLineCanvasModelImpl::setPixelSize` `0x182706f6f`,
/// constant `[0x18a6d5048] = 0x3fd3333333333333 = 0.3`): trailing empty canvas slack after the
/// last clip equals `30%` of the scrollable timeline viewport width.
const TIMELINE_TRAILING_SLACK_RATIO: f32 = 0.3;

/// Computes CapCut 9.9's exact `timeLineFlicker.contentWidth` and `maxContentX`
/// (`MainTimeLineCanvasModelImpl::setPixelSize` `0x182706f5b–0x182706f81` + `0x182709090`
/// + `MainTimeLine.qml` L411, L1153).
fn compute_timeline_scroll_bounds(
    duration_secs: f64,
    px_per_sec: f32,
    viewport_w: f32,
    time_left_margin: f32,
    has_clips: bool,
) -> (f32, f32) {
    let vp = viewport_w.max(60.0);
    let left_margin = time_left_margin.max(0.0);
    if !has_clips {
        return (vp, 0.0);
    }
    let min_canvas_w = (vp - left_margin).max(0.0);
    let candidate_w = (duration_secs.max(0.0) as f32) * px_per_sec.max(0.01)
        + vp * TIMELINE_TRAILING_SLACK_RATIO;
    let canvas_w = candidate_w.max(min_canvas_w);
    let flicker_content_w = left_margin + canvas_w;
    let max_scroll_x = (flicker_content_w - vp).max(0.0);
    (flicker_content_w, max_scroll_x)
}

/// Computes the post-zoom `timeline_scroll_x` (`contentX`) that locks the playhead at its exact
/// pre-zoom screen X across every zoom input (`Ctrl+Wheel`, trackpad pinch, toolbar `-`/`+`/slider,
/// and `Ctrl+-`/`Ctrl++`), matching CapCut 9.9 `MainTimeLineCanvasModelImpl::setPixelSize`
/// (`0x182706eb9–0x182706f21`) + `onPixelSizeChanged` (`0x1826a7576–0x1826a761a`).
fn compute_playhead_anchored_scroll_x(
    playhead_secs: f64,
    duration_secs: f64,
    old_pps: f32,
    new_pps: f32,
    old_scroll_x: f32,
    viewport_w: f32,
    time_left_margin: f32,
) -> f32 {
    let old_cursor_x = (playhead_secs.max(0.0) as f32) * old_pps.max(0.01);
    let old_screen_offset = old_cursor_x - old_scroll_x;
    let new_cursor_x = (playhead_secs.max(0.0) as f32) * new_pps.max(0.01);
    let (_, new_max_scroll_x) =
        compute_timeline_scroll_bounds(duration_secs, new_pps, viewport_w, time_left_margin, true);
    (new_cursor_x - old_screen_offset).clamp(0.0, new_max_scroll_x)
}

/// CapCut 9.9 REA (`VECreator.dll` `0x1826ee8bb`, constant `[0x18a6d53d8] = 0x4024000000000000 = 10.0`):
/// when playback auto-pages the zoomed Timeline, the playhead reappears at `viewport_w / 10.0`
/// (`10%` of viewport width from the left edge).
const TIMELINE_PLAYBACK_PAGE_INSET_DIVISOR: f32 = 10.0;

/// Updates `scroll_x` (`contentX`) and `follow_suppressed` (`!0xaa3`) during Timeline playback,
/// matching CapCut 9.9 `VECreator.dll` `0x1826a73ec–0x1826a747c` + `vtable+0x170` (`0x1826ee840`).
#[allow(clippy::too_many_arguments)]
fn compute_playback_playhead_follow_scroll(
    is_playing: bool,
    manual_scroll: bool,
    playhead_secs: f64,
    px_per_sec: f32,
    scroll_x: f32,
    viewport_w: f32,
    time_left_margin: f32,
    max_scroll_x: f32,
    follow_suppressed: bool,
) -> (f32, bool) {
    let max_s = max_scroll_x.max(0.0);
    let clamped_scroll = scroll_x.clamp(0.0, max_s);
    if !is_playing {
        return (clamped_scroll, false);
    }
    if manual_scroll {
        return (clamped_scroll, true);
    }
    let vp = viewport_w.max(60.0);
    let cursor_flicker_x =
        time_left_margin.max(0.0) + (playhead_secs.max(0.0) as f32) * px_per_sec.max(0.01);
    if cursor_flicker_x >= clamped_scroll && cursor_flicker_x <= clamped_scroll + vp {
        (clamped_scroll, false)
    } else if !follow_suppressed {
        let left_inset = vp / TIMELINE_PLAYBACK_PAGE_INSET_DIVISOR;
        let paged_scroll = (cursor_flicker_x - left_inset).clamp(0.0, max_s);
        (paged_scroll, false)
    } else {
        (clamped_scroll, true)
    }
}

/// Populated main-track geometry (`MainTimeLineTrackBase.qml` + `TimeLineTrackHeader.qml`).
#[derive(Debug, Clone, Copy)]
struct MainTrackLayout {
    /// Full-width `74px` main track row (clip vertical extent).
    lane: Rect,
    /// `video | lock | hide | mute | more` `16×16` header icons (`24px` pitch, first centered at `+15px`).
    header_icons: [Rect; 5],
    /// `38×38` `Cover` tile, `rightMargin: 8` left of `00:00`.
    cover: Rect,
}

/// CapCut 10.0 REA timeline track stack constants (`VECConstKeys` + `MainTimeLineVideoTrack.qml`
/// + `MainTimeLineTrackBase.qml` + `MainTimeLineFollowSegments.qml` + `MainTimeLine.qml:1172-1193`):
/// - Empty main-track drop placeholder height: `48px` inside a `50px` lane (`1st` drag in CapCut).
/// - Secondary/overlay video clip height: `50px` inside `52px` lane (`kSegmentVerticalGap = 1px`).
/// - Vertical gap between adjacent track lanes (`kTrackGap`): `2px` (`4px` clip-to-clip visual gap).
/// - Floating drag ghost height (`MainTimeLineFollowSegments.qml`): `50px`.
/// - Upper reserved empty drop band above topmost overlay track: `47px` (pixel-verified `427 -> 474`).
/// - Lower scroll padding below Main Track at bottom scroll: `52px` (pixel-verified `581..632`).
/// - `bottomAdsorbRect` top apron above pinned Main Track: `8px` (`1px #000000` + `7px #2F2F2F`).
const TIMELINE_EMPTY_MAIN_CLIP_H: f32 = 48.0;
const TIMELINE_OVERLAY_CLIP_H: f32 = 50.0;
const TIMELINE_SEGMENT_V_GAP: f32 = 1.0;
const TIMELINE_TRACK_GAP: f32 = 2.0;
const TIMELINE_DRAG_GHOST_H: f32 = 50.0;
const TIMELINE_UPPER_RESERVED_AREA: f32 = 47.0;
const TIMELINE_LOWER_RESERVED_AREA: f32 = 52.0;
const TIMELINE_BOTTOM_ADSORB_APRON: f32 = 8.0;

#[derive(Debug, Clone, Copy)]
struct OverlayTrackLayout {
    track_index: usize,
    /// Full track lane (`52px` tall = `50px` clip + `1px` top/bottom `kSegmentVerticalGap`).
    lane: Rect,
    clip_min_y: f32,
    clip_h: f32,
    /// `video | lock | hide | mute | more (...)` `16×16` header icons (`24px` pitch).
    header_icons: [Rect; 5],
}

#[derive(Debug, Clone)]
struct TimelineTrackStackLayout {
    /// Main video track (`track_index == 0`) lane (`clip_h + 2px`), `Cover`, and header icons.
    main: MainTrackLayout,
    main_clip_min_y: f32,
    main_clip_h: f32,
    /// Overlay video tracks (`track_index = 1..=N`) ordered bottom-to-top above the main track.
    overlays: Vec<OverlayTrackLayout>,
    /// Maximum vertical scroll offset in logical px (`0.0` when all tracks fit without scrolling).
    max_scroll_y: f32,
    /// Clamped vertical scroll offset actually applied to this layout.
    scroll_y: f32,
    /// CapCut `bottomAdsorbRect` (`Fill_Background_Level4` `#2F2F2F` + `1px #000000` top hairline)
    /// pinning the Main Track at the bottom when overlay tracks push its natural bottom past `vp_bot`.
    bottom_adsorb_rect: Option<Rect>,
    /// Maximum visible Y for overlay tracks and overlay left headers (`adsorb_top` when adsorbed,
    /// else `vp_bot`), allowing lower overlay tracks to peek cleanly behind `bottomAdsorbRect`.
    overlay_clip_max_y: f32,
}

impl TimelineTrackStackLayout {
    fn clip_vertical_band(&self, track_index: usize) -> (f32, f32) {
        if track_index == 0 {
            (self.main_clip_min_y, self.main_clip_h)
        } else if let Some(ov) = self.overlays.iter().find(|o| o.track_index == track_index) {
            (ov.clip_min_y, ov.clip_h)
        } else {
            (self.main_clip_min_y, self.main_clip_h)
        }
    }
}

/// Computes the vertical stack of the main video track (`track_index == 0`) plus any overlay video
/// tracks (`track_index >= 1`), matching CapCut 10.0 `MainTimeLine.qml` (`bottomAdsorbRect` L1172-1193)
/// and vertical scrolling.
fn compute_timeline_track_stack(
    panel_rect: Rect,
    canvas: &TimelineCanvasLayout,
    main_clip_h: f32,
    overlay_count: usize,
    scroll_x: f32,
    scroll_y: f32,
) -> TimelineTrackStackLayout {
    let vp_top = canvas.header_divider.min.y.round();
    let vp_bot = (canvas.scrollbar_rect.min.y - 2.0).max(vp_top + 40.0).round();
    let vp_h = (vp_bot - vp_top).max(40.0);
    let clip_h = main_clip_h.min((vp_h - TIMELINE_SEGMENT_V_GAP * 2.0).max(36.0)).round();
    let main_lane_h = clip_h + TIMELINE_SEGMENT_V_GAP * 2.0;

    let overlay_lane_h = TIMELINE_OVERLAY_CLIP_H + TIMELINE_SEGMENT_V_GAP * 2.0; // 52px
    let overlay_stride = overlay_lane_h + TIMELINE_TRACK_GAP; // 54px

    let (main_top, max_scroll_y, applied_scroll_y, bottom_adsorb_rect, overlay_clip_max_y) =
        if overlay_count == 0 {
            let offset = 64.0_f32.min(((vp_h - main_lane_h) * 0.5).max(6.0));
            let top = (vp_top + offset).round();
            (top, 0.0_f32, 0.0_f32, None, vp_bot)
        } else {
            let main_virtual_top =
                TIMELINE_UPPER_RESERVED_AREA + (overlay_count as f32) * overlay_stride;
            let content_h = main_virtual_top + main_lane_h + TIMELINE_LOWER_RESERVED_AREA;
            let max_sy = (content_h - vp_h).max(0.0);
            let sy = scroll_y.clamp(0.0, max_sy);
            let natural_main_top = (vp_top + main_virtual_top - sy).round();
            let natural_main_bot = natural_main_top + main_lane_h;
            if natural_main_bot > vp_bot {
                let pinned_top = (vp_bot - main_lane_h).round().max(vp_top);
                let adsorb_top = (pinned_top - TIMELINE_BOTTOM_ADSORB_APRON).max(vp_top);
                let adsorb_bot = (panel_rect.max.y - 2.0).max(vp_bot).round();
                let adsorb_rect = Rect::from_min_max(
                    Pos2::new(panel_rect.min.x, adsorb_top),
                    Pos2::new(panel_rect.max.x - 6.0, adsorb_bot),
                );
                (pinned_top, max_sy, sy, Some(adsorb_rect), adsorb_top)
            } else {
                (natural_main_top, max_sy, sy, None, vp_bot)
            }
        };

    let main_lane = Rect::from_min_max(
        Pos2::new(panel_rect.min.x, main_top),
        Pos2::new(panel_rect.max.x, main_top + main_lane_h),
    );
    let main_cy = main_lane.center().y.round();
    let mut header_icons = [Rect::NOTHING; 5];
    for (i, r) in header_icons.iter_mut().enumerate() {
        let cx = panel_rect.min.x + 15.0 + 24.0 * (i as f32);
        *r = Rect::from_center_size(Pos2::new(cx, main_cy), Vec2::splat(16.0));
    }
    let cover = Rect::from_min_size(
        Pos2::new((canvas.playhead_min_x - scroll_x - 8.0 - 38.0).round(), main_cy - 19.0),
        Vec2::splat(38.0),
    );
    let main = MainTrackLayout {
        lane: main_lane,
        header_icons,
        cover,
    };

    let mut overlays = Vec::with_capacity(overlay_count);
    for idx in 0..overlay_count {
        let track_index = idx + 1;
        let idx_from_top = overlay_count - track_index;
        let lane_top = (vp_top
            + TIMELINE_UPPER_RESERVED_AREA
            + (idx_from_top as f32) * overlay_stride
            - applied_scroll_y)
            .round();
        let lane_bot = lane_top + overlay_lane_h;
        let lane = Rect::from_min_max(
            Pos2::new(panel_rect.min.x, lane_top),
            Pos2::new(panel_rect.max.x, lane_bot),
        );
        let ov_cy = lane.center().y.round();
        let mut ov_icons = [Rect::NOTHING; 5];
        for (i, r) in ov_icons.iter_mut().enumerate() {
            let cx = panel_rect.min.x + 15.0 + 24.0 * (i as f32);
            *r = Rect::from_center_size(Pos2::new(cx, ov_cy), Vec2::splat(16.0));
        }
        overlays.push(OverlayTrackLayout {
            track_index,
            lane,
            clip_min_y: lane_top + TIMELINE_SEGMENT_V_GAP,
            clip_h: TIMELINE_OVERLAY_CLIP_H,
            header_icons: ov_icons,
        });
    }

    TimelineTrackStackLayout {
        main,
        main_clip_min_y: main_top + TIMELINE_SEGMENT_V_GAP,
        main_clip_h: clip_h,
        overlays,
        max_scroll_y,
        scroll_y: applied_scroll_y,
        bottom_adsorb_rect,
        overlay_clip_max_y,
    }
}

/// CapCut drag-over resolution matching `MainTimeLineHighlightTipsSegment.qml` (gray bordered
/// placeholder on an existing track) vs `MainTimeLineHighlightTipsTrack.qml` (`1.5px` horizontal
/// cyan line inserting a new overlay video track above/between existing tracks).
#[derive(Debug, Clone, Copy, PartialEq)]
enum TimelineDragTarget {
    ExistingTrack {
        track_index: usize,
        start_secs: f64,
        placeholder_rect: Rect,
        snap_line_x: Option<f32>,
    },
    InsertOverlayTrack {
        insert_track_index: usize,
        start_secs: f64,
        insert_line_y: f32,
        snap_line_x: Option<f32>,
    },
}

impl TimelineDragTarget {
    #[must_use]
    fn start_secs(self) -> f64 {
        match self {
            Self::ExistingTrack { start_secs, .. }
            | Self::InsertOverlayTrack { start_secs, .. } => start_secs,
        }
    }

    #[must_use]
    fn snap_line_x(self) -> Option<f32> {
        match self {
            Self::ExistingTrack { snap_line_x, .. }
            | Self::InsertOverlayTrack { snap_line_x, .. } => snap_line_x,
        }
    }
}

/// Snaps a dragged clip's start timestamp against `00:00`, the playhead, and existing clip edges
/// when `auto_snapping` is enabled (`8px` magnetic threshold).
fn snap_drag_start_secs(
    pointer_x: f32,
    origin_x: f32,
    px_per_sec: f32,
    clip_dur_secs: f64,
    ignore_clip_id: Option<u64>,
    state: &EditorWorkspaceState,
) -> (f64, Option<f32>) {
    let pps = px_per_sec.max(0.01);
    let raw_t = f64::from((pointer_x - origin_x) / pps).max(0.0);
    if !state.timeline.auto_snapping {
        return (raw_t, None);
    }
    let thresh_secs = f64::from(8.0 / pps);
    let mut candidates = Vec::with_capacity(2 + state.timeline_clips.len() * 2);
    candidates.push(0.0_f64);
    candidates.push(state.timeline_playhead_secs.max(0.0));
    for c in &state.timeline_clips {
        if ignore_clip_id == Some(c.id) {
            continue;
        }
        candidates.push(c.start_secs);
        candidates.push(c.end_secs());
    }

    let mut best_dist = thresh_secs;
    let mut snapped_start = raw_t;
    let mut snap_x: Option<f32> = None;

    for cand in candidates {
        let d_left = (raw_t - cand).abs();
        if d_left < best_dist {
            best_dist = d_left;
            snapped_start = cand.max(0.0);
            snap_x = Some((origin_x + (cand as f32) * pps).round());
        }
        let cand_from_right = cand - clip_dur_secs;
        if cand_from_right >= 0.0 {
            let d_right = (raw_t - cand_from_right).abs();
            if d_right < best_dist {
                best_dist = d_right;
                snapped_start = cand_from_right;
                snap_x = Some((origin_x + (cand as f32) * pps).round());
            }
        }
    }
    (snapped_start, snap_x)
}

/// Resolves whether a dragged media clip targets the main track (full-height bordered gray
/// placeholder), an existing non-overlapping overlay track, or inserts a new overlay track above
/// (horizontal `1.5px` cyan insertion line matching `MainTimeLineHighlightTipsTrack.qml`).
fn compute_timeline_drag_target(
    pointer: Pos2,
    origin_x: f32,
    px_per_sec: f32,
    clip_dur_secs: f64,
    stack: &TimelineTrackStackLayout,
    state: &EditorWorkspaceState,
) -> TimelineDragTarget {
    let w = ((clip_dur_secs as f32) * px_per_sec).round().max(8.0);
    if state.timeline_clips.is_empty() {
        return TimelineDragTarget::ExistingTrack {
            track_index: 0,
            start_secs: 0.0,
            placeholder_rect: Rect::from_min_size(
                Pos2::new(origin_x.round(), stack.main_clip_min_y),
                Vec2::new(w, stack.main_clip_h),
            ),
            snap_line_x: None,
        };
    }

    // Main track (`track_index == 0`): pointer on or below the main track top edge -> append slot
    // matching exact full main-track clip height (`74px` at Default) + `2px` crisp gap after clip.
    if pointer.y >= stack.main.lane.min.y {
        let main_end = state.main_track_duration_secs();
        let gap = if main_end > 0.0 { 2.0 } else { 0.0 };
        let slot_x = (origin_x + (main_end as f32) * px_per_sec + gap).round();
        let slot_w = (w - gap).max(8.0);
        return TimelineDragTarget::ExistingTrack {
            track_index: 0,
            start_secs: main_end,
            placeholder_rect: Rect::from_min_size(
                Pos2::new(slot_x, stack.main_clip_min_y),
                Vec2::new(slot_w, stack.main_clip_h),
            ),
            snap_line_x: None,
        };
    }

    // Above the main track: snap horizontally and check existing overlay tracks or insert a new one.
    let (snapped_start, snap_line_x) =
        snap_drag_start_secs(pointer.x, origin_x, px_per_sec, clip_dur_secs, None, state);

    if pointer.y >= stack.overlay_clip_max_y {
        return TimelineDragTarget::InsertOverlayTrack {
            insert_track_index: 1,
            start_secs: snapped_start,
            insert_line_y: stack.overlay_clip_max_y.round(),
            snap_line_x,
        };
    }

    if let Some(top_ov) = stack.overlays.last() {
        if pointer.y < top_ov.lane.min.y {
            return TimelineDragTarget::InsertOverlayTrack {
                insert_track_index: top_ov.track_index + 1,
                start_secs: snapped_start,
                insert_line_y: (top_ov.lane.min.y - TIMELINE_TRACK_GAP).round(),
                snap_line_x,
            };
        }
        for ov in stack.overlays.iter().rev() {
            let ov_vis_max_y = ov.lane.max.y.min(stack.overlay_clip_max_y);
            if ov.lane.min.y >= stack.overlay_clip_max_y {
                continue;
            }
            if pointer.y >= ov.lane.min.y && pointer.y <= ov_vis_max_y {
                let edge_zone = ((ov_vis_max_y - ov.lane.min.y) / 6.0).clamp(4.0, 10.0);
                if pointer.y < ov.lane.min.y + edge_zone {
                    return TimelineDragTarget::InsertOverlayTrack {
                        insert_track_index: ov.track_index + 1,
                        start_secs: snapped_start,
                        insert_line_y: (ov.lane.min.y - TIMELINE_TRACK_GAP).round(),
                        snap_line_x,
                    };
                }
                if ov_vis_max_y == ov.lane.max.y && pointer.y > ov.lane.max.y - edge_zone {
                    return TimelineDragTarget::InsertOverlayTrack {
                        insert_track_index: ov.track_index,
                        start_secs: snapped_start,
                        insert_line_y: (ov.lane.max.y + 1.0).round(),
                        snap_line_x,
                    };
                }
                if !state.has_overlap_on_track(ov.track_index, snapped_start, clip_dur_secs, None) {
                    let sx = (origin_x + (snapped_start as f32) * px_per_sec).round();
                    return TimelineDragTarget::ExistingTrack {
                        track_index: ov.track_index,
                        start_secs: snapped_start,
                        placeholder_rect: Rect::from_min_size(
                            Pos2::new(sx, ov.clip_min_y),
                            Vec2::new(w, ov.clip_h),
                        ),
                        snap_line_x,
                    };
                }
                return TimelineDragTarget::InsertOverlayTrack {
                    insert_track_index: ov.track_index + 1,
                    start_secs: snapped_start,
                    insert_line_y: (ov.lane.min.y - TIMELINE_TRACK_GAP).round(),
                    snap_line_x,
                };
            }
            if pointer.y > ov_vis_max_y {
                return TimelineDragTarget::InsertOverlayTrack {
                    insert_track_index: ov.track_index,
                    start_secs: snapped_start,
                    insert_line_y: (ov_vis_max_y + 1.0).min(stack.overlay_clip_max_y).round(),
                    snap_line_x,
                };
            }
        }
    }

    // No overlay tracks yet (or right above main track): insert overlay track 1 with cyan line
    // directly along the top of the main track (`MainTimeLineHighlightTipsTrack.qml`).
    TimelineDragTarget::InsertOverlayTrack {
        insert_track_index: 1,
        start_secs: snapped_start,
        insert_line_y: (stack.main.lane.min.y - TIMELINE_TRACK_GAP).round(),
        snap_line_x,
    }
}

#[cfg(test)]
fn compute_main_track_layout(
    panel_rect: Rect,
    canvas: &TimelineCanvasLayout,
    clip_h: f32,
    scroll_x: f32,
) -> MainTrackLayout {
    let min_top = (canvas.header_divider.min.y + 6.0).round();
    let max_bot = (canvas.scrollbar_rect.min.y - 6.0).max(min_top + 36.0).round();
    let avail_h = (max_bot - min_top).max(36.0);
    let h = clip_h.min(avail_h).round();
    let cy = canvas.drop_rect.center().y.round();
    let top = (cy - h * 0.5).clamp(min_top, (max_bot - h).max(min_top)).round();
    let lane = Rect::from_min_max(
        Pos2::new(panel_rect.min.x, top),
        Pos2::new(panel_rect.max.x, top + h),
    );
    let lane_cy = lane.center().y.round();
    let mut header_icons = [Rect::NOTHING; 5];
    for (i, r) in header_icons.iter_mut().enumerate() {
        let cx = panel_rect.min.x + 15.0 + 24.0 * (i as f32);
        *r = Rect::from_center_size(Pos2::new(cx, lane_cy), Vec2::splat(16.0));
    }
    let cover = Rect::from_min_size(
        Pos2::new((canvas.playhead_min_x - scroll_x - 8.0 - 38.0).round(), lane_cy - 19.0),
        Vec2::splat(38.0),
    );
    MainTrackLayout {
        lane,
        header_icons,
        cover,
    }
}

/// CapCut 9.9 `VECTimelineRuler` (`VECreator.dll` `0x182949B8E`–`0x18294A480`, `MainTimeLine.qml` L1413–1432)
/// visual tokens and layout geometry:
/// - `topMargin`: `3.0` logical px (`timelinePrerenderIndicator.indicatorTotalHeightSpan`)
/// - `longLineHeight`: `10.0` logical (`drawLine(x, 0, x, 10)` w/ 1px pen = `11.0px` painted)
/// - `shortLineHeight`: `longLineHeight * 0.5` (`0x188326138 = 0.5`; `drawLine(x, 0, x, 5)` = `6.0px` painted)
/// - `textOffsetX`: `4.0` (`0x18a6d4f94 = 4`), `textYSub`: `1.0` (`0x1883172f0 = 1.0`), `OverlineRegular10` (`10.0px`)
/// - Colors on `#262626`: `longLineColor = #6D6D6D` (`Line_Level4`), `lineColor = #404040` (`Transparency_White_012`),
///   `textColor = #6C6C6C` (`Grey1`).
const RULER_TOP_MARGIN: f32 = 3.0;
const RULER_HEIGHT_EXPANDED: f32 = 24.0;
const RULER_LONG_TICK_H: f32 = 11.0;
const RULER_SHORT_TICK_H: f32 = 6.0;
const RULER_TEXT_OFFSET_X: f32 = 4.0;
const RULER_TEXT_CENTER_Y_OFF: f32 = 5.5;
const RULER_TEXT_SIZE: f32 = 10.0;
const RULER_LONG_TICK_COLOR: Color32 = Color32::from_rgb(0x6D, 0x6D, 0x6D);
const RULER_SHORT_TICK_COLOR: Color32 = Color32::from_rgb(0x40, 0x40, 0x40);
const RULER_TEXT_COLOR: Color32 = Color32::from_rgb(0x6C, 0x6C, 0x6C);
/// CapCut 9.9 `VECConstKeys::kRulerPixelSize1s` (`VECreator.dll` `0x1811c8000` = `3e-4 px/µs` = `300.0 px/s`):
/// threshold above which the ruler switches into frame intervals (`15f`, `10f`, `5f`, `3f`, `2f`)
/// and displays the translucent single-frame highlight box (`MainTimeLine.qml` L1788–1795).
const RULER_PIXEL_SIZE_1S: f32 = 300.0;
/// CapCut `LVColor.White1A` over `#262626` -> `#3F3F3F` (`media_1797070355940_5f34c175.png`).
const RULER_FRAME_MASK_COLOR: Color32 = Color32::from_rgba_premultiplied(29, 29, 29, 29);

/// Returns the active Timeline frame rate (clamped cleanly, defaulting to `30.0` fps).
fn active_timeline_fps(state: &EditorWorkspaceState) -> f32 {
    state
        .active_timeline_clip_at(state.timeline_playhead_secs)
        .map(|(_, a)| a.fps)
        .or_else(|| {
            state
                .timeline_clips
                .first()
                .and_then(|c| state.media_by_id(c.media_id))
                .map(|a| a.fps)
        })
        .filter(|fps| fps.is_finite() && *fps >= 1.0)
        .unwrap_or(30.0)
}

/// One CapCut `MainRulerAccuracy` tier (`VECreator.dll` `AVTimelineRulerAccuracyConfigImpl`
/// + `VECConstKeys::kRulerPixelSize*` `0x1811c7c90`–`0x1811c80e0`).
#[derive(Debug, Clone, Copy, PartialEq)]
struct RulerAccuracy {
    major_secs: f32,
    subdivisions: u32,
}

/// Selects CapCut 9.9's exact `MainRulerAccuracy` major interval and minor subdivision count from
/// `VECConstKeys::kRulerPixelSize*` (`px/µs × 1e6`):
/// - `<= 30`: `10s` (`10` sub), `<= 60`: `5s` (`10` sub), `<= 100`: `3s` (`6` sub),
/// - `<= 150`: `2s` (`10` sub), `<= 300` (`kRulerPixelSize1s`): `1s` (`10` sub),
/// - `<= 600`: `15f` (`5` sub), `<= 800`: `10f` (`10` sub), `<= 1000`: `5f` (`5` sub),
/// - `<= 1300`: `3f` (`3` sub), `> 1300`: `2f` (`2` sub).
fn select_ruler_accuracy(px_per_sec: f32, fps: f32) -> RulerAccuracy {
    let pps = px_per_sec.max(0.001);
    let f = fps.clamp(1.0, 240.0);
    if pps <= 0.008 {
        RulerAccuracy { major_secs: 36000.0, subdivisions: 10 }
    } else if pps <= 0.016 {
        RulerAccuracy { major_secs: 18000.0, subdivisions: 10 }
    } else if pps <= 0.026 {
        RulerAccuracy { major_secs: 10800.0, subdivisions: 6 }
    } else if pps <= 0.04 {
        RulerAccuracy { major_secs: 7200.0, subdivisions: 10 }
    } else if pps <= 0.08 {
        RulerAccuracy { major_secs: 3600.0, subdivisions: 10 }
    } else if pps <= 0.16 {
        RulerAccuracy { major_secs: 1800.0, subdivisions: 10 }
    } else if pps <= 0.5 {
        RulerAccuracy { major_secs: 600.0, subdivisions: 10 }
    } else if pps <= 1.0 {
        RulerAccuracy { major_secs: 300.0, subdivisions: 10 }
    } else if pps <= 1.6 {
        RulerAccuracy { major_secs: 180.0, subdivisions: 6 }
    } else if pps <= 2.5 {
        RulerAccuracy { major_secs: 120.0, subdivisions: 10 }
    } else if pps <= 5.0 {
        RulerAccuracy { major_secs: 60.0, subdivisions: 10 }
    } else if pps <= 10.0 {
        RulerAccuracy { major_secs: 30.0, subdivisions: 10 }
    } else if pps <= 30.0 {
        RulerAccuracy { major_secs: 10.0, subdivisions: 10 }
    } else if pps <= 60.0 {
        RulerAccuracy { major_secs: 5.0, subdivisions: 10 }
    } else if pps <= 100.0 {
        RulerAccuracy { major_secs: 3.0, subdivisions: 6 }
    } else if pps <= 150.0 {
        RulerAccuracy { major_secs: 2.0, subdivisions: 10 }
    } else if pps <= RULER_PIXEL_SIZE_1S {
        RulerAccuracy { major_secs: 1.0, subdivisions: 10 }
    } else if pps <= 600.0 {
        RulerAccuracy { major_secs: 15.0 / f, subdivisions: 5 }
    } else if pps <= 800.0 {
        RulerAccuracy { major_secs: 10.0 / f, subdivisions: 10 }
    } else if pps <= 1000.0 {
        RulerAccuracy { major_secs: 5.0 / f, subdivisions: 5 }
    } else if pps <= 1300.0 {
        RulerAccuracy { major_secs: 3.0 / f, subdivisions: 3 }
    } else {
        RulerAccuracy { major_secs: 2.0 / f, subdivisions: 2 }
    }
}

/// Computes CapCut 9.9's single-frame highlight rectangle (`MainTimeLine.qml` L1788–1795) beside
/// the playhead when `px_per_sec > RULER_PIXEL_SIZE_1S` (`300.0 px/s`).
fn compute_playhead_frame_highlight_rect(
    playhead_x: f32,
    ruler_top: f32,
    px_per_sec: f32,
    fps: f32,
    ruler_clip: Rect,
) -> Option<Rect> {
    if px_per_sec <= RULER_PIXEL_SIZE_1S {
        return None;
    }
    let frame_w = (px_per_sec / fps.clamp(1.0, 240.0)).round().max(2.0);
    let raw = Rect::from_min_size(
        Pos2::new(playhead_x.round(), ruler_top.round()),
        Vec2::new(frame_w, RULER_HEIGHT_EXPANDED),
    );
    let clipped = raw.intersect(ruler_clip);
    clipped.is_positive().then_some(clipped)
}

/// Formats a CapCut ruler label (`00:00`, `00:10`, `01:30`, `1:00:00`, or unpadded sub-second
/// `5f`, `10f`, `15f`, `20f` matching `VECreator.dll` `0x18265a820`–`0x18265a99f`).
fn format_ruler_label(secs: f64, major_secs: f32, fps: f32) -> String {
    let s = secs.max(0.0);
    let f = f64::from(fps.clamp(1.0, 240.0)).round() as u64;
    if major_secs < 0.99 && f > 0 {
        let total_frames = (s * (f as f64)).round() as u64;
        let rem_frames = total_frames % f;
        if rem_frames != 0 {
            return format!("{rem_frames}f");
        }
        let whole_secs = total_frames / f;
        let (h, m, sec) = (whole_secs / 3600, (whole_secs % 3600) / 60, whole_secs % 60);
        return if h > 0 {
            format!("{h}:{m:02}:{sec:02}")
        } else {
            format!("{m:02}:{sec:02}")
        };
    }
    let total = s.round() as u64;
    let (h, m, sec) = (total / 3600, (total % 3600) / 60, total % 60);
    if h > 0 {
        format!("{h}:{m:02}:{sec:02}")
    } else {
        format!("{m:02}:{sec:02}")
    }
}

/// Paints CapCut 9.9's `VECTimelineRuler` (`0x18294A180`–`0x18294A480` 2-pass algorithm):
/// - Pass 1: all vertical ticks across visible span (`1px × 11px` `#6D6D6D` major every `subdivisions`,
///   `1px × 6px` `#404040` minor in between, top-aligned at `tb_rect.max.y + 3.0`).
/// - Pass 2: `OverlineRegular10` (`10px Regular`, `#6C6C6C`) timecode labels at `(major_x + 4.0, tick_top + 5.5)`.
#[allow(clippy::too_many_arguments)]
fn paint_timeline_ruler(
    ui: &mut egui::Ui,
    canvas: &TimelineCanvasLayout,
    panel_rect: Rect,
    tb_rect: Rect,
    origin_x: f32,
    px_per_sec: f32,
    fps: f32,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let top = tb_rect.max.y.round();
    let tick_top = top + RULER_TOP_MARGIN;
    let x_max = panel_rect.max.x - 4.0;
    let clip = Rect::from_min_max(
        Pos2::new(canvas.header_divider.max.x, top),
        Pos2::new(x_max, top + RULER_HEIGHT_EXPANDED),
    );
    let acc = select_ruler_accuracy(px_per_sec, fps);
    let major_px = acc.major_secs * px_per_sec;
    let minor_px = major_px / (acc.subdivisions as f32);
    if minor_px <= 0.5 {
        return;
    }
    let panel_bg = rgb(EditorPalette::PANEL_BG);
    let first_minor = ((clip.min.x - origin_x) / minor_px).floor().max(0.0) as u32;
    let first_major = ((clip.min.x - origin_x) / major_px)
        .floor()
        .max(0.0) as u32;
    let start_major = first_major.saturating_sub(1);

    ui.scope_builder(egui::UiBuilder::new().max_rect(clip), |ui| {
        ui.set_clip_rect(clip);

        // Pass 1 (`0x18294A2B2`): draw all major + minor ticks top-aligned at `tick_top`.
        let mut minor_idx = first_minor;
        let mut count = 0_u32;
        while count < 1000 {
            let x = (origin_x + (minor_idx as f32) * minor_px).round();
            if x > x_max {
                break;
            }
            if x >= clip.min.x {
                let is_major = (minor_idx % acc.subdivisions) == 0;
                let (h, col) = if is_major {
                    (RULER_LONG_TICK_H, RULER_LONG_TICK_COLOR)
                } else {
                    (RULER_SHORT_TICK_H, RULER_SHORT_TICK_COLOR)
                };
                ui.painter().rect_filled(
                    Rect::from_min_size(Pos2::new(x, tick_top), Vec2::new(1.0, h)),
                    CornerRadius::ZERO,
                    col,
                );
            }
            minor_idx += 1;
            count += 1;
        }

        // Pass 2 (`0x18294A3A0`): draw `OverlineRegular10` timecode labels on top of ticks.
        let mut major_idx = start_major;
        let mut label_count = 0_u32;
        while label_count < 1000 {
            let text_x = (origin_x + (major_idx as f32) * major_px).round() + RULER_TEXT_OFFSET_X;
            if text_x > x_max {
                break;
            }
            let secs = f64::from(major_idx) * f64::from(acc.major_secs);
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(text_x, tick_top + RULER_TEXT_CENTER_Y_OFF),
                &format_ruler_label(secs, acc.major_secs, fps),
                RULER_TEXT_SIZE,
                CtWeight::Regular,
                RULER_TEXT_COLOR,
                panel_bg,
            );
            major_idx += 1;
            label_count += 1;
        }
    });
}

/// CapCut 9.9 `VECTimelineCursor::paint` (`0x1829ca774–0x1829ca8cb`):
/// draws an antialiased `round(dpr)/dpr` white vertical line centered on integer `x = 7`
/// (`drawLine(7, 14, 7, height)`), straddling 2 adjacent physical pixels at ~47% alpha (`alpha = 120`,
/// compositing on `#262626` to RGB `133..147`).
const PLAYHEAD_STEM_COLOR: Color32 = Color32::from_rgba_premultiplied(120, 120, 120, 120);

fn compute_playhead_stem_rect(x: f32, top_y: f32, bottom_y: f32, ppp: f32) -> Rect {
    let half_w = 1.0 / ppp.clamp(1.0, 4.0);
    Rect::from_min_max(Pos2::new(x - half_w, top_y), Pos2::new(x + half_w, bottom_y))
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct PlayheadScrubStep {
    scrubbing: bool,
    last_x: Option<f32>,
    seek_to_x: Option<f32>,
}

/// Pure state machine matching CapCut 9.9 `MainTimeLine.qml` (`cursor.pressed`, `headerMouseArea`,
/// `cursorMouseArea`, `timelineRulerMouseArea`) for both primary and secondary mouse buttons.
#[allow(clippy::too_many_arguments)]
fn resolve_playhead_scrub_step(
    was_scrubbing: bool,
    prev_last_x: Option<f32>,
    any_pressed: bool,
    any_down: bool,
    pointer_x: Option<f32>,
    in_head: bool,
    in_stem: bool,
    in_ruler: bool,
    blocked: bool,
) -> PlayheadScrubStep {
    if was_scrubbing {
        if !any_down {
            return PlayheadScrubStep {
                scrubbing: false,
                last_x: None,
                seek_to_x: None,
            };
        }
        if let Some(px) = pointer_x {
            let moved = prev_last_x.is_none_or(|lx| (px - lx).abs() >= 0.5);
            return PlayheadScrubStep {
                scrubbing: true,
                last_x: if moved { Some(px) } else { prev_last_x },
                seek_to_x: if moved { Some(px) } else { None },
            };
        }
        return PlayheadScrubStep {
            scrubbing: true,
            last_x: prev_last_x,
            seek_to_x: None,
        };
    }

    if any_pressed && !blocked {
        if let Some(px) = pointer_x {
            if in_head || in_stem || in_ruler {
                return PlayheadScrubStep {
                    scrubbing: true,
                    last_x: Some(px),
                    seek_to_x: if in_ruler && !in_head { Some(px) } else { None },
                };
            }
        }
    }

    PlayheadScrubStep {
        scrubbing: false,
        last_x: None,
        seek_to_x: None,
    }
}

/// Moves the Timeline playhead to pointer `x`, switching the Player to `Player-Timeline 01`.
/// When zoomed into CapCut frame view (`px_per_sec > RULER_PIXEL_SIZE_1S`), snaps cleanly onto
/// discrete frame ticks so the playhead stem and 1-frame highlight box lock between adjacent frames.
fn scrub_timeline_playhead(
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    origin_x: f32,
    px_per_sec: f32,
    x: f32,
    ctx: &egui::Context,
) {
    let total = state.timeline_duration_secs();
    let raw_t = (f64::from((x - origin_x) / px_per_sec.max(0.01))).clamp(0.0, total);
    let t = if px_per_sec > RULER_PIXEL_SIZE_1S {
        let fps = f64::from(active_timeline_fps(state));
        ((raw_t * fps).round() / fps).clamp(0.0, total)
    } else {
        raw_t
    };
    state.timeline_playhead_secs = t;
    if state.selected_media_id.is_some() {
        state.selected_media_id = None;
        ui_state.reset_player_cache();
    }
    state.is_playing = false;
    ui_state.stop_playback();
    ui_state.scrub_cache.set_playback_active(false);
    ui_state.timeline_seek_dirty = true;
    ctx.request_repaint();
}

/// `Delete left (Q)` / `Delete right (W)`: splits the selected clip at the playhead and removes one side
/// as a single undoable edit.
fn delete_side_of_playhead(state: &mut EditorWorkspaceState, left: bool) -> bool {
    let Some(sel_track) = state.selected_timeline_clip().map(|c| c.track_index) else {
        return false;
    };
    if state.is_track_locked(sel_track) {
        return false;
    }
    let undo_len = state.timeline_undo_stack.len();
    if !state.split_selected_timeline_clip() {
        return false;
    }
    let right_id = state.selected_timeline_clip_id;
    let Some(idx) = state.timeline_clips.iter().position(|c| Some(c.id) == right_id) else {
        return true;
    };
    if idx == 0 || state.timeline_clips[idx - 1].track_index != sel_track {
        return true;
    }
    let left_id = state.timeline_clips[idx - 1].id;
    if left {
        state.selected_timeline_clip_id = Some(left_id);
        state.delete_selected_timeline_clip();
        state.selected_timeline_clip_id = right_id;
        if let Some(c) = state.selected_timeline_clip() {
            state.timeline_playhead_secs = c.start_secs;
        }
    } else {
        state.delete_selected_timeline_clip();
        state.selected_timeline_clip_id = Some(left_id);
    }
    state.timeline_undo_stack.truncate(undo_len + 1);
    true
}

/// Applies a clip's `Transform` (`Scale`, `Position X/Y`) to the fitted Player frame rect.
fn apply_video_transform_rect(base: Rect, src_w: f32, tf: &VideoTransform) -> Rect {
    let sx = tf.scale_x / 100.0;
    let sy = if tf.uniform_scale { sx } else { tf.scale_y / 100.0 };
    let unit = base.width() / src_w.max(1.0);
    let center = base.center() + Vec2::new(tf.pos_x * unit, -tf.pos_y * unit);
    Rect::from_center_size(center, Vec2::new(base.width() * sx, base.height() * sy))
}

/// Accumulated per-frame clip interactions shared across the overlay and main-track Z-passes.
#[derive(Default)]
struct TimelineClipPassOut {
    clicked_clip: Option<u64>,
    over_any_clip: bool,
    trim_delta: Option<(u64, bool, f64, bool, bool)>,
    volume_update: Option<(u64, f32, bool, bool)>,
    volume_tooltip: Option<(Pos2, String)>,
    started_body_drag: Option<TimelineClipDragState>,
}

/// Renders one Z-pass of Timeline clips (either overlay clips `main_pass == false` clipped above
/// `bottomAdsorbRect`, or main-track clips `main_pass == true` clipped to `canvas_clip`).
#[allow(clippy::too_many_arguments)]
fn show_timeline_clips_pass(
    ui: &mut egui::Ui,
    clips: &[TimelineClip],
    main_pass: bool,
    clip_bounds: Rect,
    stack: &TimelineTrackStackLayout,
    origin_x: f32,
    px_per_sec: f32,
    waveform_size: AudioWaveformSize,
    state: &EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    drag_media: Option<u64>,
    pointer: Option<Pos2>,
    out: &mut TimelineClipPassOut,
) {
    if !clip_bounds.is_positive() {
        return;
    }
    let primary_down = ui.input(|i| i.pointer.primary_down());

    for clip in clips {
        if (clip.track_index == 0) != main_pass {
            continue;
        }
        let Some(asset) = state.media_by_id(clip.media_id).cloned() else {
            continue;
        };
        let (clip_min_y, clip_band_h) = stack.clip_vertical_band(clip.track_index);
        let track_locked = state.is_track_locked(clip.track_index);
        let track_hidden = state.is_track_hidden(clip.track_index);
        let track_muted = state.is_track_muted(clip.track_index);
        let x0 = (origin_x + (clip.start_secs as f32) * px_per_sec).round();
        let w = ((clip.duration_secs() as f32) * px_per_sec).round().max(4.0);
        let clip_rect = Rect::from_min_size(Pos2::new(x0, clip_min_y), Vec2::new(w, clip_band_h));
        let vis = clip_rect.intersect(clip_bounds);
        if !vis.is_positive() {
            continue;
        }
        let pointer_in_clip = pointer.is_some_and(|p| vis.contains(p));
        if pointer_in_clip {
            out.over_any_clip = true;
        }

        let resp = ui.interact(
            vis,
            egui::Id::NULL.with(("ed_tl_clip", clip.id)),
            Sense::click_and_drag(),
        );
        if resp.clicked() && !track_locked {
            out.clicked_clip = Some(clip.id);
        }

        // Left / right `6px` clip edge trim handles (`MainTimeLineSegmentVideo.qml`: `cursor_cut_left`/`right`).
        let mut edge_hovered = false;
        if !track_locked
            && clip_rect.width() >= 14.0
            && !ui_state.dragging_timeline_clip.is_some_and(|d| d.active)
        {
            for is_left in [true, false] {
                let edge_rect = if is_left {
                    Rect::from_min_size(clip_rect.min, Vec2::new(6.0, clip_rect.height()))
                } else {
                    Rect::from_min_size(
                        Pos2::new(clip_rect.max.x - 6.0, clip_rect.min.y),
                        Vec2::new(6.0, clip_rect.height()),
                    )
                };
                let edge_vis = edge_rect.intersect(clip_bounds);
                if !edge_vis.is_positive() {
                    continue;
                }
                let eresp = ui.interact(
                    edge_vis,
                    egui::Id::NULL.with(("ed_tl_clip_trim", clip.id, is_left)),
                    Sense::drag(),
                );
                if eresp.hovered() || eresp.dragged() {
                    edge_hovered = true;
                    out.over_any_clip = true;
                    let cur = if is_left {
                        &editor_icons.cursor_cut_left
                    } else {
                        &editor_icons.cursor_cut_right
                    };
                    ui.ctx().set_cursor_image(Some(cur.clone()));
                }
                if eresp.drag_started() || eresp.dragged() || eresp.drag_stopped() {
                    let dx_secs = f64::from(eresp.drag_delta().x / px_per_sec.max(0.01));
                    out.trim_delta = Some((
                        clip.id,
                        is_left,
                        dx_secs,
                        eresp.drag_started(),
                        eresp.drag_stopped(),
                    ));
                }
            }
        }

        // Interactive horizontal audio volume line (`MainTimeLineSegmentVideo.qml` `SegmentKeyFrameAudioLine`
        // L1587-1693 + `VECreator.dll` `0x182a0b460`/`0x182a0b530` log dB curve + `0x182a0889a` `SizeVerCursor`).
        let mut live_clip = clip.clone();
        let has_audio_strip = asset.kind != MediaAssetKind::Photo;
        let wave_h = waveform_size.waveform_height_px(clip_rect.height(), TIMELINE_CLIP_HEAD_H);
        let wave_rect = Rect::from_min_max(
            Pos2::new(
                clip_rect.min.x,
                (clip_rect.max.y - wave_h).max(clip_rect.min.y + TIMELINE_CLIP_HEAD_H),
            ),
            clip_rect.max,
        );
        let mut vol_hovered_or_dragged = false;
        if has_audio_strip
            && !track_locked
            && ui_state.trimming_clip.is_none()
            && !ui_state.dragging_timeline_clip.is_some_and(|d| d.active)
            && wave_rect.height() >= 4.0
            && clip_rect.width() >= 16.0
        {
            let cur_vol_y = wave_rect.min.y + volume_db_to_y(live_clip.volume_db, wave_rect.height());
            let vol_hit = Rect::from_min_max(
                Pos2::new(clip_rect.min.x + 6.0, cur_vol_y - 4.0),
                Pos2::new(clip_rect.max.x - 6.0, cur_vol_y + 4.0),
            )
            .intersect(clip_bounds);
            let is_dragging_this = ui_state.dragging_volume_clip_id == Some(clip.id);
            let interact_rect = if is_dragging_this && !vol_hit.is_positive() {
                vis
            } else {
                vol_hit
            };
            if interact_rect.is_positive() {
                let vresp = ui.interact(
                    interact_rect,
                    egui::Id::NULL.with(("ed_tl_clip_vol", clip.id)),
                    Sense::click_and_drag(),
                );
                let vol_pressed = vresp.is_pointer_button_down_on() || vresp.dragged();
                if !edge_hovered && (vresp.hovered() || vol_pressed) {
                    vol_hovered_or_dragged = true;
                    out.over_any_clip = true;
                    ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
                }
                if vol_pressed {
                    let started = !is_dragging_this;
                    if let Some(p) = vresp.interact_pointer_pos().or(pointer) {
                        let new_db = if vresp.dragged() {
                            let local_y = (p.y - wave_rect.min.y).clamp(0.0, wave_rect.height());
                            let raw_db = y_to_volume_db(local_y, wave_rect.height());
                            let rounded = (raw_db * 10.0).round() / 10.0;
                            if rounded.abs() < 0.05 { 0.0 } else { rounded }
                        } else {
                            live_clip.volume_db
                        };
                        live_clip.volume_db = new_db;
                        out.volume_update = Some((clip.id, new_db, started, false));
                        let tip_local_y = (p.y - wave_rect.min.y)
                            .clamp(-wave_rect.height() * 0.5, wave_rect.height());
                        let tip_anchor = Pos2::new(
                            p.x.clamp(vis.min.x, vis.max.x),
                            wave_rect.min.y + tip_local_y,
                        );
                        out.volume_tooltip = Some((tip_anchor, format_volume_db_tip(new_db)));
                    }
                } else if is_dragging_this || vresp.drag_stopped() {
                    out.volume_update = Some((clip.id, live_clip.volume_db, false, true));
                }
            }
        }

        // Start intra-timeline clip body drag candidate when pressing anywhere on the clip body
        // outside trim edges and the audio volume line (`frame_020` -> `frame_024` -> `frame_026`).
        if !track_locked
            && !edge_hovered
            && !vol_hovered_or_dragged
            && ui_state.trimming_clip.is_none()
            && ui_state.dragging_volume_clip_id.is_none()
            && ui_state.dragging_timeline_clip.is_none()
            && drag_media.is_none()
            && !ui_state.playhead_scrubbing
            && out.started_body_drag.is_none()
            && resp.is_pointer_button_down_on()
            && primary_down
        {
            if let Some(p) = resp.interact_pointer_pos().or(pointer) {
                out.started_body_drag = Some(TimelineClipDragState {
                    clip_id: clip.id,
                    grab_offset_x: p.x - clip_rect.min.x,
                    press_pos: p,
                    active: false,
                    undo_pushed: false,
                    pending_insert_track: None,
                    snap_line_x: None,
                });
            }
        }

        let selected = state.selected_timeline_clip_id == Some(clip.id)
            || out
                .volume_update
                .is_some_and(|(id, _, _, stopped)| id == clip.id && !stopped);
        let clip_hovered = pointer_in_clip
            || edge_hovered
            || vol_hovered_or_dragged
            || ui_state.trimming_clip.is_some_and(|(id, _)| id == clip.id)
            || ui_state
                .dragging_timeline_clip
                .is_some_and(|d| d.active && d.clip_id == clip.id);
        ui.scope_builder(egui::UiBuilder::new().max_rect(vis), |ui| {
            ui.set_clip_rect(vis);
            paint_timeline_clip(
                ui,
                clip_rect,
                &live_clip,
                &asset,
                px_per_sec,
                waveform_size,
                track_muted,
                vol_hovered_or_dragged,
                ui_state,
                cleartype_text,
            );
            if track_hidden || track_locked {
                ui.painter().rect_filled(
                    clip_rect,
                    CornerRadius::same(4),
                    Color32::from_rgba_unmultiplied(0, 0, 0, 110),
                );
            }
            if selected {
                ui.painter().rect_stroke(
                    clip_rect,
                    CornerRadius::same(4),
                    Stroke::new(2.0, Color32::WHITE),
                    StrokeKind::Inside,
                );
            }
            // Hover fade-in / fade-out circular anchors (`MainTimeLineSegmentVideo.qml` L402-436:
            // `8×8` white ring + `4×4` dark core at bottom-left/right above waveform edge).
            if clip_hovered && !track_locked && clip_rect.width() >= 24.0 {
                let anchor_y = (clip_rect.max.y - wave_h.max(12.0))
                    .clamp(clip_rect.min.y + 20.0, clip_rect.max.y - 6.0)
                    .round();
                for ax in [clip_rect.min.x + 5.0, clip_rect.max.x - 5.0] {
                    let center = Pos2::new(ax.round(), anchor_y);
                    ui.painter().circle_filled(center, 4.0, Color32::WHITE);
                    ui.painter()
                        .circle_filled(center, 2.0, Color32::from_rgb(0x14, 0x14, 0x14));
                }
            }
        });
    }
}

/// Renders the populated timeline track stack in exact CapCut Z-order:
/// 1. Vertically scrollable overlay video tracks (`track_index >= 1`) + 5-icon headers + overlay clips,
///    clipped strictly above `bottomAdsorbRect` when adsorbed.
/// 2. CapCut `bottomAdsorbRect` (`Fill_Background_Level4` `#2F2F2F` + `1px #000000` top hairline).
/// 3. Main video track (`track_index == 0`) lane, 5-icon header, `Cover` tile, and main clips.
/// 4. Active clip/media drag cues (placeholders, cyan insert/snap lines, `50px` ghost) + vertical scrollbar.
/// Returns `(over_any_clip, hovered_header_tooltip)`.
#[allow(clippy::too_many_arguments)]
fn show_main_track_content(
    ui: &mut egui::Ui,
    panel_rect: Rect,
    canvas: &TimelineCanvasLayout,
    origin_x: f32,
    px_per_sec: f32,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    drag_media: Option<u64>,
    pointer: Option<Pos2>,
) -> (bool, Option<(Pos2, &'static str)>) {
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let now = ui.input(|i| i.time);
    let has_clips = !state.timeline_clips.is_empty();
    let clip_h = if has_clips {
        state.main_track.height_mode.clip_height_px()
    } else {
        TIMELINE_EMPTY_MAIN_CLIP_H
    };
    let mut stack = compute_timeline_track_stack(
        panel_rect,
        canvas,
        clip_h,
        state.overlay_track_count(),
        ui_state.timeline_scroll_x,
        ui_state.timeline_scroll_y,
    );
    ui_state.timeline_scroll_y = stack.scroll_y;

    // Process active intra-timeline clip body drag BEFORE painting so the clip slides with 0-frame lag
    // (matching CapCut's realtime horizontal slide in `frame_024` + vertical track switch/insertion).
    let (primary_down, esc_pressed) =
        ui.input(|i| (i.pointer.primary_down(), i.key_pressed(egui::Key::Escape)));
    if ui_state.trimming_clip.is_some()
        || ui_state.dragging_volume_clip_id.is_some()
        || ui_state.playhead_scrubbing
        || drag_media.is_some()
    {
        ui_state.dragging_timeline_clip = None;
    } else if let Some(mut drag) = ui_state.dragging_timeline_clip {
        let mut recompute_stack = false;
        if esc_pressed {
            if drag.active && drag.undo_pushed {
                if let Some(prev) = state.timeline_undo_stack.pop() {
                    state.timeline_clips = prev;
                    state.finish_clip_move_cleanup();
                    recompute_stack = true;
                }
            }
            ui_state.dragging_timeline_clip = None;
        } else if !primary_down {
            if drag.active {
                if let Some((ins_track, _, start_secs)) = drag.pending_insert_track {
                    let prev_ov = state.overlay_track_count();
                    state.move_timeline_clip(drag.clip_id, ins_track, start_secs, true);
                    if state.overlay_track_count() > prev_ov && ins_track > prev_ov {
                        ui_state.timeline_scroll_y = 0.0;
                    }
                }
                state.finish_clip_move_cleanup();
                ui_state.reset_player_cache();
                recompute_stack = true;
            }
            ui_state.dragging_timeline_clip = None;
        } else if let Some(p) = pointer {
            if !drag.active && (p - drag.press_pos).length() >= 4.0 {
                drag.active = true;
                state.selected_timeline_clip_id = Some(drag.clip_id);
                if !drag.undo_pushed {
                    state.timeline_undo_stack.push(state.timeline_clips.clone());
                    state.timeline_redo_stack.clear();
                    drag.undo_pushed = true;
                }
            }
            if drag.active {
                ui.ctx().request_repaint();
                if let Some((cur_track, clip_dur)) = state
                    .timeline_clips
                    .iter()
                    .find(|c| c.id == drag.clip_id)
                    .map(|c| (c.track_index, c.duration_secs()))
                {
                    let raw_left_x = p.x - drag.grab_offset_x;
                    let (snapped_start, snap_x) = snap_drag_start_secs(
                        raw_left_x,
                        origin_x,
                        px_per_sec,
                        clip_dur,
                        Some(drag.clip_id),
                        state,
                    );
                    drag.snap_line_x = snap_x;
                    drag.pending_insert_track = None;

                    if p.y >= stack.main.lane.min.y {
                        if cur_track == 0
                            || state.timeline.main_track_magnet
                            || !state.has_overlap_on_track(0, snapped_start, clip_dur, Some(drag.clip_id))
                        {
                            state.move_timeline_clip(drag.clip_id, 0, snapped_start, false);
                        }
                    } else {
                        let main_count = state
                            .timeline_clips
                            .iter()
                            .filter(|c| c.track_index == 0)
                            .count();
                        let can_leave_main = cur_track > 0 || main_count > 1;
                        if can_leave_main {
                            if let Some(top_ov) = stack.overlays.last().copied() {
                                if p.y < top_ov.lane.min.y {
                                    let other_on_top = state
                                        .timeline_clips
                                        .iter()
                                        .filter(|c| c.track_index == top_ov.track_index && c.id != drag.clip_id)
                                        .count();
                                    if cur_track != top_ov.track_index || other_on_top > 0 {
                                        drag.pending_insert_track = Some((
                                            top_ov.track_index + 1,
                                            (top_ov.lane.min.y - TIMELINE_TRACK_GAP).round(),
                                            snapped_start,
                                        ));
                                    }
                                    if cur_track > 0 {
                                        state.move_timeline_clip(drag.clip_id, cur_track, snapped_start, false);
                                    }
                                } else {
                                    let mut matched_ov = false;
                                    for ov in stack.overlays.iter().rev() {
                                        let ov_vis_max_y = ov.lane.max.y.min(stack.overlay_clip_max_y);
                                        if ov.lane.min.y >= stack.overlay_clip_max_y {
                                            continue;
                                        }
                                        if p.y >= ov.lane.min.y && p.y <= ov_vis_max_y {
                                            matched_ov = true;
                                            if !state.has_overlap_on_track(
                                                ov.track_index,
                                                snapped_start,
                                                clip_dur,
                                                Some(drag.clip_id),
                                            ) {
                                                state.move_timeline_clip(
                                                    drag.clip_id,
                                                    ov.track_index,
                                                    snapped_start,
                                                    false,
                                                );
                                            } else {
                                                drag.pending_insert_track = Some((
                                                    ov.track_index + 1,
                                                    (ov.lane.min.y - TIMELINE_TRACK_GAP).round(),
                                                    snapped_start,
                                                ));
                                            }
                                            break;
                                        }
                                    }
                                    if !matched_ov && cur_track > 0 {
                                        state.move_timeline_clip(drag.clip_id, cur_track, snapped_start, false);
                                    }
                                }
                            } else {
                                drag.pending_insert_track = Some((
                                    1,
                                    (stack.main.lane.min.y - TIMELINE_TRACK_GAP).round(),
                                    snapped_start,
                                ));
                            }
                        } else {
                            state.move_timeline_clip(drag.clip_id, 0, snapped_start, false);
                        }
                    }
                }
            }
            ui_state.dragging_timeline_clip = Some(drag);
        } else {
            ui_state.dragging_timeline_clip = Some(drag);
        }
        if recompute_stack {
            stack = compute_timeline_track_stack(
                panel_rect,
                canvas,
                clip_h,
                state.overlay_track_count(),
                ui_state.timeline_scroll_x,
                ui_state.timeline_scroll_y,
            );
            ui_state.timeline_scroll_y = stack.scroll_y;
        }
    }

    let layout = stack.main;
    let canvas_clip = Rect::from_min_max(
        Pos2::new(canvas.header_divider.max.x, canvas.header_divider.min.y),
        Pos2::new(panel_rect.max.x - 6.0, canvas.scrollbar_rect.min.y - 2.0),
    );
    let overlay_canvas_clip = Rect::from_min_max(
        canvas_clip.min,
        Pos2::new(canvas_clip.max.x, stack.overlay_clip_max_y.min(canvas_clip.max.y)),
    );
    let overlay_header_clip = Rect::from_min_max(
        Pos2::new(panel_rect.min.x, canvas.header_divider.min.y),
        Pos2::new(canvas.header_divider.min.x, stack.overlay_clip_max_y),
    );
    let main_header_clip = Rect::from_min_max(
        Pos2::new(panel_rect.min.x, canvas.header_divider.min.y),
        Pos2::new(canvas.header_divider.min.x, canvas.scrollbar_rect.min.y),
    );
    let mut header_tip: Option<(Pos2, &'static str)> = None;
    ui_state.pending_timeline_drop = None;

    // Blank canvas click deselects the Timeline clip (`Project | Details`) AND jumps playhead to clicked X.
    let blank_resp = ui.interact(canvas_clip, egui::Id::NULL.with("ed_tl_canvas_blank"), Sense::click());

    let dragging_clip_active = ui_state.dragging_timeline_clip.is_some_and(|d| d.active);
    let selected_track = if dragging_clip_active {
        None
    } else {
        state.selected_timeline_clip().map(|c| c.track_index)
    };
    let clips = state.timeline_clips.clone();
    let waveform_size = state.main_track.waveform_size;
    let mut clip_pass_out = TimelineClipPassOut {
        over_any_clip: ui_state.trimming_clip.is_some()
            || ui_state.dragging_volume_clip_id.is_some()
            || ui_state.dragging_timeline_clip.is_some(),
        ..TimelineClipPassOut::default()
    };

    // --- Z-Pass 1: Overlay video tracks (`track_index >= 1`) clipped strictly above `bottomAdsorbRect` ---
    if has_clips || drag_media.is_some() {
        for ov in &stack.overlays {
            let highlighted = selected_track == Some(ov.track_index);
            let lane_bg = if highlighted {
                Color32::from_rgb(0x2E, 0x2E, 0x2E)
            } else {
                Color32::from_rgb(0x28, 0x28, 0x28)
            };
            let ov_canvas_lane = Rect::from_min_max(
                Pos2::new(overlay_canvas_clip.min.x, ov.lane.min.y),
                Pos2::new(overlay_canvas_clip.max.x, ov.lane.max.y),
            )
            .intersect(overlay_canvas_clip);
            if ov_canvas_lane.is_positive() {
                ui.painter()
                    .rect_filled(ov_canvas_lane, CornerRadius::ZERO, lane_bg);
                if highlighted {
                    let line_col = Color32::from_rgb(0x33, 0x33, 0x33);
                    if ov.lane.min.y >= overlay_canvas_clip.min.y {
                        ui.painter().rect_filled(
                            Rect::from_min_size(
                                Pos2::new(ov_canvas_lane.min.x, ov.lane.min.y),
                                Vec2::new(ov_canvas_lane.width(), 1.0),
                            ),
                            CornerRadius::ZERO,
                            line_col,
                        );
                    }
                    if ov.lane.max.y - 1.0 <= overlay_canvas_clip.max.y {
                        ui.painter().rect_filled(
                            Rect::from_min_size(
                                Pos2::new(ov_canvas_lane.min.x, ov.lane.max.y - 1.0),
                                Vec2::new(ov_canvas_lane.width(), 1.0),
                            ),
                            CornerRadius::ZERO,
                            line_col,
                        );
                    }
                }
            }
            let ov_header_band = Rect::from_min_max(
                Pos2::new(panel_rect.min.x, ov.lane.min.y),
                Pos2::new(canvas.header_divider.min.x, ov.lane.max.y),
            )
            .intersect(overlay_header_clip);
            if ov_header_band.is_positive() {
                ui.painter().rect_filled(
                    ov_header_band,
                    CornerRadius::ZERO,
                    Color32::from_rgb(0x29, 0x29, 0x29),
                );
                if !ui_state.timeline_header_folded {
                    let hlane_resp = ui.interact(
                        ov_header_band,
                        egui::Id::NULL.with(("ed_ov_th_lane_ctx", ov.track_index)),
                        Sense::click(),
                    );
                    if hlane_resp.secondary_clicked() {
                        let anchor = hlane_resp.interact_pointer_pos().unwrap_or_else(|| {
                            Pos2::new(ov.header_icons[4].min.x, ov.header_icons[4].max.y + 4.0)
                        });
                        ui_state.track_more_anchor = anchor;
                        ui_state.track_more_menu_open = true;
                        ui_state.track_more_submenu = None;
                        ui_state.track_fold_menu_open = false;
                    }
                    let ov_locked = state.is_track_locked(ov.track_index);
                    let ov_hidden = state.is_track_hidden(ov.track_index);
                    let ov_muted = state.is_track_muted(ov.track_index);
                    let ov_icons: [(&egui::TextureHandle, u8); 5] = [
                        (&editor_icons.th_video, 0),
                        (if ov_locked { &editor_icons.th_lock_on } else { &editor_icons.th_lock_off }, 1),
                        (if ov_hidden { &editor_icons.th_hide_on } else { &editor_icons.th_hide_off }, 2),
                        (if ov_muted { &editor_icons.th_mute_on } else { &editor_icons.th_mute_off }, 3),
                        (&editor_icons.th_more, 4),
                    ];
                    ui.scope_builder(egui::UiBuilder::new().max_rect(overlay_header_clip), |ui| {
                        ui.set_clip_rect(overlay_header_clip);
                        for (tex, code) in ov_icons {
                            let r = ov.header_icons[code as usize];
                            if !r.intersect(overlay_header_clip).is_positive() {
                                continue;
                            }
                            if code > 0 {
                                let hit = r.expand(3.0).intersect(overlay_header_clip);
                                if hit.height() >= 8.0 {
                                    let resp = ui.interact(
                                        hit,
                                        egui::Id::NULL.with(("ed_ov_th_icon", ov.track_index, code)),
                                        Sense::click(),
                                    );
                                    if resp.hovered() {
                                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                        ui.painter().rect_filled(
                                            r.expand(3.0),
                                            CornerRadius::same(3),
                                            Color32::from_rgba_unmultiplied(255, 255, 255, 18),
                                        );
                                        if !ui_state.track_more_menu_open {
                                            let tip = match code {
                                                1 => if ov_locked { "Unlock track" } else { "Lock track" },
                                                2 => if ov_hidden { "Show track" } else { "Hide track" },
                                                3 => if ov_muted { "Unmute track" } else { "Mute track" },
                                                _ => "Track settings",
                                            };
                                            header_tip = Some((Pos2::new(r.center().x, r.max.y), tip));
                                        }
                                    }
                                    if resp.clicked() {
                                        match code {
                                            1 => state.toggle_track_locked(ov.track_index),
                                            2 => state.toggle_track_hidden(ov.track_index),
                                            3 => state.toggle_track_muted(ov.track_index),
                                            _ => {
                                                ui_state.track_more_menu_open = !ui_state.track_more_menu_open;
                                                ui_state.track_more_submenu = None;
                                                ui_state.track_more_anchor = Pos2::new(
                                                    r.min.x.round(),
                                                    (r.max.y + 6.0).round(),
                                                );
                                                ui_state.track_fold_menu_open = false;
                                            }
                                        }
                                    }
                                }
                            }
                            ui.painter().image(tex.id(), r, uv, Color32::WHITE);
                        }
                    });
                } else {
                    ui.scope_builder(egui::UiBuilder::new().max_rect(overlay_header_clip), |ui| {
                        ui.set_clip_rect(overlay_header_clip);
                        let r = Rect::from_center_size(
                            Pos2::new((panel_rect.min.x + 14.0).round(), ov.lane.center().y.round()),
                            Vec2::splat(16.0),
                        );
                        if r.intersect(overlay_header_clip).is_positive() {
                            ui.painter().image(editor_icons.th_video.id(), r, uv, Color32::WHITE);
                        }
                    });
                }
            }
        }

        // Overlay clips (`track_index >= 1`), clipped strictly above `bottomAdsorbRect`.
        show_timeline_clips_pass(
            ui,
            &clips,
            false,
            overlay_canvas_clip,
            &stack,
            origin_x,
            px_per_sec,
            waveform_size,
            state,
            ui_state,
            editor_icons,
            cleartype_text,
            drag_media,
            pointer,
            &mut clip_pass_out,
        );
    }

    // --- Z-Pass 2: CapCut `bottomAdsorbRect` (`MainTimeLine.qml:1172-1193`: `#2F2F2F` + `1px #000000` top border) ---
    let adsorbed = stack.bottom_adsorb_rect.is_some();
    if let Some(adsorb_rect) = stack.bottom_adsorb_rect {
        ui.painter().rect_filled(
            adsorb_rect,
            CornerRadius::ZERO,
            Color32::from_rgb(0x2F, 0x2F, 0x2F),
        );
        ui.painter().rect_filled(
            Rect::from_min_size(adsorb_rect.min, Vec2::new(adsorb_rect.width(), 1.0)),
            CornerRadius::ZERO,
            Color32::BLACK,
        );
        let div_seg = Rect::from_min_max(
            Pos2::new(canvas.header_divider.min.x, adsorb_rect.min.y + 1.0),
            Pos2::new(canvas.header_divider.max.x, adsorb_rect.max.y),
        );
        if div_seg.is_positive() {
            ui.painter().rect_filled(
                div_seg,
                CornerRadius::ZERO,
                Color32::from_rgb(0x14, 0x14, 0x14),
            );
        }
    }

    // --- Z-Pass 3: Main track (`track_index == 0`) lane, 5-icon header, `Cover`, and main clips ---
    if has_clips || drag_media.is_some() {
        let main_highlighted = selected_track == Some(0);
        let main_lane_bg = match (adsorbed, main_highlighted) {
            (true, true) => Color32::from_rgb(0x37, 0x37, 0x37),
            (true, false) => Color32::from_rgb(0x32, 0x32, 0x32),
            (false, true) => Color32::from_rgb(0x2E, 0x2E, 0x2E),
            (false, false) => Color32::from_rgb(0x28, 0x28, 0x28),
        };
        let main_canvas_lane = Rect::from_min_max(
            Pos2::new(canvas_clip.min.x, layout.lane.min.y),
            Pos2::new(canvas_clip.max.x, layout.lane.max.y),
        )
        .intersect(canvas_clip);
        if main_canvas_lane.is_positive() {
            ui.painter()
                .rect_filled(main_canvas_lane, CornerRadius::ZERO, main_lane_bg);
            if main_highlighted {
                let border_col = if adsorbed {
                    Color32::from_rgb(0x3D, 0x3D, 0x3D)
                } else {
                    Color32::from_rgb(0x33, 0x33, 0x33)
                };
                if layout.lane.min.y >= canvas_clip.min.y {
                    ui.painter().rect_filled(
                        Rect::from_min_size(
                            Pos2::new(main_canvas_lane.min.x, layout.lane.min.y),
                            Vec2::new(main_canvas_lane.width(), 1.0),
                        ),
                        CornerRadius::ZERO,
                        border_col,
                    );
                }
                if layout.lane.max.y - 1.0 <= canvas_clip.max.y {
                    ui.painter().rect_filled(
                        Rect::from_min_size(
                            Pos2::new(main_canvas_lane.min.x, layout.lane.max.y - 1.0),
                            Vec2::new(main_canvas_lane.width(), 1.0),
                        ),
                        CornerRadius::ZERO,
                        border_col,
                    );
                }
            }
        }
        let header_band = Rect::from_min_max(
            Pos2::new(panel_rect.min.x, layout.lane.min.y),
            Pos2::new(canvas.header_divider.min.x, layout.lane.max.y),
        )
        .intersect(main_header_clip);
        if header_band.is_positive() {
            let hdr_bg = if adsorbed {
                Color32::from_rgb(0x2F, 0x2F, 0x2F)
            } else {
                Color32::from_rgb(0x29, 0x29, 0x29)
            };
            ui.painter()
                .rect_filled(header_band, CornerRadius::ZERO, hdr_bg);
        }
    }

    // Main track header icons (`TimeLineTrackHeader.qml` L123-245):
    // - Expanded (`124px`): `video | lock | hide | mute | more (...)` + right-click track settings menu.
    // - Folded (`28px` populated): single centered `...` (`th_more`) opening Lock/Hide/Mute menu.
    if !ui_state.timeline_header_folded {
        if has_clips {
            let header_lane = Rect::from_min_max(
                Pos2::new(panel_rect.min.x, layout.lane.min.y),
                Pos2::new(canvas.header_divider.min.x, layout.lane.max.y),
            )
            .intersect(main_header_clip);
            if header_lane.is_positive() {
                let hlane_resp = ui.interact(
                    header_lane,
                    egui::Id::NULL.with("ed_th_lane_ctx"),
                    Sense::click(),
                );
                if hlane_resp.secondary_clicked() {
                    let anchor = hlane_resp.interact_pointer_pos().unwrap_or_else(|| {
                        Pos2::new(layout.header_icons[4].min.x, layout.header_icons[4].max.y + 4.0)
                    });
                    ui_state.track_more_anchor = anchor;
                    ui_state.track_more_menu_open = true;
                    ui_state.track_more_submenu = None;
                    ui_state.track_fold_menu_open = false;
                }
            }
        }
        let icons: [(Option<&egui::TextureHandle>, u8); 5] = if has_clips {
            [
                (Some(&editor_icons.th_video), 0),
                (
                    Some(if state.main_track.locked { &editor_icons.th_lock_on } else { &editor_icons.th_lock_off }),
                    1,
                ),
                (
                    Some(if state.main_track.hidden { &editor_icons.th_hide_on } else { &editor_icons.th_hide_off }),
                    2,
                ),
                (
                    Some(if state.main_track.muted { &editor_icons.th_mute_on } else { &editor_icons.th_mute_off }),
                    3,
                ),
                (Some(&editor_icons.th_more), 4),
            ]
        } else {
            [
                (None, 0),
                (Some(&editor_icons.th_lock_off), 1),
                (Some(&editor_icons.th_hide_off), 2),
                (None, 3),
                (None, 4),
            ]
        };
        ui.scope_builder(egui::UiBuilder::new().max_rect(main_header_clip), |ui| {
            ui.set_clip_rect(main_header_clip);
            for (tex, code) in icons {
                let Some(tex) = tex else { continue };
                let r = layout.header_icons[code as usize];
                if has_clips && code > 0 {
                    let hit = r.expand(3.0).intersect(main_header_clip);
                    if hit.is_positive() {
                        let resp = ui.interact(hit, egui::Id::NULL.with(("ed_th_icon", code)), Sense::click());
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            ui.painter().rect_filled(
                                r.expand(3.0),
                                CornerRadius::same(3),
                                Color32::from_rgba_unmultiplied(255, 255, 255, 18),
                            );
                            if !ui_state.track_more_menu_open {
                                let tip = match code {
                                    1 => if state.main_track.locked { "Unlock track" } else { "Lock track" },
                                    2 => if state.main_track.hidden { "Show track" } else { "Hide track" },
                                    3 => if state.main_track.muted { "Unmute track" } else { "Mute track" },
                                    _ => "Track settings",
                                };
                                header_tip = Some((Pos2::new(r.center().x, r.max.y), tip));
                            }
                        }
                        if resp.clicked() {
                            match code {
                                1 => state.main_track.locked = !state.main_track.locked,
                                2 => state.main_track.hidden = !state.main_track.hidden,
                                3 => state.main_track.muted = !state.main_track.muted,
                                _ => {
                                    ui_state.track_more_menu_open = !ui_state.track_more_menu_open;
                                    ui_state.track_more_submenu = None;
                                    ui_state.track_more_anchor = Pos2::new(r.min.x.round(), (r.max.y + 6.0).round());
                                    ui_state.track_fold_menu_open = false;
                                }
                            }
                        }
                    }
                }
                ui.painter().image(tex.id(), r, uv, Color32::WHITE);
            }
        });
    } else if has_clips {
        // Folded populated header (`28px`, `TimeLineTrackHeader.qml` L123-148): centered `...` icon.
        let r = Rect::from_center_size(
            Pos2::new((panel_rect.min.x + 14.0).round(), layout.lane.center().y.round()),
            Vec2::splat(16.0),
        );
        let hit = r.expand(3.0);
        let resp = ui.interact(hit, egui::Id::NULL.with("ed_th_fold_more"), Sense::click());
        if resp.hovered() || ui_state.track_fold_menu_open {
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            ui.painter().rect_filled(
                hit,
                CornerRadius::same(3),
                Color32::from_rgba_unmultiplied(255, 255, 255, 18),
            );
        }
        ui.painter().image(editor_icons.th_more.id(), r, uv, Color32::WHITE);
        if resp.clicked() {
            ui_state.track_fold_menu_open = !ui_state.track_fold_menu_open;
            ui_state.track_fold_anchor = Pos2::new((panel_rect.min.x + 10.0).round(), (hit.max.y + 4.0).round());
            ui_state.track_more_menu_open = false;
        }
    }

    // `Cover` tile (`MainTimeLineMainTrackInnerHeader.qml` L355-455): `38×38`, `#3B3B3B` (`Fill_Background_Level5`),
    // `radius: 4`, dashed `Alpha10W_White_01` (`dashPattern: [1, 3]`), `btncoverEdit.svg` (`14×14`, `topMargin: 5`),
    // and `"Cover"` (`OverlineRegular10`, `bottomMargin: 5`).
    let mut cover_clicked = false;
    let cover_hit = layout.cover.intersect(canvas_clip);
    if cover_hit.is_positive() {
        let cresp = ui.interact(cover_hit, egui::Id::NULL.with("ed_tl_cover"), Sense::click());
        let cover_bg = if cresp.hovered() && has_clips {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            Color32::from_rgb(0x45, 0x45, 0x45)
        } else {
            Color32::from_rgb(0x3B, 0x3B, 0x3B)
        };
        let cover_inner = compute_cover_inner_layout(layout.cover);
        ui.scope_builder(egui::UiBuilder::new().max_rect(canvas_clip), |ui| {
            ui.set_clip_rect(canvas_clip);
            ui.painter().rect_filled(layout.cover, CornerRadius::same(4), cover_bg);
            paint_dashed_rounded_rect(
                ui.painter(),
                layout.cover.shrink(0.5),
                3.5,
                1.0,
                Color32::from_rgba_unmultiplied(255, 255, 255, 26),
                1.0,
                3.0,
            );
            ui.painter().image(
                editor_icons.th_cover_edit.id(),
                cover_inner.icon_rect,
                uv,
                Color32::WHITE,
            );
            cleartype_text.paint_center_w(
                ui,
                cover_inner.label_center,
                "Cover",
                10.0,
                CtWeight::Regular,
                Color32::from_rgb(0xD4, 0xD4, 0xD4),
                cover_bg,
            );
        });
        if cresp.clicked() && has_clips {
            cover_clicked = true;
            ui_state.show_toast("Cover editor ready", now);
        }
    }

    // Main track clips (`track_index == 0`), rendered on top of `bottomAdsorbRect`.
    if has_clips {
        show_timeline_clips_pass(
            ui,
            &clips,
            true,
            canvas_clip,
            &stack,
            origin_x,
            px_per_sec,
            waveform_size,
            state,
            ui_state,
            editor_icons,
            cleartype_text,
            drag_media,
            pointer,
            &mut clip_pass_out,
        );
    }

    let TimelineClipPassOut {
        clicked_clip,
        over_any_clip,
        trim_delta,
        volume_update,
        volume_tooltip,
        started_body_drag,
    } = clip_pass_out;

    if let Some(body_drag) = started_body_drag {
        if ui_state.dragging_timeline_clip.is_none()
            && trim_delta.is_none()
            && volume_update.is_none()
        {
            ui_state.dragging_timeline_clip = Some(body_drag);
        }
    }

    if let Some((cid, new_db, started, stopped)) = volume_update {
        if started {
            state.timeline_undo_stack.push(state.timeline_clips.clone());
            state.timeline_redo_stack.clear();
            state.selected_timeline_clip_id = Some(cid);
            ui_state.dragging_volume_clip_id = Some(cid);
        }
        let clip_track = state
            .timeline_clips
            .iter()
            .find(|c| c.id == cid)
            .map_or(0, |c| c.track_index);
        let track_is_muted = state.is_track_muted(clip_track);
        if let Some(c) = state.timeline_clips.iter_mut().find(|c| c.id == cid) {
            c.volume_db = new_db.clamp(
                capcut_core::editor::VOLUME_DB_MIN,
                capcut_core::editor::VOLUME_DB_MAX,
            );
            if ui_state.playback_clip_id == Some(cid) {
                if let Some(pb) = ui_state.playback.as_ref() {
                    let live_gain = if track_is_muted { 0.0 } else { c.volume_linear_gain() };
                    pb.set_audio_gain(live_gain);
                }
            }
        }
        if stopped {
            ui_state.dragging_volume_clip_id = None;
        }
    } else if ui_state.dragging_volume_clip_id.is_some()
        && !ui.input(|i| i.pointer.primary_down())
    {
        ui_state.dragging_volume_clip_id = None;
    }

    // Floating jet-black dB tooltip pill (`MainTimeLineSegmentVideo.qml` L1678-1692: `Black0`, `r=4`,
    // `ButtonRegular11`, `Text_Primary`, `x: tipX + 10`, `y: tipY - height - 10`).
    if let Some((anchor, tip_text)) = volume_tooltip {
        let pill_bg = Color32::BLACK;
        let pill_fg = Color32::WHITE;
        let tw = cleartype_text.measure_width(ui, &tip_text, 11.0, CtWeight::Regular, pill_fg, pill_bg);
        let pill_w = (tw + 14.0).round();
        let pill_h = 22.0;
        let px = (anchor.x + 10.0)
            .clamp(canvas_clip.min.x + 4.0, (canvas_clip.max.x - pill_w - 4.0).max(canvas_clip.min.x + 4.0))
            .round();
        let py = (anchor.y - pill_h - 10.0)
            .clamp(panel_rect.min.y + 4.0, (panel_rect.max.y - pill_h - 4.0).max(panel_rect.min.y + 4.0))
            .round();
        egui::Area::new(egui::Id::NULL.with("ed_tl_vol_tip"))
            .order(egui::Order::Tooltip)
            .fixed_pos(Pos2::new(px, py))
            .interactable(false)
            .show(ui.ctx(), |ui| {
                let (tr, _) = ui.allocate_exact_size(Vec2::new(pill_w, pill_h), Sense::hover());
                ui.painter().rect_filled(tr, CornerRadius::same(4), pill_bg);
                cleartype_text.paint_center_w(
                    ui,
                    tr.center().round(),
                    &tip_text,
                    11.0,
                    CtWeight::Regular,
                    pill_fg,
                    pill_bg,
                );
            });
    }

    if let Some((cid, is_left, dx_secs, started, stopped)) = trim_delta {
        if started {
            state.timeline_undo_stack.push(state.timeline_clips.clone());
            state.timeline_redo_stack.clear();
            state.selected_timeline_clip_id = Some(cid);
            ui_state.trimming_clip = Some((cid, is_left));
        }
        if dx_secs.abs() > 1e-4 && state.trim_timeline_clip(cid, is_left, dx_secs) {
            ui_state.reset_player_cache();
        }
        if stopped {
            ui_state.trimming_clip = None;
        }
    }

    if !ui_state.playhead_scrubbing {
        if let Some(id) = clicked_clip {
            state.selected_timeline_clip_id = Some(id);
        } else if blank_resp.clicked() && !cover_clicked && !over_any_clip {
            state.selected_timeline_clip_id = None;
            state.project_inspector_tab = ProjectInspectorTab::Project;
            if let Some(p) = blank_resp.interact_pointer_pos() {
                scrub_timeline_playhead(state, ui_state, origin_x, px_per_sec, p.x, ui.ctx());
            }
        }
    }

    // Active intra-timeline clip drag cyan insert/snap guides (`MainTimeLineHighlightTipsTrack/Line`).
    if let Some(drag) = ui_state.dragging_timeline_clip.filter(|d| d.active) {
        ui.scope_builder(egui::UiBuilder::new().max_rect(canvas_clip), |ui| {
            ui.set_clip_rect(canvas_clip);
            if let Some((_, insert_line_y, _)) = drag.pending_insert_track {
                let soft = Color32::from_rgba_unmultiplied(0x00, 0x4D, 0x52, 90);
                ui.painter().rect_filled(
                    Rect::from_min_size(
                        Pos2::new(canvas_clip.min.x, insert_line_y - 1.0),
                        Vec2::new(canvas_clip.width(), 3.0),
                    ),
                    CornerRadius::ZERO,
                    soft,
                );
                ui.painter().rect_filled(
                    Rect::from_min_size(
                        Pos2::new(canvas_clip.min.x, insert_line_y),
                        Vec2::new(canvas_clip.width(), 1.5),
                    ),
                    CornerRadius::ZERO,
                    Color32::from_rgb(0x00, 0x4D, 0x52),
                );
            }
            if let Some(sx) = drag.snap_line_x {
                if sx >= canvas_clip.min.x && sx <= canvas_clip.max.x {
                    ui.painter().rect_filled(
                        Rect::from_min_size(
                            Pos2::new(sx, canvas_clip.min.y),
                            Vec2::new(1.5, canvas_clip.height()),
                        ),
                        CornerRadius::ZERO,
                        Color32::from_rgb(0x00, 0x4D, 0x52),
                    );
                }
            }
        });
    }

    // Drag-over feedback (`MainTimeLineHighlightTipsSegment.qml`, `MainTimeLineHighlightTipsTrack.qml`,
    // `MainTimeLineHighlightTipsLine.qml`, and `MainTimeLineFollowSegments.qml`):
    // - On main/overlay track: full track-height gray bordered drop slot (`#3A3A3A` + `1px #404040`).
    // - Above main track (or between/over overlay tracks): full-width `1.5px` `#004D52` horizontal
    //   cyan track-insertion line (with NO main-track gray placeholder!) + `50px` dark-teal ghost clip.
    if let (Some(media_id), Some(p)) = (drag_media, pointer) {
        if let Some(asset) = state.media_by_id(media_id).cloned() {
            let (in_r, out_r) = ui_state
                .media_trim_ranges
                .get(&media_id)
                .copied()
                .unwrap_or((0.0, 1.0));
            let dur = (f64::from(out_r - in_r) * asset.duration_secs).max(0.1);
            let w = ((dur as f32) * px_per_sec).round().max(8.0);
            let target = compute_timeline_drag_target(p, origin_x, px_per_sec, dur, &stack, state);
            ui_state.pending_timeline_drop = Some(target);

            let ghost_x = match target {
                TimelineDragTarget::ExistingTrack { track_index: 0, .. } => (p.x - 2.0).round(),
                _ if target.snap_line_x().is_some() => {
                    (origin_x + (target.start_secs() as f32) * px_per_sec).round()
                }
                _ => (p.x - 2.0).round(),
            };
            let ghost_y = (p.y - 36.0).round();
            let ghost = Rect::from_min_size(
                Pos2::new(ghost_x, ghost_y),
                Vec2::new(w, TIMELINE_DRAG_GHOST_H),
            );

            ui.scope_builder(egui::UiBuilder::new().max_rect(canvas_clip), |ui| {
                ui.set_clip_rect(canvas_clip);
                match target {
                    TimelineDragTarget::ExistingTrack { placeholder_rect, .. } => {
                        ui.painter().rect(
                            placeholder_rect,
                            CornerRadius::same(4),
                            Color32::from_rgb(0x3A, 0x3A, 0x3A),
                            Stroke::new(1.0, Color32::from_rgb(0x40, 0x40, 0x40)),
                            StrokeKind::Inside,
                        );
                    }
                    TimelineDragTarget::InsertOverlayTrack { insert_line_y, .. } => {
                        let soft = Color32::from_rgba_unmultiplied(0x00, 0x4D, 0x52, 90);
                        ui.painter().rect_filled(
                            Rect::from_min_size(
                                Pos2::new(canvas_clip.min.x, insert_line_y - 1.0),
                                Vec2::new(canvas_clip.width(), 3.0),
                            ),
                            CornerRadius::ZERO,
                            soft,
                        );
                        ui.painter().rect_filled(
                            Rect::from_min_size(
                                Pos2::new(canvas_clip.min.x, insert_line_y),
                                Vec2::new(canvas_clip.width(), 1.5),
                            ),
                            CornerRadius::ZERO,
                            Color32::from_rgb(0x00, 0x4D, 0x52),
                        );
                    }
                }
                if let Some(sx) = target.snap_line_x() {
                    if sx >= canvas_clip.min.x && sx <= canvas_clip.max.x {
                        ui.painter().rect_filled(
                            Rect::from_min_size(
                                Pos2::new(sx, canvas_clip.min.y),
                                Vec2::new(1.5, canvas_clip.height()),
                            ),
                            CornerRadius::ZERO,
                            Color32::from_rgb(0x00, 0x4D, 0x52),
                        );
                    }
                }

                // `MainTimeLineFollowSegments.qml` L100-130 & L218-255 (`50px` tall `#014A51`, `r=4`,
                // top-left `14px` pill `leftMargin: 4`, `top + 2`, `OverlineRegular10` `#F0F0F0`).
                let ghost_bg = Color32::from_rgba_unmultiplied(0x01, 0x4A, 0x51, 242);
                ui.painter().rect_filled(ghost, CornerRadius::same(4), ghost_bg);
                let pill_bg = Color32::from_rgb(0x1A, 0x5F, 0x64);
                let pill_fg = Color32::from_rgb(0xF0, 0xF0, 0xF0);
                let tw = cleartype_text.measure_width(
                    ui,
                    &asset.file_name,
                    10.0,
                    CtWeight::Regular,
                    pill_fg,
                    pill_bg,
                );
                let pill = Rect::from_min_size(
                    Pos2::new(ghost.min.x + 4.0, ghost.min.y + 2.0),
                    Vec2::new((tw + 6.0).round().min(ghost.width() - 8.0).max(8.0), 14.0),
                );
                ui.painter().rect_filled(pill, CornerRadius::same(2), pill_bg);
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(pill.min.x + 3.0, pill.center().y.round()),
                    &asset.file_name,
                    10.0,
                    CtWeight::Regular,
                    pill_fg,
                    pill_bg,
                );
            });
        }
    }

    // Right-edge draggable vertical scrollbar when overlay tracks exceed viewport height (`MainTimeLine.qml`).
    if stack.max_scroll_y > 0.5 {
        let vsb_track = Rect::from_min_max(
            Pos2::new(panel_rect.max.x - 5.0, canvas.header_divider.min.y + 2.0),
            Pos2::new(panel_rect.max.x - 1.0, (canvas.scrollbar_rect.min.y - 4.0).max(canvas.header_divider.min.y + 26.0)),
        );
        let vp_h = (canvas_clip.height()).max(40.0);
        let ratio = (vp_h / (vp_h + stack.max_scroll_y)).clamp(0.15, 0.92);
        let thumb_h = (vsb_track.height() * ratio)
            .max(24.0)
            .min(vsb_track.height())
            .round();
        let travel = (vsb_track.height() - thumb_h).max(1.0);
        let frac = (ui_state.timeline_scroll_y / stack.max_scroll_y).clamp(0.0, 1.0);
        let thumb_rect = Rect::from_min_size(
            Pos2::new(vsb_track.min.x, (vsb_track.min.y + frac * travel).round()),
            Vec2::new(vsb_track.width(), thumb_h),
        );
        let vsb_resp = ui.interact(
            vsb_track.expand2(Vec2::new(3.0, 0.0)),
            egui::Id::NULL.with("ed_tl_vscroll"),
            Sense::click_and_drag(),
        );
        if vsb_resp.dragged() {
            ui_state.timeline_scroll_y = (ui_state.timeline_scroll_y
                + vsb_resp.drag_delta().y / travel * stack.max_scroll_y)
                .clamp(0.0, stack.max_scroll_y);
        } else if vsb_resp.clicked() {
            if let Some(p) = vsb_resp.interact_pointer_pos() {
                let f = ((p.y - vsb_track.min.y - thumb_h * 0.5) / travel).clamp(0.0, 1.0);
                ui_state.timeline_scroll_y = f * stack.max_scroll_y;
            }
        }
        let vsb_col = if vsb_resp.hovered() || vsb_resp.dragged() {
            Color32::from_rgb(0x7D, 0x7D, 0x7D)
        } else {
            Color32::from_rgb(0x46, 0x46, 0x46)
        };
        ui.painter().rect_filled(thumb_rect, CornerRadius::same(2), vsb_col);
    }

    (over_any_clip, header_tip)
}

/// Exact CapCut 9.9 `SegmentKeyFrameAudioLine::volumeToYPosition` (`VECreator.dll` `0x182a0b460`):
/// maps `volume_db` in `[-60.0, +20.0]` logarithmically onto `[strip_h, 0.0]` via `(H + 1) - (H + 1)^t`.
fn volume_db_to_y(volume_db: f32, strip_h: f32) -> f32 {
    let h = strip_h.max(1.0);
    let min_db = capcut_core::editor::VOLUME_DB_MIN;
    let max_db = capcut_core::editor::VOLUME_DB_MAX;
    let t = ((volume_db.clamp(min_db, max_db) - min_db) / (max_db - min_db)).clamp(0.0, 1.0);
    let base = h + 1.0;
    (base - base.powf(t)).clamp(0.0, h)
}

/// Exact inverse `SegmentKeyFrameAudioLine::yPositionToVolume` (`VECreator.dll` `0x182a0b530`):
/// maps local strip Y in `[0.0, strip_h]` back onto `volume_db` in `[+20.0, -60.0]`.
fn y_to_volume_db(local_y: f32, strip_h: f32) -> f32 {
    let h = strip_h.max(1.0);
    let min_db = capcut_core::editor::VOLUME_DB_MIN;
    let max_db = capcut_core::editor::VOLUME_DB_MAX;
    let y = local_y.clamp(0.0, h);
    let base = h + 1.0;
    let t = ((h - y + 1.0).ln() / base.ln()).clamp(0.0, 1.0);
    (min_db + t * (max_db - min_db)).clamp(min_db, max_db)
}

/// Exact CapCut 9.9 `MainTimeLineSegmentVideo.qml` L1683 + `VECreator.dll` `0x182a08a92` (`'f', 1`)
/// volume line tooltip label: `"-∞dB"` at `-60.0dB`, `"0.0dB"` at zero, else `"{:.1}dB"`.
fn format_volume_db_tip(volume_db: f32) -> String {
    let rounded = (volume_db.clamp(
        capcut_core::editor::VOLUME_DB_MIN,
        capcut_core::editor::VOLUME_DB_MAX,
    ) * 10.0)
        .round()
        / 10.0;
    if rounded <= capcut_core::editor::VOLUME_DB_MIN + 0.05 {
        "-∞dB".to_owned()
    } else if rounded.abs() < 0.05 {
        "0.0dB".to_owned()
    } else {
        format!("{rounded:.1}dB")
    }
}

/// Exact CapCut 9.9 `SoundWaveRenderer` colors (`VECreator.dll` + pixel-sampled live CapCut):
/// background `#004D52`, normal bar teal `#00777E`, peak warning amber-orange `#F08A34`, and
/// over-limit clipping red `#EA3223`.
const WAVE_STRIP_BG: Color32 = Color32::from_rgb(0x00, 0x4D, 0x52);
const WAVE_BAR_TEAL: Color32 = Color32::from_rgb(0x00, 0x77, 0x7E);
const WAVE_BAR_WARN_ORANGE: Color32 = Color32::from_rgb(0xF0, 0x8A, 0x34);
const WAVE_BAR_CLIP_RED: Color32 = Color32::from_rgb(0xEA, 0x32, 0x23);

/// CapCut 9.9 `SoundWaveRenderer` (`VECreator.dll` `0x181eba29f–0x181eba39a`, `.data` `0x18f57fde0..0x18f57fdf4`:
/// `max_db = +2.0`, `warn_db = -2.0`, `ref_db = -6.0`, `min_db = -50.0`, `gamma = 2.0`):
/// computes `(teal_px, orange_px, red_px)` stacked from the bottom of a waveform strip of height `strip_h`
/// for a scaled linear peak `amp = raw_peak * volume_linear_gain`.
fn compute_waveform_bar_zones(amp: f32, strip_h: f32) -> (f32, f32, f32) {
    let h = strip_h.floor();
    if amp <= 1e-4 || h < 1.0 {
        return (0.0, 0.0, 0.0);
    }
    const MIN_DB: f32 = -50.0;
    const REF_DB: f32 = -6.0;
    const MAX_DB: f32 = 2.0;
    const REF_SPAN: f32 = REF_DB - MIN_DB; // 44.0
    const MAX_SPAN: f32 = MAX_DB - MIN_DB; // 52.0
    const TEAL_FRAC: f32 = REF_SPAN / MAX_SPAN; // 44 / 52 ≈ 0.84615

    let db = (20.0 * amp.log10()).clamp(MIN_DB, MAX_DB);
    if db <= MIN_DB + 1e-4 {
        return (0.0, 0.0, 0.0);
    }
    let norm = ((db - MIN_DB) / REF_SPAN).max(0.0);
    let ratio = (norm * norm * TEAL_FRAC).clamp(0.0, 1.0);
    let total_px = (ratio * h).round().clamp(1.0, h);
    if h < 4.0 {
        return (total_px, 0.0, 0.0);
    }
    // Exact CapCut `VECreator.dll` `0x181ebc862–0x181ebc937` `[-50..-6] : [-6..-2] : [-2..+2]` (`44 : 4 : 4`)
    // pixel bands: on `16px` strip -> `14px` teal (`#00777E`), `1px` orange (`#F08A34`), `1px` red (`#EA3223`).
    let red_band = (h * (4.0 / MAX_SPAN)).round().max(1.0);
    let teal_cap = (h * TEAL_FRAC).round().clamp(1.0, (h - red_band - 1.0).max(1.0));
    let orange_cap = (h - red_band).max(teal_cap);

    let teal_px = total_px.min(teal_cap);
    let orange_px = (total_px - teal_px).clamp(0.0, (orange_cap - teal_cap).max(0.0));
    let red_px = (total_px - teal_px - orange_px).max(0.0);
    (teal_px, orange_px, red_px)
}

/// Appends one unfeathered pixel-aligned solid quad into `mesh` (matching CapCut's `QSGSoundWaveNode`
/// GPU geometry). Required for `1×1` px orange (`#F08A34`) and red (`#EA3223`) waveform peak tips
/// because `epaint`'s feathered `rect_filled` shrinks `1×1` rects inward by `0.5px` on all 4 sides,
/// collapsing their inner quad to zero area and causing 0 pixels to rasterize on the GPU.
#[inline]
fn push_crisp_quad(mesh: &mut egui::Mesh, rect: Rect, color: Color32) {
    let base = mesh.vertices.len() as u32;
    mesh.colored_vertex(rect.left_top(), color);
    mesh.colored_vertex(rect.right_top(), color);
    mesh.colored_vertex(rect.right_bottom(), color);
    mesh.colored_vertex(rect.left_bottom(), color);
    mesh.add_triangle(base, base + 1, base + 2);
    mesh.add_triangle(base, base + 2, base + 3);
}

const TIMELINE_CLIP_HEAD_H: f32 = 18.0; // `MainTimeLineSegmentVideo.qml` L2831-2833 (`topMargin: 2 + height: 16`), aligning thumbnail top with `Cover`.

/// Paints one Timeline video clip block (`MainTimeLineSegmentVideo.qml`): `#004D52` `18px` title bar
/// with `#1A5F64` filename + `HH:MM:SS:FF` timecode pills, tiled filmstrip, `#004D52` audio waveform strip
/// with `#00777E` / `#F08A34` / `#EA3223` peak-colored bars, and `SegmentKeyFrameAudioLine`.
#[allow(clippy::too_many_arguments)]
fn paint_timeline_clip(
    ui: &mut egui::Ui,
    rect: Rect,
    clip: &capcut_core::editor::TimelineClip,
    asset: &ImportedMediaAsset,
    px_per_sec: f32,
    waveform_size: AudioWaveformSize,
    track_muted: bool,
    vol_line_active: bool,
    ui_state: &EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let wave_h = waveform_size.waveform_height_px(rect.height(), TIMELINE_CLIP_HEAD_H);
    let strip_h = (rect.height() - TIMELINE_CLIP_HEAD_H - wave_h).max(0.0);
    let head_bg = WAVE_STRIP_BG;
    let pill_bg = Color32::from_rgb(0x1A, 0x5F, 0x64);
    let wave_bg = WAVE_STRIP_BG;
    let head = Rect::from_min_size(rect.min, Vec2::new(rect.width(), TIMELINE_CLIP_HEAD_H));
    let strip = Rect::from_min_size(Pos2::new(rect.min.x, head.max.y), Vec2::new(rect.width(), strip_h));
    let wave = Rect::from_min_max(Pos2::new(rect.min.x, strip.max.y), rect.max);

    ui.painter().rect_filled(head, CornerRadius { nw: 4, ne: 4, sw: 0, se: 0 }, head_bg);
    if strip_h > 0.5 {
        ui.painter().rect_filled(strip, CornerRadius::ZERO, Color32::from_rgb(0x0E, 0x3C, 0x40));
    }
    ui.painter().rect_filled(wave, CornerRadius { nw: 0, ne: 0, sw: 4, se: 4 }, wave_bg);

    // Title pills: `[filename]` `[HH:MM:SS:FF]` matching CapCut (`MainTimeLineSegmentVideo.qml` L2829-2833:
    // `leftMargin: 4`, `topMargin: 2`, `pill_h: 14`, pinned cleanly when scrolled).
    let vis_clip = rect.intersect(ui.clip_rect());
    let fg = Color32::from_rgb(0xF0, 0xF0, 0xF0);
    let tc = ImportedMediaAsset::format_timecode(clip.duration_secs(), asset.fps);
    let name_w = cleartype_text.measure_width(ui, &asset.file_name, 10.0, CtWeight::Regular, fg, pill_bg);
    let tc_w = cleartype_text.measure_width(ui, &tc, 10.0, CtWeight::Regular, fg, pill_bg);
    let pill_y = (head.min.y + 2.0).round();
    let pill_h = 14.0;
    let pill_left = (rect.min.x.max(vis_clip.min.x) + 4.0)
        .min((rect.max.x - name_w - 10.0).max(rect.min.x + 4.0))
        .round();
    let name_pill = Rect::from_min_size(
        Pos2::new(pill_left, pill_y),
        Vec2::new((name_w + 6.0).round(), pill_h),
    );
    ui.painter().rect_filled(name_pill, CornerRadius::same(2), pill_bg);
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(name_pill.min.x + 3.0, name_pill.center().y.round()),
        &asset.file_name,
        10.0,
        CtWeight::Regular,
        fg,
        pill_bg,
    );
    let tc_x = (name_pill.max.x + 4.0).round();
    if tc_x + 24.0 < rect.max.x {
        let tc_pill = Rect::from_min_size(
            Pos2::new(tc_x, pill_y),
            Vec2::new((tc_w + 6.0).round(), pill_h),
        );
        ui.painter().rect_filled(tc_pill, CornerRadius::same(2), pill_bg);
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(tc_pill.min.x + 3.0, tc_pill.center().y.round()),
            &tc,
            10.0,
            CtWeight::Regular,
            fg,
            pill_bg,
        );
    }

    // Filmstrip tiles sampled at their timeline position, culled to visible clip bounds for 60fps zoom.
    let dur_src = asset.duration_secs.max(0.1);
    if strip_h > 1.0 {
        let vis_strip = strip.intersect(ui.clip_rect());
        if vis_strip.is_positive() {
            let painter = ui.painter().with_clip_rect(vis_strip);
            if let Some(tex) = ui_state.media_filmstrips.get(&asset.id) {
                let ts = tex.resolution_vec2();
                let tiles = 8.0_f32;
                let tile_w = (strip_h * (ts.x / tiles) / ts.y.max(1.0)).max(8.0);
                let mut k = ((vis_strip.min.x - strip.min.x) / tile_w).floor().max(0.0);
                while strip.min.x + k * tile_w < vis_strip.max.x {
                    let x = (strip.min.x + k * tile_w).round();
                    let t = clip.trim_in_secs + f64::from((k + 0.5) * tile_w / px_per_sec.max(0.01));
                    let frac = (t / dur_src).clamp(0.0, 0.999) as f32;
                    let idx = (frac * tiles).floor();
                    let tile_uv = Rect::from_min_max(
                        Pos2::new(idx / tiles, 0.0),
                        Pos2::new((idx + 1.0) / tiles, 1.0),
                    );
                    painter.image(
                        tex.id(),
                        Rect::from_min_size(Pos2::new(x, strip.min.y), Vec2::new(tile_w.ceil(), strip_h)),
                        tile_uv,
                        Color32::WHITE,
                    );
                    k += 1.0;
                }
            } else if let Some(tex) = ui_state.media_textures.get(&asset.id) {
                let ts = tex.resolution_vec2();
                let tile_w = (strip_h * ts.x / ts.y.max(1.0)).max(8.0);
                let first_k = ((vis_strip.min.x - strip.min.x) / tile_w).floor().max(0.0);
                let mut x = strip.min.x + first_k * tile_w;
                while x < vis_strip.max.x {
                    painter.image(
                        tex.id(),
                        Rect::from_min_size(Pos2::new(x.round(), strip.min.y), Vec2::new(tile_w.ceil(), strip_h)),
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                    x += tile_w;
                }
            }
        }
    }

    // Real PCM peak waveform bars scaled dynamically by `clip.volume_linear_gain()` using CapCut 9.9
    // `SoundWaveRenderer` dBFS curve + `#00777E` (teal) / `#F08A34` (amber-orange) / `#EA3223` (clip red)
    // peak zones (`VECreator.dll` `0x181eba29f–0x181eba39a`), plus `SegmentKeyFrameAudioLine`.
    if wave.height() > 2.0 {
        let vis_wave = wave.intersect(ui.clip_rect());
        if vis_wave.is_positive() {
            let wpainter = ui.painter().with_clip_rect(vis_wave);
            let gain = clip.volume_linear_gain();
            if let Some(peaks) = ui_state.media_waveforms.get(&asset.id).filter(|p| !p.is_empty()) {
                let bar_alpha = if track_muted { 77 } else { 255 };
                let teal_col = Color32::from_rgba_unmultiplied(
                    WAVE_BAR_TEAL.r(),
                    WAVE_BAR_TEAL.g(),
                    WAVE_BAR_TEAL.b(),
                    bar_alpha,
                );
                let warn_col = Color32::from_rgba_unmultiplied(
                    WAVE_BAR_WARN_ORANGE.r(),
                    WAVE_BAR_WARN_ORANGE.g(),
                    WAVE_BAR_WARN_ORANGE.b(),
                    bar_alpha,
                );
                let clip_col = Color32::from_rgba_unmultiplied(
                    WAVE_BAR_CLIP_RED.r(),
                    WAVE_BAR_CLIP_RED.g(),
                    WAVE_BAR_CLIP_RED.b(),
                    bar_alpha,
                );
                let base_y = wave.max.y.round();
                let strip_h = (base_y - wave.min.y.round()).max(1.0);
                let start_step = (((vis_wave.min.x - wave.min.x - 1.0) / 2.0).floor().max(0.0)) as u32;
                let mut dx = 1.0 + (start_step as f32) * 2.0;
                let dx_end = (vis_wave.max.x - wave.min.x).min(wave.width() - 1.0);
                let mut wave_mesh = egui::Mesh::default();
                while dx < dx_end {
                    let t0 = clip.trim_in_secs + f64::from(dx / px_per_sec.max(0.01));
                    let t1 = clip.trim_in_secs + f64::from((dx + 2.0) / px_per_sec.max(0.01));
                    let f0 = (t0 / dur_src).clamp(0.0, 0.999999);
                    let f1 = (t1 / dur_src).clamp(f0, 1.0);
                    let pi0 = ((f0 * peaks.len() as f64).floor() as usize).min(peaks.len() - 1);
                    let pi_end = ((f1 * peaks.len() as f64).floor() as usize)
                        .max(pi0 + 1)
                        .min(peaks.len());
                    let mut raw_peak = peaks[pi0];
                    for &p in &peaks[(pi0 + 1)..pi_end] {
                        if p > raw_peak {
                            raw_peak = p;
                        }
                    }
                    let (teal_h, orange_h, red_h) = compute_waveform_bar_zones(raw_peak * gain, strip_h);
                    let x = (wave.min.x + dx).round();
                    if teal_h >= 1.0 {
                        let y_top = base_y - teal_h;
                        push_crisp_quad(
                            &mut wave_mesh,
                            Rect::from_min_max(Pos2::new(x, y_top), Pos2::new(x + 1.0, base_y)),
                            teal_col,
                        );
                    }
                    if orange_h >= 1.0 {
                        let y_bot = base_y - teal_h;
                        let y_top = y_bot - orange_h;
                        push_crisp_quad(
                            &mut wave_mesh,
                            Rect::from_min_max(Pos2::new(x, y_top), Pos2::new(x + 1.0, y_bot)),
                            warn_col,
                        );
                    }
                    if red_h >= 1.0 {
                        let y_bot = base_y - teal_h - orange_h;
                        let y_top = y_bot - red_h;
                        push_crisp_quad(
                            &mut wave_mesh,
                            Rect::from_min_max(Pos2::new(x, y_top), Pos2::new(x + 1.0, y_bot)),
                            clip_col,
                        );
                    }
                    dx += 2.0;
                }
                if !wave_mesh.is_empty() {
                    wpainter.add(egui::Shape::mesh(wave_mesh));
                }
            }
            if asset.kind != MediaAssetKind::Photo {
                // `SegmentKeyFrameAudioLine`: 1px white horizontal line (`opacity: 0.3` idle, `1.0` hover/drag).
                let line_y = (wave.min.y + volume_db_to_y(clip.volume_db, wave.height()))
                    .clamp(wave.min.y + 0.5, wave.max.y - 0.5);
                let line_alpha = if vol_line_active { 255 } else { 77 };
                let line_col = Color32::from_rgba_unmultiplied(255, 255, 255, line_alpha);
                wpainter.hline(vis_wave.min.x..=vis_wave.max.x, line_y, Stroke::new(1.0, line_col));
            }
        }
    }
}

/// CapCut 9.9 expanded track header `...` (`Track settings`) popup (`TimeLineTrackHeader.qml`):
/// `Track height >` (`Short` / `Default` / `Tall`) & `Audio waveform size >` (`30%` / `60%` / `100%`).
fn show_track_more_menu_popup(
    ui: &egui::Ui,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let bounds = ui.ctx().content_rect();
    let popup_size = Vec2::new(148.0, 62.0);
    let popup_pos = Pos2::new(
        ui_state.track_more_anchor.x.clamp(bounds.min.x + 4.0, (bounds.max.x - popup_size.x - 4.0).max(4.0)).round(),
        ui_state.track_more_anchor.y.clamp(bounds.min.y + 4.0, (bounds.max.y - popup_size.y - 4.0).max(4.0)).round(),
    );
    let popup_rect = Rect::from_min_size(popup_pos, popup_size);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
    let hover_bg = Color32::from_rgb(0x48, 0x48, 0x4A);
    let mut close = false;
    let mut sub_rect: Option<Rect> = None;

    egui::Area::new(egui::Id::NULL.with("ed_tl_track_more_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(popup_size, Sense::hover());
            paint_lv_menu_surface(ui.painter(), rect, 8);
            for (idx, label) in ["Track height", "Audio waveform size"].into_iter().enumerate() {
                let row = Rect::from_min_size(
                    Pos2::new(rect.min.x + 4.0, rect.min.y + 4.0 + (idx as f32) * 27.0),
                    Vec2::new(rect.width() - 8.0, 27.0),
                );
                let resp = ui.interact(row, egui::Id::NULL.with(("ed_th_more_row", idx)), Sense::click());
                let active = resp.hovered() || ui_state.track_more_submenu == Some(idx);
                if resp.hovered() || resp.clicked() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui_state.track_more_submenu = Some(idx);
                }
                let rbg = if active {
                    ui.painter().rect_filled(row, CornerRadius::same(4), hover_bg);
                    hover_bg
                } else {
                    menu_bg
                };
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new((row.min.x + 8.0).round(), row.center().y.round()),
                    label,
                    11.5,
                    CtWeight::Regular,
                    rgb(EditorPalette::TEXT_PRIMARY),
                    rbg,
                );
                ui.painter().image(
                    editor_icons.menu_sub_arrow.id(),
                    Rect::from_center_size(Pos2::new((row.max.x - 10.0).round(), row.center().y.round()), Vec2::new(6.0, 10.0)),
                    uv,
                    Color32::WHITE,
                );
            }
        });

    if let Some(sub_idx) = ui_state.track_more_submenu {
        let sub_size = Vec2::new(102.0, 89.0);
        let raw_y = popup_rect.min.y + (sub_idx as f32) * 27.0;
        let sub_pos = Pos2::new(
            (popup_rect.max.x + 6.0).min(bounds.max.x - sub_size.x - 4.0).round(),
            raw_y.clamp(bounds.min.y + 4.0, (bounds.max.y - sub_size.y - 4.0).max(4.0)).round(),
        );
        let srect = Rect::from_min_size(sub_pos, sub_size);
        sub_rect = Some(srect);

        egui::Area::new(egui::Id::NULL.with("ed_tl_track_more_sub"))
            .order(egui::Order::Foreground)
            .fixed_pos(sub_pos)
            .interactable(true)
            .show(ui.ctx(), |ui| {
                let (rect, _) = ui.allocate_exact_size(sub_size, Sense::hover());
                paint_lv_menu_surface(ui.painter(), rect, 8);
                if sub_idx == 0 {
                    for (i, mode) in TrackHeightMode::ALL.into_iter().enumerate() {
                        let row = Rect::from_min_size(
                            Pos2::new(rect.min.x + 4.0, rect.min.y + 4.0 + (i as f32) * 27.0),
                            Vec2::new(rect.width() - 8.0, 27.0),
                        );
                        let resp = ui.interact(row, egui::Id::NULL.with(("ed_th_height_opt", i)), Sense::click());
                        let rbg = if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            ui.painter().rect_filled(row, CornerRadius::same(4), hover_bg);
                            hover_bg
                        } else {
                            menu_bg
                        };
                        if state.main_track.height_mode == mode {
                            ui.painter().image(
                                editor_icons.menu_check_cyan.id(),
                                Rect::from_center_size(Pos2::new(row.min.x + 13.0, row.center().y.round()), Vec2::splat(16.0)),
                                uv,
                                Color32::WHITE,
                            );
                        }
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new((row.min.x + 26.0).round(), row.center().y.round()),
                            mode.label(),
                            11.5,
                            CtWeight::Regular,
                            rgb(EditorPalette::TEXT_PRIMARY),
                            rbg,
                        );
                        if resp.clicked() {
                            state.main_track.height_mode = mode;
                            close = true;
                        }
                    }
                } else {
                    for (i, sz) in AudioWaveformSize::ALL.into_iter().enumerate() {
                        let row = Rect::from_min_size(
                            Pos2::new(rect.min.x + 4.0, rect.min.y + 4.0 + (i as f32) * 27.0),
                            Vec2::new(rect.width() - 8.0, 27.0),
                        );
                        let resp = ui.interact(row, egui::Id::NULL.with(("ed_th_wave_opt", i)), Sense::click());
                        let rbg = if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            ui.painter().rect_filled(row, CornerRadius::same(4), hover_bg);
                            hover_bg
                        } else {
                            menu_bg
                        };
                        if state.main_track.waveform_size == sz {
                            ui.painter().image(
                                editor_icons.menu_check_cyan.id(),
                                Rect::from_center_size(Pos2::new(row.min.x + 13.0, row.center().y.round()), Vec2::splat(16.0)),
                                uv,
                                Color32::WHITE,
                            );
                        }
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new((row.min.x + 26.0).round(), row.center().y.round()),
                            sz.label(),
                            11.5,
                            CtWeight::Regular,
                            rgb(EditorPalette::TEXT_PRIMARY),
                            rbg,
                        );
                        if resp.clicked() {
                            state.main_track.waveform_size = sz;
                            close = true;
                        }
                    }
                }
            });
    }

    let in_any = |p: Pos2| popup_rect.contains(p) || sub_rect.is_some_and(|r| r.contains(p));
    if ui.input(|i| i.pointer.interact_pos().is_some_and(in_any)) {
        ui_state.media_click_over_popup = true;
    }
    let clicked_out = ui.input(|i| {
        (i.pointer.primary_pressed() || i.pointer.secondary_pressed())
            && i.pointer.interact_pos().is_some_and(|p| !in_any(p))
    });
    if close || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.track_more_menu_open = false;
        ui_state.track_more_submenu = None;
    }
}

/// CapCut 9.9 folded populated track header `...` popup (`TimeLineTrackHeader.qml` L123-148):
/// `Lock track`, `Hide track`, `Mute track` (`frame_036.png`).
fn show_track_fold_menu_popup(
    ui: &egui::Ui,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let bounds = ui.ctx().content_rect();
    let popup_size = Vec2::new(176.0, 89.0);
    let popup_pos = Pos2::new(
        ui_state.track_fold_anchor.x.clamp(bounds.min.x + 4.0, (bounds.max.x - popup_size.x - 4.0).max(4.0)).round(),
        ui_state.track_fold_anchor.y.clamp(bounds.min.y + 4.0, (bounds.max.y - popup_size.y - 4.0).max(4.0)).round(),
    );
    let popup_rect = Rect::from_min_size(popup_pos, popup_size);
    let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
    let hover_bg = Color32::from_rgb(0x48, 0x48, 0x4A);
    let mut close = false;

    let labels = [
        if state.main_track.locked { "Unlock track" } else { "Lock track" },
        if state.main_track.hidden { "Show track" } else { "Hide track" },
        if state.main_track.muted { "Unmute track" } else { "Mute track" },
    ];

    egui::Area::new(egui::Id::NULL.with("ed_tl_track_fold_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(popup_size, Sense::hover());
            paint_lv_menu_surface(ui.painter(), rect, 8);
            for (idx, label) in labels.into_iter().enumerate() {
                let row = Rect::from_min_size(
                    Pos2::new(rect.min.x + 4.0, rect.min.y + 4.0 + (idx as f32) * 27.0),
                    Vec2::new(rect.width() - 8.0, 27.0),
                );
                let resp = ui.interact(row, egui::Id::NULL.with(("ed_th_fold_row", idx)), Sense::click());
                let rbg = if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter().rect_filled(row, CornerRadius::same(4), hover_bg);
                    hover_bg
                } else {
                    menu_bg
                };
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new((row.min.x + 12.0).round(), row.center().y.round()),
                    label,
                    11.5,
                    CtWeight::Regular,
                    rgb(EditorPalette::TEXT_PRIMARY),
                    rbg,
                );
                if resp.clicked() {
                    match idx {
                        0 => state.main_track.locked = !state.main_track.locked,
                        1 => state.main_track.hidden = !state.main_track.hidden,
                        _ => state.main_track.muted = !state.main_track.muted,
                    }
                    close = true;
                }
            }
        });

    if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| popup_rect.contains(p))) {
        ui_state.media_click_over_popup = true;
    }
    let clicked_out = ui.input(|i| {
        (i.pointer.primary_pressed() || i.pointer.secondary_pressed())
            && i.pointer.interact_pos().is_some_and(|p| !popup_rect.contains(p))
    });
    if close || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.track_fold_menu_open = false;
    }
}

/// Resolves the exact CapCut 9.9 REA `24×24` icon texture for each `TimelineSelectTool`.
fn select_tool_icon(
    editor_icons: &EditorIconTextures,
    tool: TimelineSelectTool,
) -> &egui::TextureHandle {
    match tool {
        TimelineSelectTool::Select => &editor_icons.tl_select,
        TimelineSelectTool::Split => &editor_icons.tl_mode_split,
        TimelineSelectTool::SelectLeftward => &editor_icons.tl_mode_select_left,
        TimelineSelectTool::SelectRightward => &editor_icons.tl_mode_select_right,
    }
}

/// Exact CapCut 9.9 Timeline left-toolbar geometry (`MainTimeLineToolBar.qml`:
/// `toolHeaderButtons` + scrollable `leftTabBar` + `leftSwitchBtn`).
#[derive(Debug, Clone, Copy)]
struct TimelineLeftToolbarLayout {
    add_btn: Rect,
    sep_1: Rect,
    select_combo: Rect,
    sep_2: Rect,
    viewport: Rect,
    item_rects: [Rect; 9],
    switch_btn: Option<Rect>,
}

/// Computes exact physical-pixel rects for `MainTimeLineToolBar.qml`'s left toolbar:
/// - `toolHeaderButtons`: `leftMargin: 4`, `spacing: 8`, `add (24)`, `sep (1×16)`, `IconComboBox (44×24)`, `sep (1×16)`
/// - `leftTabBar`: `leftMargin: 8`, `leftToolbarContent` `leftMargin: 8`, 9 native `24×24` items at `spacing: 12`
///   (`contentWidth = 312px`)
/// - `leftSwitchBtn`: `32×32` `<`/`>` pill anchored to `currentDraftDescription.left` (`center.x - 30`) when overflowing.
fn compute_timeline_left_toolbar_layout(
    tb_rect: Rect,
    right_toolbar_min_x: f32,
    scrolled: bool,
) -> TimelineLeftToolbarLayout {
    const HEADER_LEFT_MARGIN: f32 = 4.0;
    const HEADER_SPACING: f32 = 8.0;
    const BTN: f32 = 24.0;
    const COMBO_W: f32 = 44.0;
    const ITEM_SPACING: f32 = 12.0;
    const CONTENT_WIDTH: f32 = 9.0 * BTN + 8.0 * ITEM_SPACING; // 312px (`leftToolbarContent.width`)
    const SWITCH_W: f32 = 32.0;

    let btn_y = (tb_rect.min.y + 4.0).round();
    let sep_y = (tb_rect.min.y + 8.0).round();
    let mut x = (tb_rect.min.x + HEADER_LEFT_MARGIN).round();

    let add_btn = Rect::from_min_size(Pos2::new(x, btn_y), Vec2::splat(BTN));
    x += BTN + HEADER_SPACING;

    let sep_1 = Rect::from_min_size(Pos2::new(x, sep_y), Vec2::new(1.0, 16.0));
    x += 1.0 + HEADER_SPACING;

    let select_combo = Rect::from_min_size(Pos2::new(x, btn_y), Vec2::new(COMBO_W, BTN));
    x += COMBO_W + HEADER_SPACING;

    let sep_2 = Rect::from_min_size(Pos2::new(x, sep_y), Vec2::new(1.0, 16.0));
    let left_tab_min_x = (sep_2.max.x + 8.0).round();

    // `leftSwitchBtn` anchors to `currentDraftDescription.left` (`center.x - 30`), never crossing `right_tb`.
    let center_limit = (tb_rect.center().x - 30.0)
        .min(right_toolbar_min_x - 12.0)
        .max(left_tab_min_x + 48.0)
        .round();
    let available_no_switch = center_limit - left_tab_min_x;
    let needs_switch = (CONTENT_WIDTH + 8.0) > available_no_switch;

    let (viewport_max_x, switch_btn) = if needs_switch {
        let sw_min_x = (center_limit - SWITCH_W).max(left_tab_min_x + 24.0).round();
        let sw = Rect::from_min_size(
            Pos2::new(sw_min_x, tb_rect.min.y.round()),
            Vec2::new(SWITCH_W, tb_rect.height()),
        );
        (sw.min.x, Some(sw))
    } else {
        (center_limit, None)
    };
    let viewport = Rect::from_min_max(
        Pos2::new(left_tab_min_x, tb_rect.min.y),
        Pos2::new(viewport_max_x, tb_rect.max.y),
    );

    let scroll_x = if needs_switch && scrolled {
        (CONTENT_WIDTH + 8.0 - viewport.width()).max(0.0).round()
    } else {
        0.0
    };

    let mut item_rects = [Rect::NOTHING; 9];
    let first_item_x = (left_tab_min_x + 8.0 - scroll_x).round();
    for (idx, slot) in item_rects.iter_mut().enumerate() {
        let ix = first_item_x + (idx as f32) * (BTN + ITEM_SPACING);
        *slot = Rect::from_min_size(Pos2::new(ix, btn_y), Vec2::splat(BTN));
    }

    TimelineLeftToolbarLayout {
        add_btn,
        sep_1,
        select_combo,
        sep_2,
        viewport,
        item_rects,
        switch_btn,
    }
}

/// CapCut 9.9 `IconComboBox.qml` dropdown popup (`148×118`, `#262626`, `r=4`, soft shadow,
/// `4 × 28px` rows with `#4F4F4F` active/hover pill, `24×24` tool icons, and white shortcuts `A B [ ]`).
fn show_select_tool_popup(
    ui: &egui::Ui,
    anchor: Rect,
    toolbar_bottom_y: f32,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    const POPUP_W: f32 = 148.0;
    const MARGIN: f32 = 3.0;
    const ROW_H: f32 = 28.0;
    const POPUP_H: f32 = MARGIN * 2.0 + ROW_H * 4.0; // 118px

    let popup_size = Vec2::new(POPUP_W, POPUP_H);
    let popup_pos = Pos2::new(anchor.min.x.round(), (toolbar_bottom_y + 1.0).round());
    let popup_rect = Rect::from_min_size(popup_pos, popup_size);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let mut close = false;

    egui::Area::new(egui::Id::NULL.with("ed_tl_select_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(popup_size, Sense::hover());

            // Tight GPU Gaussian drop shadow + subtle 0.5px hairline matching `IconComboBox.qml`
            // without casting a wide dark halo across the timeline canvas.
            let corner = CornerRadius::same(4);
            let drop_shadow = egui::Shadow {
                offset: [0, 3],
                blur: 10,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(0, 0, 0, 95),
            };
            ui.painter().add(drop_shadow.as_shape(rect, corner));

            let menu_bg = Color32::from_rgb(0x26, 0x26, 0x26);
            let highlight_bg = Color32::from_rgb(0x4F, 0x4F, 0x4F);
            let text_fg = Color32::from_rgb(0xEB, 0xEB, 0xEB);
            ui.painter().rect(
                rect,
                corner,
                menu_bg,
                Stroke::new(0.5, Color32::from_rgba_unmultiplied(0x14, 0x14, 0x14, 120)),
                StrokeKind::Outside,
            );

            for (idx, tool) in TimelineSelectTool::ALL.into_iter().enumerate() {
                let row = Rect::from_min_size(
                    Pos2::new(rect.min.x + MARGIN, rect.min.y + MARGIN + (idx as f32) * ROW_H),
                    Vec2::new(POPUP_W - MARGIN * 2.0, ROW_H),
                );
                let resp = ui.interact(row, egui::Id::NULL.with(("ed_sel_opt", idx)), Sense::click());
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui_state.select_tool_highlight_idx = idx;
                }
                let is_highlighted = ui_state.select_tool_highlight_idx == idx;
                let rbg = if is_highlighted {
                    ui.painter().rect_filled(row, corner, highlight_bg);
                    highlight_bg
                } else {
                    menu_bg
                };

                // `IconComboBox.qml`: vertically center the `24×24` icon inside the `28px` row
                // (`+2px` top/bottom) with label aligned cleanly to the row's vertical centerline.
                let icon_tex = select_tool_icon(editor_icons, tool);
                let icon_rect = Rect::from_min_size(
                    Pos2::new((row.min.x + 1.0).round(), (row.min.y + 2.0).round()),
                    Vec2::splat(24.0),
                );
                ui.painter().image(icon_tex.id(), icon_rect, uv, Color32::WHITE);

                // `nameText` (`left: image.right + 5`, `LVFont.ButtonRegular11`, white).
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new((row.min.x + 30.0).round(), row.center().y.round()),
                    tool.label(),
                    11.5,
                    CtWeight::Regular,
                    text_fg,
                    rbg,
                );

                // `actionText` (`rightMargin: 8`, `LVFont.ButtonRegular11`, white `A B [ ]`).
                let sc = tool.shortcut();
                let sw = cleartype_text.measure_width(ui, sc, 11.5, CtWeight::Regular, text_fg, rbg);
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new((row.max.x - 8.0 - sw).round(), row.center().y.round()),
                    sc,
                    11.5,
                    CtWeight::Regular,
                    text_fg,
                    rbg,
                );

                if resp.clicked() {
                    state.timeline.select_tool = tool;
                    close = true;
                }
            }
        });

    if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| popup_rect.contains(p))) {
        ui_state.media_click_over_popup = true;
    }
    let clicked_out = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !popup_rect.contains(p) && !anchor.contains(p))
    });
    if close || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.select_tool_menu_open = false;
    }
}

/// Exact CapCut 9.9 Timeline right-toolbar item geometry (`MainTimeLineToolBar.qml` `toolRightButtons`).
#[derive(Debug, Clone, Copy)]
struct TimelineRightToolbarLayout {
    voiceover: Rect,
    sep_left: Rect,
    magnet: Rect,
    snapping: Rect,
    linkage_main: Rect,
    linkage_arrow: Rect,
    preview_main: Rect,
    preview_arrow: Rect,
    sep_right: Rect,
    zoom_fit: Rect,
    zoom_out: Rect,
    zoom_slider: Option<Rect>,
    zoom_in: Rect,
}

/// Computes exact physical-pixel rects for `MainTimeLineToolBar.qml`'s `toolRightButtons` `Row`
/// (`spacing: 12`, `rightMargin: 4`, `24×24` icon buttons, `38×24` `VEAnimSwitchMenuButton` split pills,
/// top-anchored `1×16` vertical dividers, and adaptive `96px` `VESlider` when `tb_rect.width() >= 944px`).
fn compute_timeline_right_toolbar_layout(tb_rect: Rect) -> TimelineRightToolbarLayout {
    const SPACING: f32 = 12.0;
    const RIGHT_MARGIN: f32 = 4.0;
    const BTN: f32 = 24.0;
    const ARROW_W: f32 = 13.0;
    const SPLIT_GAP: f32 = 1.0;
    const SLIDER_W: f32 = 96.0;
    // Matches `MainTimeLineToolBar.qml` L85-127: `constRightX (438 + 4) <= root.width / 2 - 30`.
    let show_slider = tb_rect.width() >= 944.0;
    let total_width = if show_slider { 438.0 } else { 330.0 };

    let btn_y = (tb_rect.min.y + 4.0).round();
    let sep_y = tb_rect.min.y.round();
    let mut x = (tb_rect.max.x - RIGHT_MARGIN - total_width).round();

    let voiceover = Rect::from_min_size(Pos2::new(x, btn_y), Vec2::splat(BTN));
    x += BTN + SPACING;

    let sep_left = Rect::from_min_size(Pos2::new(x, sep_y), Vec2::new(1.0, 16.0));
    x += 1.0 + SPACING;

    let magnet = Rect::from_min_size(Pos2::new(x, btn_y), Vec2::splat(BTN));
    x += BTN + SPACING;

    let snapping = Rect::from_min_size(Pos2::new(x, btn_y), Vec2::splat(BTN));
    x += BTN + SPACING;

    let linkage_main = Rect::from_min_size(Pos2::new(x, btn_y), Vec2::splat(BTN));
    let linkage_arrow = Rect::from_min_size(
        Pos2::new(x + BTN + SPLIT_GAP, btn_y),
        Vec2::new(ARROW_W, BTN),
    );
    x += BTN + SPLIT_GAP + ARROW_W + SPACING;

    let preview_main = Rect::from_min_size(Pos2::new(x, btn_y), Vec2::splat(BTN));
    let preview_arrow = Rect::from_min_size(
        Pos2::new(x + BTN + SPLIT_GAP, btn_y),
        Vec2::new(ARROW_W, BTN),
    );
    x += BTN + SPLIT_GAP + ARROW_W + SPACING;

    let sep_right = Rect::from_min_size(Pos2::new(x, sep_y), Vec2::new(1.0, 16.0));
    x += 1.0 + SPACING;

    let zoom_fit = Rect::from_min_size(Pos2::new(x, btn_y), Vec2::splat(BTN));
    x += BTN + SPACING;

    let zoom_out = Rect::from_min_size(Pos2::new(x, btn_y), Vec2::splat(BTN));
    x += BTN + SPACING;

    let zoom_slider = if show_slider {
        let r = Rect::from_min_size(Pos2::new(x, btn_y), Vec2::new(SLIDER_W, BTN));
        x += SLIDER_W + SPACING;
        Some(r)
    } else {
        None
    };

    let zoom_in = Rect::from_min_size(Pos2::new(x, btn_y), Vec2::splat(BTN));

    TimelineRightToolbarLayout {
        voiceover,
        sep_left,
        magnet,
        snapping,
        linkage_main,
        linkage_arrow,
        preview_main,
        preview_arrow,
        sep_right,
        zoom_fit,
        zoom_out,
        zoom_slider,
        zoom_in,
    }
}

/// Renders CapCut 9.9's `VEAnimSwitchMenuButton.qml` (`38×24`, outer `radius: 4`):
/// left `24×24` switch + `1px` `#262626` gap + right `13×24` `#141414` dropdown chevron cap
/// (`new_color_table_downIcon.svg` / `new_color_table_upIcon.svg`, `12×8`, `#EBEBEB`).
#[allow(clippy::too_many_arguments)]
fn paint_timeline_split_switch(
    ui: &mut egui::Ui,
    id: &str,
    main_rect: Rect,
    arrow_rect: Rect,
    checked: bool,
    menu_open: bool,
    tex_on: &egui::TextureHandle,
    tex_off: &egui::TextureHandle,
    arrow_down: &egui::TextureHandle,
    arrow_up: &egui::TextureHandle,
) -> (bool, bool, bool) {
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let main_resp = ui.interact(main_rect, egui::Id::NULL.with((id, "main")), Sense::click());
    let arrow_resp = ui.interact(arrow_rect, egui::Id::NULL.with((id, "arrow")), Sense::click());

    let main_hov = main_resp.hovered();
    let arrow_hov = arrow_resp.hovered();
    if main_hov || arrow_hov {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let checked_bg = Color32::from_rgb(0x14, 0x14, 0x14);
    let hover_bg = Color32::from_rgb(0x3B, 0x3B, 0x3B);
    let partner_hover_bg = Color32::from_rgb(0x2F, 0x2F, 0x2F);
    let left_radius = CornerRadius { nw: 4, ne: 0, sw: 4, se: 0 };
    let right_radius = CornerRadius { nw: 0, ne: 4, sw: 0, se: 4 };

    // Left 24×24 switch half (`VEAnimSwitchButton` clipped on outer left corners, square inner seam).
    if checked {
        ui.painter().rect_filled(main_rect, left_radius, checked_bg);
        ui.painter().image(tex_on.id(), main_rect, uv, Color32::WHITE);
        if main_hov {
            ui.painter().rect_filled(
                main_rect,
                left_radius,
                Color32::from_rgba_unmultiplied(255, 255, 255, 14),
            );
        }
    } else {
        if main_hov {
            ui.painter().rect_filled(main_rect, left_radius, hover_bg);
        } else if arrow_hov || menu_open {
            ui.painter().rect_filled(main_rect, left_radius, partner_hover_bg);
        }
        ui.painter().image(tex_off.id(), main_rect, uv, Color32::WHITE);
    }

    // Right 13×24 dropdown chevron cap (`QUIButton`, `leftMargin: 1`, `checkedMaskColor: #141414`).
    let arrow_bg = if arrow_hov || menu_open {
        Some(hover_bg)
    } else if checked {
        Some(checked_bg)
    } else {
        None
    };
    if let Some(bg) = arrow_bg {
        ui.painter().rect_filled(arrow_rect, right_radius, bg);
    }
    let arrow_tex = if menu_open { arrow_up } else { arrow_down };
    let arrow_img_rect = Rect::from_min_size(
        Pos2::new((arrow_rect.min.x + 1.0).round(), (arrow_rect.min.y + 8.0).round()),
        Vec2::new(12.0, 8.0),
    );
    ui.painter().image(arrow_tex.id(), arrow_img_rect, uv, Color32::WHITE);

    (main_resp.clicked(), arrow_resp.clicked(), main_hov)
}

/// Renders CapCut 9.9's `VESlider` (`width: 96`, `#FFFFFF1F` track, `#D4D4D4` fill, white thumb)
/// between Zoom Out and Zoom In when the Timeline toolbar is wide enough (`>= 944px`).
fn paint_timeline_zoom_slider(ui: &mut egui::Ui, rect: Rect, zoom_level: &mut f32) {
    let resp = ui.interact(rect, egui::Id::NULL.with("tl_zoom_slider"), Sense::click_and_drag());
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if (resp.clicked() || resp.dragged()) && rect.width() > 8.0 {
        if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
            let t = ((pos.x - (rect.min.x + 4.0)) / (rect.width() - 8.0)).clamp(0.0, 1.0);
            *zoom_level = t;
        }
    }

    let cy = rect.center().y.round();
    let track_rect = Rect::from_min_size(
        Pos2::new(rect.min.x, cy - 1.0),
        Vec2::new(rect.width(), 2.0),
    );
    ui.painter().rect_filled(
        track_rect,
        CornerRadius::same(1),
        Color32::from_rgba_unmultiplied(255, 255, 255, 31),
    );

    let frac = zoom_level.clamp(0.0, 1.0);
    let knob_x = (rect.min.x + 4.0 + frac * (rect.width() - 8.0)).round();
    if knob_x > rect.min.x {
        ui.painter().rect_filled(
            Rect::from_min_max(track_rect.min, Pos2::new(knob_x, track_rect.max.y)),
            CornerRadius::same(1),
            Color32::from_rgb(0xD4, 0xD4, 0xD4),
        );
    }
    let thumb_rect = Rect::from_center_size(Pos2::new(knob_x, cy), Vec2::new(6.0, 10.0));
    ui.painter().rect_filled(thumb_rect, CornerRadius::same(3), Color32::WHITE);
}

/// Compact popup for `Linkage` chevron (`MainTimeLineToolBar.qml` `customLinkageMenu`).
fn show_linkage_menu_popup(
    ui: &egui::Ui,
    anchor: Rect,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
    now: f64,
) {
    let popup_size = Vec2::new(178.0, 34.0);
    let popup_pos = Pos2::new(anchor.min.x.round(), (anchor.max.y + 4.0).round());
    let popup_rect = Rect::from_min_size(popup_pos, popup_size);
    let mut close = false;

    egui::Area::new(egui::Id::NULL.with("ed_tl_linkage_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(popup_size, Sense::hover());
            let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
            paint_lv_menu_surface(ui.painter(), rect, 8);
            let row = Rect::from_min_size(
                Pos2::new(rect.min.x + 4.0, rect.min.y + 4.0),
                Vec2::new(rect.width() - 8.0, 26.0),
            );
            let resp = ui.interact(row, egui::Id::NULL.with("ed_tl_link_settings"), Sense::click());
            let rbg = if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                ui.painter().rect_filled(row, CornerRadius::same(4), h);
                h
            } else {
                menu_bg
            };
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(row.min.x + 14.0, row.center().y.round()),
                "Linkage settings",
                11.5,
                CtWeight::Regular,
                rgb(EditorPalette::TEXT_PRIMARY),
                rbg,
            );
            if resp.clicked() {
                ui_state.show_toast("Main track linkage settings", now);
                close = true;
            }
        });

    if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| popup_rect.contains(p))) {
        ui_state.media_click_over_popup = true;
    }
    let clicked_out = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !popup_rect.contains(p) && !anchor.contains(p))
    });
    if close || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.linkage_menu_open = false;
    }
}

/// Compact popup for `Preview axis` chevron (`MainTimeLineToolBar.qml` `previewAxisMenu`).
fn show_preview_axis_menu_popup(
    ui: &egui::Ui,
    anchor: Rect,
    preview_axis_enabled: bool,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    now: f64,
) {
    let popup_size = Vec2::new(191.0, 62.0);
    let popup_pos = Pos2::new(anchor.min.x.round(), (anchor.max.y + 4.0).round());
    let popup_rect = Rect::from_min_size(popup_pos, popup_size);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let mut close = false;

    egui::Area::new(egui::Id::NULL.with("ed_tl_preview_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(popup_size, Sense::hover());
            let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
            paint_lv_menu_surface(ui.painter(), rect, 8);
            let items = [
                ("Preview video and audio", true),
                ("Preview video only", false),
            ];
            for (idx, (label, video_and_audio)) in items.into_iter().enumerate() {
                let row = Rect::from_min_size(
                    Pos2::new(rect.min.x + 4.0, rect.min.y + 4.0 + (idx as f32) * 27.0),
                    Vec2::new(rect.width() - 8.0, 27.0),
                );
                let resp = ui.interact(
                    row,
                    egui::Id::NULL.with(("ed_tl_prev_opt", idx)),
                    if preview_axis_enabled { Sense::click() } else { Sense::hover() },
                );
                let active = ui_state.preview_video_and_audio == video_and_audio;
                let rbg = if resp.hovered() && preview_axis_enabled {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                    ui.painter().rect_filled(row, CornerRadius::same(4), h);
                    h
                } else {
                    menu_bg
                };
                if active {
                    let check_tint = if preview_axis_enabled {
                        Color32::WHITE
                    } else {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 110)
                    };
                    ui.painter().image(
                        editor_icons.menu_check_cyan.id(),
                        Rect::from_center_size(Pos2::new(row.min.x + 14.0, row.center().y.round()), Vec2::splat(24.0)),
                        uv,
                        check_tint,
                    );
                }
                let text_fg = if preview_axis_enabled {
                    rgb(EditorPalette::TEXT_PRIMARY)
                } else {
                    Color32::from_rgb(0x68, 0x68, 0x6C)
                };
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(row.min.x + 30.0, row.center().y.round()),
                    label,
                    11.5,
                    CtWeight::Regular,
                    text_fg,
                    rbg,
                );
                if resp.clicked() && preview_axis_enabled {
                    ui_state.preview_video_and_audio = video_and_audio;
                    ui_state.show_toast(label, now);
                    close = true;
                }
            }
        });

    if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| popup_rect.contains(p))) {
        ui_state.media_click_over_popup = true;
    }
    let clicked_out = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !popup_rect.contains(p) && !anchor.contains(p))
    });
    if close || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.preview_axis_menu_open = false;
    }
}

/// Computes the Player video display `Rect` snapped to exact integer physical screen pixels
/// (even-aligned width & height) together with its physical `(w_px, h_px)` dimensions.
fn compute_player_frame_rect(
    canvas_rect: Rect,
    src_w: f32,
    src_h: f32,
    ppp: f32,
) -> (Rect, (u32, u32)) {
    let cw_px = (canvas_rect.width() * ppp).floor().max(2.0);
    let ch_px = (canvas_rect.height() * ppp).floor().max(2.0);
    let scale = (cw_px / src_w.max(1.0)).min(ch_px / src_h.max(1.0));
    let draw_w_px = (((src_w * scale).round() as u32).max(2) / 2) * 2;
    let draw_h_px = (((src_h * scale).round() as u32).max(2) / 2) * 2;
    let draw_w_px = draw_w_px.clamp(2, (cw_px as u32 & !1).max(2));
    let draw_h_px = draw_h_px.clamp(2, (ch_px as u32 & !1).max(2));
    let min_x_px = (canvas_rect.center().x * ppp - (draw_w_px as f32) * 0.5).round();
    let min_y_px = (canvas_rect.center().y * ppp - (draw_h_px as f32) * 0.5).round();
    let rect = Rect::from_min_size(
        Pos2::new(min_x_px / ppp, min_y_px / ppp),
        Vec2::new((draw_w_px as f32) / ppp, (draw_h_px as f32) / ppp),
    );
    (rect, (draw_w_px, draw_h_px))
}

/// Panel 4: Right Full-Height Player (`Player.qml` + `ControlItem.qml` + `AudioIndicatorIcon.qml`).
fn show_player_panel(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let (header_rect, body_rect) =
        paint_panel_shell(ui.painter(), rect, EditorLayoutMetrics::PANEL_HEADER_HEIGHT);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let header_bg = rgb(EditorPalette::PANEL_HEADER_BG);
    let panel_bg = rgb(EditorPalette::PANEL_BG);
    let now = ui.input(|i| i.time);

    // Header: `"Previewing — video"` when a Media bin asset is selected, else `"Player-Timeline 01"`.
    let selected_asset = state.selected_media().cloned();
    let header_title: &str = selected_asset
        .as_ref()
        .map_or(state.player_title.as_str(), |a| a.kind.preview_header_label());
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((header_rect.min.x + 12.0).round(), header_rect.center().y.round()),
        header_title,
        12.0,
        CtWeight::Regular,
        rgb(EditorPalette::TEXT_PRIMARY),
        header_bg,
    );
    // Player More Menu (`Player.qml` L477-501: `width: 30`, `rightMargin: 8`, `topMargin: 5`, `bottomMargin: 5`, `opacity: 0.5` when idle/empty).
    let menu_rect = Rect::from_min_size(
        Pos2::new((header_rect.max.x - 8.0 - 30.0).round(), (header_rect.min.y + 5.0).round()),
        Vec2::new(30.0, (header_rect.height() - 10.0).max(20.0)),
    );
    let menu_resp = ui.interact(menu_rect, egui::Id::NULL.with("ed_player_menu"), Sense::click());
    let menu_tint = if ui_state.player_menu_open || menu_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        ui.painter().rect_filled(
            menu_rect,
            CornerRadius::same(4),
            Color32::from_rgba_unmultiplied(255, 255, 255, 16),
        );
        Color32::from_rgb(0xE0, 0xE0, 0xE6)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 128)
    };
    ui.painter().image(
        editor_icons.player_menu.id(),
        menu_rect,
        uv,
        menu_tint,
    );
    if menu_resp.clicked() {
        ui_state.player_menu_open = !ui_state.player_menu_open;
    }

    if ui_state.player_menu_open {
        show_player_menu_popup(ui, menu_rect, ui_state, cleartype_text, now);
    }

    // Bottom Player Transport Bar (`ControlItem.qml`: `height: 36`).
    let ctrl_h = EditorLayoutMetrics::PLAYER_CONTROL_HEIGHT;
    let ctrl_rect = Rect::from_min_max(
        Pos2::new(body_rect.min.x, (body_rect.max.y - ctrl_h).max(body_rect.min.y)),
        body_rect.max,
    );

    // Live Preview Canvas (`Player.qml` L621-624: `topMargin: 1, left/right/bottomMargin: 8`).
    // Snap `frame_rect` to exact integer physical display pixels (`ppp`) so 1:1 Lanczos-3 frames
    // render with zero sub-pixel offset and zero GPU bilinear softening.
    let canvas_rect = Rect::from_min_max(
        Pos2::new(body_rect.min.x + 8.0, body_rect.min.y + 1.0),
        Pos2::new(body_rect.max.x - 8.0, (ctrl_rect.min.y - 8.0).max(body_rect.min.y + 8.0)),
    );
    if canvas_rect.is_positive() {
        let ppp = ui.ctx().pixels_per_point().clamp(0.5, 4.0);
        ui_state.player_canvas_phys_size = (
            ((canvas_rect.width() * ppp).floor() as u32).max(2),
            ((canvas_rect.height() * ppp).floor() as u32).max(2),
        );
    }
    let active_timeline = selected_asset.is_none().then(|| {
        state
            .active_timeline_clip_at(state.timeline_playhead_secs)
            .map(|(c, a)| (c.clone(), a.clone()))
    }).flatten();
    let has_timeline = !state.timeline_clips.is_empty();

    if let Some(ref asset) = selected_asset {
        let (src_w, src_h) = if asset.width > 0 && asset.height > 0 {
            (asset.width as f32, asset.height as f32)
        } else {
            ui_state
                .player_live_texture
                .as_ref()
                .and_then(|(id, tex)| (*id == asset.id).then_some(tex))
                .or_else(|| ui_state.media_textures.get(&asset.id))
                .map_or((0.0, 0.0), |tex| {
                    let ts = tex.resolution_vec2();
                    (ts.x, ts.y)
                })
        };
        if src_w > 0.0 && src_h > 0.0 && canvas_rect.is_positive() {
            let ppp = ui.ctx().pixels_per_point().clamp(0.5, 4.0);
            let (frame_rect, frame_phys) =
                compute_player_frame_rect(canvas_rect, src_w, src_h, ppp);
            ui_state.player_target_phys_size = frame_phys;

            if asset.kind == MediaAssetKind::Video {
                ui_state
                    .scrub_cache
                    .ensure_cached(asset, frame_phys, ui.ctx().clone());
            }

            // When paused on a video, automatically decode a crisp 1:1 Lanczos-3 frame at the exact
            // Player physical pixel size (eliminates double-resampling & resize blur).
            if asset.kind == MediaAssetKind::Video && !state.is_playing {
                let target_phys = media_playback::compute_viewport_playback_dimensions(
                    asset.width,
                    asset.height,
                    frame_phys.0,
                    frame_phys.1,
                );
                let live_matches = ui_state.player_live_texture.as_ref().is_some_and(|(id, tex)| {
                    if *id != asset.id {
                        return false;
                    }
                    let [tw, th] = tex.resolution();
                    (tw as i32 - target_phys.0 as i32).abs() <= 4
                        && (th as i32 - target_phys.1 as i32).abs() <= 4
                });
                let req_key = (asset.id, target_phys.0, target_phys.1);
                if !live_matches && ui_state.player_still_req_key != Some(req_key) {
                    ui_state.player_still_req_key = Some(req_key);
                    ui_state.seek_worker.request(
                        asset.id,
                        asset.path.clone(),
                        state.preview_time_secs,
                        target_phys,
                        SeekMode::Exact,
                        ui.ctx().clone(),
                    );
                }
            }

            let preview_tex = ui_state
                .player_live_texture
                .as_ref()
                .and_then(|(id, tex)| (*id == asset.id).then_some(tex))
                .or_else(|| ui_state.media_textures.get(&asset.id));
            if let Some(tex) = preview_tex {
                ui.painter().rect_filled(frame_rect, CornerRadius::ZERO, Color32::BLACK);
                ui.painter().image(tex.id(), frame_rect, uv, Color32::WHITE);
            }
        }
    } else if let Some((ref clip, ref asset)) = active_timeline {
        let (src_w, src_h) = if asset.width > 0 && asset.height > 0 {
            (asset.width as f32, asset.height as f32)
        } else {
            ui_state
                .player_live_texture
                .as_ref()
                .and_then(|(id, tex)| (*id == asset.id).then_some(tex))
                .or_else(|| ui_state.media_textures.get(&asset.id))
                .map_or((0.0, 0.0), |tex| {
                    let ts = tex.resolution_vec2();
                    (ts.x, ts.y)
                })
        };
        if src_w > 0.0 && src_h > 0.0 && canvas_rect.is_positive() {
            let ppp = ui.ctx().pixels_per_point().clamp(0.5, 4.0);
            let (base_rect, frame_phys) =
                compute_player_frame_rect(canvas_rect, src_w, src_h, ppp);
            ui_state.player_target_phys_size = frame_phys;

            // Black composition viewport canvas (`base_rect`).
            ui.painter().rect_filled(base_rect, CornerRadius::ZERO, Color32::BLACK);

            if !state.is_track_hidden(clip.track_index) {
                let src_time = timeline_clip_source_secs(
                    clip.start_secs,
                    clip.trim_in_secs,
                    clip.trim_out_secs,
                    state.timeline_playhead_secs,
                );
                if asset.kind == MediaAssetKind::Video {
                    ui_state
                        .scrub_cache
                        .ensure_cached(asset, frame_phys, ui.ctx().clone());
                }
                if asset.kind == MediaAssetKind::Video && !state.is_playing {
                    let target_phys = media_playback::compute_viewport_playback_dimensions(
                        asset.width,
                        asset.height,
                        frame_phys.0,
                        frame_phys.1,
                    );
                    if ui_state.playhead_scrubbing {
                        // CapCut realtime scrubbing (`SeekMode::FastScrub` + in-memory frame cache):
                        // 0ms synchronous GPU texture swap from `ScrubCacheManager`, falling back
                        // to ONE coalesced `FastScrub` worker only before the cache covers `src_time`.
                        ui_state.timeline_still_key = None;
                        ui_state.timeline_seek_dirty = false;
                        if !ui_state.apply_cached_scrub_frame(ui.ctx(), asset.id, src_time, 0.35) {
                            let bucket = (src_time * 30.0).round() as i64;
                            if ui_state.last_fast_scrub_key != Some((asset.id, bucket)) {
                                ui_state.last_fast_scrub_key = Some((asset.id, bucket));
                                ui_state.seek_worker.request(
                                    asset.id,
                                    asset.path.clone(),
                                    src_time,
                                    target_phys,
                                    SeekMode::FastScrub,
                                    ui.ctx().clone(),
                                );
                            }
                        }
                    } else {
                        let src_ms = (src_time * 1000.0).round() as i64;
                        let req_key = (clip.id, target_phys.0, target_phys.1, src_ms);
                        if ui_state.timeline_still_key != Some(req_key) {
                            ui_state.timeline_still_key = Some(req_key);
                            ui_state.last_fast_scrub_key = None;
                            // On direct ruler jumps (or when no live texture exists for this asset),
                            // swap in the nearest cached frame synchronously before Exact Lanczos-3 arrives.
                            let needs_instant_preview = ui_state.timeline_seek_dirty
                                || ui_state
                                    .player_live_texture
                                    .as_ref()
                                    .is_none_or(|(id, _)| *id != asset.id);
                            if needs_instant_preview {
                                let _ = ui_state.apply_cached_scrub_frame(
                                    ui.ctx(),
                                    asset.id,
                                    src_time,
                                    0.35,
                                );
                            }
                            ui_state.timeline_seek_dirty = false;
                            ui_state.seek_worker.request(
                                asset.id,
                                asset.path.clone(),
                                src_time,
                                target_phys,
                                SeekMode::Exact,
                                ui.ctx().clone(),
                            );
                        }
                    }
                }

                let preview_tex = ui_state
                    .player_live_texture
                    .as_ref()
                    .and_then(|(id, tex)| (*id == asset.id).then_some(tex))
                    .or_else(|| ui_state.media_textures.get(&asset.id));
                let draw_rect = apply_video_transform_rect(base_rect, src_w, &clip.transform);
                if let Some(tex) = preview_tex {
                    let clip_painter = ui.painter().with_clip_rect(base_rect);
                    clip_painter.image(tex.id(), draw_rect, uv, Color32::WHITE);
                }

                // CapCut `Player.qml` selected-clip transform bounding box (`1px #FFFFFF` + 4 circular white corner handles).
                if state.selected_timeline_clip_id == Some(clip.id) {
                    let box_painter = ui.painter().with_clip_rect(canvas_rect.expand(4.0));
                    box_painter.rect_stroke(
                        draw_rect,
                        CornerRadius::ZERO,
                        Stroke::new(1.0, Color32::WHITE),
                        StrokeKind::Inside,
                    );
                    for corner in [
                        draw_rect.left_top(),
                        draw_rect.right_top(),
                        draw_rect.left_bottom(),
                        draw_rect.right_bottom(),
                    ] {
                        box_painter.circle(
                            corner,
                            3.5,
                            Color32::WHITE,
                            Stroke::new(0.75, Color32::from_rgb(0x20, 0x20, 0x24)),
                        );
                    }
                }
            }
        }
    }

    let cy = ctrl_rect.center().y.round();
    let tc_x = (ctrl_rect.min.x + 10.0).round();
    let timecode_spec: Option<(f64, f64, f32)> = if let Some(ref asset) = selected_asset {
        Some((state.preview_time_secs, asset.duration_secs, asset.fps))
    } else if has_timeline {
        let fps = active_timeline
            .as_ref()
            .map(|(_, a)| a.fps)
            .or_else(|| {
                state
                    .timeline_clips
                    .first()
                    .and_then(|c| state.media_by_id(c.media_id))
                    .map(|a| a.fps)
            })
            .unwrap_or(30.0);
        Some((state.timeline_playhead_secs, state.timeline_duration_secs(), fps))
    } else {
        None
    };
    let tc_w = if let Some((cur_secs, tot_secs, fps)) = timecode_spec {
        let cur_tc = ImportedMediaAsset::format_timecode(cur_secs, fps);
        let sep = " / ";
        let tot_tc = ImportedMediaAsset::format_timecode(tot_secs, fps);
        let cyan = rgb(EditorPalette::BRAND_CYAN);
        let muted = Color32::from_rgb(0x6E, 0x6E, 0x74);
        let tot_fg = rgb(EditorPalette::TEXT_SECONDARY);
        let w1 = cleartype_text.measure_width(ui, &cur_tc, 11.0, CtWeight::Regular, cyan, panel_bg);
        let w2 = cleartype_text.measure_width(ui, sep, 11.0, CtWeight::Regular, muted, panel_bg);
        let w3 = cleartype_text.measure_width(ui, &tot_tc, 11.0, CtWeight::Regular, tot_fg, panel_bg);
        cleartype_text.paint_left_center_w(ui, Pos2::new(tc_x, cy), &cur_tc, 11.0, CtWeight::Regular, cyan, panel_bg);
        cleartype_text.paint_left_center_w(ui, Pos2::new(tc_x + w1, cy), sep, 11.0, CtWeight::Regular, muted, panel_bg);
        cleartype_text.paint_left_center_w(ui, Pos2::new(tc_x + w1 + w2, cy), &tot_tc, 11.0, CtWeight::Regular, tot_fg, panel_bg);
        w1 + w2 + w3
    } else {
        let tc_color = rgb(EditorPalette::TIMECODE_DISABLED);
        let tc_text = "00:00:00:00 / 00:00:00:00";
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(tc_x, cy),
            tc_text,
            11.0,
            CtWeight::Regular,
            tc_color,
            panel_bg,
        );
        cleartype_text.measure_width(ui, tc_text, 11.0, CtWeight::Regular, tc_color, panel_bg)
    };

    // Stereo L/R 5-block audio level meter (`AudioIndicatorIcon.qml`: 2 columns × 5 blocks;
    // unlit `#373636`, green `#1C6F1C`, orange `#AC5702`, red `#BE0301`).
    let meter_x = (tc_x + tc_w + 10.0).round();
    let meter_top = (cy - 7.0).round();
    let active_transport = selected_asset.is_some() || has_timeline;
    let active_meter = active_transport;
    for col_idx in 0..2 {
        let bx = meter_x + (col_idx as f32) * 7.0;
        let level = ui_state.audio_levels[col_idx];
        for row_idx in 0..5 {
            let by = meter_top + (row_idx as f32) * 3.0;
            let threshold = ((5 - row_idx - 1) as f32) * 0.2 + 0.1;
            let lit = active_meter && level >= threshold;
            let col = if !active_meter {
                Color32::from_rgb(0x33, 0x33, 0x36)
            } else if !lit {
                Color32::from_rgb(0x37, 0x36, 0x36)
            } else if row_idx == 0 {
                Color32::from_rgb(0xBE, 0x03, 0x01)
            } else if row_idx == 1 {
                Color32::from_rgb(0xAC, 0x57, 0x02)
            } else {
                Color32::from_rgb(0x1C, 0x6F, 0x1C)
            };
            ui.painter().rect_filled(
                Rect::from_min_size(Pos2::new(bx, by), Vec2::new(5.0, 2.0)),
                CornerRadius::same(1),
                col,
            );
        }
    }

    // Centered Play/Pause button (`ControlItem.qml`: `28×28`, active white when previewing media or Timeline).
    let play_cx = ctrl_rect.center().x.max(meter_x + 28.0).round();
    let play_rect = Rect::from_center_size(Pos2::new(play_cx, cy), Vec2::splat(26.0));
    let play_resp = ui.interact(play_rect, egui::Id::NULL.with("ed_player_play"), Sense::click());
    if play_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let play_tex = if state.is_playing {
        &editor_icons.player_pause
    } else {
        &editor_icons.player_play
    };
    let play_tint = if active_transport {
        if play_resp.hovered() {
            Color32::WHITE
        } else {
            Color32::from_rgb(0xE0, 0xE0, 0xE6)
        }
    } else if play_resp.hovered() {
        Color32::from_rgb(0xB0, 0xB0, 0xB8)
    } else {
        Color32::from_rgb(0x64, 0x64, 0x6A)
    };
    ui.painter().image(play_tex.id(), play_rect, uv, play_tint);
    if play_resp.clicked() && active_transport {
        if selected_asset.is_some() {
            toggle_media_preview_playback(state, ui_state, ui.ctx());
        } else {
            toggle_timeline_playback(state, ui_state, ui.ctx());
        }
    }
}

fn show_player_menu_popup(
    ui: &egui::Ui,
    anchor: Rect,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
    now: f64,
) {
    let items = ["Preview quality", "Export still frame", "Show safe area"];
    let popup_size = Vec2::new(152.0, (items.len() as f32) * 28.0 + 10.0);
    let popup_pos = Pos2::new((anchor.max.x - popup_size.x).round(), anchor.max.y + 4.0);
    let popup_rect = Rect::from_min_size(popup_pos, popup_size);
    let mut close = false;

    egui::Area::new(egui::Id::NULL.with("ed_player_menu_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(popup_size, Sense::hover());
            let menu_bg = Color32::from_rgb(0x2E, 0x2E, 0x32);
            ui.painter().rect(
                rect,
                CornerRadius::same(8),
                menu_bg,
                Stroke::new(1.0, Color32::from_rgb(0x3D, 0x3D, 0x42)),
                StrokeKind::Inside,
            );
            for (idx, label) in items.iter().enumerate() {
                let row = Rect::from_min_size(
                    Pos2::new(rect.min.x + 4.0, rect.min.y + 5.0 + (idx as f32) * 28.0),
                    Vec2::new(rect.width() - 8.0, 28.0),
                );
                let resp = ui.interact(row, egui::Id::NULL.with(("ed_pm_opt", idx)), Sense::click());
                let rbg = if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    let h = Color32::from_rgb(0x3E, 0x3E, 0x44);
                    ui.painter().rect_filled(row, CornerRadius::same(4), h);
                    h
                } else {
                    menu_bg
                };
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(row.min.x + 10.0, row.center().y.round()),
                    label,
                    11.5,
                    CtWeight::Regular,
                    rgb(EditorPalette::TEXT_PRIMARY),
                    rbg,
                );
                if resp.clicked() {
                    ui_state.show_toast(*label, now);
                    close = true;
                }
            }
        });

    if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| popup_rect.contains(p))) {
        ui_state.media_click_over_popup = true;
    }
    let clicked_out = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !popup_rect.contains(p) && !anchor.contains(p))
    });
    if close || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.player_menu_open = false;
    }
}

/// Floating bottom-right `EditPilot` capsule (`CommonAgentCollapsedBubble.qml`: `pillHeight: 48`, `radius: 24`).
fn show_editpilot_pill(
    ui: &mut egui::Ui,
    window_rect: Rect,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let now = ui.input(|i| i.time);
    let pill_h = EditorLayoutMetrics::EDITPILOT_PILL_HEIGHT;
    let quick_half_w = 40.5_f32;
    let label = "EditPilot";
    let pill_bg = Color32::from_rgb(0x34, 0x36, 0x3A);
    let label_w = cleartype_text.measure_width(ui, label, 12.0, CtWeight::Medium, Color32::WHITE, pill_bg);
    let pill_w = (86.5 + label_w).round();

    let default_pos = Pos2::new(
        (window_rect.max.x - pill_w - 14.0).round(),
        (window_rect.max.y - pill_h - 14.0).round(),
    );
    let min_x = window_rect.min.x + 16.0;
    let max_x = (window_rect.max.x - pill_w - 14.0).max(min_x);
    let min_y = window_rect.min.y + EditorLayoutMetrics::TITLEBAR_HEIGHT + 12.0;
    let max_y = (window_rect.max.y - pill_h - 14.0).max(min_y);

    let pos = Pos2::new(
        (default_pos.x + ui_state.editpilot_offset.x).clamp(min_x, max_x).round(),
        (default_pos.y + ui_state.editpilot_offset.y).clamp(min_y, max_y).round(),
    );
    let pill_rect = Rect::from_min_size(pos, Vec2::new(pill_w, pill_h));
    if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| pill_rect.contains(p))) {
        ui_state.media_click_over_popup = true;
    }

    // Soft ambient drop shadow behind the floating capsule.
    for (expand, dy, alpha) in [(6.0, 6.0, 34), (3.0, 3.0, 56), (1.0, 1.0, 72)] {
        ui.painter().rect_filled(
            pill_rect.translate(Vec2::new(0.0, dy)).expand(expand),
            CornerRadius::same(24 + expand as u8),
            Color32::from_rgba_unmultiplied(0, 0, 0, alpha),
        );
    }

    let resp = ui.interact(
        pill_rect,
        egui::Id::NULL.with("ed_editpilot_pill"),
        Sense::click_and_drag(),
    );
    if resp.dragged() {
        ui_state.editpilot_offset += resp.drag_delta();
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    } else if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    // Pill base fill + soft cyan-teal inner sheen on the right EditPilot half + crisp rim stroke.
    let fill = if resp.hovered() && !resp.dragged() {
        Color32::from_rgb(0x3B, 0x3E, 0x43)
    } else {
        pill_bg
    };
    ui.painter().rect_filled(pill_rect, CornerRadius::same(24), fill);
    // Subtle cyan glow centered around the EditPilot emblem (matches CapCut's `collapsed_bubble_mask_with_quick_edit.png`).
    let glow_center = Pos2::new(pill_rect.min.x + quick_half_w + 20.0, pill_rect.center().y);
    ui.painter().circle_filled(
        glow_center,
        18.0,
        Color32::from_rgba_unmultiplied(0x00, 0xC8, 0xDC, 24),
    );
    ui.painter().circle_filled(
        glow_center,
        11.0,
        Color32::from_rgba_unmultiplied(0x00, 0xD8, 0xEC, 26),
    );
    ui.painter().rect_stroke(
        pill_rect,
        CornerRadius::same(24),
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 58)),
        StrokeKind::Inside,
    );

    // Left Quick Edit icon (`quickEditHalf`: `32×32`, `leftMargin: 6`, `20×20` icon at 0.4 opacity).
    let qe_center = Pos2::new((pill_rect.min.x + 22.0).round(), pill_rect.center().y.round());
    let pointer_in_left = ui
        .input(|i| i.pointer.hover_pos())
        .is_some_and(|p| pill_rect.contains(p) && p.x < pill_rect.min.x + quick_half_w);
    if pointer_in_left && !resp.dragged() {
        ui.painter().circle_filled(
            qe_center,
            16.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, 16),
        );
    }
    ui.painter().image(
        editor_icons.quick_edit_entry.id(),
        Rect::from_center_size(qe_center, Vec2::splat(19.0)),
        uv,
        Color32::from_rgba_unmultiplied(255, 255, 255, 118),
    );

    // Subtle vertical divider (`x = pill_rect.min.x + quick_half_w`).
    let div_x = (pill_rect.min.x + quick_half_w).round();
    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new(div_x, (pill_rect.min.y + 8.0).round()),
            Vec2::new(1.0, pill_h - 16.0),
        ),
        CornerRadius::ZERO,
        Color32::from_rgba_unmultiplied(255, 255, 255, 34),
    );

    // Right EditPilot cyan logo (`20×20`) + `"EditPilot"` (`12px` Medium `#FFFFFF`).
    let logo_cx = (div_x + 19.0).round();
    ui.painter().image(
        editor_icons.editpilot_logo.id(),
        Rect::from_center_size(Pos2::new(logo_cx, pill_rect.center().y.round()), Vec2::splat(20.0)),
        uv,
        Color32::WHITE,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((logo_cx + 15.0).round(), pill_rect.center().y.round()),
        label,
        12.0,
        CtWeight::Medium,
        Color32::WHITE,
        fill,
    );

    if resp.clicked() {
        if pointer_in_left {
            ui_state.show_toast("Quick Edit activates once media is added", now);
        } else {
            ui_state.show_toast("EditPilot assistant ready", now);
        }
    }
}

/// Interactive `Project settings` modal dialog (`ProjectConfigDialog.qml`).
fn show_modify_dialog(
    ui: &egui::Ui,
    window_rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let draft = ui_state.modify_draft.get_or_insert_with(|| {
        let fps = if state.details.frame_rate.ends_with("fps")
            && !state.details.frame_rate.contains(' ')
        {
            state.details.frame_rate.replace("fps", " fps")
        } else {
            state.details.frame_rate.clone()
        };
        ModifyDialogDraft {
            tab: 0,
            name: state.details.name.clone(),
            copy_media: false,
            color_space: "Rec. 709 SDR".to_owned(),
            arrange_layers: state.details.arrange_layers,
            aspect_ratio: state.details.aspect_ratio.clone(),
            resolution: state.details.resolution.clone(),
            frame_rate: fps,
            proxy_enabled: state.details.proxy_enabled,
            proxy_resolution: "720P".to_owned(),
            open_combo: None,
        }
    });

    // Modal scrim backdrop (blocks hover/clicks on underlying editor panels).
    egui::Area::new(egui::Id::NULL.with("ed_modify_scrim"))
        .order(egui::Order::Middle)
        .fixed_pos(window_rect.min)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (scrim_rect, _) = ui.allocate_exact_size(window_rect.size(), Sense::click_and_drag());
            ui.painter().rect_filled(
                scrim_rect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(0, 0, 0, 125),
            );
        });
    let dlg_h = if draft.tab == 0 { 616.0 } else { 252.0 };
    let dlg_size = Vec2::new(512.0, dlg_h);
    let dlg_pos = Pos2::new(
        (window_rect.center().x - dlg_size.x * 0.5).round(),
        (window_rect.center().y - dlg_size.y * 0.5).round(),
    );
    let mut close = ui.input(|i| i.key_pressed(egui::Key::Escape));
    let mut save = false;
    let mut pending_tab: Option<usize> = None;
    let mut toggle_proxy = false;
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let mut hovered_tip: Option<(Pos2, &'static str)> = None;
    let mut active_combo_popup: Option<(&'static str, Rect, &[&'static str])> = None;

    egui::Area::new(egui::Id::NULL.with("ed_modify_dialog"))
        .order(egui::Order::Foreground)
        .fixed_pos(dlg_pos)
        .constrain(false)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (dlg_rect, _) = ui.allocate_exact_size(dlg_size, Sense::click_and_drag());
            let bg = Color32::from_rgb(0x22, 0x22, 0x24);
            let card_bg = Color32::from_rgb(0x19, 0x19, 0x1B);
            let field_bg = Color32::from_rgb(0x2B, 0x2B, 0x2E);
            let muted_fg = Color32::from_rgb(0x98, 0x98, 0x9E);
            let header_fg = Color32::from_rgb(0x7E, 0x7E, 0x84);
            let text_fg = rgb(EditorPalette::TEXT_PRIMARY);
            let cyan = rgb(EditorPalette::BRAND_CYAN);

            let shadow = egui::Shadow {
                offset: [0, 8],
                blur: 28,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(0, 0, 0, 115),
            };
            ui.painter().add(shadow.as_shape(dlg_rect, CornerRadius::same(10)));
            ui.painter().rect(
                dlg_rect,
                CornerRadius::same(10),
                bg,
                Stroke::new(1.0, Color32::from_rgb(0x34, 0x34, 0x38)),
                StrokeKind::Inside,
            );

            // Title bar ("Project settings" + subtle divider).
            let title_y = (dlg_rect.min.y + 20.0).round();
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new((dlg_rect.min.x + 18.0).round(), title_y),
                "Project settings",
                12.5,
                CtWeight::SemiBold,
                text_fg,
                bg,
            );
            ui.painter().hline(
                dlg_rect.min.x..=dlg_rect.max.x,
                (dlg_rect.min.y + 38.0).round(),
                Stroke::new(1.0, Color32::from_rgb(0x2E, 0x2E, 0x30)),
            );

            // Segmented tab strip (`Details` | `Performance`).
            let tab_outer = Rect::from_min_size(
                Pos2::new(dlg_rect.min.x + 16.0, dlg_rect.min.y + 48.0),
                Vec2::new(dlg_rect.width() - 32.0, 26.0),
            );
            let tab_track_bg = Color32::from_rgb(0x18, 0x18, 0x1A);
            ui.painter().rect_filled(tab_outer, CornerRadius::same(6), tab_track_bg);
            let half_w = (tab_outer.width() - 4.0) * 0.5;
            for (t_idx, t_label) in ["Details", "Performance"].into_iter().enumerate() {
                let trect = Rect::from_min_size(
                    Pos2::new(tab_outer.min.x + 2.0 + (t_idx as f32) * half_w, tab_outer.min.y + 2.0),
                    Vec2::new(half_w, tab_outer.height() - 4.0),
                );
                let tresp = ui.interact(trect, egui::Id::NULL.with(("ed_ps_tab", t_idx)), Sense::click());
                if tresp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if tresp.clicked() {
                    pending_tab = Some(t_idx);
                    draft.open_combo = None;
                }
                let active = draft.tab == t_idx;
                let tbg = if active {
                    let pill = Color32::from_rgb(0x38, 0x38, 0x3C);
                    ui.painter().rect_filled(trect, CornerRadius::same(4), pill);
                    pill
                } else {
                    tab_track_bg
                };
                let tfg = if active { text_fg } else { Color32::from_rgb(0xB4, 0xB4, 0xBC) };
                cleartype_text.paint_center_w(
                    ui,
                    trect.center().round(),
                    t_label,
                    11.5,
                    if active { CtWeight::Medium } else { CtWeight::Regular },
                    tfg,
                    tbg,
                );
            }

            // Inner `#19191B` content card (`radius: 8`).
            let card_rect = Rect::from_min_max(
                Pos2::new(dlg_rect.min.x + 16.0, tab_outer.max.y + 14.0),
                Pos2::new(dlg_rect.max.x - 16.0, dlg_rect.max.y - 58.0),
            );
            ui.painter().rect_filled(card_rect, CornerRadius::same(8), card_bg);

            let label_x = (card_rect.min.x + 22.0).round();
            let val_x = (card_rect.min.x + 180.0).round();
            let val_w = (card_rect.max.x - 22.0 - val_x).max(160.0);

            let paint_combo = |ui: &egui::Ui,
                               ct: &mut ClearTypeTextCache,
                               id_key: &'static str,
                               y: f32,
                               val: &str,
                               is_open: bool|
             -> (Rect, bool) {
                let r = Rect::from_min_size(Pos2::new(val_x, y), Vec2::new(val_w, 24.0));
                let resp = ui.interact(r, egui::Id::NULL.with(("ed_ps_cmb", id_key)), Sense::click());
                let bg_c = if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    Color32::from_rgb(0x33, 0x33, 0x37)
                } else {
                    field_bg
                };
                ui.painter().rect_filled(r, CornerRadius::same(4), bg_c);
                ct.paint_left_center_w(
                    ui,
                    Pos2::new(r.min.x + 10.0, r.center().y.round()),
                    val,
                    11.5,
                    CtWeight::Regular,
                    text_fg,
                    bg_c,
                );
                let arrow_tex = if is_open {
                    editor_icons.menu_arrow_up.id()
                } else {
                    editor_icons.menu_arrow_down.id()
                };
                ui.painter().image(
                    arrow_tex,
                    Rect::from_min_size(Pos2::new(r.max.x - 18.0, (r.center().y - 3.5).round()), Vec2::new(10.0, 7.0)),
                    uv,
                    Color32::from_rgb(0xC8, 0xC8, 0xCE),
                );
                (r, resp.clicked())
            };

            let paint_switch = |ui: &egui::Ui, id_key: &str, pos: Pos2, on: bool| -> bool {
                let r = Rect::from_min_size(pos, Vec2::new(36.0, 16.0));
                let resp = ui.interact(r, egui::Id::NULL.with(id_key), Sense::click());
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                let track = if on {
                    cyan
                } else {
                    Color32::from_rgb(0x42, 0x42, 0x46)
                };
                ui.painter().rect_filled(r, CornerRadius::same(8), track);
                let knob_x = if on { r.max.x - 8.0 } else { r.min.x + 8.0 };
                ui.painter().circle_filled(Pos2::new(knob_x, r.center().y), 5.5, Color32::WHITE);
                resp.clicked()
            };

            if draft.tab == 0 {
                let mut y = card_rect.min.y + 20.0;
                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 8.0), "Details", 11.5, CtWeight::Regular, header_fg, card_bg);
                y += 30.0;

                // Name
                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 12.0), "Name", 11.5, CtWeight::Regular, text_fg, card_bg);
                let name_box = Rect::from_min_size(Pos2::new(val_x, y), Vec2::new(val_w, 24.0));
                ui.painter().rect_filled(name_box, CornerRadius::same(4), field_bg);
                let mut child_ui = ui.new_child(egui::UiBuilder::new().max_rect(name_box.shrink2(Vec2::new(8.0, 3.0))));
                child_ui.add(
                    egui::TextEdit::singleline(&mut draft.name)
                        .frame(egui::Frame::NONE)
                        .font(FontId::new(11.5, FontFamily::Proportional))
                        .text_color(text_fg),
                );
                y += 38.0;

                // Save to
                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 7.0), "Save to", 11.5, CtWeight::Regular, text_fg, card_bg);
                let full_path = state.details.full_path();
                let path_lines = wrap_text_lines(ui, cleartype_text, &full_path, 11.0, val_w, muted_fg, card_bg);
                for (li, line) in path_lines.iter().take(2).enumerate() {
                    cleartype_text.paint_left_center_w(ui, Pos2::new(val_x, y + 7.0 + (li as f32) * 15.0), line, 11.0, CtWeight::Regular, muted_fg, card_bg);
                }
                y += (path_lines.len().clamp(1, 2) as f32) * 15.0 + 18.0;

                // Imported media
                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 8.0), "Imported media", 11.5, CtWeight::Regular, text_fg, card_bg);
                for (r_idx, (r_label, is_copy)) in [("Copy media to project", true), ("Stay in original location", false)].into_iter().enumerate() {
                    let ry = y + (r_idx as f32) * 24.0;
                    let rhit = Rect::from_min_size(Pos2::new(val_x, ry), Vec2::new(val_w, 18.0));
                    let rresp = ui.interact(rhit, egui::Id::NULL.with(("ed_ps_imp", r_idx)), Sense::click());
                    if rresp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if rresp.clicked() {
                        draft.copy_media = is_copy;
                    }
                    let sel = draft.copy_media == is_copy;
                    let rc = Pos2::new(val_x + 7.0, rhit.center().y);
                    ui.painter().circle_stroke(rc, 6.0, Stroke::new(1.2, if sel { cyan } else { Color32::from_rgb(0x6C, 0x6C, 0x72) }));
                    if sel {
                        ui.painter().circle_filled(rc, 3.0, cyan);
                    }
                    cleartype_text.paint_left_center_w(ui, Pos2::new(val_x + 20.0, rhit.center().y.round()), r_label, 11.5, CtWeight::Medium, text_fg, card_bg);
                }
                y += 58.0;

                // Color space
                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 12.0), "Color space", 11.5, CtWeight::Regular, text_fg, card_bg);
                let (cs_rect, cs_click) = paint_combo(ui, cleartype_text, "color_space", y, &draft.color_space, draft.open_combo == Some("color_space"));
                if cs_click {
                    draft.open_combo = if draft.open_combo == Some("color_space") { None } else { Some("color_space") };
                }
                if draft.open_combo == Some("color_space") {
                    active_combo_popup = Some(("color_space", cs_rect, &["Rec. 709 SDR", "Rec. 2020 SDR", "Rec. 2100 HLG", "Rec. 2100 PQ"]));
                }
                y += 38.0;

                // Arrange layers (?)
                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 8.0), "Arrange layers", 11.5, CtWeight::Regular, text_fg, card_bg);
                let al_kw = cleartype_text.measure_width(ui, "Arrange layers", 11.5, CtWeight::Regular, text_fg, card_bg);
                let al_tip_rect = Rect::from_min_size(Pos2::new((label_x + al_kw + 5.0).round(), y + 3.0), Vec2::splat(10.0));
                ui.painter().image(editor_icons.help_tip.id(), al_tip_rect, uv, Color32::WHITE);
                if ui.interact(al_tip_rect, egui::Id::NULL.with("ed_ps_al_tip"), Sense::hover()).hovered() {
                    hovered_tip = Some((Pos2::new(al_tip_rect.center().x, al_tip_rect.max.y), "Layers can be reordered in every new project by default."));
                }
                if paint_switch(ui, "ed_ps_al_sw", Pos2::new(val_x, y), draft.arrange_layers) {
                    draft.arrange_layers = !draft.arrange_layers;
                }
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(val_x, y + 26.0),
                    "*Cannot be turned off after turned on",
                    11.0,
                    CtWeight::Regular,
                    Color32::from_rgb(0xC9, 0xA8, 0x00),
                    card_bg,
                );
                y += 50.0;

                // Divider
                ui.painter().rect_filled(
                    Rect::from_min_size(Pos2::new(label_x, y), Vec2::new(card_rect.width() - 44.0, 1.0)),
                    CornerRadius::ZERO,
                    Color32::from_rgb(0x2A, 0x2A, 0x2E),
                );
                y += 18.0;

                // Timeline settings
                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 8.0), "Timeline settings", 11.5, CtWeight::Regular, header_fg, card_bg);
                y += 30.0;

                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 8.0), "Apply to", 11.5, CtWeight::Regular, text_fg, card_bg);
                cleartype_text.paint_left_center_w(ui, Pos2::new(val_x, y + 8.0), "Timeline 01", 11.5, CtWeight::Regular, muted_fg, card_bg);
                y += 32.0;

                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 12.0), "Aspect ratio", 11.5, CtWeight::Regular, text_fg, card_bg);
                let (ar_rect, ar_click) = paint_combo(ui, cleartype_text, "aspect_ratio", y, &draft.aspect_ratio, draft.open_combo == Some("aspect_ratio"));
                if ar_click {
                    draft.open_combo = if draft.open_combo == Some("aspect_ratio") { None } else { Some("aspect_ratio") };
                }
                if draft.open_combo == Some("aspect_ratio") {
                    active_combo_popup = Some((
                        "aspect_ratio",
                        ar_rect,
                        &[
                            "Original",
                            "---",
                            "16:9",
                            "4:3",
                            "2.35:1",
                            "2:1",
                            "1.85:1",
                            "---",
                            "9:16",
                            "3:4",
                            "5.8-inch",
                            "1:1",
                        ],
                    ));
                }
                y += 36.0;

                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 12.0), "Resolution", 11.5, CtWeight::Regular, text_fg, card_bg);
                let (res_rect, res_click) = paint_combo(ui, cleartype_text, "resolution", y, &draft.resolution, draft.open_combo == Some("resolution"));
                if res_click {
                    draft.open_combo = if draft.open_combo == Some("resolution") { None } else { Some("resolution") };
                }
                if draft.open_combo == Some("resolution") {
                    active_combo_popup = Some(("resolution", res_rect, &["Adapted", "Custom"]));
                }
                y += 36.0;

                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 12.0), "Frame rate", 11.5, CtWeight::Regular, text_fg, card_bg);
                let fr_kw = cleartype_text.measure_width(ui, "Frame rate", 11.5, CtWeight::Regular, text_fg, card_bg);
                let fr_tip_rect = Rect::from_min_size(Pos2::new((label_x + fr_kw + 5.0).round(), y + 7.0), Vec2::splat(10.0));
                ui.painter().image(editor_icons.help_tip.id(), fr_tip_rect, uv, Color32::WHITE);
                if ui.interact(fr_tip_rect, egui::Id::NULL.with("ed_ps_fr_tip"), Sense::hover()).hovered() {
                    hovered_tip = Some((Pos2::new(fr_tip_rect.center().x, fr_tip_rect.max.y), "Set the frame rate for the current timeline."));
                }
                let (fr_rect, fr_click) = paint_combo(ui, cleartype_text, "frame_rate", y, &draft.frame_rate, draft.open_combo == Some("frame_rate"));
                if fr_click {
                    draft.open_combo = if draft.open_combo == Some("frame_rate") { None } else { Some("frame_rate") };
                }
                if draft.open_combo == Some("frame_rate") {
                    active_combo_popup = Some((
                        "frame_rate",
                        fr_rect,
                        &["24.00 fps", "25.00 fps", "29.97 fps", "30.00 fps", "50.00 fps", "59.94 fps", "60.00 fps"],
                    ));
                }
            } else {
                let mut y = card_rect.min.y + 24.0;
                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 8.0), "Proxy", 11.5, CtWeight::Regular, text_fg, card_bg);
                if paint_switch(ui, "ed_ps_px_sw", Pos2::new(val_x, y), draft.proxy_enabled) {
                    toggle_proxy = true;
                }
                if !draft.proxy_enabled {
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(val_x, y + 32.0),
                        "Turn it on to edit smoothly and faster without losing",
                        11.0,
                        CtWeight::Regular,
                        muted_fg,
                        card_bg,
                    );
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(val_x, y + 47.0),
                        "video quality.",
                        11.0,
                        CtWeight::Regular,
                        muted_fg,
                        card_bg,
                    );
                } else {
                    y += 38.0;
                    cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 12.0), "Resolution", 11.5, CtWeight::Regular, text_fg, card_bg);
                    let (pr_rect, pr_click) = paint_combo(ui, cleartype_text, "proxy_resolution", y, &draft.proxy_resolution, draft.open_combo == Some("proxy_resolution"));
                    if pr_click {
                        draft.open_combo = if draft.open_combo == Some("proxy_resolution") { None } else { Some("proxy_resolution") };
                    }
                    if draft.open_combo == Some("proxy_resolution") {
                        active_combo_popup = Some(("proxy_resolution", pr_rect, &["720P", "540P"]));
                    }
                }
            }

            // Bottom Save & Cancel full-width 50/50 buttons (`height: 28`, `spacing: 8`).
            let btn_y = dlg_rect.max.y - 44.0;
            let btn_w = ((dlg_rect.width() - 32.0 - 8.0) * 0.5).floor();
            let save_rect = Rect::from_min_size(Pos2::new(dlg_rect.min.x + 16.0, btn_y), Vec2::new(btn_w, 28.0));
            let cancel_rect = Rect::from_min_size(Pos2::new(save_rect.max.x + 8.0, btn_y), Vec2::new(btn_w, 28.0));

            let save_resp = ui.interact(save_rect, egui::Id::NULL.with("ed_ps_save"), Sense::click());
            let sbg = if save_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x0C, 0xCB, 0xD7)
            } else {
                cyan
            };
            ui.painter().rect_filled(save_rect, CornerRadius::same(4), sbg);
            cleartype_text.paint_center_w(ui, save_rect.center().round(), "Save", 12.0, CtWeight::SemiBold, Color32::WHITE, sbg);
            if save_resp.clicked() {
                save = true;
            }

            let cancel_resp = ui.interact(cancel_rect, egui::Id::NULL.with("ed_ps_cancel"), Sense::click());
            let cbg = if cancel_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x58, 0x58, 0x5C)
            } else {
                Color32::from_rgb(0x48, 0x48, 0x4C)
            };
            ui.painter().rect_filled(cancel_rect, CornerRadius::same(4), cbg);
            cleartype_text.paint_center_w(ui, cancel_rect.center().round(), "Cancel", 12.0, CtWeight::SemiBold, text_fg, cbg);
            if cancel_resp.clicked() {
                close = true;
            }
        });

    if let Some((key, anchor, opts)) = active_combo_popup {
        let current_val = match key {
            "color_space" => draft.color_space.clone(),
            "aspect_ratio" => draft.aspect_ratio.clone(),
            "resolution" => draft.resolution.clone(),
            "frame_rate" => draft.frame_rate.clone(),
            "proxy_resolution" => draft.proxy_resolution.clone(),
            _ => String::new(),
        };
        let row_h = 28.0;
        let div_h = 9.0;
        let total_rows_h: f32 = opts.iter().map(|&o| if o == "---" { div_h } else { row_h }).sum();
        let pop_w = if key == "aspect_ratio" { 216.0 } else { anchor.width() };
        let pop_h = 12.0 + total_rows_h;
        let pop_y = if key == "frame_rate" {
            (anchor.min.y - pop_h - 3.0).max(window_rect.min.y + 8.0)
        } else if key == "aspect_ratio" || anchor.max.y + 3.0 + pop_h > window_rect.max.y - 16.0 {
            (anchor.center().y - pop_h * 0.5).clamp(window_rect.min.y + 8.0, (window_rect.max.y - pop_h - 12.0).max(window_rect.min.y + 8.0))
        } else {
            anchor.max.y + 3.0
        };
        let pop_pos = Pos2::new(anchor.min.x.round(), pop_y.round());
        let pop_size = Vec2::new(pop_w, pop_h);
        let pop_rect = Rect::from_min_size(pop_pos, pop_size);
        egui::Area::new(egui::Id::NULL.with(("ed_ps_cmb_pop", key)))
            .order(egui::Order::Tooltip)
            .fixed_pos(pop_pos)
            .interactable(true)
            .show(ui.ctx(), |ui| {
                let (rect, _) = ui.allocate_exact_size(pop_size, Sense::hover());
                let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
                paint_lv_menu_surface(ui.painter(), rect, 6);
                let mut cy = rect.min.y + 6.0;
                for (idx, &opt) in opts.iter().enumerate() {
                    if opt == "---" {
                        let line_y = (cy + div_h * 0.5).round();
                        ui.painter().hline(
                            (rect.min.x + 4.0)..=(rect.max.x - 4.0),
                            line_y,
                            Stroke::new(1.0, Color32::from_rgb(0x3E, 0x3E, 0x42)),
                        );
                        cy += div_h;
                        continue;
                    }
                    let row = Rect::from_min_size(
                        Pos2::new(rect.min.x + 4.0, cy),
                        Vec2::new(rect.width() - 8.0, row_h),
                    );
                    cy += row_h;
                    let resp = ui.interact(row, egui::Id::NULL.with(("ed_ps_opt", key, idx)), Sense::click());
                    let rbg = if resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                        ui.painter().rect_filled(row, CornerRadius::same(4), h);
                        h
                    } else {
                        menu_bg
                    };
                    if opt == current_val {
                        let chk_rect = Rect::from_min_size(
                            Pos2::new(rect.min.x + 4.0, (row.center().y - 14.0).round()),
                            Vec2::splat(28.0),
                        );
                        ui.painter().image(editor_icons.menu_check_cyan.id(), chk_rect, uv, Color32::WHITE);
                    }
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(row.min.x + 30.0, row.center().y.round()),
                        opt,
                        11.5,
                        CtWeight::Regular,
                        rgb(EditorPalette::TEXT_PRIMARY),
                        rbg,
                    );
                    if key == "aspect_ratio" {
                        let icon_sz = match opt {
                            "16:9" => Some(Vec2::new(17.0, 9.0)),
                            "4:3" => Some(Vec2::new(16.0, 12.0)),
                            "2.35:1" => Some(Vec2::new(17.0, 7.0)),
                            "2:1" => Some(Vec2::new(17.0, 8.0)),
                            "1.85:1" => Some(Vec2::new(17.0, 9.0)),
                            "9:16" => Some(Vec2::new(9.0, 17.0)),
                            "3:4" => Some(Vec2::new(12.0, 16.0)),
                            "5.8-inch" => Some(Vec2::new(8.0, 17.0)),
                            "1:1" => Some(Vec2::new(15.0, 15.0)),
                            _ => None,
                        };
                        if let Some(sz) = icon_sz {
                            let ir = Rect::from_center_size(
                                Pos2::new((row.max.x - 20.0).round(), row.center().y.round()),
                                sz,
                            );
                            ui.painter().rect(
                                ir,
                                CornerRadius::ZERO,
                                Color32::from_rgb(0x48, 0x48, 0x4C),
                                Stroke::new(1.0, Color32::from_rgb(0xB8, 0xB8, 0xC0)),
                                StrokeKind::Inside,
                            );
                        }
                    }
                    if resp.clicked() {
                        match key {
                            "color_space" => draft.color_space = opt.to_owned(),
                            "aspect_ratio" => draft.aspect_ratio = opt.to_owned(),
                            "resolution" => draft.resolution = opt.to_owned(),
                            "frame_rate" => draft.frame_rate = opt.to_owned(),
                            "proxy_resolution" => draft.proxy_resolution = opt.to_owned(),
                            _ => {}
                        }
                        draft.open_combo = None;
                    }
                }
            });
        let click_away = ui.input(|i| {
            i.pointer.primary_pressed()
                && i.pointer.interact_pos().is_some_and(|p| !pop_rect.contains(p) && !anchor.contains(p))
        });
        if click_away {
            draft.open_combo = None;
        }
    }

    if let Some(next_tab) = pending_tab {
        draft.tab = next_tab;
        ui.ctx().request_repaint();
    }
    if toggle_proxy {
        draft.proxy_enabled = !draft.proxy_enabled;
        ui.ctx().request_repaint();
    }

    if let Some((tip_pos, tip_text)) = hovered_tip {
        paint_instant_lv_tooltip(ui, tip_pos, window_rect, tip_text, cleartype_text);
    }

    if save {
        if let Some(d) = ui_state.modify_draft.take() {
            let _ = state.rename_project(&d.name);
            state.details.arrange_layers = d.arrange_layers;
            state.details.aspect_ratio = d.aspect_ratio;
            state.details.resolution = d.resolution;
            state.details.frame_rate = d.frame_rate.replace(" fps", "fps");
            state.details.proxy_enabled = d.proxy_enabled;
        }
        ui_state.modify_dialog_open = false;
    } else if close {
        ui_state.modify_draft = None;
        ui_state.modify_dialog_open = false;
    }
}

fn show_status_toast(
    ui: &egui::Ui,
    window_rect: Rect,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let now = ui.input(|i| i.time);
    let Some((ref msg, started)) = ui_state.status_toast else {
        return;
    };
    let elapsed = (now - started).max(0.0);
    if elapsed >= 2.4 {
        ui_state.status_toast = None;
        return;
    }
    ui.ctx().request_repaint();
    let toast_bg = Color32::from_rgb(0x32, 0x32, 0x37);
    let tw = cleartype_text.measure_width(ui, msg, 11.5, CtWeight::Medium, Color32::WHITE, toast_bg);
    let rect = Rect::from_center_size(
        Pos2::new(window_rect.center().x.round(), (window_rect.min.y + 56.0).round()),
        Vec2::new((tw + 26.0).round(), 28.0),
    );
    ui.painter().rect(
        rect,
        CornerRadius::same(6),
        toast_bg,
        Stroke::new(1.0, Color32::from_rgb(0x46, 0x46, 0x4E)),
        StrokeKind::Inside,
    );
    cleartype_text.paint_center_w(
        ui,
        rect.center().round(),
        msg,
        11.5,
        CtWeight::Medium,
        Color32::WHITE,
        toast_bg,
    );
}

/// Paints a crisp 7×4 upward (`expanded = true`) or downward (`expanded = false`) chevron.
fn paint_small_chevron(painter: &egui::Painter, center: Pos2, expanded: bool, color: Color32) {
    let stroke = Stroke::new(1.3, color);
    let pts = if expanded {
        vec![
            Pos2::new(center.x - 3.2, center.y + 1.5),
            Pos2::new(center.x, center.y - 1.7),
            Pos2::new(center.x + 3.2, center.y + 1.5),
        ]
    } else {
        vec![
            Pos2::new(center.x - 3.2, center.y - 1.5),
            Pos2::new(center.x, center.y + 1.7),
            Pos2::new(center.x + 3.2, center.y - 1.5),
        ]
    };
    painter.add(Shape::line(pts, stroke));
}

/// Interior geometry of the `38×38` timeline `Cover` tile (`MainTimeLineMainTrackInnerHeader.qml` L406-435):
/// `14×14` edit icon anchored at `topMargin: 5` and `"Cover"` (`OverlineRegular10`) at `bottomMargin: 5`.
#[derive(Debug, Clone, Copy)]
struct CoverInnerLayout {
    icon_rect: Rect,
    label_center: Pos2,
}

fn compute_cover_inner_layout(cover: Rect) -> CoverInnerLayout {
    let cx = cover.center().x.round();
    CoverInnerLayout {
        icon_rect: Rect::from_min_size(Pos2::new((cx - 7.0).round(), cover.min.y + 5.0), Vec2::splat(14.0)),
        // `OverlineRegular10` (`14px` line height) anchored at `bottomMargin: 5`:
        // `cover.max.y - 5.0 - 7.0 = cover.min.y + 26.0` (baseline at `cover.max.y - 9.0`).
        label_center: Pos2::new(cx, cover.max.y - 12.0),
    }
}

#[derive(Debug, Clone, Copy)]
struct MediaToolbarLayout {
    top_y: f32,
    left_x: f32,
    btn_h: f32,
    import_btn: Rect,
    record_btn: Rect,
    search_btn: Option<Rect>,
    sep_search: Option<Rect>,
    sep_ai_leading: Option<Rect>,
    view_btn: Option<Rect>,
    sep_view_sort: Option<Rect>,
    sort_btn: Option<Rect>,
    sep_sort_filter: Rect,
    filter_btn: Rect,
    blank_gap: Rect,
}

/// Computes exact CapCut 10.0 `LocalMediaImport.qml` populated toolbar rects for `content_rect`.
fn compute_media_toolbar_layout(content_rect: Rect) -> MediaToolbarLayout {
    let top_y = (content_rect.min.y + 12.0).round();
    let left_x = (content_rect.min.x + 12.0).round();
    let btn_h = 24.0;
    let sep_top = top_y + 8.0;
    let sep_rect = |slot_min_x: f32| -> Rect {
        Rect::from_min_size(Pos2::new((slot_min_x + 4.0).round(), sep_top), Vec2::new(1.0, 8.0))
    };

    let import_btn = Rect::from_min_size(Pos2::new(left_x, top_y), Vec2::new(72.0, btn_h));
    let record_btn = Rect::from_min_size(
        Pos2::new((import_btn.max.x + 8.0).round(), top_y),
        Vec2::new(64.0, btn_h),
    );

    // `rightFunctionBar` has `width: 130, rightMargin: 12` when wide enough; when `aiGroupButton` is
    // hidden its 6 visible `Row` items occupy 115px (`sep(9)+grid(24)+sep(9)+sort(32)+sep(9)+filter(32)`),
    // leaving 15px trailing space inside the 130px box. When narrower than 332px, drop the 15px pad.
    let filter_right = if content_rect.width() >= 332.0 {
        (content_rect.max.x - 12.0 - 15.0).round()
    } else {
        (content_rect.max.x - 12.0).round()
    };

    let filter_btn = Rect::from_min_size(
        Pos2::new(filter_right - 32.0, top_y),
        Vec2::new(32.0, btn_h),
    );
    let sep_sort_filter = sep_rect(filter_btn.min.x - 9.0);

    let sort_cand = Rect::from_min_size(
        Pos2::new(filter_btn.min.x - 9.0 - 32.0, top_y),
        Vec2::new(32.0, btn_h),
    );
    let sort_btn = (sort_cand.min.x >= record_btn.max.x + 2.0).then_some(sort_cand);

    let sep_vs_slot = sort_cand.min.x - 9.0;
    let sep_view_sort = sort_btn.map(|_| sep_rect(sep_vs_slot));

    let view_cand = Rect::from_min_size(
        Pos2::new(sep_vs_slot - 24.0, top_y),
        Vec2::new(24.0, btn_h),
    );
    let view_btn = (sort_btn.is_some() && view_cand.min.x >= record_btn.max.x + 2.0).then_some(view_cand);

    let right_bar_min_x = if content_rect.width() >= 332.0 {
        (view_cand.min.x - 9.0).round()
    } else {
        view_cand.min.x
    };
    let sep_ai_leading = (content_rect.width() >= 332.0 && view_btn.is_some())
        .then(|| sep_rect(right_bar_min_x));

    // `sep` (`width: 1`, `rightMargin: 2` left of `rightFunctionBar`) + `searchBtn` (`24×24`, `rightMargin: 2`).
    let sep_s_cand = Rect::from_min_size(
        Pos2::new((right_bar_min_x - 3.0).round(), sep_top),
        Vec2::new(1.0, 8.0),
    );
    let search_cand = Rect::from_min_size(
        Pos2::new((sep_s_cand.min.x - 2.0 - 24.0).round(), top_y),
        Vec2::new(24.0, btn_h),
    );
    let (search_btn, sep_search) = if view_btn.is_some() && search_cand.min.x >= record_btn.max.x + 2.0 {
        (Some(search_cand), Some(sep_s_cand))
    } else {
        (None, None)
    };

    let right_edge_x = search_btn
        .map(|r| r.min.x)
        .or_else(|| view_btn.map(|r| r.min.x))
        .or_else(|| sort_btn.map(|r| r.min.x))
        .unwrap_or(filter_btn.min.x);
    let blank_gap = if right_edge_x - 2.0 > record_btn.max.x + 2.0 {
        Rect::from_min_max(
            Pos2::new(record_btn.max.x + 2.0, content_rect.min.y),
            Pos2::new(right_edge_x - 2.0, top_y + btn_h + 4.0),
        )
    } else {
        Rect::NOTHING
    };

    MediaToolbarLayout {
        top_y,
        left_x,
        btn_h,
        import_btn,
        record_btn,
        search_btn,
        sep_search,
        sep_ai_leading,
        view_btn,
        sep_view_sort,
        sort_btn,
        sep_sort_filter,
        filter_btn,
        blank_gap,
    }
}

/// Computes unfeathered axis-aligned quads and diagonal arc segments for a dashed rounded rectangle
/// (`QUIShapeRectangle` `ShapePath.DashLine`).
fn collect_dashed_rounded_rect_primitives(
    rect: Rect,
    radius: f32,
    stroke_w: f32,
    dash_len: f32,
    gap_len: f32,
) -> (Vec<Rect>, Vec<[Pos2; 2]>) {
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5);
    let mut poly: Vec<Pos2> = Vec::with_capacity(48);
    let corners = [
        (Pos2::new(rect.max.x - r, rect.min.y + r), -std::f32::consts::FRAC_PI_2, 0.0),
        (Pos2::new(rect.max.x - r, rect.max.y - r), 0.0, std::f32::consts::FRAC_PI_2),
        (Pos2::new(rect.min.x + r, rect.max.y - r), std::f32::consts::FRAC_PI_2, std::f32::consts::PI),
        (Pos2::new(rect.min.x + r, rect.min.y + r), std::f32::consts::PI, 1.5 * std::f32::consts::PI),
    ];
    for (center, a0, a1) in corners {
        for s in 0..=4 {
            let a = a0 + (a1 - a0) * (s as f32 / 4.0);
            poly.push(Pos2::new(center.x + r * a.cos(), center.y + r * a.sin()));
        }
    }
    if let Some(&first) = poly.first() {
        poly.push(first);
    }

    let pattern = dash_len + gap_len;
    let half_w = stroke_w * 0.5;
    let crisp_axis_quads = stroke_w <= 1.25;
    let mut quads = Vec::new();
    let mut segments = Vec::new();
    let mut dist = 0.0_f32;
    for seg in poly.windows(2) {
        let a = seg[0];
        let b = seg[1];
        let seg_len = a.distance(b);
        if seg_len < 0.01 {
            continue;
        }
        let is_horiz = (a.y - b.y).abs() < 0.01;
        let is_vert = (a.x - b.x).abs() < 0.01;
        let dir = (b - a) / seg_len;
        let mut cursor = 0.0_f32;
        while cursor < seg_len {
            let phase = dist % pattern;
            let in_dash = phase < dash_len;
            let rem_phase = if in_dash { dash_len - phase } else { pattern - phase };
            let step = rem_phase.min(seg_len - cursor);
            if in_dash && step > 0.2 {
                let p0 = a + dir * cursor;
                let p1 = a + dir * (cursor + step);
                if crisp_axis_quads && (is_horiz || is_vert) {
                    let q = if is_horiz {
                        Rect::from_min_max(
                            Pos2::new(p0.x.min(p1.x), p0.y - half_w),
                            Pos2::new(p0.x.max(p1.x), p0.y + half_w),
                        )
                    } else {
                        Rect::from_min_max(
                            Pos2::new(p0.x - half_w, p0.y.min(p1.y)),
                            Pos2::new(p0.x + half_w, p0.y.max(p1.y)),
                        )
                    };
                    quads.push(q);
                } else {
                    segments.push([p0, p1]);
                }
            }
            cursor += step;
            dist += step;
        }
    }
    (quads, segments)
}

/// Paints a clean dashed rounded rectangle matching Qt `QUIShapeRectangle` `ShapePath.DashLine`.
fn paint_dashed_rounded_rect(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    stroke_w: f32,
    color: Color32,
    dash_len: f32,
    gap_len: f32,
) {
    let (quads, segments) =
        collect_dashed_rounded_rect_primitives(rect, radius, stroke_w, dash_len, gap_len);
    if !quads.is_empty() {
        let mut mesh = egui::Mesh::default();
        for q in quads {
            push_crisp_quad(&mut mesh, q, color);
        }
        painter.add(egui::Shape::mesh(mesh));
    }
    if !segments.is_empty() {
        let stroke = Stroke::new(stroke_w, color);
        for seg in segments {
            painter.line_segment(seg, stroke);
        }
    }
}

/// Greedy path/word wrapper so long Windows paths cleanly wrap across 2+ lines inside `Details`.
fn wrap_text_lines(
    ui: &egui::Ui,
    cleartype_text: &mut ClearTypeTextCache,
    text: &str,
    pixel_size: f32,
    max_width: f32,
    fg: Color32,
    bg: Color32,
) -> Vec<String> {
    if cleartype_text.measure_width(ui, text, pixel_size, CtWeight::Regular, fg, bg) <= max_width {
        return vec![text.to_owned()];
    }
    let mut lines = Vec::new();
    let mut cur = String::new();
    for ch in text.chars() {
        let mut candidate = cur.clone();
        candidate.push(ch);
        if !cur.is_empty()
            && cleartype_text.measure_width(ui, &candidate, pixel_size, CtWeight::Regular, fg, bg)
                > max_width
        {
            // Prefer breaking right after `/` when possible for clean path wrapping.
            if let Some(slash_idx) = cur.rfind('/') {
                if slash_idx > 4 && slash_idx + 1 < cur.len() {
                    let head = cur[..=slash_idx].to_owned();
                    let tail = cur[slash_idx + 1..].to_owned();
                    lines.push(head);
                    cur = tail;
                    cur.push(ch);
                    continue;
                }
            }
            lines.push(std::mem::take(&mut cur));
        }
        cur.push(ch);
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portrait_preview_layout_matches_capcut_panel_topology() {
        let grid = Rect::from_min_size(Pos2::new(8.0, 36.0), Vec2::new(1252.0, 606.0));
        let state = EditorWorkspaceState::new_project("1211", "C:/Drafts");
        let rects = compute_panel_rects(grid, &state);

        // Player spans full grid height on the right.
        assert!((rects.player.min.y - grid.min.y).abs() < 1.0);
        assert!((rects.player.max.y - grid.max.y).abs() < 1.0);
        assert!((rects.player.max.x - grid.max.x).abs() < 1.0);

        // Media & Details sit side-by-side in the top-left row with exact 6px gap.
        assert!((rects.media.min.y - rects.details.min.y).abs() < 1.0);
        assert!((rects.media.max.y - rects.details.max.y).abs() < 1.0);
        assert!((rects.details.min.x - rects.media.max.x - EditorLayoutMetrics::PANEL_GAP).abs() < 1.0);

        // Timeline spans full width under Media + Details and stops left of Player.
        assert!((rects.timeline.min.x - rects.media.min.x).abs() < 1.0);
        assert!((rects.timeline.max.x - rects.details.max.x).abs() < 1.0);
        assert!((rects.timeline.min.y - rects.media.max.y - EditorLayoutMetrics::PANEL_GAP).abs() < 1.0);
        assert!((rects.timeline.max.y - grid.max.y).abs() < 1.0);

        // Exact CapCut 1268x650 initial proportions: Media 462px (shows 9 tabs through Adjus...),
        // Details 377px, Player 401px, top panel row 325px.
        assert_eq!(rects.media.width(), 462.0);
        assert_eq!(rects.details.width(), 377.0);
        assert_eq!(rects.player.width(), 401.0);
        assert_eq!(rects.media.height(), 325.0);
    }

    #[test]
    fn default_media_and_attributes_layouts_match_capcut_schematics() {
        let grid = Rect::from_min_size(Pos2::new(8.0, 36.0), Vec2::new(1252.0, 606.0));
        let mut state = EditorWorkspaceState::new_project("1211", "C:/Drafts");

        // Default (`layout_default.svg`): Media | Player | Details over full-width Timeline.
        state.layout_mode = EditorLayoutMode::Default;
        let r_def = compute_panel_rects(grid, &state);
        assert!(r_def.media.max.x < r_def.player.min.x);
        assert!(r_def.player.max.x < r_def.details.min.x);
        assert!((r_def.timeline.min.x - grid.min.x).abs() < 1.0);
        assert!((r_def.timeline.max.x - grid.max.x).abs() < 1.0);

        // Media (`layout_media.svg`): full-height Left Media; Player | Details top-right; Timeline bottom-right.
        state.layout_mode = EditorLayoutMode::Media;
        let r_med = compute_panel_rects(grid, &state);
        assert!((r_med.media.min.y - grid.min.y).abs() < 1.0);
        assert!((r_med.media.max.y - grid.max.y).abs() < 1.0);
        assert!(r_med.media.max.x < r_med.timeline.min.x);

        // Attributes (`layout_adjustment.svg`): full-height Right Details; Media | Player top-left; Timeline bottom-left.
        state.layout_mode = EditorLayoutMode::Attributes;
        let r_att = compute_panel_rects(grid, &state);
        assert!((r_att.details.min.y - grid.min.y).abs() < 1.0);
        assert!((r_att.details.max.y - grid.max.y).abs() < 1.0);
        assert!(r_att.timeline.max.x < r_att.details.min.x);

        // Reset restores defaults cleanly.
        state.left_column_ratio = 0.55;
        state.reset_current_layout();
        assert!((state.left_column_ratio - 0.678).abs() < 1e-5);
    }

    #[test]
    fn timeline_right_toolbar_layout_matches_capcut_qml_metrics() {
        // Default 1268×650 Vertical layout Timeline toolbar (~848×32): slider hidden, total 330px, rightMargin 4px.
        let narrow_tb = Rect::from_min_size(Pos2::new(8.0, 380.0), Vec2::new(848.0, 32.0));
        let layout = compute_timeline_right_toolbar_layout(narrow_tb);
        assert!(layout.zoom_slider.is_none());
        assert_eq!(layout.zoom_in.max.x - layout.voiceover.min.x, 330.0);
        assert_eq!(layout.zoom_in.max.x, narrow_tb.max.x - 4.0);

        // Exact 12px uniform spacing (`MainTimeLineToolBar.qml` `toolRightButtons.spacing: 12`).
        assert_eq!(layout.sep_left.min.x - layout.voiceover.max.x, 12.0);
        assert_eq!(layout.magnet.min.x - layout.sep_left.max.x, 12.0);
        assert_eq!(layout.snapping.min.x - layout.magnet.max.x, 12.0);
        assert_eq!(layout.linkage_main.min.x - layout.snapping.max.x, 12.0);
        assert_eq!(layout.linkage_arrow.min.x - layout.linkage_main.max.x, 1.0);
        assert_eq!(layout.linkage_arrow.width(), 13.0);
        assert_eq!(layout.preview_main.min.x - layout.linkage_arrow.max.x, 12.0);
        assert_eq!(layout.preview_arrow.min.x - layout.preview_main.max.x, 1.0);
        assert_eq!(layout.sep_right.min.x - layout.preview_arrow.max.x, 12.0);
        assert_eq!(layout.zoom_fit.min.x - layout.sep_right.max.x, 12.0);
        assert_eq!(layout.zoom_out.min.x - layout.zoom_fit.max.x, 12.0);
        assert_eq!(layout.zoom_in.min.x - layout.zoom_out.max.x, 12.0);

        // Both vertical dividers are top-anchored (`y = tb.min.y`, `1×16`).
        assert_eq!(layout.sep_left.min.y, narrow_tb.min.y);
        assert_eq!(layout.sep_left.height(), 16.0);
        assert_eq!(layout.sep_right.min.y, narrow_tb.min.y);
        assert_eq!(layout.sep_right.height(), 16.0);

        // Wide Timeline toolbar (>= 944px, e.g. Default layout): 96px `VESlider` appears cleanly.
        let wide_tb = Rect::from_min_size(Pos2::new(8.0, 380.0), Vec2::new(1252.0, 32.0));
        let wide = compute_timeline_right_toolbar_layout(wide_tb);
        let slider = wide.zoom_slider.expect("zoom slider visible on wide timeline");
        assert_eq!(wide.zoom_in.max.x - wide.voiceover.min.x, 438.0);
        assert_eq!(slider.width(), 96.0);
        assert_eq!(slider.min.x - wide.zoom_out.max.x, 12.0);
        assert_eq!(wide.zoom_in.min.x - slider.max.x, 12.0);
    }

    #[test]
    fn timeline_left_toolbar_layout_and_scroll_match_capcut_qml() {
        // Default 1268×650 Vertical layout Timeline toolbar (`848×32`):
        // header spacing 4/8/44/8, scrollable 9 items at 12px spacing, `<` / `>` switch pill visible.
        let tb = Rect::from_min_size(Pos2::new(8.0, 380.0), Vec2::new(848.0, 32.0));
        let right_tb = compute_timeline_right_toolbar_layout(tb);
        let left_0 = compute_timeline_left_toolbar_layout(tb, right_tb.voiceover.min.x, false);

        assert_eq!(left_0.add_btn.min.x, tb.min.x + 4.0);
        assert_eq!(left_0.sep_1.min.x - left_0.add_btn.max.x, 8.0);
        assert_eq!(left_0.select_combo.min.x - left_0.sep_1.max.x, 8.0);
        assert_eq!(left_0.select_combo.width(), 44.0);
        assert_eq!(left_0.sep_2.min.x - left_0.select_combo.max.x, 8.0);
        assert_eq!(left_0.viewport.min.x - left_0.sep_2.max.x, 8.0);
        assert_eq!(left_0.item_rects[0].min.x - left_0.viewport.min.x, 8.0);
        for i in 0..8 {
            assert_eq!(left_0.item_rects[i + 1].min.x - left_0.item_rects[i].max.x, 12.0);
        }
        let sw = left_0.switch_btn.expect("overflow switch pill visible at 848px width");
        assert_eq!(sw.width(), 32.0);
        // First 7 items (Undo..Add marker) sit inside viewport; items 8-9 (Video expand, AI Smart Edit) overflow.
        assert!(left_0.item_rects[6].max.x <= left_0.viewport.max.x);
        assert!(left_0.item_rects[8].max.x > left_0.viewport.max.x);

        // After clicking `<`, toolbar scrolls left so Video expand & AI Smart Edit sit cleanly inside viewport.
        let left_1 = compute_timeline_left_toolbar_layout(tb, right_tb.voiceover.min.x, true);
        assert!(left_1.item_rects[0].max.x <= left_1.viewport.min.x);
        assert!(left_1.item_rects[8].min.x >= left_1.viewport.min.x);
        assert_eq!(left_1.item_rects[8].max.x, left_1.viewport.max.x);

        // Wide Timeline (`Default` layout `1252px`): all 9 tools fit with no `<` switch pill needed.
        let wide_tb = Rect::from_min_size(Pos2::new(8.0, 380.0), Vec2::new(1252.0, 32.0));
        let wide_right = compute_timeline_right_toolbar_layout(wide_tb);
        let wide_left = compute_timeline_left_toolbar_layout(wide_tb, wide_right.voiceover.min.x, false);
        assert!(wide_left.switch_btn.is_none());
        assert!(wide_left.item_rects[8].max.x <= wide_left.viewport.max.x);
    }

    #[test]
    fn timeline_canvas_layout_matches_capcut_qml_and_rea() {
        let panel = Rect::from_min_size(Pos2::new(8.0, 368.0), Vec2::new(848.0, 274.0));
        let tb = Rect::from_min_size(panel.min, Vec2::new(panel.width(), 32.0));
        let c = compute_timeline_canvas_layout(panel, tb, 0.0, false);

        // `timeLineHeader` (`foldWidth = 28px`) 1px divider starts below 27px ruler band and reaches panel bottom.
        assert_eq!(c.header_divider.min.x, panel.min.x + 27.0);
        assert_eq!(c.header_divider.width(), 1.0);
        assert_eq!(c.header_divider.min.y, tb.max.y + 27.0);
        assert_eq!(c.header_divider.max.y, panel.max.y);

        // Empty dropzone (`timeLinePlaceHolder`): `left = +78px`, `height = 70px`, `32×32` icon at `leftMargin: 16`.
        assert_eq!(c.drop_rect.min.x, panel.min.x + 78.0);
        assert_eq!(c.drop_rect.height(), 70.0);
        assert_eq!(c.placeholder_icon.width(), 32.0);
        assert_eq!(c.placeholder_icon.min.x, c.drop_rect.min.x + 16.0);

        // Playhead handle (`14×14`) flush under toolbar hairline; 2px stem sits on dropzone left edge and stops above scrollbar.
        assert_eq!(c.playhead_head.min.y, tb.max.y);
        assert_eq!(c.playhead_head.width(), 14.0);
        assert_eq!(c.playhead_stem.width(), 2.0);
        assert_eq!(c.playhead_stem.center().x, c.drop_rect.min.x);
        assert_eq!(c.playhead_stem.min.y, c.playhead_head.max.y);
        assert!(c.playhead_stem.max.y < c.scrollbar_rect.min.y);

        // Bottom horizontal scrollbar (`6px` tall pill) begins right after `header_divider` (`+3px`).
        assert_eq!(c.scrollbar_rect.min.x, c.header_divider.min.x + 3.0);
        assert_eq!(c.scrollbar_rect.height(), 6.0);
        assert_eq!(c.scrollbar_rect.max.y, panel.max.y - 2.0);

        // Folded `timeLineHeader` collapses to 6px slim edge and shifts dropzone & scrollbar left cleanly.
        let folded = compute_timeline_canvas_layout(panel, tb, 0.0, true);
        assert_eq!(folded.header_divider.min.x, panel.min.x + 5.0);
        assert_eq!(folded.drop_rect.min.x, panel.min.x + 56.0);
        assert_eq!(folded.scrollbar_rect.min.x, folded.header_divider.min.x + 3.0);
    }

    #[test]
    fn media_deselect_zones_match_capcut_rea_rules() {
        let state = EditorWorkspaceState::new_project("1211", "C:/Projects");
        let grid = Rect::from_min_max(Pos2::new(8.0, 36.0), Pos2::new(1260.0, 642.0));
        let rects = compute_panel_rects(grid, &state);
        let media_grid = Rect::from_min_max(
            Pos2::new(rects.media.min.x + 120.0, rects.media.min.y + 92.0),
            Pos2::new(rects.media.max.x, rects.media.max.y - 41.0),
        );
        let toolbar_gap = Rect::from_min_max(
            Pos2::new(rects.media.min.x + 278.0, rects.media.min.y + 42.0),
            Pos2::new(rects.media.min.x + 332.0, rects.media.min.y + 70.0),
        );

        // Zones that MUST deselect in CapCut 9.9 REA:
        // 1. Empty Media grid space (left or right click).
        let blank_media_pt = Pos2::new(media_grid.max.x - 40.0, media_grid.center().y);
        assert!(classify_media_deselect_click(blank_media_pt, true, false, media_grid, toolbar_gap, rects.timeline, false, false));
        assert!(classify_media_deselect_click(blank_media_pt, false, true, media_grid, toolbar_gap, rects.timeline, false, false));
        // 2. Empty Media toolbar gap between [Record] and [Search].
        assert!(classify_media_deselect_click(toolbar_gap.center(), true, false, media_grid, toolbar_gap, rects.timeline, false, false));
        // 3. Clicking Timeline panel (toolbar or canvas).
        assert!(classify_media_deselect_click(rects.timeline.center(), true, false, media_grid, toolbar_gap, rects.timeline, false, false));

        // Zones that MUST KEEP selection in CapCut 9.9 REA:
        // 1. Details panel (Project Config / Modify / blank area).
        assert!(!classify_media_deselect_click(rects.details.center(), true, false, media_grid, toolbar_gap, rects.timeline, false, false));
        // 2. Player panel (preview video / Play button / transport bar).
        assert!(!classify_media_deselect_click(rects.player.center(), true, false, media_grid, toolbar_gap, rects.timeline, false, false));
        // 3. Top Title Bar.
        assert!(!classify_media_deselect_click(Pos2::new(600.0, 18.0), true, false, media_grid, toolbar_gap, rects.timeline, false, false));
        // 4. AI clipper footer bar below Media grid.
        let clipper_pt = Pos2::new(media_grid.center().x, rects.media.max.y - 20.0);
        assert!(!classify_media_deselect_click(clipper_pt, true, false, media_grid, toolbar_gap, rects.timeline, false, false));
        // 5. Clicking on a Media card or its outside trim handles.
        assert!(!classify_media_deselect_click(blank_media_pt, true, false, media_grid, toolbar_gap, rects.timeline, true, false));
        // 6. Clicking an open floating popup overlapping the Media grid or Timeline.
        assert!(!classify_media_deselect_click(blank_media_pt, true, false, media_grid, toolbar_gap, rects.timeline, false, true));
        assert!(!classify_media_deselect_click(rects.timeline.center(), true, false, media_grid, toolbar_gap, rects.timeline, false, true));
    }

    #[test]
    fn player_frame_rect_snaps_to_exact_physical_pixels() {
        let canvas = Rect::from_min_size(Pos2::new(867.0, 79.0), Vec2::new(385.0, 520.0));
        for ppp in [1.0_f32, 1.25, 1.5, 2.0] {
            let (rect, (w_px, h_px)) = compute_player_frame_rect(canvas, 576.0, 1080.0, ppp);
            assert_eq!(w_px % 2, 0);
            assert_eq!(h_px % 2, 0);
            assert!(((rect.min.x * ppp) - (rect.min.x * ppp).round()).abs() < 1e-3);
            assert!(((rect.min.y * ppp) - (rect.min.y * ppp).round()).abs() < 1e-3);
            assert!(((rect.width() * ppp) - (w_px as f32)).abs() < 1e-3);
            assert!(((rect.height() * ppp) - (h_px as f32)).abs() < 1e-3);
        }
    }

    #[test]
    fn media_card_click_autoplay_and_seek_match_capcut_rea() {
        let thumb = Rect::from_min_size(Pos2::new(100.0, 100.0), Vec2::new(120.0, 80.0));
        let click_mid = Some(Pos2::new(160.0, 140.0)); // 50% across thumbnail

        // 1. Clicking an UNSELECTED video card anywhere (even at 50% X) MUST start from 0.0 and auto-play
        //    (`MediaInfoViewModel::checkPreviewClicked` early-returns when !isSelected; `clicked` -> `vtable[0x288]`).
        assert_eq!(
            resolve_media_card_interaction(false, false, false, 14.0, 0.0, 1.0, thumb, click_mid, true, false, false),
            Some(MediaCardClickOutcome::SelectAndAutoPlay { target_secs: 0.0, auto_play: true })
        );
        // With rough-cut trim [0.25, 0.75], clicking unselected starts from in_secs (3.5s) and auto-plays.
        assert_eq!(
            resolve_media_card_interaction(false, false, false, 14.0, 0.25, 0.75, thumb, click_mid, true, false, false),
            Some(MediaCardClickOutcome::SelectAndAutoPlay { target_secs: 3.5, auto_play: true })
        );
        // Clicking an unselected photo selects at 0.0 without auto-play.
        assert_eq!(
            resolve_media_card_interaction(false, false, true, 0.0, 0.0, 1.0, thumb, click_mid, true, false, false),
            Some(MediaCardClickOutcome::SelectAndAutoPlay { target_secs: 0.0, auto_play: false })
        );
        // Dragging an unselected card does NOT trigger seek-scrub.
        assert_eq!(
            resolve_media_card_interaction(false, false, false, 14.0, 0.0, 1.0, thumb, click_mid, false, true, false),
            None
        );

        // 2. Clicking an ALREADY-SELECTED video card inside thumbnail seeks to clicked X and preserves playing state.
        assert_eq!(
            resolve_media_card_interaction(true, true, false, 14.0, 0.0, 1.0, thumb, click_mid, true, false, false),
            Some(MediaCardClickOutcome::SeekSelected { target_secs: 7.0, reset_trim: false, keep_playing: true })
        );
        assert_eq!(
            resolve_media_card_interaction(true, false, false, 14.0, 0.0, 1.0, thumb, click_mid, true, false, false),
            Some(MediaCardClickOutcome::SeekSelected { target_secs: 7.0, reset_trim: false, keep_playing: false })
        );
        // Clicking outside rough-cut range on an already-selected card resets trim (`checkInRoughCut` `0x182040cb0`).
        let click_outside_trim = Some(Pos2::new(115.0, 140.0)); // 12.5% < 25% in_ratio -> exact 1.75s
        assert_eq!(
            resolve_media_card_interaction(true, true, false, 14.0, 0.25, 0.75, thumb, click_outside_trim, true, false, false),
            Some(MediaCardClickOutcome::SeekSelected { target_secs: 1.75, reset_trim: true, keep_playing: true })
        );
        // Clicking filename below thumbnail on already-selected card does not jump playhead.
        let click_label = Some(Pos2::new(140.0, 190.0));
        assert_eq!(
            resolve_media_card_interaction(true, true, false, 14.0, 0.0, 1.0, thumb, click_label, true, false, false),
            None
        );

        // 3. `playLine` visibility: hidden when paused at 0.0, immediately visible at left edge when auto-playing at 0.0,
        //    and hidden during rough-cut handle dragging (`ResourceInfoView.qml` L62).
        assert_eq!(compute_media_playline_x(thumb, 0.0, false, false), None);
        assert_eq!(compute_media_playline_x(thumb, 0.0, true, false), Some(thumb.min.x + 2.0));
        assert_eq!(compute_media_playline_x(thumb, 0.5, false, false), Some(thumb.min.x + 60.0));
        assert_eq!(compute_media_playline_x(thumb, 0.5, true, true), None);

        // 4. Hover `+` (`importBtn`, `ResourceInfoView.qml` L552-574): `18×18` anchored `rightMargin: 4, bottomMargin: 4`.
        let btn = compute_media_add_btn_rect(thumb, thumb, true);
        assert_eq!(btn.size(), Vec2::splat(18.0));
        assert_eq!(btn.max.x, thumb.max.x - 4.0);
        assert_eq!(btn.max.y, thumb.max.y - 4.0);
    }

    #[test]
    fn populated_timeline_drag_layout_and_transform_match_capcut_rea() {
        // 1. Default zoom (`0.35`) is exact `16.0 px/s` (`00:10` every 160px; `13.77s` clip = 220px).
        let px_per_sec = timeline_px_per_sec(0.35);
        assert!((px_per_sec - 16.0).abs() < 1e-4);
        assert_eq!((13.77_f32 * px_per_sec).round(), 220.0);

        // 2. Populated/drag-over `timeLineHeader` expands to `124px` (`header_divider` at `panel.min.x + 123`),
        //    folds cleanly to `28px` (`panel.min.x + 27`, `MainTimeLine.qml` `foldWidth`), `Cover` is `38×38`
        //    at `rightMargin: 8` left of `00:00`, and track height modes produce `50` / `74` / `102px` lanes.
        let panel = Rect::from_min_size(Pos2::new(8.0, 368.0), Vec2::new(848.0, 274.0));
        let tb = Rect::from_min_size(panel.min, Vec2::new(panel.width(), 32.0));
        let exp = compute_timeline_canvas_layout_ex(panel, tb, 0.0, false, true);
        assert_eq!(exp.header_divider.min.x, panel.min.x + 123.0);
        assert_eq!(exp.playhead_min_x, panel.min.x + 174.0);
        let folded_pop = compute_timeline_canvas_layout_ex(panel, tb, 0.0, true, true);
        assert_eq!(folded_pop.header_divider.min.x, panel.min.x + 27.0);
        assert_eq!(folded_pop.playhead_min_x, panel.min.x + 78.0);
        let main = compute_main_track_layout(panel, &exp, TrackHeightMode::Default.clip_height_px(), 0.0);
        assert_eq!(main.lane.height(), 74.0);
        assert_eq!(main.cover.size(), Vec2::splat(38.0));
        assert_eq!(main.cover.min.x - exp.header_divider.max.x, 4.0);
        assert_eq!(exp.playhead_min_x - main.cover.max.x, 8.0);
        assert_eq!(main.cover.min.y - main.lane.min.y, TIMELINE_CLIP_HEAD_H);
        assert_eq!(main.lane.max.y - main.cover.max.y, TIMELINE_CLIP_HEAD_H);
        let main_folded = compute_main_track_layout(panel, &folded_pop, TrackHeightMode::Default.clip_height_px(), 0.0);
        assert_eq!(main_folded.cover.size(), Vec2::splat(38.0));
        assert_eq!(main_folded.cover.min.x - folded_pop.header_divider.max.x, 4.0);
        assert_eq!(folded_pop.playhead_min_x - main_folded.cover.max.x, 8.0);
        assert_eq!(
            compute_main_track_layout(panel, &exp, TrackHeightMode::Short.clip_height_px(), 0.0).lane.height(),
            50.0
        );
        assert_eq!(
            compute_main_track_layout(panel, &exp, TrackHeightMode::Tall.clip_height_px(), 0.0).lane.height(),
            102.0
        );
        assert_eq!(AudioWaveformSize::Pct30.waveform_height_px(74.0, TIMELINE_CLIP_HEAD_H), 16.0);
        assert_eq!(AudioWaveformSize::Pct60.waveform_height_px(74.0, TIMELINE_CLIP_HEAD_H), 34.0);
        assert_eq!(AudioWaveformSize::Pct100.waveform_height_px(74.0, TIMELINE_CLIP_HEAD_H), 56.0);

        // 3. Drag-out threshold (`VEDataItem.qml` `LongPressMouseArea` + Qt DnD) starts after `6px`
        //    movement for both unselected and already-selected cards (even inside card bounds),
        //    and places the `70×70` floating cover so the `[+]` badge clears the bottom cyan edge by 1px.
        let candidate = MediaDragCandidate {
            media_id: 1,
            press_pos: Pos2::new(150.0, 140.0),
        };
        assert!(!should_start_media_drag(&candidate, Pos2::new(153.0, 140.0)));
        assert!(should_start_media_drag(&candidate, Pos2::new(157.0, 140.0)));
        let preview = compute_media_drag_preview_rect(Pos2::new(64.0, 119.0));
        assert_eq!(preview, Rect::from_min_size(Pos2::new(49.0, 68.0), Vec2::splat(70.0)));

        // 4. `apply_video_transform_rect` maps scale & position accurately around viewport center.
        let base = Rect::from_min_size(Pos2::new(900.0, 100.0), Vec2::new(288.0, 540.0));
        let mut tf = VideoTransform::default();
        assert_eq!(apply_video_transform_rect(base, 576.0, &tf), base);
        tf.scale_x = 50.0;
        tf.pos_x = 100.0;
        tf.pos_y = 40.0;
        let out = apply_video_transform_rect(base, 576.0, &tf);
        assert!((out.width() - 144.0).abs() < 1e-3);
        assert!((out.height() - 270.0).abs() < 1e-3);
        assert!((out.center().x - (base.center().x + 50.0)).abs() < 1e-3);
        assert!((out.center().y - (base.center().y - 20.0)).abs() < 1e-3);

        // 5. `VECTimelineCursor::paint` (`0x1829ca774–0x1829ca8cb`) stem spans exact 2 physical pixels
        //    at `alpha = 120`, and `resolve_playhead_scrub_step` toggles solid-white pressed state cleanly
        //    on cap, stem, or ruler press (both primary and secondary buttons) without dropping across clips.
        for ppp in [1.0_f32, 1.25, 1.5, 2.0] {
            let stem = compute_playhead_stem_rect(200.0, 414.0, 628.0, ppp);
            assert!(((stem.width() * ppp) - 2.0).abs() < 1e-3);
            assert!((stem.center().x - 200.0).abs() < 1e-3);
        }
        assert_eq!(PLAYHEAD_STEM_COLOR, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 120));

        // Pressing on cap (stationary) turns solid-white immediately without jittering X.
        let s1 = resolve_playhead_scrub_step(false, None, true, true, Some(200.0), true, false, true, false);
        assert_eq!(s1, PlayheadScrubStep { scrubbing: true, last_x: Some(200.0), seek_to_x: None });
        // Dragging horizontally while held continues scrubbing even when pointer leaves cap/stem (e.g. over clip).
        let s2 = resolve_playhead_scrub_step(s1.scrubbing, s1.last_x, false, true, Some(240.0), false, false, false, false);
        assert_eq!(s2, PlayheadScrubStep { scrubbing: true, last_x: Some(240.0), seek_to_x: Some(240.0) });
        // Releasing mouse immediately returns cap to hollow white.
        let s3 = resolve_playhead_scrub_step(s2.scrubbing, s2.last_x, false, false, Some(240.0), false, false, false, false);
        assert_eq!(s3, PlayheadScrubStep { scrubbing: false, last_x: None, seek_to_x: None });
        // Pressing on ruler away from cap immediately jumps playhead AND enters solid-white pressed state.
        let s4 = resolve_playhead_scrub_step(false, None, true, true, Some(310.0), false, false, true, false);
        assert_eq!(s4, PlayheadScrubStep { scrubbing: true, last_x: Some(310.0), seek_to_x: Some(310.0) });
    }

    #[test]
    fn rapid_scrub_then_immediate_play_transitions_cleanly_without_stall() {
        let mut state = EditorWorkspaceState::new_project("Scrub Test", "");
        let mid = state.add_imported_media(
            "nonexistent_test_clip.mp4".into(),
            "test.mp4".into(),
            MediaAssetKind::Video,
            20.2,
            1080,
            1920,
            30.0,
            "12:00:00".into(),
        );
        let clip_id = state
            .add_media_to_timeline(mid, 0.0, 1.0, "12:00:01".into())
            .expect("clip added");
        state.selected_media_id = None;

        let mut ui_state = EditorUiState::default();
        ui_state.player_target_phys_size = (304, 540);
        let ctx = egui::Context::default();

        // Simulate rapid back-and-forth playhead scrubbing (like CapCut reference recording).
        let origin_x = 180.0_f32;
        let px_per_sec = 16.0_f32;
        for target_secs in [0.5_f32, 7.1, 3.7, 5.8, 6.0, 5.1, 3.8, 4.4, 4.6] {
            ui_state.playhead_scrubbing = true;
            scrub_timeline_playhead(
                &mut state,
                &mut ui_state,
                origin_x,
                px_per_sec,
                origin_x + target_secs * px_per_sec,
                &ctx,
            );
            assert!(!state.is_playing);
            assert!(ui_state.playback.is_none());
            assert!(ui_state.timeline_seek_dirty);
            assert!((state.timeline_playhead_secs - f64::from(target_secs)).abs() < 1e-3);
        }

        // Immediately pressing Play clears scrubbing, flushes seek queue, and starts playback at exact scrubbed time.
        toggle_timeline_playback(&mut state, &mut ui_state, &ctx);
        assert!(state.is_playing);
        assert!(!ui_state.playhead_scrubbing);
        assert!(!ui_state.timeline_seek_dirty);
        assert_eq!(ui_state.playback_clip_id, Some(clip_id));
        assert!(ui_state.playback.is_some());
        assert!((state.timeline_playhead_secs - 4.6).abs() < 1e-3);

        // Immediately scrubbing again mid-playback halts playback cleanly with zero stuck state.
        scrub_timeline_playhead(
            &mut state,
            &mut ui_state,
            origin_x,
            px_per_sec,
            origin_x + 2.0 * px_per_sec,
            &ctx,
        );
        assert!(!state.is_playing);
        assert!(ui_state.playback.is_none());
        assert_eq!(ui_state.playback_clip_id, None);
        assert!((state.timeline_playhead_secs - 2.0).abs() < 1e-3);
    }

    #[test]
    fn timeline_ruler_ticks_colors_and_accuracy_match_capcut_rea() {
        // Exact CapCut 9.9 `VECTimelineRuler::paint` (`0x18294A180`) & `MainTimeLine.qml` L1413-1432 tokens.
        assert_eq!(RULER_TOP_MARGIN, 3.0);
        assert_eq!(RULER_HEIGHT_EXPANDED, 24.0);
        assert_eq!(RULER_LONG_TICK_H, 11.0);
        assert_eq!(RULER_SHORT_TICK_H, 6.0);
        assert_eq!(RULER_TEXT_OFFSET_X, 4.0);
        assert_eq!(RULER_TEXT_SIZE, 10.0);
        assert_eq!(RULER_PIXEL_SIZE_1S, 300.0);
        assert_eq!(RULER_LONG_TICK_COLOR, Color32::from_rgb(0x6D, 0x6D, 0x6D));
        assert_eq!(RULER_SHORT_TICK_COLOR, Color32::from_rgb(0x40, 0x40, 0x40));
        assert_eq!(RULER_TEXT_COLOR, Color32::from_rgb(0x6C, 0x6C, 0x6C));

        // Exact CapCut `VECConstKeys::kRulerPixelSize*` (`VECreator.dll` `0x1811c7c90`–`0x1811c80e0`):
        assert_eq!(select_ruler_accuracy(10.8, 30.0), RulerAccuracy { major_secs: 10.0, subdivisions: 10 });
        assert_eq!(select_ruler_accuracy(16.0, 30.0), RulerAccuracy { major_secs: 10.0, subdivisions: 10 });
        assert_eq!(select_ruler_accuracy(45.0, 30.0), RulerAccuracy { major_secs: 5.0, subdivisions: 10 });
        assert_eq!(select_ruler_accuracy(80.0, 30.0), RulerAccuracy { major_secs: 3.0, subdivisions: 6 });
        assert_eq!(select_ruler_accuracy(250.0, 30.0), RulerAccuracy { major_secs: 1.0, subdivisions: 10 });
        assert_eq!(select_ruler_accuracy(450.0, 30.0), RulerAccuracy { major_secs: 0.5, subdivisions: 5 });
        assert_eq!(select_ruler_accuracy(700.0, 30.0), RulerAccuracy { major_secs: 10.0 / 30.0, subdivisions: 10 });
        // `840 px/s` (28px/frame @ 30fps, exact screenshot `media_1797070355940_5f34c175.png`): `5f`, 5 subdivisions.
        let acc_5f = select_ruler_accuracy(840.0, 30.0);
        assert!((acc_5f.major_secs - 5.0 / 30.0).abs() < 1e-6);
        assert_eq!(acc_5f.subdivisions, 5);
        assert_eq!(select_ruler_accuracy(1100.0, 30.0), RulerAccuracy { major_secs: 3.0 / 30.0, subdivisions: 3 });
        assert_eq!(select_ruler_accuracy(1448.0, 30.0), RulerAccuracy { major_secs: 2.0 / 30.0, subdivisions: 2 });

        // Label formatting matches `0x18265a820` (`MM:SS`, `H:MM:SS`, and unpadded `5f`/`10f`/`15f`/`20f`).
        assert_eq!(format_ruler_label(0.0, 10.0, 30.0), "00:00");
        assert_eq!(format_ruler_label(10.0, 10.0, 30.0), "00:10");
        assert_eq!(format_ruler_label(60.0, 10.0, 30.0), "01:00");
        assert_eq!(format_ruler_label(3665.0, 60.0, 30.0), "1:01:05");
        assert_eq!(format_ruler_label(5.0 / 30.0, 5.0 / 30.0, 30.0), "5f");
        assert_eq!(format_ruler_label(10.0 / 30.0, 5.0 / 30.0, 30.0), "10f");
        assert_eq!(format_ruler_label(15.0 / 30.0, 5.0 / 30.0, 30.0), "15f");
        assert_eq!(format_ruler_label(20.0 / 30.0, 5.0 / 30.0, 30.0), "20f");
        assert_eq!(format_ruler_label(1.0, 5.0 / 30.0, 30.0), "00:01");

        // CapCut `MainTimeLine.qml` L1788–1795 single-frame highlight box:
        // hidden at `<= 300 px/s`, `28px × 24px` right of playhead at `840 px/s @ 30fps`.
        let clip = Rect::from_min_max(Pos2::new(124.0, 30.0), Pos2::new(800.0, 54.0));
        assert_eq!(compute_playhead_frame_highlight_rect(200.0, 30.0, 300.0, 30.0, clip), None);
        let box_rect = compute_playhead_frame_highlight_rect(200.0, 30.0, 840.0, 30.0, clip)
            .expect("frame highlight visible above kRulerPixelSize1s");
        assert_eq!(box_rect, Rect::from_min_size(Pos2::new(200.0, 30.0), Vec2::new(28.0, 24.0)));

        // Frame-snapping when scrubbing above `kRulerPixelSize1s`: pointer at `2.3f` snaps cleanly to `2f`.
        let mut st = EditorWorkspaceState::new_project("Frame Snap", "");
        let mid = st.add_imported_media(
            "clip.mp4".into(),
            "clip.mp4".into(),
            MediaAssetKind::Video,
            20.0,
            1080,
            1920,
            30.0,
            "12:00:00".into(),
        );
        st.add_media_to_timeline(mid, 0.0, 1.0, "12:00:01".into());
        let mut ui_st = EditorUiState::default();
        let ctx = egui::Context::default();
        scrub_timeline_playhead(&mut st, &mut ui_st, 180.0, 840.0, 180.0 + 2.3 * 28.0, &ctx);
        assert!((st.timeline_playhead_secs - 2.0 / 30.0).abs() < 1e-6);
    }

    #[test]
    fn timeline_zoom_anchors_to_playhead_matching_capcut_rea() {
        // Exact CapCut 9.9 `MainTimeLineCanvasModelImpl::setPixelSize` (`0x182706f6f`, `[0x18a6d5048] = 0.3`)
        // + `onPixelSizeChanged` (`0x1826a7576–0x1826a761a`) scroll bounds & playhead screen-X lock.
        let viewport_w = 880.0_f32;
        let time_left_margin = 50.0_f32;
        let header_div_x = 124.0_f32;
        let playhead_min_x = header_div_x + time_left_margin;
        let duration_secs = 20.2_f64;

        // 1. Scroll bounds include `viewport_w * 0.3` trailing slack and `time_left_margin`.
        let (content_w, max_scroll) =
            compute_timeline_scroll_bounds(duration_secs, 100.0, viewport_w, time_left_margin, true);
        let expected_content_w = time_left_margin + (duration_secs as f32) * 100.0 + viewport_w * 0.3;
        assert!((content_w - expected_content_w).abs() < 1e-3);
        assert!((max_scroll - (expected_content_w - viewport_w)).abs() < 1e-3);

        // 2. Playhead at `00:07` (`media_1797072079115_d05f0d6e.png`): zooming IN from 64 -> 1448 px/s
        //    and back OUT to 64 px/s keeps the playhead locked at the exact same screen X (`0.0px` drift).
        let playhead_secs = 7.0_f64;
        let mut pps = 64.0_f32;
        let mut scroll_x = 200.0_f32;
        let initial_screen_x = playhead_min_x + (playhead_secs as f32) * pps - scroll_x;
        for &next_pps in &[96.0_f32, 160.0, 320.0, 640.0, 1200.0, 1448.0, 500.0, 128.0, 64.0] {
            scroll_x = compute_playhead_anchored_scroll_x(
                playhead_secs,
                duration_secs,
                pps,
                next_pps,
                scroll_x,
                viewport_w,
                time_left_margin,
            );
            pps = next_pps;
            let screen_x = playhead_min_x + (playhead_secs as f32) * pps - scroll_x;
            assert!(
                (screen_x - initial_screen_x).abs() < 1e-2,
                "playhead drifted at pps={next_pps}: got {screen_x}, expected {initial_screen_x}"
            );
            assert!(screen_x >= header_div_x && screen_x <= header_div_x + viewport_w);
        }

        // 3. Playhead at `00:00`: zooming IN repeatedly keeps `scroll_x == 0` and playhead glued at `playhead_min_x`.
        let mut scroll_zero = 0.0_f32;
        let mut pps_zero = 16.0_f32;
        for &next_pps in &[32.0_f32, 80.0, 300.0, 840.0, 1448.0] {
            scroll_zero = compute_playhead_anchored_scroll_x(
                0.0,
                duration_secs,
                pps_zero,
                next_pps,
                scroll_zero,
                viewport_w,
                time_left_margin,
            );
            pps_zero = next_pps;
            assert_eq!(scroll_zero, 0.0);
        }

        // 4. Playhead inside the `50px` Cover left-margin gutter (`old_screen_offset = -20px`, visible at
        //    `header_div_x + 30px`) stays locked right in place when zooming IN.
        let gutter_scroll = compute_playhead_anchored_scroll_x(
            2.0,
            duration_secs,
            50.0,
            200.0,
            120.0, // `2.0 * 50 - 120 = -20` -> `playhead_x = playhead_min_x - 20 = header_div_x + 30`
            viewport_w,
            time_left_margin,
        );
        let gutter_screen_x = playhead_min_x + 2.0 * 200.0 - gutter_scroll;
        assert!((gutter_screen_x - (header_div_x + 30.0)).abs() < 1e-2);

        // 5. Playhead near clip end (`00:19.5` of `20.2s`): stays visible inside viewport through full zoom sweep.
        let mut end_scroll = 0.0_f32;
        let mut end_pps = 16.0_f32;
        for &next_pps in &[32.0_f32, 64.0, 160.0, 480.0, 1200.0, 300.0, 40.0, 16.0] {
            end_scroll = compute_playhead_anchored_scroll_x(
                19.5,
                duration_secs,
                end_pps,
                next_pps,
                end_scroll,
                viewport_w,
                time_left_margin,
            );
            end_pps = next_pps;
            let screen_x = playhead_min_x + 19.5 * end_pps - end_scroll;
            assert!(
                screen_x >= header_div_x && screen_x <= header_div_x + viewport_w,
                "end playhead went off-screen at pps={next_pps}: screen_x={screen_x}"
            );
        }
    }

    #[test]
    fn timeline_playback_auto_pages_playhead_matching_capcut_rea() {
        // Exact CapCut 9.9 `VECreator.dll` `0x1826a73ec–0x1826a747c` + `vtable+0x170` (`0x1826ee840`,
        // `[0x18a6d53d8] = 10.0`): while zoomed in and playing, crossing the viewport edge turns the
        // page so the playhead reappears at `viewport_w / 10.0` (`10%` from the left edge).
        let viewport_w = 800.0_f32;
        let time_left_margin = 50.0_f32;
        let header_div_x = 124.0_f32;
        let playhead_min_x = header_div_x + time_left_margin;
        let duration_secs = 20.2_f64;
        let pps = 840.0_f32; // deep frame-level zoom (`media_1797073852667_2c8aec3e.png`)
        let (_, max_scroll) =
            compute_timeline_scroll_bounds(duration_secs, pps, viewport_w, time_left_margin, true);

        // 1. Continuous playback sweep from `00:00` to `00:15` at `840 px/s`: playhead NEVER leaves
        //    the viewport and every page turn lands exactly at `header_div_x + viewport_w / 10.0`.
        let mut scroll_x = 0.0_f32;
        let mut suppressed = false;
        let mut page_turns = 0usize;
        for step in 0..=450 {
            let t = f64::from(step) / 30.0;
            let prev_scroll = scroll_x;
            let (next_scroll, next_sup) = compute_playback_playhead_follow_scroll(
                true,
                false,
                t,
                pps,
                scroll_x,
                viewport_w,
                time_left_margin,
                max_scroll,
                suppressed,
            );
            scroll_x = next_scroll;
            suppressed = next_sup;
            let screen_x = playhead_min_x + (t as f32) * pps - scroll_x;
            assert!(
                screen_x >= header_div_x - 0.5 && screen_x <= header_div_x + viewport_w + 0.5,
                "playhead disappeared at t={t:.2}s: screen_x={screen_x}"
            );
            if (scroll_x - prev_scroll).abs() > 1.0 {
                page_turns += 1;
                assert!(
                    (screen_x - (header_div_x + viewport_w / 10.0)).abs() < 1e-2,
                    "page turn at t={t:.2}s landed at {screen_x}, expected {}",
                    header_div_x + viewport_w / 10.0
                );
            }
        }
        assert!(page_turns >= 10, "expected multiple CapCut page turns across 15s at 840 px/s");

        // 2. Playback looping back to `00:00` when scrolled near `00:15` immediately jumps back to `0.0`.
        let (rewound_scroll, rewound_sup) = compute_playback_playhead_follow_scroll(
            true,
            false,
            0.0,
            pps,
            scroll_x,
            viewport_w,
            time_left_margin,
            max_scroll,
            false,
        );
        assert_eq!(rewound_scroll, 0.0);
        assert!(!rewound_sup);

        // 3. Manual horizontal scroll during playback suppresses follow (`0x591 -> 0xaa3 = 0`)
        //    until playhead re-enters view (`0x1826a7461`) or playback stops (`0x1826a740d`).
        let (manual_scroll, manual_sup) = compute_playback_playhead_follow_scroll(
            true,
            true,
            10.0,
            pps,
            2000.0,
            viewport_w,
            time_left_margin,
            max_scroll,
            false,
        );
        assert_eq!(manual_scroll, 2000.0);
        assert!(manual_sup);
        // Next frame still off-screen while suppressed: does not fight the user's manual scroll.
        let (held_scroll, held_sup) = compute_playback_playhead_follow_scroll(
            true,
            false,
            10.1,
            pps,
            manual_scroll,
            viewport_w,
            time_left_margin,
            max_scroll,
            manual_sup,
        );
        assert_eq!(held_scroll, 2000.0);
        assert!(held_sup);
        // Pausing clears suppression so resuming playback immediately re-follows the playhead.
        let (_, cleared_sup) = compute_playback_playhead_follow_scroll(
            false,
            false,
            10.1,
            pps,
            held_scroll,
            viewport_w,
            time_left_margin,
            max_scroll,
            held_sup,
        );
        assert!(!cleared_sup);
    }

    #[test]
    fn timeline_volume_line_log_curve_and_tips_match_capcut_rea() {
        // Exact CapCut 9.9 `SegmentKeyFrameAudioLine::volumeToYPosition` (`0x182a0b460`) and
        // `yPositionToVolume` (`0x182a0b530`) on a `16px` waveform strip (`MainTimeLineSegmentVideo.qml:1463`).
        let h = 16.0_f32;
        assert!((volume_db_to_y(20.0, h) - 0.0).abs() < 1e-4);
        assert!((volume_db_to_y(-60.0, h) - 16.0).abs() < 1e-4);
        // `0.0dB` (`t = 0.75`): `17 - 17^0.75 ≈ 8.6256px` (just below vertical center).
        let y0 = volume_db_to_y(0.0, h);
        assert!((y0 - (17.0 - 17.0_f32.powf(0.75))).abs() < 1e-4);

        // Round-trip across CapCut recording values (`-60`, `-23.1`, `-11.2`, `-2.9`, `0.0`, `3.1`, `6.3`, `11.0`, `20.0`).
        for &db in &[-60.0_f32, -23.1, -11.2, -2.9, 0.0, 3.1, 6.3, 11.0, 20.0] {
            let y = volume_db_to_y(db, h);
            let back = y_to_volume_db(y, h);
            assert!(
                (back - db).abs() < 1e-3,
                "volume round-trip mismatch for {db}dB: y={y}, back={back}"
            );
        }

        // Exact tooltip strings (`MainTimeLineSegmentVideo.qml:1683`).
        assert_eq!(format_volume_db_tip(-60.0), "-∞dB");
        assert_eq!(format_volume_db_tip(-23.1), "-23.1dB");
        assert_eq!(format_volume_db_tip(-0.02), "0.0dB");
        assert_eq!(format_volume_db_tip(0.0), "0.0dB");
        assert_eq!(format_volume_db_tip(6.3), "6.3dB");
        assert_eq!(format_volume_db_tip(20.0), "20.0dB");

        // Linear amplitude gain sanity (`-60dB` = true silence `0.0`, `0dB` = `1.0`, `+20dB` = `10.0`).
        let mut st = EditorWorkspaceState::new_project("Vol Test", "");
        let mid = st.add_imported_media(
            "clip.mp4".into(),
            "clip.mp4".into(),
            MediaAssetKind::Video,
            20.0,
            1080,
            1920,
            30.0,
            "12:00:00".into(),
        );
        let cid = st.add_media_to_timeline(mid, 0.0, 1.0, "12:00:01".into()).unwrap();
        let clip = st.timeline_clips.iter_mut().find(|c| c.id == cid).unwrap();
        assert_eq!(clip.volume_db, 0.0);
        assert!((clip.volume_linear_gain() - 1.0).abs() < 1e-5);
        clip.volume_db = -60.0;
        assert_eq!(clip.volume_linear_gain(), 0.0);
        clip.volume_db = 20.0;
        assert!((clip.volume_linear_gain() - 10.0).abs() < 1e-4);

        // CapCut `SoundWaveRenderer` (`VECreator.dll` `0x181eba29f–0x181eba39a`, `0x18f57fde0..0x18f57fdf4`)
        // exact stacked bar colors (`#00777E` teal / `#F08A34` amber-orange / `#EA3223` red) on `16px` strip:
        assert_eq!(WAVE_STRIP_BG, Color32::from_rgb(0x00, 0x4D, 0x52));
        assert_eq!(WAVE_BAR_TEAL, Color32::from_rgb(0x00, 0x77, 0x7E));
        assert_eq!(WAVE_BAR_WARN_ORANGE, Color32::from_rgb(0xF0, 0x8A, 0x34));
        assert_eq!(WAVE_BAR_CLIP_RED, Color32::from_rgb(0xEA, 0x32, 0x23));
        // Silence -> (0, 0, 0)
        assert_eq!(compute_waveform_bar_zones(0.0, 16.0), (0.0, 0.0, 0.0));
        // `-6 dBFS` (`0.50`) -> all teal (`14px`, zero orange/red)
        assert_eq!(compute_waveform_bar_zones(0.50, 16.0), (14.0, 0.0, 0.0));
        // `-3 dBFS` (`0.71`) -> `14px` teal + `1px` orange warning tip (zero red)
        assert_eq!(compute_waveform_bar_zones(0.71, 16.0), (14.0, 1.0, 0.0));
        // Overdriven `+20 dB` (`amp >= 1.0`) -> `14px` teal + `1px` orange + `1px` red clip cap!
        assert_eq!(compute_waveform_bar_zones(2.5, 16.0), (14.0, 1.0, 1.0));
        // Taller strip (`57px`, `100%` preset) preserves exact `44 : 4 : 4` dB zone ratio:
        assert_eq!(compute_waveform_bar_zones(2.5, 57.0), (48.0, 5.0, 4.0));
        // Unfeathered crisp mesh quads preserve exact `1×1` orange/red caps with full area (never collapsed).
        let mut mesh = egui::Mesh::default();
        push_crisp_quad(&mut mesh, Rect::from_min_max(Pos2::new(10.0, 1.0), Pos2::new(11.0, 2.0)), WAVE_BAR_WARN_ORANGE);
        push_crisp_quad(&mut mesh, Rect::from_min_max(Pos2::new(10.0, 0.0), Pos2::new(11.0, 1.0)), WAVE_BAR_CLIP_RED);
        assert_eq!(mesh.vertices.len(), 8);
        assert_eq!(mesh.indices.len(), 12);
        assert_eq!(mesh.vertices[0].color, WAVE_BAR_WARN_ORANGE);
        assert_eq!(mesh.vertices[4].color, WAVE_BAR_CLIP_RED);
    }

    #[test]
    fn timeline_cover_metrics_and_spacing_match_capcut_rea() {
        // Exact CapCut 10.0/9.9 `MainTimeLine.qml` + `MainTimeLineMainTrackInnerHeader.qml` +
        // `VECContext.timelineOffset = 50.0` (`!ai_rough_cut_abtest`) geometry, even under fractional panel origins.
        for x_off in [8.0_f32, 8.4, 8.6] {
            let panel = Rect::from_min_size(Pos2::new(x_off, 368.0), Vec2::new(848.0, 274.0));
            let tb = Rect::from_min_size(panel.min, Vec2::new(panel.width(), 32.0));
            for folded in [false, true] {
                let canvas = compute_timeline_canvas_layout_ex(panel, tb, 0.0, folded, true);
                let main = compute_main_track_layout(
                    panel,
                    &canvas,
                    TrackHeightMode::Default.clip_height_px(),
                    0.0,
                );
                assert_eq!(main.cover.size(), Vec2::splat(38.0));
                assert_eq!(main.cover.min.x - canvas.header_divider.max.x, 4.0);
                assert_eq!(canvas.playhead_min_x - main.cover.max.x, 8.0);
                assert_eq!(canvas.playhead_min_x - canvas.header_divider.max.x, 50.0);
                assert_eq!(main.cover.min.y - main.lane.min.y, TIMELINE_CLIP_HEAD_H);
                assert_eq!(main.lane.max.y - main.cover.max.y, TIMELINE_CLIP_HEAD_H);
            }
        }

        // Inside `38×38` `Cover` tile (`y=37..75` matching CapCut crop `y=37..74`):
        // - `14×14` edit icon sits at `topMargin: 5` (`y=42..56`)
        // - `"Cover"` (`OverlineRegular10`) sits at `bottomMargin: 5` (`center.y = 63`, DirectWrite baseline `y=67` / ink `y=60..66`).
        let cover = Rect::from_min_size(Pos2::new(17.0, 37.0), Vec2::splat(38.0));
        let inner = compute_cover_inner_layout(cover);
        assert_eq!(inner.icon_rect, Rect::from_min_size(Pos2::new(29.0, 42.0), Vec2::splat(14.0)));
        assert_eq!(inner.label_center, Pos2::new(36.0, 63.0));

        // Border `dashPattern: [1, 3]` emits crisp `1×1` axis-aligned quads spaced at `4px` stride (`1px` dash, `3px` gap).
        let (quads, _) = collect_dashed_rounded_rect_primitives(cover.shrink(0.5), 3.5, 1.0, 1.0, 3.0);
        let top_row: Vec<Rect> = quads
            .into_iter()
            .filter(|q| (q.min.y - 37.0).abs() < 0.01 && (q.max.y - 38.0).abs() < 0.01)
            .collect();
        assert!(top_row.len() >= 6, "expected dotted [1,3] dashes on top edge, got {}", top_row.len());
        for q in &top_row {
            assert!((q.width() - 1.0).abs() < 1e-3 && (q.height() - 1.0).abs() < 1e-3);
        }
        // Adjacent dashes along top edge are spaced 4px apart (1px dash + 3px gap).
        let mut xs: Vec<f32> = top_row.iter().map(|q| q.min.x).collect();
        xs.sort_by(|a, b| a.total_cmp(b));
        for pair in xs.windows(2) {
            assert!((pair[1] - pair[0] - 4.0).abs() < 0.05, "unexpected dash spacing: {pair:?}");
        }
    }

    #[test]
    fn media_toolbar_layout_matches_capcut_rea() {
        // Default Vertical layout Media content area (`x=130..470`, `width=340px`, right below `y=44`).
        let wide_content = Rect::from_min_size(Pos2::new(130.0, 44.0), Vec2::new(340.0, 260.0));
        let l = compute_media_toolbar_layout(wide_content);

        assert_eq!(l.top_y, 56.0);
        assert_eq!(l.left_x, 142.0);
        assert_eq!(l.import_btn, Rect::from_min_size(Pos2::new(142.0, 56.0), Vec2::new(72.0, 24.0)));
        assert_eq!(l.record_btn.min.x - l.import_btn.max.x, 8.0);
        assert_eq!(l.record_btn, Rect::from_min_size(Pos2::new(222.0, 56.0), Vec2::new(64.0, 24.0)));

        // CapCut `LocalMediaImport.qml` `rightFunctionBar` (`width: 130, rightMargin: 12`) + `sep` + `searchBtn`.
        let srch = l.search_btn.expect("search icon visible at 340px content width");
        let sep_s = l.sep_search.expect("search sep visible at 340px content width");
        let sep_ai = l.sep_ai_leading.expect("leading rightFunctionBar sep visible at 340px width");
        let view = l.view_btn.expect("grid/list icon visible at 340px width");
        let sep_vs = l.sep_view_sort.expect("view/sort sep visible");
        let sort = l.sort_btn.expect("sort button visible at 340px width");

        assert_eq!(srch.size(), Vec2::new(24.0, 24.0));
        assert_eq!(view.size(), Vec2::new(24.0, 24.0));
        assert_eq!(sort.size(), Vec2::new(32.0, 24.0));
        assert_eq!(l.filter_btn.size(), Vec2::new(32.0, 24.0));
        assert_eq!(wide_content.max.x - l.filter_btn.max.x, 27.0); // 12px margin + 15px in 130px row
        assert_eq!(l.filter_btn.min.x - sort.max.x, 9.0);
        assert_eq!(sort.min.x - view.max.x, 9.0);
        assert_eq!(sep_vs.size(), Vec2::new(1.0, 8.0));
        assert_eq!(l.sep_sort_filter.size(), Vec2::new(1.0, 8.0));
        assert_eq!(sep_ai.size(), Vec2::new(1.0, 8.0));
        assert_eq!(sep_s.size(), Vec2::new(1.0, 8.0));
        assert_eq!(sep_s.min.x - srch.max.x, 2.0);
        assert!(srch.min.x > l.record_btn.max.x);
        assert!(l.blank_gap.width() >= 9.0);

        // Compact Default layout (`276px` content width): drops trailing 15px pad & search to prevent overlap.
        let narrow_content = Rect::from_min_size(Pos2::new(128.0, 44.0), Vec2::new(276.0, 260.0));
        let nl = compute_media_toolbar_layout(narrow_content);
        assert_eq!(narrow_content.max.x - nl.filter_btn.max.x, 12.0);
        let nview = nl.view_btn.expect("grid/list fits cleanly at 276px");
        assert!(nl.search_btn.is_none());
        assert!(nview.min.x >= nl.record_btn.max.x + 2.0);

        // `+ Import` dashed border `[2, 1]` emits crisp `2×1` interior quads at `3px` stride along top edge.
        let (quads, _) = collect_dashed_rounded_rect_primitives(l.import_btn.shrink(0.5), 3.5, 1.0, 2.0, 1.0);
        let top_row: Vec<Rect> = quads
            .into_iter()
            .filter(|q| (q.min.y - 56.0).abs() < 0.01 && (q.max.y - 57.0).abs() < 0.01)
            .collect();
        let mut interior_xs: Vec<f32> = top_row
            .iter()
            .filter(|q| (q.width() - 2.0).abs() < 1e-3 && (q.height() - 1.0).abs() < 1e-3)
            .map(|q| q.min.x)
            .collect();
        assert!(interior_xs.len() >= 18, "expected [2,1] dashes along +Import top edge, got {}", interior_xs.len());
        interior_xs.sort_by(|a, b| a.total_cmp(b));
        for pair in interior_xs.windows(2) {
            assert!((pair[1] - pair[0] - 3.0).abs() < 0.05, "unexpected +Import dash stride: {pair:?}");
        }
    }

    #[test]
    fn timeline_drag_placeholder_cyan_insert_line_and_overlay_stack_match_capcut_rea() {
        let mut st = EditorWorkspaceState::new_project("1212", "C:/Drafts");
        let mid = st.add_imported_media(
            "C:/Downloads/1212_jernih_hd_1080p.mp4".into(),
            "1212_jernih_hd_1080p.mp4".into(),
            MediaAssetKind::Video,
            20.2,
            1920,
            1080,
            30.0,
            "21:40:00".into(),
        );
        st.add_media_to_timeline(mid, 0.0, 1.0, "21:40:01".into());

        let panel = Rect::from_min_size(Pos2::new(0.0, 480.0), Vec2::new(980.0, 320.0));
        let tb = Rect::from_min_size(panel.min, Vec2::new(panel.width(), EditorLayoutMetrics::TIMELINE_TOOLBAR_HEIGHT));
        let canvas = compute_timeline_canvas_layout_ex(panel, tb, 0.0, false, true);
        let origin_x = canvas.playhead_min_x;
        let pps = 10.0_f32;

        // 0. Empty timeline (1st drag): `50px` main lane (`48px` gray placeholder at `00:00`).
        let empty_st = EditorWorkspaceState::new_project("empty", "C:/Drafts");
        let stack_empty = compute_timeline_track_stack(panel, &canvas, TIMELINE_EMPTY_MAIN_CLIP_H, 0, 0.0, 0.0);
        assert_eq!(stack_empty.main.lane.height(), 50.0);
        assert_eq!(stack_empty.main_clip_h, 48.0);
        assert!(stack_empty.bottom_adsorb_rect.is_none());
        match compute_timeline_drag_target(
            Pos2::new(origin_x + 40.0, stack_empty.main.lane.min.y - 30.0),
            origin_x,
            pps,
            20.2,
            &stack_empty,
            &empty_st,
        ) {
            TimelineDragTarget::ExistingTrack { track_index, start_secs, placeholder_rect, .. } => {
                assert_eq!(track_index, 0);
                assert!((start_secs - 0.0).abs() < 1e-6);
                assert_eq!(placeholder_rect.height(), 48.0);
                assert_eq!(placeholder_rect.min.x, origin_x.round());
            }
            other => panic!("expected empty main-track 48px placeholder, got {other:?}"),
        }

        // 1. Populated main track (2nd drag): full `74px` gray placeholder aligned top-to-bottom with clip 1 (`2px` seam).
        let stack0 = compute_timeline_track_stack(panel, &canvas, TrackHeightMode::Default.clip_height_px(), 0, 0.0, 0.0);
        assert_eq!(stack0.main.lane.height(), 76.0);
        assert_eq!(stack0.main_clip_h, 74.0);
        assert!(stack0.bottom_adsorb_rect.is_none());
        let main_ptr = Pos2::new(origin_x + 260.0, stack0.main.lane.center().y);
        match compute_timeline_drag_target(main_ptr, origin_x, pps, 20.2, &stack0, &st) {
            TimelineDragTarget::ExistingTrack { track_index, start_secs, placeholder_rect, .. } => {
                assert_eq!(track_index, 0);
                assert!((start_secs - 20.2).abs() < 1e-4);
                assert_eq!(placeholder_rect.height(), 74.0);
                assert_eq!(placeholder_rect.min.y, stack0.main_clip_min_y);
                assert_eq!(placeholder_rect.min.x, (origin_x + 202.0 + 2.0).round());
            }
            other => panic!("expected main-track ExistingTrack placeholder, got {other:?}"),
        }

        // 2. Dragging ABOVE main track near `00:00`: switches to `InsertOverlayTrack` cyan line (`track 1`),
        //    snapped cleanly to `0.0s`, with NO main-track placeholder.
        let above_ptr = Pos2::new(origin_x + 4.0, stack0.main.lane.min.y - 30.0);
        match compute_timeline_drag_target(above_ptr, origin_x, pps, 20.2, &stack0, &st) {
            TimelineDragTarget::InsertOverlayTrack { insert_track_index, start_secs, insert_line_y, .. } => {
                assert_eq!(insert_track_index, 1);
                assert!((start_secs - 0.0).abs() < 1e-6);
                assert_eq!(insert_line_y, (stack0.main.lane.min.y - TIMELINE_TRACK_GAP).round());
            }
            other => panic!("expected InsertOverlayTrack above main track, got {other:?}"),
        }

        // 3. After dropping above main track: overlay track 1 (`52px` lane, `50px` clip, 5 header icons)
        //    stacks `2px` above main.
        st.add_media_to_timeline_on_track(mid, 0.0, 1.0, 1, 0.0, true, "21:40:02".into());
        let stack1 = compute_timeline_track_stack(panel, &canvas, TrackHeightMode::Default.clip_height_px(), 1, 0.0, 0.0);
        assert_eq!(stack1.overlays.len(), 1);
        let ov1 = stack1.overlays[0];
        assert_eq!(ov1.lane.height(), 52.0);
        assert_eq!(ov1.clip_h, 50.0);
        assert_eq!(ov1.header_icons.len(), 5);
        assert_eq!(ov1.lane.max.y + TIMELINE_TRACK_GAP, stack1.main.lane.min.y);

        // Dragging over existing clip on overlay track 1 inserts overlay track 2 above it, while
        // dragging into free space after 20.2s on overlay track 1 targets ExistingTrack(1) (`50px`).
        let overlap_ptr = Pos2::new(origin_x + 50.0, ov1.lane.center().y);
        assert!(matches!(
            compute_timeline_drag_target(overlap_ptr, origin_x, pps, 20.2, &stack1, &st),
            TimelineDragTarget::InsertOverlayTrack { insert_track_index: 2, .. }
        ));
        let free_ov_ptr = Pos2::new(origin_x + 260.0, ov1.lane.center().y);
        match compute_timeline_drag_target(free_ov_ptr, origin_x, pps, 10.0, &stack1, &st) {
            TimelineDragTarget::ExistingTrack { track_index, placeholder_rect, .. } => {
                assert_eq!(track_index, 1);
                assert_eq!(placeholder_rect.height(), 50.0);
            }
            other => panic!("expected ExistingTrack(1) in free overlay space, got {other:?}"),
        }

        // 4. CapCut 10.0 `bottomAdsorbRect` (`MainTimeLine.qml:1172-1193`, pixel-verified `frame_038/052/058`):
        //    at CapCut's ~272px timeline height (`vp_h ≈ 205px`), adding Overlay Track 2 pushes the natural
        //    Main Track bottom past `vp_bot`, pinning Main Track to the bottom with an `8px` top apron
        //    and clipping Track 1 behind `bottomAdsorbRect`; scrolling down (`scroll_y = 55`) seamlessly
        //    releases `bottomAdsorbRect` so all 3 tracks glide up together.
        let capcut_panel = Rect::from_min_size(Pos2::new(0.0, 368.0), Vec2::new(854.0, 274.0));
        let capcut_tb = Rect::from_min_size(
            capcut_panel.min,
            Vec2::new(capcut_panel.width(), EditorLayoutMetrics::TIMELINE_TOOLBAR_HEIGHT),
        );
        let capcut_canvas = compute_timeline_canvas_layout_ex(capcut_panel, capcut_tb, 0.0, false, true);
        let adsorbed = compute_timeline_track_stack(
            capcut_panel,
            &capcut_canvas,
            TrackHeightMode::Default.clip_height_px(),
            2,
            0.0,
            0.0,
        );
        let adsorb_rect = adsorbed
            .bottom_adsorb_rect
            .expect("2 overlay tracks in ~205px viewport must activate bottomAdsorbRect");
        assert_eq!(adsorb_rect.min.y, adsorbed.main.lane.min.y - TIMELINE_BOTTOM_ADSORB_APRON);
        assert_eq!(adsorbed.overlay_clip_max_y, adsorb_rect.min.y);
        assert!(adsorbed.max_scroll_y > 60.0);
        // Track 1 peeks above `bottomAdsorbRect` while its bottom is clipped behind the dock.
        assert!(adsorbed.overlays[0].lane.min.y < adsorb_rect.min.y);
        assert!(adsorbed.overlays[0].lane.max.y > adsorb_rect.min.y);

        let scrolled = compute_timeline_track_stack(
            capcut_panel,
            &capcut_canvas,
            TrackHeightMode::Default.clip_height_px(),
            2,
            0.0,
            55.0,
        );
        assert!(
            scrolled.bottom_adsorb_rect.is_none(),
            "scrolling down past natural Main Track bottom releases bottomAdsorbRect"
        );
        assert_eq!(
            scrolled.overlays[0].lane.max.y + TIMELINE_TRACK_GAP,
            scrolled.main.lane.min.y
        );
    }
}
