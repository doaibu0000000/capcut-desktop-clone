//! Pure-Rust editor workspace domain models, layout presets, color tokens, and metrics
//! matching CapCut Desktop 9.9 (`MainWindow.qml`, `EditorLayout.qml`, `ProjectConfigView.qml`,
//! `NewTabPanel.qml`, `MainTimeLine.qml`, `Player.qml`, and `CommonAgentCollapsedBubble.qml`).

use crate::theme::Rgb;

/// Top-level application view destination.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppScreen {
    #[default]
    Home,
    Editor,
}

/// Panel docking layout preset selectable from the Editor top-right `Layout` menu
/// (`Default`, `Media`, `Generative`, `Attributes` | `Vertical`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EditorLayoutMode {
    /// Standard desktop layout: Top-Left Media, Top-Center Player, Top-Right Details,
    /// and full-width Bottom Timeline (`layout_default.svg`).
    Default,
    /// Full-height Left Media; Top-Right Player + Details over Bottom-Right Timeline (`layout_media.svg`).
    Media,
    /// AI/Generative-focused workspace with wide Top-Left Media and `Generate` expanded.
    Generative,
    /// Full-height Right Details inspector; Top-Left Media + Player over Bottom-Left Timeline (`layout_adjustment.svg`).
    Attributes,
    /// Portrait/Vertical-Player layout: Top-Left Media, Top-Center Details,
    /// Bottom-Left+Center Timeline, and full-height Right Player (`layout_vertical.svg`).
    #[default]
    Vertical,
}

impl EditorLayoutMode {
    /// Top 4 layout presets shown above the separator in CapCut's Layout menu.
    pub const TOP_GROUP: [Self; 4] = [
        Self::Default,
        Self::Media,
        Self::Generative,
        Self::Attributes,
    ];

    /// All 5 selectable layout presets in exact menu order.
    pub const ALL: [Self; 5] = [
        Self::Default,
        Self::Media,
        Self::Generative,
        Self::Attributes,
        Self::Vertical,
    ];

    /// Exact English label matching CapCut Desktop 9.9's `Layout` menu.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::Media => "Media",
            Self::Generative => "Generative",
            Self::Attributes => "Attributes",
            Self::Vertical => "Vertical",
        }
    }
}

/// Top category tabs inside the Editor Media/Material browser (`NewTabPanel.qml`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MediaMainTab {
    #[default]
    Media,
    Audio,
    Text,
    Stickers,
    Effects,
    Transitions,
    Captions,
    Filters,
    Adjustment,
    Templates,
    AiAvatar,
}

impl MediaMainTab {
    pub const ALL: [Self; 11] = [
        Self::Media,
        Self::Audio,
        Self::Text,
        Self::Stickers,
        Self::Effects,
        Self::Transitions,
        Self::Captions,
        Self::Filters,
        Self::Adjustment,
        Self::Templates,
        Self::AiAvatar,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Media => "Media",
            Self::Audio => "Audio",
            Self::Text => "Text",
            Self::Stickers => "Stickers",
            Self::Effects => "Effects",
            Self::Transitions => "Transitions",
            Self::Captions => "Captions",
            Self::Filters => "Filters",
            Self::Adjustment => "Adjustment",
            Self::Templates => "Templates",
            Self::AiAvatar => "AI avatar",
        }
    }
}

/// Accordion sections in the Media left navigation tree (`NewMediaInspector.qml`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MediaTreeGroup {
    Import,
    Yours,
    Generate,
    Spaces,
    Library,
    Dreamina,
}

impl MediaTreeGroup {
    pub const ALL: [Self; 6] = [
        Self::Import,
        Self::Yours,
        Self::Generate,
        Self::Spaces,
        Self::Library,
        Self::Dreamina,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Import => "Import",
            Self::Yours => "Yours",
            Self::Generate => "Generate",
            Self::Spaces => "Spaces",
            Self::Library => "Library",
            Self::Dreamina => "Dreamina",
        }
    }

    #[must_use]
    pub const fn has_ai_badge(self) -> bool {
        matches!(self, Self::Generate)
    }

    #[must_use]
    pub const fn children(self) -> &'static [MediaTreeChild] {
        match self {
            Self::Import => &[
                MediaTreeChild::Media,
                MediaTreeChild::Timeline,
                MediaTreeChild::Subprojects,
            ],
            Self::Yours => &[
                MediaTreeChild::Favorites,
                MediaTreeChild::Presets,
                MediaTreeChild::BrandAssets,
            ],
            Self::Generate => &[
                MediaTreeChild::AiImage,
                MediaTreeChild::AiVideo,
                MediaTreeChild::AiDialogueScene,
            ],
            Self::Spaces => &[MediaTreeChild::MySpace],
            Self::Library => &[
                MediaTreeChild::Trending,
                MediaTreeChild::ChristmasNewYear,
                MediaTreeChild::GreenScreen,
                MediaTreeChild::Background,
                MediaTreeChild::IntroEnd,
                MediaTreeChild::LibraryTransitions,
                MediaTreeChild::Scenery,
                MediaTreeChild::Atmosphere,
                MediaTreeChild::Life,
            ],
            Self::Dreamina => &[],
        }
    }
}

/// Selectable leaf nodes inside the Media left navigation tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MediaTreeChild {
    #[default]
    Media,
    Timeline,
    Subprojects,
    Favorites,
    Presets,
    BrandAssets,
    AiImage,
    AiVideo,
    AiDialogueScene,
    MySpace,
    Trending,
    ChristmasNewYear,
    GreenScreen,
    Background,
    IntroEnd,
    LibraryTransitions,
    Scenery,
    Atmosphere,
    Life,
    DreaminaAssets,
}

impl MediaTreeChild {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Media => "Media",
            Self::Timeline => "Timeline",
            Self::Subprojects => "Subprojects",
            Self::Favorites => "Favorites",
            Self::Presets => "My presets",
            Self::BrandAssets => "Brand assets",
            Self::AiImage => "AI image",
            Self::AiVideo => "AI video",
            Self::AiDialogueScene => "AI dialogue scene",
            Self::MySpace => "My Space",
            Self::Trending => "Trending",
            Self::ChristmasNewYear => "Christmas&NewYear",
            Self::GreenScreen => "Green Screen",
            Self::Background => "Background",
            Self::IntroEnd => "Intro&End",
            Self::LibraryTransitions => "Transitions",
            Self::Scenery => "Scenery",
            Self::Atmosphere => "Atmosphere",
            Self::Life => "Life",
            Self::DreaminaAssets => "Dreamina",
        }
    }
}

/// Active pointer/selection mode in the Timeline toolbar (`statusSwitchBtn` in `MainTimeLineToolBar.qml`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimelineSelectTool {
    #[default]
    Select,
    Split,
    SelectRightward,
    SelectLeftward,
}

impl TimelineSelectTool {
    pub const ALL: [Self; 4] = [
        Self::Select,
        Self::Split,
        Self::SelectLeftward,
        Self::SelectRightward,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Select => "Select",
            Self::Split => "Split",
            Self::SelectLeftward => "Select leftward",
            Self::SelectRightward => "Select rightward",
        }
    }

    #[must_use]
    pub const fn shortcut(self) -> &'static str {
        match self {
            Self::Select => "A",
            Self::Split => "B",
            Self::SelectLeftward => "[",
            Self::SelectRightward => "]",
        }
    }
}

/// Project configuration details rendered in the `Details` inspector (`ProjectConfigView.qml`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectDetails {
    pub name: String,
    pub projects_root: String,
    pub imported_media: String,
    pub arrange_layers: bool,
    pub proxy_enabled: bool,
    pub aspect_ratio: String,
    pub resolution: String,
    pub frame_rate: String,
    pub color_space: String,
}

impl ProjectDetails {
    /// Creates a new default project matching CapCut's auto-generated `MMDD` draft metadata.
    #[must_use]
    pub fn new_draft(name: impl Into<String>, projects_root: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            projects_root: projects_root.into(),
            imported_media: "Stay in original location".to_owned(),
            arrange_layers: true,
            proxy_enabled: false,
            aspect_ratio: "Original".to_owned(),
            resolution: "Adapted".to_owned(),
            frame_rate: "30.00fps".to_owned(),
            color_space: "Rec.709 SDR".to_owned(),
        }
    }

    /// Full draft folder path shown in the `Path:` row of `Details`.
    #[must_use]
    pub fn full_path(&self) -> String {
        let root = self.projects_root.trim_end_matches(['/', '\\']);
        format!("{root}/{}", self.name)
    }

    #[must_use]
    pub const fn arrange_layers_label(&self) -> &'static str {
        if self.arrange_layers {
            "Turned on"
        } else {
            "Turned off"
        }
    }

    #[must_use]
    pub const fn proxy_label(&self) -> &'static str {
        if self.proxy_enabled {
            "Turned on"
        } else {
            "Turned off"
        }
    }
}

/// Timeline toggle & zoom state (`MainTimeLineToolBar.qml`).
#[derive(Debug, Clone, PartialEq)]
pub struct TimelineToolState {
    pub select_tool: TimelineSelectTool,
    pub main_track_magnet: bool,
    pub auto_snapping: bool,
    pub linkage: bool,
    pub preview_axis: bool,
    pub zoom_level: f32,
    pub playhead_fraction: f32,
}

impl Default for TimelineToolState {
    fn default() -> Self {
        Self {
            select_tool: TimelineSelectTool::Select,
            main_track_magnet: true,
            auto_snapping: true,
            linkage: true,
            preview_axis: false,
            zoom_level: 0.35,
            playhead_fraction: 0.0,
        }
    }
}

impl TimelineToolState {
    pub fn zoom_in(&mut self) {
        self.zoom_level = (self.zoom_level + 0.1).clamp(0.0, 1.0);
    }

    pub fn zoom_out(&mut self) {
        self.zoom_level = (self.zoom_level - 0.1).clamp(0.0, 1.0);
    }

    pub fn zoom_fit(&mut self) {
        self.zoom_level = 0.35;
    }
}

/// Kind of imported local media asset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MediaAssetKind {
    Video,
    Photo,
    Audio,
}

impl MediaAssetKind {
    /// Classifies a media file by its lowercase extension (without leading dot).
    #[must_use]
    pub fn from_extension(ext: &str) -> Self {
        match ext.to_ascii_lowercase().as_str() {
            "png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif" | "tif" | "tiff" => Self::Photo,
            "mp3" | "wav" | "aac" | "flac" | "m4a" | "ogg" | "wma" => Self::Audio,
            _ => Self::Video,
        }
    }

    /// CapCut Player header label when previewing a selected item from the Media bin.
    #[must_use]
    pub const fn preview_header_label(self) -> &'static str {
        match self {
            Self::Video => "Previewing — video",
            Self::Photo => "Previewing — photo",
            Self::Audio => "Previewing — audio",
        }
    }
}

/// Metadata for an imported local media item displayed in the Media bin & Player preview.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportedMediaAsset {
    pub id: u64,
    pub path: String,
    pub file_name: String,
    pub kind: MediaAssetKind,
    pub duration_secs: f64,
    pub width: u32,
    pub height: u32,
    pub fps: f32,
}

impl ImportedMediaAsset {
    /// Formats duration as CapCut's card badge (`MM:SS`, or `H:MM:SS` if >= 1 hour).
    #[must_use]
    pub fn format_card_duration(&self) -> String {
        let total = self.duration_secs.max(0.0).round() as u64;
        let hrs = total / 3600;
        let mins = (total % 3600) / 60;
        let secs = total % 60;
        if hrs > 0 {
            format!("{hrs}:{mins:02}:{secs:02}")
        } else {
            format!("{mins:02}:{secs:02}")
        }
    }

    /// Formats a timestamp as CapCut's `HH:MM:SS:FF` player timecode.
    #[must_use]
    pub fn format_timecode(secs: f64, fps: f32) -> String {
        let rate = if fps.is_finite() && fps >= 1.0 {
            fps.round() as u64
        } else {
            30
        };
        let total_frames = (secs.max(0.0) * (rate as f64)).floor() as u64;
        let frames = total_frames % rate;
        let total_secs = total_frames / rate;
        let hrs = total_secs / 3600;
        let mins = (total_secs % 3600) / 60;
        let s = total_secs % 60;
        format!("{hrs:02}:{mins:02}:{s:02}:{frames:02}")
    }
}

/// Video clip spatial transform properties (`SegmentTransformView.qml`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VideoTransform {
    pub scale_x: f32,
    pub scale_y: f32,
    pub uniform_scale: bool,
    pub pos_x: f32,
    pub pos_y: f32,
    pub rotate_deg: f32,
}

impl Default for VideoTransform {
    fn default() -> Self {
        Self {
            scale_x: 100.0,
            scale_y: 100.0,
            uniform_scale: true,
            pos_x: 0.0,
            pos_y: 0.0,
            rotate_deg: 0.0,
        }
    }
}

impl VideoTransform {
    /// Restores default identity transform (`100%`, `0`, `0`, `0.00°`).
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// Minimum Timeline clip audio volume in dB (`MainTimeLineSegmentVideo.qml` L1602: `volumeDown: -60`, displayed as `-∞dB`).
pub const VOLUME_DB_MIN: f32 = -60.0;
/// Maximum Timeline clip audio volume in dB (`MainTimeLineSegmentVideo.qml` L1601: `volumeUp: 20`).
pub const VOLUME_DB_MAX: f32 = 20.0;

/// A placed clip segment on the Timeline (`0` = main video track, `1..` = overlay video tracks
/// stacked upward above the main track matching `MainTimeLineVideoTrack.qml`).
#[derive(Debug, Clone, PartialEq)]
pub struct TimelineClip {
    pub id: u64,
    pub media_id: u64,
    /// Video track index (`0` = main track at bottom, `1, 2, ...` = overlay tracks stacked upward).
    pub track_index: usize,
    pub start_secs: f64,
    pub trim_in_secs: f64,
    pub trim_out_secs: f64,
    pub transform: VideoTransform,
    /// Audio clip volume gain in dB (`-60.0` = `-∞dB` mute .. `+20.0dB`, default `0.0dB`).
    pub volume_db: f32,
}

impl TimelineClip {
    /// Active duration of the clip on the Timeline.
    #[must_use]
    pub fn duration_secs(&self) -> f64 {
        (self.trim_out_secs - self.trim_in_secs).max(0.1)
    }

    /// Timeline end timestamp (`start_secs + duration_secs`).
    #[must_use]
    pub fn end_secs(&self) -> f64 {
        self.start_secs + self.duration_secs()
    }

    /// Linear PCM amplitude multiplier derived from `volume_db` (`-60.0dB` -> `0.0` true mute,
    /// `0.0dB` -> `1.0`, `+20.0dB` -> `10.0`).
    #[must_use]
    pub fn volume_linear_gain(&self) -> f32 {
        if self.volume_db <= VOLUME_DB_MIN + 1e-3 {
            0.0
        } else {
            10.0_f32.powf(self.volume_db.clamp(VOLUME_DB_MIN, VOLUME_DB_MAX) / 20.0)
        }
    }
}

/// Vertical height preset for the main Timeline track (`Track height`: Short / Default / Tall).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TrackHeightMode {
    Short,
    #[default]
    Default,
    Tall,
}

impl TrackHeightMode {
    pub const ALL: [Self; 3] = [Self::Short, Self::Default, Self::Tall];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Short => "Short",
            Self::Default => "Default",
            Self::Tall => "Tall",
        }
    }

    /// Clip height in logical pixels matching CapCut 9.9 (`Short` = 50, `Default` = 74, `Tall` = 102).
    #[must_use]
    pub const fn clip_height_px(self) -> f32 {
        match self {
            Self::Short => 50.0,
            Self::Default => 74.0,
            Self::Tall => 102.0,
        }
    }
}

/// Audio waveform strip height ratio inside video clips (`Audio waveform size`: 30% / 60% / 100%).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AudioWaveformSize {
    #[default]
    Pct30,
    Pct60,
    Pct100,
}

impl AudioWaveformSize {
    pub const ALL: [Self; 3] = [Self::Pct30, Self::Pct60, Self::Pct100];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Pct30 => "30%",
            Self::Pct60 => "60%",
            Self::Pct100 => "100%",
        }
    }

    /// Computes waveform band height inside the clip body below the `17px` title header
    /// (`MainTimeLineSegmentVideo.qml` L1463: `16px` at `Default` 74px height + `30%` preset).
    #[must_use]
    pub fn waveform_height_px(self, clip_h: f32, header_h: f32) -> f32 {
        let body = (clip_h - header_h).max(8.0);
        match self {
            Self::Pct30 => (body * 0.28).round().clamp(10.0, body),
            Self::Pct60 => (body * 0.60).round().clamp(14.0, body),
            Self::Pct100 => body,
        }
    }
}

/// Active tab in Panel 2 when Timeline has clips and no clip is selected (`Project | Details`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ProjectInspectorTab {
    #[default]
    Project,
    Details,
}

/// Toggle states and display presets for the main Timeline track header (`TimeLineTrackHeader.qml`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MainTrackHeaderState {
    pub locked: bool,
    pub hidden: bool,
    pub muted: bool,
    pub height_mode: TrackHeightMode,
    pub waveform_size: AudioWaveformSize,
}

/// Toggle states for an overlay video track (`track_index >= 1`, `MainTimeLineVideoTrack.qml`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OverlayTrackHeaderState {
    pub locked: bool,
    pub hidden: bool,
    pub muted: bool,
}

/// Top-level tabs in the Video Clip Inspector (`DraftInspectorVideo.qml`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum VideoInspectorTab {
    #[default]
    Video,
    Audio,
    Speed,
    Animation,
    Adjust,
    Ai,
}

impl VideoInspectorTab {
    pub const ALL: [Self; 6] = [
        Self::Video,
        Self::Audio,
        Self::Speed,
        Self::Animation,
        Self::Adjust,
        Self::Ai,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Video => "Video",
            Self::Audio => "Audio",
            Self::Speed => "Speed",
            Self::Animation => "Animation",
            Self::Adjust => "Adjust",
            Self::Ai => "AI stylize",
        }
    }
}

/// Sub-tabs inside the `Video` tab (`VideoSettingSubView.qml`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum VideoBasicSubTab {
    #[default]
    Basic,
    RemoveBg,
    Mask,
    Retouch,
}

impl VideoBasicSubTab {
    pub const ALL: [Self; 4] = [Self::Basic, Self::RemoveBg, Self::Mask, Self::Retouch];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Basic => "Basic",
            Self::RemoveBg => "Remove BG",
            Self::Mask => "Mask",
            Self::Retouch => "Retouch",
        }
    }
}

/// Complete domain state for an active Editor session.
#[derive(Debug, Clone, PartialEq)]
pub struct EditorWorkspaceState {
    pub layout_mode: EditorLayoutMode,
    pub active_media_tab: MediaMainTab,
    pub selected_tree_child: MediaTreeChild,
    pub expanded_groups: [bool; 6],
    pub details: ProjectDetails,
    pub timeline: TimelineToolState,
    pub imported_media: Vec<ImportedMediaAsset>,
    pub selected_media_id: Option<u64>,
    pub timeline_clips: Vec<TimelineClip>,
    pub next_timeline_clip_id: u64,
    pub selected_timeline_clip_id: Option<u64>,
    pub timeline_playhead_secs: f64,
    pub main_track: MainTrackHeaderState,
    /// Header toggle states for overlay video tracks (`index 0` = `track_index 1`, stacked upward).
    pub overlay_tracks: Vec<OverlayTrackHeaderState>,
    pub video_inspector_tab: VideoInspectorTab,
    pub video_sub_tab: VideoBasicSubTab,
    pub project_inspector_tab: ProjectInspectorTab,
    pub global_edits: [bool; 6],
    pub transform_expanded: bool,
    pub timeline_undo_stack: Vec<Vec<TimelineClip>>,
    pub timeline_redo_stack: Vec<Vec<TimelineClip>>,
    pub auto_saved_time: Option<String>,
    pub preview_time_secs: f64,
    pub next_media_id: u64,
    pub credits_balance: u32,
    pub player_title: String,
    pub is_playing: bool,
    /// Horizontal split ratio of left-column (Media+Details+Timeline) vs full-height right Player.
    pub left_column_ratio: f32,
    /// Horizontal split ratio between Media and Details inside the top-left row.
    pub media_details_ratio: f32,
    /// Vertical split ratio between Top (Media+Details) and Bottom (Timeline).
    pub top_timeline_ratio: f32,
}

impl EditorWorkspaceState {
    /// Creates a new empty project workspace matching CapCut 9.9's initial post-`Create project` view.
    #[must_use]
    pub fn new_project(draft_name: impl Into<String>, projects_root: impl Into<String>) -> Self {
        Self {
            layout_mode: EditorLayoutMode::Vertical,
            active_media_tab: MediaMainTab::Media,
            selected_tree_child: MediaTreeChild::Media,
            // Only `Import` expanded on launch, matching CapCut 9.9 (`Yours`, `Generate`, `Spaces`, `Library`, `Dreamina` collapsed).
            expanded_groups: [true, false, false, false, false, false],
            details: ProjectDetails::new_draft(draft_name, projects_root),
            timeline: TimelineToolState::default(),
            imported_media: Vec::new(),
            selected_media_id: None,
            timeline_clips: Vec::new(),
            next_timeline_clip_id: 1,
            selected_timeline_clip_id: None,
            timeline_playhead_secs: 0.0,
            main_track: MainTrackHeaderState::default(),
            overlay_tracks: Vec::new(),
            video_inspector_tab: VideoInspectorTab::Video,
            video_sub_tab: VideoBasicSubTab::Basic,
            project_inspector_tab: ProjectInspectorTab::Project,
            global_edits: [false; 6],
            transform_expanded: true,
            timeline_undo_stack: Vec::new(),
            timeline_redo_stack: Vec::new(),
            auto_saved_time: None,
            preview_time_secs: 0.0,
            next_media_id: 1,
            credits_balance: 500,
            player_title: "Player-Timeline 01".to_owned(),
            is_playing: false,
            left_column_ratio: 0.678,
            media_details_ratio: 0.551,
            top_timeline_ratio: 0.542,
        }
    }

    /// Registers a newly imported media file, selects it for preview, and updates the auto-saved clock.
    pub fn add_imported_media(
        &mut self,
        path: String,
        file_name: String,
        kind: MediaAssetKind,
        duration_secs: f64,
        width: u32,
        height: u32,
        fps: f32,
        saved_hms: String,
    ) -> u64 {
        let id = self.next_media_id;
        self.next_media_id += 1;
        self.imported_media.push(ImportedMediaAsset {
            id,
            path,
            file_name,
            kind,
            duration_secs,
            width,
            height,
            fps,
        });
        self.selected_media_id = Some(id);
        self.selected_timeline_clip_id = None;
        self.preview_time_secs = 0.0;
        self.is_playing = false;
        self.auto_saved_time = Some(saved_hms);
        id
    }

    /// Refines an already-imported media asset's metadata in-place once background probing completes.
    pub fn update_imported_media_metadata(
        &mut self,
        id: u64,
        duration_secs: f64,
        width: u32,
        height: u32,
        fps: f32,
    ) {
        if let Some(asset) = self.imported_media.iter_mut().find(|m| m.id == id) {
            if duration_secs.is_finite() && duration_secs > 0.0 {
                asset.duration_secs = duration_secs;
            }
            if width > 0 && height > 0 {
                asset.width = width;
                asset.height = height;
            }
            if fps.is_finite() && fps >= 1.0 {
                asset.fps = fps;
            }
        }
    }

    /// Returns the currently selected imported media item (if any).
    #[must_use]
    pub fn selected_media(&self) -> Option<&ImportedMediaAsset> {
        let id = self.selected_media_id?;
        self.imported_media.iter().find(|m| m.id == id)
    }

    /// Finds an imported media asset by id.
    #[must_use]
    pub fn media_by_id(&self, id: u64) -> Option<&ImportedMediaAsset> {
        self.imported_media.iter().find(|m| m.id == id)
    }

    /// Returns true if the given media asset has at least one clip placed on the Timeline.
    #[must_use]
    pub fn is_media_added_to_timeline(&self, media_id: u64) -> bool {
        self.timeline_clips.iter().any(|c| c.media_id == media_id)
    }

    /// Total duration across all Timeline tracks (main + overlay).
    #[must_use]
    pub fn timeline_duration_secs(&self) -> f64 {
        self.timeline_clips
            .iter()
            .map(TimelineClip::end_secs)
            .fold(0.0_f64, f64::max)
    }

    /// Total duration of the main video track (`track_index == 0`).
    #[must_use]
    pub fn main_track_duration_secs(&self) -> f64 {
        self.timeline_clips
            .iter()
            .filter(|c| c.track_index == 0)
            .map(TimelineClip::end_secs)
            .fold(0.0_f64, f64::max)
    }

    /// Number of overlay video tracks currently present above the main track (`0` when only main exists).
    #[must_use]
    pub fn overlay_track_count(&self) -> usize {
        let max_clip_track = self
            .timeline_clips
            .iter()
            .map(|c| c.track_index)
            .max()
            .unwrap_or(0);
        max_clip_track.max(self.overlay_tracks.len())
    }

    #[must_use]
    pub fn is_track_locked(&self, track_index: usize) -> bool {
        if track_index == 0 {
            self.main_track.locked
        } else {
            self.overlay_tracks
                .get(track_index - 1)
                .is_some_and(|t| t.locked)
        }
    }

    #[must_use]
    pub fn is_track_hidden(&self, track_index: usize) -> bool {
        if track_index == 0 {
            self.main_track.hidden
        } else {
            self.overlay_tracks
                .get(track_index - 1)
                .is_some_and(|t| t.hidden)
        }
    }

    #[must_use]
    pub fn is_track_muted(&self, track_index: usize) -> bool {
        if track_index == 0 {
            self.main_track.muted
        } else {
            self.overlay_tracks
                .get(track_index - 1)
                .is_some_and(|t| t.muted)
        }
    }

    pub fn toggle_track_locked(&mut self, track_index: usize) {
        if track_index == 0 {
            self.main_track.locked = !self.main_track.locked;
        } else if let Some(t) = self.overlay_tracks.get_mut(track_index - 1) {
            t.locked = !t.locked;
        }
    }

    pub fn toggle_track_hidden(&mut self, track_index: usize) {
        if track_index == 0 {
            self.main_track.hidden = !self.main_track.hidden;
        } else if let Some(t) = self.overlay_tracks.get_mut(track_index - 1) {
            t.hidden = !t.hidden;
        }
    }

    pub fn toggle_track_muted(&mut self, track_index: usize) {
        if track_index == 0 {
            self.main_track.muted = !self.main_track.muted;
        } else if let Some(t) = self.overlay_tracks.get_mut(track_index - 1) {
            t.muted = !t.muted;
        }
    }

    /// Returns whether `[start_secs, start_secs + duration_secs)` overlaps any existing clip on `track_index`.
    #[must_use]
    pub fn has_overlap_on_track(
        &self,
        track_index: usize,
        start_secs: f64,
        duration_secs: f64,
        ignore_clip_id: Option<u64>,
    ) -> bool {
        let end_secs = start_secs + duration_secs.max(0.05);
        self.timeline_clips.iter().any(|c| {
            c.track_index == track_index
                && Some(c.id) != ignore_clip_id
                && c.start_secs < end_secs - 1e-4
                && c.end_secs() > start_secs + 1e-4
        })
    }

    fn sync_overlay_tracks(&mut self) {
        let max_track = self
            .timeline_clips
            .iter()
            .map(|c| c.track_index)
            .max()
            .unwrap_or(0);
        if self.overlay_tracks.len() < max_track {
            self.overlay_tracks
                .resize(max_track, OverlayTrackHeaderState::default());
        } else {
            self.overlay_tracks.truncate(max_track);
        }
    }

    fn compact_empty_overlay_tracks(&mut self) {
        let max_track = self
            .timeline_clips
            .iter()
            .map(|c| c.track_index)
            .max()
            .unwrap_or(0);
        let mut t = 1;
        let mut limit = max_track;
        while t <= limit {
            let has_any = self.timeline_clips.iter().any(|c| c.track_index == t);
            if !has_any {
                for c in &mut self.timeline_clips {
                    if c.track_index > t {
                        c.track_index -= 1;
                    }
                }
                if t - 1 < self.overlay_tracks.len() {
                    self.overlay_tracks.remove(t - 1);
                }
                limit -= 1;
            } else {
                t += 1;
            }
        }
        self.sync_overlay_tracks();
    }

    /// Adds an imported media asset onto the Timeline main track (matching CapCut `+` button & main-track drop),
    /// selects the newly placed clip, deselects the Media bin card, and records an Undo snapshot.
    pub fn add_media_to_timeline(
        &mut self,
        media_id: u64,
        in_ratio: f32,
        out_ratio: f32,
        saved_hms: String,
    ) -> Option<u64> {
        let start = self.main_track_duration_secs();
        self.add_media_to_timeline_on_track(media_id, in_ratio, out_ratio, 0, start, false, saved_hms)
    }

    /// Adds an imported media asset onto either the main track (`track_index == 0`) or an overlay
    /// video track above it (`track_index >= 1`). When `insert_new_track` is true on `track_index >= 1`,
    /// existing tracks at or above `track_index` shift upward by one lane (matching CapCut's cyan
    /// horizontal track-insertion line `MainTimeLineHighlightTipsTrack.qml`).
    #[allow(clippy::too_many_arguments)]
    pub fn add_media_to_timeline_on_track(
        &mut self,
        media_id: u64,
        in_ratio: f32,
        out_ratio: f32,
        track_index: usize,
        start_secs: f64,
        insert_new_track: bool,
        saved_hms: String,
    ) -> Option<u64> {
        let asset = self.media_by_id(media_id)?.clone();
        let dur = asset.duration_secs.max(0.1);
        let in_r = in_ratio.clamp(0.0, 0.99) as f64;
        let out_r = out_ratio.clamp((in_r + 0.01) as f32, 1.0) as f64;
        let trim_in_secs = in_r * dur;
        let trim_out_secs = (out_r * dur).max(trim_in_secs + 0.1);

        self.timeline_undo_stack.push(self.timeline_clips.clone());
        self.timeline_redo_stack.clear();

        let was_empty = self.timeline_clips.is_empty();
        let effective_track = if was_empty { 0 } else { track_index };

        if effective_track > 0 {
            if insert_new_track {
                for c in &mut self.timeline_clips {
                    if c.track_index >= effective_track {
                        c.track_index += 1;
                    }
                }
                let idx = effective_track - 1;
                if idx <= self.overlay_tracks.len() {
                    self.overlay_tracks
                        .insert(idx, OverlayTrackHeaderState::default());
                } else {
                    self.overlay_tracks
                        .resize(effective_track, OverlayTrackHeaderState::default());
                }
            } else if self.overlay_tracks.len() < effective_track {
                self.overlay_tracks
                    .resize(effective_track, OverlayTrackHeaderState::default());
            }
        }

        let placed_start = if effective_track == 0 {
            if self.timeline.main_track_magnet || was_empty {
                self.main_track_duration_secs()
            } else {
                start_secs.max(0.0)
            }
        } else {
            start_secs.max(0.0)
        };

        let clip_id = self.next_timeline_clip_id;
        self.next_timeline_clip_id += 1;

        self.timeline_clips.push(TimelineClip {
            id: clip_id,
            media_id,
            track_index: effective_track,
            start_secs: placed_start,
            trim_in_secs,
            trim_out_secs,
            transform: VideoTransform::default(),
            volume_db: 0.0,
        });

        self.sync_overlay_tracks();
        self.selected_media_id = None;
        self.selected_timeline_clip_id = Some(clip_id);
        self.is_playing = false;
        if was_empty {
            self.timeline_playhead_secs = 0.0;
        }
        self.video_inspector_tab = VideoInspectorTab::Video;
        self.video_sub_tab = VideoBasicSubTab::Basic;
        self.auto_saved_time = Some(saved_hms);
        Some(clip_id)
    }

    /// Returns the currently selected Timeline clip (if any).
    #[must_use]
    pub fn selected_timeline_clip(&self) -> Option<&TimelineClip> {
        let id = self.selected_timeline_clip_id?;
        self.timeline_clips.iter().find(|c| c.id == id)
    }

    /// Returns a mutable reference to the currently selected Timeline clip (if any).
    #[must_use]
    pub fn selected_timeline_clip_mut(&mut self) -> Option<&mut TimelineClip> {
        let id = self.selected_timeline_clip_id?;
        self.timeline_clips.iter_mut().find(|c| c.id == id)
    }

    /// Resolves the topmost visible Timeline clip covering `time_secs` (overlay tracks override the
    /// main track beneath them, matching CapCut's compositing order), falling back to a clip ending
    /// right at `time_secs` (`<= 0.05s`).
    #[must_use]
    pub fn active_timeline_clip_at(
        &self,
        time_secs: f64,
    ) -> Option<(&TimelineClip, &ImportedMediaAsset)> {
        let clip = self
            .timeline_clips
            .iter()
            .filter(|c| !self.is_track_hidden(c.track_index))
            .filter(|c| time_secs >= c.start_secs && time_secs < c.end_secs())
            .max_by_key(|c| (c.track_index, c.id))
            .or_else(|| {
                self.timeline_clips
                    .iter()
                    .filter(|c| !self.is_track_hidden(c.track_index))
                    .filter(|c| (time_secs - c.end_secs()).abs() <= 0.05)
                    .max_by_key(|c| (c.track_index, c.id))
            })
            .or_else(|| {
                self.timeline_clips
                    .iter()
                    .filter(|c| time_secs >= c.start_secs && time_secs < c.end_secs())
                    .max_by_key(|c| (c.track_index, c.id))
            })?;
        let asset = self.media_by_id(clip.media_id)?;
        Some((clip, asset))
    }

    /// Deletes the currently selected Timeline clip, compacts the main track when magnet is ON,
    /// and collapses any overlay track left completely empty.
    pub fn delete_selected_timeline_clip(&mut self) -> bool {
        let Some(sel_id) = self.selected_timeline_clip_id else {
            return false;
        };
        let Some(idx) = self.timeline_clips.iter().position(|c| c.id == sel_id) else {
            return false;
        };
        let removed_track = self.timeline_clips[idx].track_index;
        self.timeline_undo_stack.push(self.timeline_clips.clone());
        self.timeline_redo_stack.clear();
        self.timeline_clips.remove(idx);
        if removed_track == 0 && self.timeline.main_track_magnet {
            let mut cursor = 0.0;
            for c in self.timeline_clips.iter_mut().filter(|c| c.track_index == 0) {
                c.start_secs = cursor;
                cursor = c.end_secs();
            }
        } else if removed_track > 0 {
            self.compact_empty_overlay_tracks();
        }
        self.selected_timeline_clip_id = None;
        self.is_playing = false;
        let max_t = self.timeline_duration_secs();
        if self.timeline_playhead_secs > max_t {
            self.timeline_playhead_secs = max_t;
        }
        true
    }

    /// Splits the selected Timeline clip at `timeline_playhead_secs` if playhead lies strictly inside it.
    pub fn split_selected_timeline_clip(&mut self) -> bool {
        let Some(sel_id) = self.selected_timeline_clip_id else {
            return false;
        };
        let Some(idx) = self.timeline_clips.iter().position(|c| c.id == sel_id) else {
            return false;
        };
        let clip = self.timeline_clips[idx].clone();
        let t = self.timeline_playhead_secs;
        if t <= clip.start_secs + 0.08 || t >= clip.end_secs() - 0.08 {
            return false;
        }
        let split_offset = t - clip.start_secs;
        let split_src = clip.trim_in_secs + split_offset;

        self.timeline_undo_stack.push(self.timeline_clips.clone());
        self.timeline_redo_stack.clear();

        let right_id = self.next_timeline_clip_id;
        self.next_timeline_clip_id += 1;

        self.timeline_clips[idx].trim_out_secs = split_src;
        let right = TimelineClip {
            id: right_id,
            media_id: clip.media_id,
            track_index: clip.track_index,
            start_secs: t,
            trim_in_secs: split_src,
            trim_out_secs: clip.trim_out_secs,
            transform: clip.transform,
            volume_db: clip.volume_db,
        };
        self.timeline_clips.insert(idx + 1, right);
        self.selected_timeline_clip_id = Some(right_id);
        true
    }

    /// Trims a Timeline clip's left or right edge within its source media bounds and compacts
    /// subsequent main-track clips when `main_track_magnet` is enabled.
    pub fn trim_timeline_clip(&mut self, clip_id: u64, is_left: bool, delta_secs: f64) -> bool {
        if delta_secs.abs() < 1e-4 {
            return false;
        }
        let Some(idx) = self.timeline_clips.iter().position(|c| c.id == clip_id) else {
            return false;
        };
        let clip_track = self.timeline_clips[idx].track_index;
        if self.is_track_locked(clip_track) {
            return false;
        }
        let media_id = self.timeline_clips[idx].media_id;
        let max_src = self
            .media_by_id(media_id)
            .map_or(self.timeline_clips[idx].trim_out_secs, |a| a.duration_secs.max(0.1));
        let clip = &mut self.timeline_clips[idx];
        const MIN_DUR: f64 = 0.2;
        if is_left {
            let new_in = (clip.trim_in_secs + delta_secs)
                .clamp(0.0, (clip.trim_out_secs - MIN_DUR).max(0.0));
            if (new_in - clip.trim_in_secs).abs() < 1e-4 {
                return false;
            }
            let shift = new_in - clip.trim_in_secs;
            clip.trim_in_secs = new_in;
            if clip_track > 0 || !self.timeline.main_track_magnet {
                clip.start_secs = (clip.start_secs + shift).max(0.0);
            }
        } else {
            let new_out = (clip.trim_out_secs + delta_secs)
                .clamp((clip.trim_in_secs + MIN_DUR).min(max_src), max_src);
            if (new_out - clip.trim_out_secs).abs() < 1e-4 {
                return false;
            }
            clip.trim_out_secs = new_out;
        }
        if clip_track == 0 && self.timeline.main_track_magnet {
            let mut cursor = 0.0;
            for c in self.timeline_clips.iter_mut().filter(|c| c.track_index == 0) {
                c.start_secs = cursor;
                cursor = c.end_secs();
            }
        }
        let total = self.timeline_duration_secs();
        if self.timeline_playhead_secs > total {
            self.timeline_playhead_secs = total;
        }
        true
    }

    /// Moves an existing Timeline clip to `(new_track_index, new_start_secs)` during intra-timeline
    /// dragging (matching CapCut's live drag on overlay tracks and main track).
    /// When `insert_new_track` is true on `new_track_index >= 1`, shifts tracks `>= new_track_index`
    /// upward by one lane so the clip lands cleanly on a brand-new overlay track.
    pub fn move_timeline_clip(
        &mut self,
        clip_id: u64,
        new_track_index: usize,
        new_start_secs: f64,
        insert_new_track: bool,
    ) -> bool {
        let Some(idx) = self.timeline_clips.iter().position(|c| c.id == clip_id) else {
            return false;
        };
        let old_track = self.timeline_clips[idx].track_index;
        if self.is_track_locked(old_track) || (!insert_new_track && self.is_track_locked(new_track_index)) {
            return false;
        }
        let dur = self.timeline_clips[idx].duration_secs();
        let target_start = new_start_secs.max(0.0);

        if insert_new_track && new_track_index > 0 {
            for c in &mut self.timeline_clips {
                if c.id != clip_id && c.track_index >= new_track_index {
                    c.track_index += 1;
                }
            }
            let hdr_idx = new_track_index - 1;
            if hdr_idx <= self.overlay_tracks.len() {
                self.overlay_tracks
                    .insert(hdr_idx, OverlayTrackHeaderState::default());
            } else {
                self.overlay_tracks
                    .resize(new_track_index, OverlayTrackHeaderState::default());
            }
            if let Some(c) = self.timeline_clips.iter_mut().find(|c| c.id == clip_id) {
                c.track_index = new_track_index;
                c.start_secs = target_start;
            }
            if old_track == 0 && self.timeline.main_track_magnet {
                self.compact_main_track();
            }
            self.sync_overlay_tracks();
            return true;
        }

        if new_track_index > 0 {
            if self.has_overlap_on_track(new_track_index, target_start, dur, Some(clip_id)) {
                return false;
            }
            if self.overlay_tracks.len() < new_track_index {
                self.overlay_tracks
                    .resize(new_track_index, OverlayTrackHeaderState::default());
            }
            if let Some(c) = self.timeline_clips.iter_mut().find(|c| c.id == clip_id) {
                c.track_index = new_track_index;
                c.start_secs = target_start;
            }
            if old_track == 0 && self.timeline.main_track_magnet {
                self.compact_main_track();
            }
            self.sync_overlay_tracks();
            return true;
        }

        // Moving onto main track (`track_index == 0`).
        if self.timeline.main_track_magnet {
            if let Some(c) = self.timeline_clips.iter_mut().find(|c| c.id == clip_id) {
                c.track_index = 0;
                c.start_secs = target_start;
            }
            // Re-sort main track clips by dragged target center/start and re-compact seamlessly.
            let mut main_clips: Vec<TimelineClip> = Vec::new();
            let mut other_clips: Vec<TimelineClip> = Vec::new();
            for c in self.timeline_clips.drain(..) {
                if c.track_index == 0 {
                    main_clips.push(c);
                } else {
                    other_clips.push(c);
                }
            }
            main_clips.sort_by(|a, b| a.start_secs.total_cmp(&b.start_secs));
            let mut cursor = 0.0;
            for c in &mut main_clips {
                c.start_secs = cursor;
                cursor = c.end_secs();
            }
            self.timeline_clips = main_clips;
            self.timeline_clips.extend(other_clips);
            return true;
        }

        if self.has_overlap_on_track(0, target_start, dur, Some(clip_id)) {
            return false;
        }
        if let Some(c) = self.timeline_clips.iter_mut().find(|c| c.id == clip_id) {
            c.track_index = 0;
            c.start_secs = target_start;
        }
        true
    }

    fn compact_main_track(&mut self) {
        let mut cursor = 0.0;
        for c in self.timeline_clips.iter_mut().filter(|c| c.track_index == 0) {
            c.start_secs = cursor;
            cursor = c.end_secs();
        }
    }

    /// Collapses empty overlay tracks and clamps the playhead after an intra-timeline clip drag ends.
    pub fn finish_clip_move_cleanup(&mut self) {
        self.compact_empty_overlay_tracks();
        let total = self.timeline_duration_secs();
        if self.timeline_playhead_secs > total {
            self.timeline_playhead_secs = total;
        }
    }

    /// Undoes the last Timeline edit (`Ctrl+Z`).
    pub fn undo_timeline(&mut self) -> bool {
        let Some(prev) = self.timeline_undo_stack.pop() else {
            return false;
        };
        self.timeline_redo_stack.push(self.timeline_clips.clone());
        self.timeline_clips = prev;
        self.sync_overlay_tracks();
        self.selected_timeline_clip_id = self.timeline_clips.last().map(|c| c.id);
        self.is_playing = false;
        let max_t = self.timeline_duration_secs();
        self.timeline_playhead_secs = self.timeline_playhead_secs.min(max_t);
        true
    }

    /// Redoes the last undone Timeline edit (`Ctrl+Shift+Z`).
    pub fn redo_timeline(&mut self) -> bool {
        let Some(next) = self.timeline_redo_stack.pop() else {
            return false;
        };
        self.timeline_undo_stack.push(self.timeline_clips.clone());
        self.timeline_clips = next;
        self.sync_overlay_tracks();
        self.selected_timeline_clip_id = self.timeline_clips.last().map(|c| c.id);
        self.is_playing = false;
        let max_t = self.timeline_duration_secs();
        self.timeline_playhead_secs = self.timeline_playhead_secs.min(max_t);
        true
    }

    /// Resets the panel split ratios for the active layout mode back to CapCut 9.9 defaults.
    pub fn reset_current_layout(&mut self) {
        self.left_column_ratio = 0.678;
        self.media_details_ratio = 0.551;
        self.top_timeline_ratio = 0.542;
    }

    /// Returns whether the given left-tree group is currently expanded.
    #[must_use]
    pub const fn is_group_expanded(&self, group: MediaTreeGroup) -> bool {
        self.expanded_groups[group as usize]
    }

    /// Toggles expansion for a left-tree accordion group.
    pub fn toggle_group(&mut self, group: MediaTreeGroup) {
        let idx = group as usize;
        self.expanded_groups[idx] = !self.expanded_groups[idx];
    }

    /// Sanitizes and applies a renamed project title matching `MainWindowStyleTitleBar.qml`.
    pub fn rename_project(&mut self, raw: &str) -> bool {
        let filtered: String = raw
            .chars()
            .filter(|c| !matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\n' | '\r'))
            .collect();
        let cleaned: String = filtered
            .trim()
            .trim_start_matches('.')
            .trim()
            .chars()
            .take(64)
            .collect();
        if cleaned.is_empty() {
            return false;
        }
        self.details.name = cleaned;
        true
    }
}

/// CapCut Desktop 9.9 Editor dark neutral color palette (`LVColor` tokens verified via REA).
pub struct EditorPalette;

impl EditorPalette {
    /// Outer window canvas & inter-panel gap (`LVColor.Fill_Background_Level2`, `#1C1C1C`).
    pub const WINDOW_BG: Rgb = Rgb::new(0x1C, 0x1C, 0x1C);
    /// Panel interior body (`LVColor.Fill_Background_Level3`, `#262626`).
    pub const PANEL_BG: Rgb = Rgb::new(0x26, 0x26, 0x26);
    /// Panel header, footer, and AI tool card fill (`LVColor.Fill_Background_Level4`, `#303030`).
    pub const PANEL_HEADER_BG: Rgb = Rgb::new(0x30, 0x30, 0x30);
    /// Media Import dropzone idle fill (`#3B3B3B`).
    pub const IMPORT_BOX_BG: Rgb = Rgb::new(0x3B, 0x3B, 0x3B);
    /// Media Import dropzone hover fill (`#434346`).
    pub const IMPORT_BOX_HOVER: Rgb = Rgb::new(0x43, 0x43, 0x46);
    /// Secondary left-menu button fill (`LVColor.Black5`, `#353538`).
    pub const BUTTON_BG: Rgb = Rgb::new(0x35, 0x35, 0x38);
    /// Secondary left-menu button hover fill (`#444448`).
    pub const BUTTON_HOVER: Rgb = Rgb::new(0x44, 0x44, 0x48);
    /// Titlebar right secondary pills (`Pro`, `+ 500`, `Share` — `LVColor.Fill_Button_Level3`, `#4F4F4F`).
    pub const TITLEBAR_PILL_BG: Rgb = Rgb::new(0x4F, 0x4F, 0x4F);
    /// Titlebar right secondary pills hover fill (`LVColor.Fill_Button_Level4`, `#5C5C60`).
    pub const TITLEBAR_PILL_HOVER: Rgb = Rgb::new(0x5C, 0x5C, 0x60);
    /// Modify footer button fill (`VETextButton_secondary1`, `#48484C`).
    pub const MODIFY_BTN_BG: Rgb = Rgb::new(0x48, 0x48, 0x4C);
    /// Modify footer button hover fill (`#55555A`).
    pub const MODIFY_BTN_HOVER: Rgb = Rgb::new(0x55, 0x55, 0x5A);
    /// CapCut primary cyan (`LVColor.Brand_Primary_Default`, `#00C1CD`).
    pub const BRAND_CYAN: Rgb = Rgb::new(0x00, 0xC1, 0xCD);
    /// CapCut primary cyan hover (`LVColor.Brand_Primary_Hover`, `#19CED9`).
    pub const BRAND_CYAN_HOVER: Rgb = Rgb::new(0x19, 0xCE, 0xD9);
    /// CapCut primary cyan pressed (`LVColor.Brand_Primary_Pressed`, `#00A5B0`).
    pub const BRAND_CYAN_PRESSED: Rgb = Rgb::new(0x00, 0xA5, 0xB0);
    /// Crisp primary text (`LVColor.Text_Primary`, `#E8E8EC`).
    pub const TEXT_PRIMARY: Rgb = Rgb::new(0xE8, 0xE8, 0xEC);
    /// Secondary detail value text (`LVColor.Text_Secondary`, `#D0D0D5`).
    pub const TEXT_SECONDARY: Rgb = Rgb::new(0xD0, 0xD0, 0xD5);
    /// Muted label / placeholder text (`LVColor.Text_Placeholder`, `#86868C`).
    pub const TEXT_MUTED: Rgb = Rgb::new(0x86, 0x86, 0x8C);
    /// Disabled player timecode text (`#38383B` from `ControlItem.qml: "#343435"`).
    pub const TIMECODE_DISABLED: Rgb = Rgb::new(0x38, 0x38, 0x3B);
    /// Hairline header separator (`LVColor.Black0`, `#1F1F21`).
    pub const HAIRLINE_DARK: Rgb = Rgb::new(0x1F, 0x1F, 0x21);
    /// Subtle internal divider (`LVColor.Line_Level2`, `#343438`).
    pub const DIVIDER_LINE: Rgb = Rgb::new(0x34, 0x34, 0x38);
    /// AI tool card border (`GenAiButton.qml: "#3E3E42"`).
    pub const CARD_BORDER: Rgb = Rgb::new(0x3E, 0x3E, 0x42);
    /// Tree group row background (`#303032`) and active pill (`#343438`).
    pub const TREE_GROUP_BG: Rgb = Rgb::new(0x30, 0x30, 0x32);
    pub const TREE_ACTIVE_BG: Rgb = Rgb::new(0x33, 0x33, 0x37);
}

/// CapCut Desktop 9.9 Editor geometry metrics (`MainWindow.qml` + panel QMLs).
pub struct EditorLayoutMetrics;

impl EditorLayoutMetrics {
    /// `MainWindow.qml`: `minimumVirtualWidth: CAPCUT ? 1268 : 1180`, `minimumVirtualHeight: 650`.
    pub const MIN_WINDOW_WIDTH: f32 = 1268.0;
    pub const MIN_WINDOW_HEIGHT: f32 = 650.0;
    /// `MainWindow.qml`: `titleBar.height: 36`.
    pub const TITLEBAR_HEIGHT: f32 = 36.0;
    /// Outer margin around the docked editor panel grid (`MainWindow.qml`: `8px`).
    pub const OUTER_MARGIN: f32 = 8.0;
    /// Gap between docked panels (`DockWidgetFrame` splitter gutter: `6px`).
    pub const PANEL_GAP: f32 = 6.0;
    /// Docked panel corner radius (`8px` across Media, Details, Timeline, Player).
    pub const PANEL_RADIUS: u8 = 8;
    /// Top header strip height inside Media tabs, Details header, and Player header (`42px`).
    pub const PANEL_HEADER_HEIGHT: f32 = 42.0;
    /// Details bottom footer bar height (`ProjectConfigView.qml`: `controlItem.height: 36`).
    pub const DETAILS_FOOTER_HEIGHT: f32 = 36.0;
    /// Timeline toolbar height (`MainTimeLine.qml`: `toolBarHeight: 32`).
    pub const TIMELINE_TOOLBAR_HEIGHT: f32 = 32.0;
    /// Player bottom control strip height (`Player.qml`: `36px`).
    pub const PLAYER_CONTROL_HEIGHT: f32 = 36.0;
    /// Left tree sidebar width inside Media panel (`NewTabPanel.qml`: `leftTabWidth: CAPCUT ? 120 : 96`).
    pub const MEDIA_TREE_WIDTH: f32 = 120.0;
    /// Floating EditPilot capsule height (`CommonAgentCollapsedBubble.qml`: `pillHeight: 48`).
    pub const EDITPILOT_PILL_HEIGHT: f32 = 48.0;

    /// Computes initial editor window `(width, height)` matching CapCut's smallest initial editor size
    /// (`MainWindow.qml`: `minimumVirtualWidth: 1268`, `minimumVirtualHeight: 650`), clamping down only
    /// if the display work area is smaller than `1268×650`.
    #[must_use]
    pub fn window_size_for_work_area(work_w: f32, work_h: f32) -> (f32, f32) {
        let max_w = (work_w - 24.0).max(960.0);
        let max_h = (work_h - 24.0).max(540.0);
        let w = Self::MIN_WINDOW_WIDTH.min(max_w).round();
        let h = Self::MIN_WINDOW_HEIGHT.min(max_h).round();
        (w, h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_project_defaults_match_capcut_editor_state() {
        let state = EditorWorkspaceState::new_project(
            "1211",
            "C:/Users/agung/AppData/Local/AlurStudio/User Data/Projects/com.alurstudio.draft",
        );
        assert_eq!(state.layout_mode, EditorLayoutMode::Vertical);
        assert_eq!(EditorLayoutMode::ALL.len(), 5);
        assert_eq!(EditorLayoutMode::TOP_GROUP.len(), 4);
        assert_eq!(state.active_media_tab, MediaMainTab::Media);
        assert_eq!(state.selected_tree_child, MediaTreeChild::Media);
        assert!(state.is_group_expanded(MediaTreeGroup::Import));
        assert!(!state.is_group_expanded(MediaTreeGroup::Yours));
        assert!(!state.is_group_expanded(MediaTreeGroup::Generate));
        assert!(MediaTreeGroup::Generate.has_ai_badge());
        assert_eq!(state.details.name, "1211");
        assert!(state.details.full_path().ends_with("/1211"));
        assert_eq!(state.details.imported_media, "Stay in original location");
        assert_eq!(state.details.arrange_layers_label(), "Turned on");
        assert_eq!(state.details.proxy_label(), "Turned off");
        assert_eq!(state.details.aspect_ratio, "Original");
        assert_eq!(state.details.resolution, "Adapted");
        assert_eq!(state.credits_balance, 500);
        assert_eq!(state.player_title, "Player-Timeline 01");
        assert!(state.timeline.main_track_magnet);
        assert!(state.timeline.auto_snapping);
        assert!(state.timeline.linkage);
        assert!(!state.timeline.preview_axis);
        assert_eq!(
            TimelineSelectTool::ALL.map(TimelineSelectTool::shortcut),
            ["A", "B", "[", "]"]
        );
    }

    #[test]
    fn rename_project_sanitizes_invalid_filename_chars() {
        let mut state = EditorWorkspaceState::new_project("1211", "C:/Drafts");
        assert!(state.rename_project("..My/Video:Edit*01"));
        assert_eq!(state.details.name, "MyVideoEdit01");
        assert_eq!(state.details.full_path(), "C:/Drafts/MyVideoEdit01");
        assert!(!state.rename_project("///..."));
        assert_eq!(state.details.name, "MyVideoEdit01");
    }

    #[test]
    fn toggle_group_and_zoom_clamp_cleanly() {
        let mut state = EditorWorkspaceState::new_project("1211", "C:/Drafts");
        assert!(!state.is_group_expanded(MediaTreeGroup::Generate));
        state.toggle_group(MediaTreeGroup::Generate);
        assert!(state.is_group_expanded(MediaTreeGroup::Generate));

        for _ in 0..20 {
            state.timeline.zoom_in();
        }
        assert!((state.timeline.zoom_level - 1.0).abs() < 1e-5);
        for _ in 0..20 {
            state.timeline.zoom_out();
        }
        assert!((state.timeline.zoom_level - 0.0).abs() < 1e-5);
        state.timeline.zoom_fit();
        assert!((state.timeline.zoom_level - 0.35).abs() < 1e-5);
    }

    #[test]
    fn editor_window_size_matches_main_window_qml_rule() {
        // 1920x1032 work area -> exact CapCut minimum initial editor footprint 1268x650
        assert_eq!(
            EditorLayoutMetrics::window_size_for_work_area(1920.0, 1032.0),
            (1268.0, 650.0)
        );
        // Compact 1366x728 work area -> still fits 1268x650 cleanly
        assert_eq!(
            EditorLayoutMetrics::window_size_for_work_area(1366.0, 728.0),
            (1268.0, 650.0)
        );
        // Smaller display -> clamps gracefully inside work area
        assert_eq!(
            EditorLayoutMetrics::window_size_for_work_area(1200.0, 640.0),
            (1176.0, 616.0)
        );
    }

    #[test]
    fn imported_media_formats_duration_and_timecode_cleanly() {
        let mut state = EditorWorkspaceState::new_project("1211", "C:/Drafts");
        let id = state.add_imported_media(
            "C:/Downloads/demo.mp4".to_owned(),
            "demo.mp4".to_owned(),
            MediaAssetKind::Video,
            13.78,
            1080,
            1920,
            30.0,
            "21:12:17".to_owned(),
        );
        let item = state.selected_media().expect("selected media exists");
        assert_eq!(item.id, id);
        assert_eq!(item.format_card_duration(), "00:14");
        assert_eq!(ImportedMediaAsset::format_timecode(item.duration_secs, item.fps), "00:00:13:23");
        assert_eq!(item.kind.preview_header_label(), "Previewing — video");
        assert_eq!(state.auto_saved_time.as_deref(), Some("21:12:17"));
    }

    #[test]
    fn adding_splitting_deleting_and_undoing_timeline_clips_works() {
        let mut state = EditorWorkspaceState::new_project("1211", "C:/Drafts");
        let media_id = state.add_imported_media(
            "C:/Downloads/demo.mp4".to_owned(),
            "demo.mp4".to_owned(),
            MediaAssetKind::Video,
            14.0,
            1080,
            1920,
            30.0,
            "23:04:43".to_owned(),
        );
        assert!(!state.is_media_added_to_timeline(media_id));

        let clip_id = state
            .add_media_to_timeline(media_id, 0.0, 1.0, "23:05:03".to_owned())
            .expect("clip dropped onto timeline");
        assert!(state.is_media_added_to_timeline(media_id));
        assert_eq!(state.selected_media_id, None);
        assert_eq!(state.selected_timeline_clip_id, Some(clip_id));
        assert!((state.timeline_duration_secs() - 14.0).abs() < 1e-6);

        // Mutate transform & verify reset restores identity.
        {
            let clip = state.selected_timeline_clip_mut().unwrap();
            clip.transform.scale_x = 150.0;
            clip.transform.pos_x = 42.0;
            clip.transform.rotate_deg = 15.0;
            clip.transform.reset();
            assert_eq!(clip.transform, VideoTransform::default());
        }

        // Split at 5.0s -> 2 clips totaling 14.0s.
        state.timeline_playhead_secs = 5.0;
        assert!(state.split_selected_timeline_clip());
        assert_eq!(state.timeline_clips.len(), 2);
        assert!((state.timeline_duration_secs() - 14.0).abs() < 1e-6);

        // Delete right half, then undo & redo cleanly.
        assert!(state.delete_selected_timeline_clip());
        assert_eq!(state.timeline_clips.len(), 1);
        assert!(state.undo_timeline());
        assert_eq!(state.timeline_clips.len(), 2);
        assert!(state.redo_timeline());
        assert_eq!(state.timeline_clips.len(), 1);

        // Track height / waveform presets & edge trimming clamp cleanly within source bounds.
        assert_eq!(TrackHeightMode::Short.clip_height_px(), 50.0);
        assert_eq!(TrackHeightMode::Default.clip_height_px(), 74.0);
        assert_eq!(TrackHeightMode::Tall.clip_height_px(), 102.0);
        assert_eq!(AudioWaveformSize::Pct30.waveform_height_px(74.0, 17.0), 16.0);
        assert_eq!(AudioWaveformSize::Pct100.waveform_height_px(74.0, 17.0), 57.0);
        let rem_id = state.timeline_clips[0].id;
        let orig_dur = state.timeline_clips[0].duration_secs();
        assert!(state.trim_timeline_clip(rem_id, false, -2.0));
        assert!((state.timeline_clips[0].duration_secs() - (orig_dur - 2.0)).abs() < 1e-4);
    }

    #[test]
    fn overlay_video_tracks_stack_composite_and_prune_cleanly() {
        let mut state = EditorWorkspaceState::new_project("1212", "C:/Drafts");
        let m1 = state.add_imported_media(
            "C:/Downloads/base.mp4".to_owned(),
            "base.mp4".to_owned(),
            MediaAssetKind::Video,
            20.0,
            1920,
            1080,
            30.0,
            "21:00:00".to_owned(),
        );
        let m2 = state.add_imported_media(
            "C:/Downloads/overlay.mp4".to_owned(),
            "overlay.mp4".to_owned(),
            MediaAssetKind::Video,
            10.0,
            1920,
            1080,
            30.0,
            "21:00:01".to_owned(),
        );
        let base_id = state
            .add_media_to_timeline(m1, 0.0, 1.0, "21:00:02".to_owned())
            .unwrap();
        assert_eq!(state.overlay_track_count(), 0);

        // Drop overlay above main track at 2.0s -> creates overlay track 1.
        let ov_id = state
            .add_media_to_timeline_on_track(m2, 0.0, 1.0, 1, 2.0, true, "21:00:03".to_owned())
            .unwrap();
        assert_eq!(state.overlay_track_count(), 1);
        assert_eq!(state.selected_timeline_clip_id, Some(ov_id));
        assert!((state.main_track_duration_secs() - 20.0).abs() < 1e-6);
        assert!((state.timeline_duration_secs() - 20.0).abs() < 1e-6);

        // Topmost visible track wins at 5.0s; hiding overlay track falls back to main track.
        assert_eq!(state.active_timeline_clip_at(5.0).unwrap().0.id, ov_id);
        state.toggle_track_hidden(1);
        assert_eq!(state.active_timeline_clip_at(5.0).unwrap().0.id, base_id);
        state.toggle_track_hidden(1);

        // Deleting the only overlay clip prunes the empty overlay track without moving base clip.
        state.selected_timeline_clip_id = Some(ov_id);
        assert!(state.delete_selected_timeline_clip());
        assert_eq!(state.overlay_track_count(), 0);
        assert_eq!(state.timeline_clips.len(), 1);
        assert_eq!(state.timeline_clips[0].id, base_id);
        assert!((state.timeline_clips[0].start_secs - 0.0).abs() < 1e-6);

        // Undo restores the overlay track cleanly.
        assert!(state.undo_timeline());
        assert_eq!(state.overlay_track_count(), 1);
        assert_eq!(state.timeline_clips.len(), 2);

        // Moving an existing overlay clip horizontally updates its start_secs cleanly without shifting main track.
        assert!(state.move_timeline_clip(ov_id, 1, 13.0, false));
        let moved = state.timeline_clips.iter().find(|c| c.id == ov_id).unwrap();
        assert_eq!(moved.track_index, 1);
        assert!((moved.start_secs - 13.0).abs() < 1e-6);
        assert!((state.timeline_duration_secs() - 23.0).abs() < 1e-6);
        assert!((state.main_track_duration_secs() - 20.0).abs() < 1e-6);

        // Dragging it back to 0.0s works cleanly.
        assert!(state.move_timeline_clip(ov_id, 1, 0.0, false));
        state.finish_clip_move_cleanup();
        let back = state.timeline_clips.iter().find(|c| c.id == ov_id).unwrap();
        assert!((back.start_secs - 0.0).abs() < 1e-6);
        assert_eq!(state.overlay_track_count(), 1);
    }
}
