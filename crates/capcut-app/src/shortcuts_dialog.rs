//! CapCut Desktop 10.0-matched `Shortcuts` modal dialog (`GeneralBiz/help_dialog/HelpDialog.qml`).
//!
//! Renders all 4 categories (`Timeline`, `Player`, `Basic`, `Other`), 5 independent keymap
//! presets (`Shortcut 1`..`Shortcut 5`), dynamic container heights (`500 / 192 / 392 / 72 px`),
//! crisp `#E5E5E5` keycap pills and SVG icons, interactive hover/focus borders, clear button,
//! live shortcut capture, conflict replacement, and `Reset` / `Save` / `Cancel` actions.

use std::collections::HashSet;

use capcut_core::editor::EditorPalette;
use eframe::egui::{self, Color32, CornerRadius, CursorIcon, Key, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};
use crate::editor::{paint_instant_lv_tooltip, paint_lv_menu_surface, EditorUiState};
use crate::editor_icons::EditorIconTextures;

/// Tab categories matching `HelpDialog.qml` (`pc_timeline`, `player`, `base`, `others_pc`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ShortcutTab {
    #[default]
    Timeline = 0,
    Player = 1,
    Basic = 2,
    Other = 3,
}

impl ShortcutTab {
    pub const ALL: [Self; 4] = [Self::Timeline, Self::Player, Self::Basic, Self::Other];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Timeline => "Timeline",
            Self::Player => "Player",
            Self::Basic => "Basic",
            Self::Other => "Other",
        }
    }
}

/// How an individual shortcut row may be modified in CapCut (`ShortcutItemDelegate.qml`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutEditMode {
    /// Standard keyboard shortcut (`Ctrl/Shift/Alt + Key` or bare `Key`).
    Keyboard,
    /// Modifier prefix attached to wheel or mouse click (`Ctrl+Scroll`, `Shift+LeftMouse`).
    ModifierOnly,
    /// Fixed gesture/hold hint (`Cancel player alignment`: `Long press Ctrl`, `Up/Down`: `Scroll`).
    ReadOnly,
}

/// Static definition of a shortcut row in the CapCut catalog.
#[derive(Debug, Clone, Copy)]
pub struct ShortcutSpec {
    pub id: &'static str,
    pub tab: ShortcutTab,
    pub label: &'static str,
    pub default_keys: &'static [&'static str],
    pub edit_mode: ShortcutEditMode,
}

/// One preset slot (`Shortcut 1`..`Shortcut 5`) mapping shortcut IDs to key token sequences.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortcutPresetMap {
    pub bindings: Vec<(&'static str, Vec<String>)>,
}

impl ShortcutPresetMap {
    #[must_use]
    pub fn default_preset() -> Self {
        let bindings = SHORTCUT_CATALOG
            .iter()
            .map(|spec| {
                (
                    spec.id,
                    spec.default_keys.iter().map(|s| (*s).to_owned()).collect(),
                )
            })
            .collect();
        Self { bindings }
    }

    #[must_use]
    pub fn get(&self, id: &str) -> &[String] {
        self.bindings
            .iter()
            .find(|(k, _)| *k == id)
            .map_or(&[], |(_, v)| v.as_slice())
    }

    pub fn set(&mut self, id: &'static str, keys: Vec<String>) {
        if let Some((_, existing)) = self.bindings.iter_mut().find(|(k, _)| *k == id) {
            *existing = keys;
        }
    }
}

/// Persistent + active editing state for the `Shortcuts` dialog.
#[derive(Debug, Clone)]
pub struct ShortcutsState {
    pub active_preset: usize,
    pub saved_presets: [ShortcutPresetMap; 5],
}

impl Default for ShortcutsState {
    fn default() -> Self {
        Self {
            active_preset: 0,
            saved_presets: std::array::from_fn(|_| ShortcutPresetMap::default_preset()),
        }
    }
}

/// Open modal draft state created when `Shortcuts` dialog opens and discarded on `Cancel`.
#[derive(Debug, Clone)]
pub struct ShortcutsDialogDraft {
    pub tab: ShortcutTab,
    pub active_preset: usize,
    pub draft_presets: [ShortcutPresetMap; 5],
    pub dirty: bool,
    pub preset_menu_open: bool,
    pub editing_id: Option<&'static str>,
    pub scroll_y: f32,
    pub conflict_toast: Option<(String, f64)>,
}

impl ShortcutsDialogDraft {
    #[must_use]
    pub fn from_state(state: &ShortcutsState) -> Self {
        Self {
            tab: ShortcutTab::Timeline,
            active_preset: state.active_preset.min(4),
            draft_presets: state.saved_presets.clone(),
            dirty: false,
            preset_menu_open: false,
            editing_id: None,
            scroll_y: 0.0,
            conflict_toast: None,
        }
    }

    #[must_use]
    pub fn current_map(&self) -> &ShortcutPresetMap {
        &self.draft_presets[self.active_preset.min(4)]
    }

    pub fn current_map_mut(&mut self) -> &mut ShortcutPresetMap {
        &mut self.draft_presets[self.active_preset.min(4)]
    }

    pub fn select_preset(&mut self, preset_idx: usize) {
        let next = preset_idx.min(4);
        if next != self.active_preset {
            self.active_preset = next;
            self.editing_id = None;
            self.dirty = true;
        }
        self.preset_menu_open = false;
    }

    pub fn clear_shortcut(&mut self, id: &'static str) {
        if let Some(spec) = SHORTCUT_CATALOG.iter().find(|s| s.id == id) {
            if spec.edit_mode == ShortcutEditMode::ReadOnly {
                return;
            }
        }
        if !self.current_map().get(id).is_empty() {
            self.current_map_mut().set(id, Vec::new());
            self.dirty = true;
        }
        self.editing_id = None;
    }

    /// Assigns `new_keys` to `id`, clearing any conflicting binding in the same preset.
    pub fn assign_shortcut(&mut self, id: &'static str, new_keys: Vec<String>) -> Option<&'static str> {
        let mut cleared_label = None;
        if !new_keys.is_empty() {
            let existing_ids: Vec<&'static str> = self
                .current_map()
                .bindings
                .iter()
                .filter(|(other_id, keys)| *other_id != id && *keys == new_keys)
                .map(|(other_id, _)| *other_id)
                .collect();
            for other_id in existing_ids {
                if let Some(spec) = SHORTCUT_CATALOG.iter().find(|s| s.id == other_id) {
                    cleared_label = Some(spec.label);
                }
                self.current_map_mut().set(other_id, Vec::new());
            }
        }
        if self.current_map().get(id) != new_keys.as_slice() {
            self.current_map_mut().set(id, new_keys);
            self.dirty = true;
        }
        self.editing_id = None;
        cleared_label
    }

    pub fn reset_active_preset(&mut self) {
        let defaults = ShortcutPresetMap::default_preset();
        if self.current_map() != &defaults {
            *self.current_map_mut() = defaults;
            self.dirty = true;
        }
        self.editing_id = None;
    }

    #[must_use]
    pub fn find_duplicates_in_tab(&self, tab: ShortcutTab) -> HashSet<&'static str> {
        let map = self.current_map();
        let tab_items: Vec<&ShortcutSpec> = SHORTCUT_CATALOG
            .iter()
            .filter(|s| s.tab == tab)
            .collect();
        let mut dupes = HashSet::new();
        for (i, a) in tab_items.iter().enumerate() {
            let ka = map.get(a.id);
            if ka.is_empty() {
                continue;
            }
            for b in tab_items.iter().skip(i + 1) {
                if ka == map.get(b.id) {
                    dupes.insert(a.id);
                    dupes.insert(b.id);
                }
            }
        }
        dupes
    }
}

/// Complete CapCut Desktop 10.0.0.4298 shortcut catalog (`82 + 8 + 18 + 1 = 109` items).
/// Ordered sequentially per column (`FlowTopToBottom` 2-column grid matching the 9 screenshots).
pub const SHORTCUT_CATALOG: &[ShortcutSpec] = &[
    // --- Timeline Left Column (0..41) ---
    ShortcutSpec { id: "tl_split", tab: ShortcutTab::Timeline, label: "Split", default_keys: &["C"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_split_all", tab: ShortcutTab::Timeline, label: "Split all", default_keys: &["Ctrl", "Shift", "B"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_select_mode", tab: ShortcutTab::Timeline, label: "Select mode", default_keys: &["A"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_split_mode", tab: ShortcutTab::Timeline, label: "Split mode", default_keys: &["B"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_select_leftward", tab: ShortcutTab::Timeline, label: "Select leftward", default_keys: &["["], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_select_rightward", tab: ShortcutTab::Timeline, label: "Select rightward", default_keys: &["]"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_main_magnet", tab: ShortcutTab::Timeline, label: "Main track magnet", default_keys: &["P"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_auto_snapping", tab: ShortcutTab::Timeline, label: "Auto snapping", default_keys: &["N"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_linkage", tab: ShortcutTab::Timeline, label: "Linkage switch", default_keys: &["~"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_preview_axis", tab: ShortcutTab::Timeline, label: "Preview axis switch", default_keys: &["S"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_zoom_in", tab: ShortcutTab::Timeline, label: "Zoom in", default_keys: &["Ctrl", "+"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_zoom_out", tab: ShortcutTab::Timeline, label: "Zoom out", default_keys: &["Ctrl", "-"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_zoom_scroll", tab: ShortcutTab::Timeline, label: "Zoom in/Zoom out", default_keys: &["Ctrl", "Scroll"], edit_mode: ShortcutEditMode::ModifierOnly },
    ShortcutSpec { id: "tl_up_down", tab: ShortcutTab::Timeline, label: "Up/Down", default_keys: &["Scroll"], edit_mode: ShortcutEditMode::ReadOnly },
    ShortcutSpec { id: "tl_left_right", tab: ShortcutTab::Timeline, label: "Left/Right", default_keys: &["Alt", "Scroll"], edit_mode: ShortcutEditMode::ModifierOnly },
    ShortcutSpec { id: "tl_activate_clip", tab: ShortcutTab::Timeline, label: "Activate/Deactivate clip", default_keys: &["V"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_extract_audio", tab: ShortcutTab::Timeline, label: "Extract/Restore audio", default_keys: &["Ctrl", "Shift", "S"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_add_marker", tab: ShortcutTab::Timeline, label: "Add marker", default_keys: &["M"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_add_marker_color", tab: ShortcutTab::Timeline, label: "Add marker with new color", default_keys: &["Alt", "M"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_next_marker", tab: ShortcutTab::Timeline, label: "Go to next marker", default_keys: &["Shift", "M"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_prev_marker", tab: ShortcutTab::Timeline, label: "Go to previous marker", default_keys: &["Alt", "Shift", "M"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_prev_frame", tab: ShortcutTab::Timeline, label: "Previous frame", default_keys: &["Left"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_next_frame", tab: ShortcutTab::Timeline, label: "Next frame", default_keys: &["Right"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_first_frame", tab: ShortcutTab::Timeline, label: "Locate to first frame", default_keys: &["Home"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_last_frame", tab: ShortcutTab::Timeline, label: "Locate to last frame", default_keys: &["End"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_last_cut", tab: ShortcutTab::Timeline, label: "Last cut point", default_keys: &["Up"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_next_cut", tab: ShortcutTab::Timeline, label: "Next cut point", default_keys: &["Down"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_in_point", tab: ShortcutTab::Timeline, label: "In point", default_keys: &["I"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_out_point", tab: ShortcutTab::Timeline, label: "Out point", default_keys: &["O"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_select_by_clip", tab: ShortcutTab::Timeline, label: "Select by clip", default_keys: &["Shift", "X"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_deselect", tab: ShortcutTab::Timeline, label: "Deselect", default_keys: &["Alt", "X"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_group", tab: ShortcutTab::Timeline, label: "Group", default_keys: &["Ctrl", "G"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_ungroup", tab: ShortcutTab::Timeline, label: "Ungroup", default_keys: &["Ctrl", "Shift", "G"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_speed_panel", tab: ShortcutTab::Timeline, label: "Show speed panel", default_keys: &["Ctrl", "R"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_curve_speed", tab: ShortcutTab::Timeline, label: "Curve speed", default_keys: &["Shift", "B"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_create_compound", tab: ShortcutTab::Timeline, label: "Create compound clip (subproject)", default_keys: &["Alt", "G"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_undo_compound", tab: ShortcutTab::Timeline, label: "Undo compound clip (subproject)", default_keys: &["Alt", "Shift", "G"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_vol_up", tab: ShortcutTab::Timeline, label: "Volume +0.1dB", default_keys: &["Ctrl", "."], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_vol_down", tab: ShortcutTab::Timeline, label: "Volume -0.1dB", default_keys: &["Ctrl", ","], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_in", tab: ShortcutTab::Timeline, label: "In", default_keys: &["Shift", "Enter"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_shuttle_left", tab: ShortcutTab::Timeline, label: "Shuttle left", default_keys: &["J"], edit_mode: ShortcutEditMode::Keyboard },

    // --- Timeline Right Column (41..82) ---
    ShortcutSpec { id: "tl_shuttle_stop", tab: ShortcutTab::Timeline, label: "Shuttle stop", default_keys: &["K"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_shuttle_right", tab: ShortcutTab::Timeline, label: "Shuttle right", default_keys: &["L"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_delete_left", tab: ShortcutTab::Timeline, label: "Delete left", default_keys: &["Q"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_delete_right", tab: ShortcutTab::Timeline, label: "Delete right", default_keys: &["W"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_kf_panel", tab: ShortcutTab::Timeline, label: "Show/Hide keyframe panel", default_keys: &["Alt", "K"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_add_kf_panel", tab: ShortcutTab::Timeline, label: "Add keyframe on keyframe panel", default_keys: &["Shift", "LeftMouse"], edit_mode: ShortcutEditMode::ModifierOnly },
    ShortcutSpec { id: "tl_add_kf", tab: ShortcutTab::Timeline, label: "Add keyframe", default_keys: &["Shift", "Alt", "K"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_ease_in", tab: ShortcutTab::Timeline, label: "Ease in", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_ease_out", tab: ShortcutTab::Timeline, label: "Ease out", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_easing", tab: ShortcutTab::Timeline, label: "Easing", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_linear", tab: ShortcutTab::Timeline, label: "Linear", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_adjust_props", tab: ShortcutTab::Timeline, label: "Adjust properties", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_step_fwd_many", tab: ShortcutTab::Timeline, label: "Step forward many frames", default_keys: &["Shift", "Left"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_step_back_many", tab: ShortcutTab::Timeline, label: "Step back many frames", default_keys: &["Shift", "Right"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_zoom_fit", tab: ShortcutTab::Timeline, label: "Zoom to fit timeline", default_keys: &["Shift", "Z"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_freeze", tab: ShortcutTab::Timeline, label: "Freeze", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_reverse", tab: ShortcutTab::Timeline, label: "Reverse", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_mirror", tab: ShortcutTab::Timeline, label: "Mirror", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_rotate", tab: ShortcutTab::Timeline, label: "Rotate", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_crop", tab: ShortcutTab::Timeline, label: "Crop", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_trim", tab: ShortcutTab::Timeline, label: "Trim clip", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_captions", tab: ShortcutTab::Timeline, label: "Generate captions", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_dont_isolate", tab: ShortcutTab::Timeline, label: "Don't isolate voice", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_keep_vocal", tab: ShortcutTab::Timeline, label: "Keep vocal", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_remove_vocal", tab: ShortcutTab::Timeline, label: "Remove vocal", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_sync_av", tab: ShortcutTab::Timeline, label: "Sync video and audio", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_transcript", tab: ShortcutTab::Timeline, label: "Transcript", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_open_file", tab: ShortcutTab::Timeline, label: "Open file location", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_link_media", tab: ShortcutTab::Timeline, label: "Link to media", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_separate", tab: ShortcutTab::Timeline, label: "Separate", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_split_scenes", tab: ShortcutTab::Timeline, label: "Split scenes", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_replace_clip", tab: ShortcutTab::Timeline, label: "Replace clip", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_img_to_video", tab: ShortcutTab::Timeline, label: "Image to video", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_export_clips", tab: ShortcutTab::Timeline, label: "Export selected clips", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_live_photo", tab: ShortcutTab::Timeline, label: "Apply as a LIVE photo", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_multicam", tab: ShortcutTab::Timeline, label: "Create multi-camera clip", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_save_preset", tab: ShortcutTab::Timeline, label: "Save preset", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_preprocess_compound", tab: ShortcutTab::Timeline, label: "Pre-process compound clip (subproject)", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_clear_beats", tab: ShortcutTab::Timeline, label: "Clear beats", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_voiceover", tab: ShortcutTab::Timeline, label: "Voiceover", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_record_screen", tab: ShortcutTab::Timeline, label: "Record screen", default_keys: &["Ctrl", "Alt", "P"], edit_mode: ShortcutEditMode::Keyboard },

    // --- Player Tab (8 items = 4 left + 4 right) ---
    ShortcutSpec { id: "pl_play_pause", tab: ShortcutTab::Player, label: "Play/Pause", default_keys: &["Space"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "pl_fullscreen", tab: ShortcutTab::Player, label: "Enter/Exit full screen", default_keys: &["Ctrl", "Shift", "F"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "pl_cancel_align", tab: ShortcutTab::Player, label: "Cancel player alignment", default_keys: &["Long press Ctrl"], edit_mode: ShortcutEditMode::ReadOnly },
    ShortcutSpec { id: "pl_zoom_in", tab: ShortcutTab::Player, label: "Zoom in player", default_keys: &["Alt", "Shift", "+"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "pl_zoom_out", tab: ShortcutTab::Player, label: "Zoom out player", default_keys: &["Alt", "Shift", "-"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "pl_zoom_fit", tab: ShortcutTab::Player, label: "Zoom to fit player", default_keys: &["Alt", "Shift", "Z"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "pl_rulers", tab: ShortcutTab::Player, label: "Show/hide rulers", default_keys: &["Ctrl", "Alt", "R"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "pl_guides", tab: ShortcutTab::Player, label: "Show/hide guides", default_keys: &["Ctrl", ";"], edit_mode: ShortcutEditMode::Keyboard },

    // --- Basic Tab (18 items = 9 left + 9 right) ---
    ShortcutSpec { id: "ba_copy", tab: ShortcutTab::Basic, label: "Copy", default_keys: &["Ctrl", "C"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_cut", tab: ShortcutTab::Basic, label: "Cut", default_keys: &["Ctrl", "X"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_paste", tab: ShortcutTab::Basic, label: "Paste", default_keys: &["Ctrl", "V"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_copy_attr", tab: ShortcutTab::Basic, label: "Copy attributes", default_keys: &["Ctrl", "Shift", "C"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_paste_attr", tab: ShortcutTab::Basic, label: "Paste attributes", default_keys: &["Ctrl", "Shift", "V"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_delete", tab: ShortcutTab::Basic, label: "Delete", default_keys: &["D"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_undo", tab: ShortcutTab::Basic, label: "Undo", default_keys: &["Ctrl", "Z"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_reset", tab: ShortcutTab::Basic, label: "Reset", default_keys: &["Ctrl", "Shift", "Z"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_import_media", tab: ShortcutTab::Basic, label: "Import media", default_keys: &["Ctrl", "I"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_export_still", tab: ShortcutTab::Basic, label: "Export still frames", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_export", tab: ShortcutTab::Basic, label: "Export", default_keys: &["Ctrl", "E"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_new_project", tab: ShortcutTab::Basic, label: "New project", default_keys: &["Ctrl", "N"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_switch_panel", tab: ShortcutTab::Basic, label: "Switch material panel", default_keys: &["Tab"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_dictate", tab: ShortcutTab::Basic, label: "Dictate", default_keys: &["Ctrl", "D"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_back_to_edit", tab: ShortcutTab::Basic, label: "Back to edit", default_keys: &["Ctrl", "Alt", "Q"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_quit", tab: ShortcutTab::Basic, label: "Quit", default_keys: &["Ctrl", "Q"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_full_screen", tab: ShortcutTab::Basic, label: "Full screen", default_keys: &["Ctrl", "F"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_exit_full_screen", tab: ShortcutTab::Basic, label: "Exit full screen", default_keys: &["Esc"], edit_mode: ShortcutEditMode::Keyboard },

    // --- Other Tab (1 item) ---
    ShortcutSpec { id: "ot_resize_text_center", tab: ShortcutTab::Other, label: "Resize the text box from the center", default_keys: &["Alt", "LeftMouse"], edit_mode: ShortcutEditMode::ModifierOnly },
];

/// Exact pixel metrics derived from CapCut `HelpDialog.qml` + SubViews + PNG measurements.
#[derive(Debug, Clone, Copy)]
pub struct ShortcutsDialogLayout {
    pub dialog_rect: Rect,
    pub titlebar_rect: Rect,
    pub close_rect: Rect,
    pub tabbar_rect: Rect,
    pub tab_rects: [Rect; 4],
    pub combo_rect: Rect,
    pub container_rect: Rect,
    pub viewport_rect: Rect,
    pub divider_rect: Rect,
    pub row_count: usize,
    pub total_content_h: f32,
    pub needs_scrollbar: bool,
    pub scroll_track_rect: Rect,
    pub reset_rect: Rect,
    pub save_rect: Rect,
    pub cancel_rect: Rect,
}

impl ShortcutsDialogLayout {
    pub const DIALOG_WIDTH: f32 = 720.0;
    pub const TITLEBAR_HEIGHT: f32 = 36.0;
    pub const OUTER_MARGIN: f32 = 16.0;
    pub const SECTION_GAP: f32 = 16.0;
    pub const TABBAR_HEIGHT: f32 = 24.0;
    pub const TAB_WIDTH: f32 = 70.0;
    pub const COMBO_WIDTH: f32 = 146.0;
    pub const LIST_PADDING_Y: f32 = 16.0;
    pub const CELL_HEIGHT: f32 = 40.0;
    pub const MAX_CONTAINER_HEIGHT: f32 = 500.0;
    pub const FOOTER_HEIGHT: f32 = 22.0;
    pub const FOOTER_BTN_WIDTH: f32 = 72.0;
    pub const FOOTER_BTN_GAP: f32 = 8.0;
    pub const KEYBOX_HEIGHT: f32 = 30.0;
    pub const KEYBOX_INPUT_WIDTH: f32 = 110.0;
    pub const CLEAR_GUTTER_WIDTH: f32 = 24.0;
    pub const CELL_RIGHT_PAD: f32 = 11.0;
}

/// Computes the CapCut-identical `Shortcuts` dialog geometry centered within `window_rect`.
#[must_use]
pub fn compute_shortcuts_dialog_layout(window_rect: Rect, tab: ShortcutTab) -> ShortcutsDialogLayout {
    let item_count = SHORTCUT_CATALOG.iter().filter(|s| s.tab == tab).count();
    let row_count = item_count.div_ceil(2).max(1);
    let total_content_h = (row_count as f32) * ShortcutsDialogLayout::CELL_HEIGHT;
    let container_h = (total_content_h + ShortcutsDialogLayout::LIST_PADDING_Y * 2.0)
        .min(ShortcutsDialogLayout::MAX_CONTAINER_HEIGHT);
    let overhead_h = ShortcutsDialogLayout::TITLEBAR_HEIGHT
        + ShortcutsDialogLayout::SECTION_GAP
        + ShortcutsDialogLayout::TABBAR_HEIGHT
        + ShortcutsDialogLayout::SECTION_GAP
        + ShortcutsDialogLayout::SECTION_GAP
        + ShortcutsDialogLayout::FOOTER_HEIGHT
        + ShortcutsDialogLayout::OUTER_MARGIN; // 36+16+24+16+16+22+16 = 146
    let dlg_w = ShortcutsDialogLayout::DIALOG_WIDTH;
    let dlg_h = overhead_h + container_h;

    let dlg_pos = Pos2::new(
        (window_rect.center().x - dlg_w * 0.5).round(),
        (window_rect.center().y - dlg_h * 0.5).round(),
    );
    let dialog_rect = Rect::from_min_size(dlg_pos, Vec2::new(dlg_w, dlg_h));
    let titlebar_rect = Rect::from_min_size(
        dialog_rect.min,
        Vec2::new(dlg_w, ShortcutsDialogLayout::TITLEBAR_HEIGHT),
    );
    let close_rect = Rect::from_min_size(
        Pos2::new(dialog_rect.max.x - 16.0 - 16.0, titlebar_rect.center().y - 11.0),
        Vec2::splat(22.0),
    );

    let controls_y = dialog_rect.min.y
        + ShortcutsDialogLayout::TITLEBAR_HEIGHT
        + ShortcutsDialogLayout::SECTION_GAP;
    let tab_w = ShortcutsDialogLayout::TAB_WIDTH;
    let tabbar_rect = Rect::from_min_size(
        Pos2::new(dialog_rect.min.x + ShortcutsDialogLayout::OUTER_MARGIN, controls_y),
        Vec2::new(tab_w * 4.0, ShortcutsDialogLayout::TABBAR_HEIGHT),
    );
    let tab_rects = std::array::from_fn(|idx| {
        Rect::from_min_size(
            Pos2::new(tabbar_rect.min.x + (idx as f32) * tab_w, controls_y),
            Vec2::new(tab_w, ShortcutsDialogLayout::TABBAR_HEIGHT),
        )
    });
    let combo_rect = Rect::from_min_size(
        Pos2::new(
            dialog_rect.max.x - ShortcutsDialogLayout::OUTER_MARGIN - ShortcutsDialogLayout::COMBO_WIDTH,
            controls_y,
        ),
        Vec2::new(ShortcutsDialogLayout::COMBO_WIDTH, ShortcutsDialogLayout::TABBAR_HEIGHT),
    );

    let container_y = controls_y + ShortcutsDialogLayout::TABBAR_HEIGHT + ShortcutsDialogLayout::SECTION_GAP;
    let container_w = dlg_w - ShortcutsDialogLayout::OUTER_MARGIN * 2.0; // 688
    let container_rect = Rect::from_min_size(
        Pos2::new(dialog_rect.min.x + ShortcutsDialogLayout::OUTER_MARGIN, container_y),
        Vec2::new(container_w, container_h),
    );
    let viewport_rect = Rect::from_min_max(
        Pos2::new(container_rect.min.x, container_rect.min.y + ShortcutsDialogLayout::LIST_PADDING_Y),
        Pos2::new(container_rect.max.x, container_rect.max.y - ShortcutsDialogLayout::LIST_PADDING_Y),
    );
    let divider_rect = Rect::from_min_max(
        Pos2::new((container_rect.center().x - 1.0).round(), viewport_rect.min.y),
        Pos2::new((container_rect.center().x - 1.0).round() + 1.0, viewport_rect.max.y),
    );
    let needs_scrollbar = total_content_h > viewport_rect.height() + 0.5;
    let scroll_track_rect = Rect::from_min_max(
        Pos2::new(container_rect.max.x - 8.0, viewport_rect.min.y),
        Pos2::new(container_rect.max.x - 2.0, viewport_rect.max.y),
    );

    let footer_y = container_rect.max.y + ShortcutsDialogLayout::SECTION_GAP;
    let btn_w = ShortcutsDialogLayout::FOOTER_BTN_WIDTH;
    let btn_h = ShortcutsDialogLayout::FOOTER_HEIGHT;
    let reset_rect = Rect::from_min_size(
        Pos2::new(dialog_rect.min.x + ShortcutsDialogLayout::OUTER_MARGIN, footer_y),
        Vec2::new(btn_w, btn_h),
    );
    let cancel_rect = Rect::from_min_size(
        Pos2::new(dialog_rect.max.x - ShortcutsDialogLayout::OUTER_MARGIN - btn_w, footer_y),
        Vec2::new(btn_w, btn_h),
    );
    let save_rect = Rect::from_min_size(
        Pos2::new(
            cancel_rect.min.x - ShortcutsDialogLayout::FOOTER_BTN_GAP - btn_w,
            footer_y,
        ),
        Vec2::new(btn_w, btn_h),
    );

    ShortcutsDialogLayout {
        dialog_rect,
        titlebar_rect,
        close_rect,
        tabbar_rect,
        tab_rects,
        combo_rect,
        container_rect,
        viewport_rect,
        divider_rect,
        row_count,
        total_content_h,
        needs_scrollbar,
        scroll_track_rect,
        reset_rect,
        save_rect,
        cancel_rect,
    }
}

/// Renders CapCut Desktop's `Shortcuts` modal dialog over the Editor workspace.
pub fn show_shortcuts_dialog(
    ui: &mut egui::Ui,
    window_rect: Rect,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    now: f64,
) {
    let draft = ui_state
        .shortcuts_draft
        .get_or_insert_with(|| ShortcutsDialogDraft::from_state(&ui_state.shortcuts_state));
    let layout = compute_shortcuts_dialog_layout(window_rect, draft.tab);
    let max_scroll = (layout.total_content_h - layout.viewport_rect.height()).max(0.0);
    draft.scroll_y = draft.scroll_y.clamp(0.0, max_scroll);

    // Dark modal mask (`LVWindow.qml`: `darkMaskOpacity: 0.6`).
    egui::Area::new(egui::Id::NULL.with("ed_shortcuts_scrim"))
        .order(egui::Order::Middle)
        .fixed_pos(window_rect.min)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (scrim_rect, _) = ui.allocate_exact_size(window_rect.size(), Sense::click_and_drag());
            ui.painter().rect_filled(
                scrim_rect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(0, 0, 0, 153),
            );
        });

    let mut close_dialog = false;
    let mut save_dialog = false;
    let mut toggle_preset_menu = false;
    let mut hovered_tip: Option<(Pos2, &'static str)> = None;

    // Handle active keyboard shortcut capture or Esc cancellation cleanly before painting rows.
    if let Some(edit_id) = draft.editing_id {
        if let Some(captured) = capture_shortcut_input(ui, edit_id) {
            match captured {
                CapturedShortcut::Cancel => draft.editing_id = None,
                CapturedShortcut::Clear => draft.clear_shortcut(edit_id),
                CapturedShortcut::Assign(keys) => {
                    if let Some(cleared) = draft.assign_shortcut(edit_id, keys) {
                        draft.conflict_toast = Some((
                            format!("Replaced shortcut previously used by \"{cleared}\""),
                            now,
                        ));
                    }
                }
            }
            ui.ctx().request_repaint();
        }
    } else if ui.input(|i| i.key_pressed(Key::Escape)) {
        if draft.preset_menu_open {
            draft.preset_menu_open = false;
        } else {
            close_dialog = true;
        }
    }

    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let dlg_bg = Color32::from_rgb(0x26, 0x26, 0x26);
    let title_bg = Color32::from_rgb(0x30, 0x30, 0x30);
    let list_bg = Color32::from_rgb(0x14, 0x14, 0x14);

    egui::Area::new(egui::Id::NULL.with("ed_shortcuts_dialog"))
        .order(egui::Order::Foreground)
        .fixed_pos(layout.dialog_rect.min)
        .constrain(false)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (dlg_rect, _) =
                ui.allocate_exact_size(layout.dialog_rect.size(), Sense::click_and_drag());

            // Outer drop shadow + `#262626` body + `#2F2F2F` hairline (`LVColor.White0A`).
            let shadow = egui::Shadow {
                offset: [0, 8],
                blur: 28,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(0, 0, 0, 128),
            };
            ui.painter().add(shadow.as_shape(dlg_rect, CornerRadius::same(8)));
            ui.painter().rect_filled(dlg_rect, CornerRadius::same(8), dlg_bg);
            ui.painter().rect_stroke(
                dlg_rect,
                CornerRadius::same(8),
                Stroke::new(1.0, Color32::from_rgb(0x2F, 0x2F, 0x2F)),
                StrokeKind::Inside,
            );

            // Title bar (`36px`, `#303030`, top-rounded `8px`, bottom `1px` black separator).
            ui.painter().rect_filled(
                layout.titlebar_rect,
                CornerRadius { nw: 8, ne: 8, sw: 0, se: 0 },
                title_bg,
            );
            ui.painter().rect_filled(
                Rect::from_min_size(
                    Pos2::new(dlg_rect.min.x, layout.titlebar_rect.max.y - 1.0),
                    Vec2::new(dlg_rect.width(), 1.0),
                ),
                CornerRadius::ZERO,
                Color32::BLACK,
            );
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(dlg_rect.min.x + 16.0, layout.titlebar_rect.center().y.round()),
                "Shortcuts",
                12.0,
                CtWeight::Regular,
                Color32::from_rgb(0xD6, 0xDC, 0xDF),
                title_bg,
            );

            // Close `×` icon (`10×10` crisp strokes inside `22×22` hit target).
            let close_resp =
                ui.interact(layout.close_rect, egui::Id::NULL.with("ed_sc_close"), Sense::click());
            let close_fg = if close_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::WHITE
            } else {
                Color32::from_rgb(0xC7, 0xC7, 0xC7)
            };
            let cx = (dlg_rect.max.x - 18.0).round();
            let cy = layout.titlebar_rect.center().y.round();
            let x_r = 4.5;
            ui.painter().line_segment(
                [Pos2::new(cx - x_r, cy - x_r), Pos2::new(cx + x_r, cy + x_r)],
                Stroke::new(1.25, close_fg),
            );
            ui.painter().line_segment(
                [Pos2::new(cx + x_r, cy - x_r), Pos2::new(cx - x_r, cy + x_r)],
                Stroke::new(1.25, close_fg),
            );
            if close_resp.clicked() {
                close_dialog = true;
            }

            // Tab bar (`Timeline`, `Player`, `Basic`, `Other` — `280×24`, `#1C1C1C`, active `#3B3B3B`).
            let tab_track_bg = Color32::from_rgb(0x1C, 0x1C, 0x1C);
            ui.painter()
                .rect_filled(layout.tabbar_rect, CornerRadius::same(4), tab_track_bg);
            for (idx, tab) in ShortcutTab::ALL.iter().enumerate() {
                let trect = layout.tab_rects[idx];
                let t_resp = ui.interact(trect, egui::Id::NULL.with(("ed_sc_tab", idx)), Sense::click());
                let selected = draft.tab == *tab;
                if t_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                let tbg = if selected {
                    Color32::from_rgb(0x3B, 0x3B, 0x3B)
                } else if t_resp.hovered() {
                    Color32::from_rgb(0x28, 0x28, 0x2A)
                } else {
                    tab_track_bg
                };
                if selected || t_resp.hovered() {
                    ui.painter().rect_filled(trect, CornerRadius::same(4), tbg);
                }
                let tfg = if selected || t_resp.hovered() {
                    Color32::from_rgb(0xF2, 0xF5, 0xF5)
                } else {
                    Color32::from_rgb(0xCA, 0xCB, 0xCA)
                };
                cleartype_text.paint_center_w(
                    ui,
                    trect.center().round(),
                    tab.label(),
                    11.5,
                    if selected { CtWeight::Medium } else { CtWeight::Regular },
                    tfg,
                    tbg,
                );
                if t_resp.clicked() && !selected {
                    draft.tab = *tab;
                    draft.scroll_y = 0.0;
                    draft.editing_id = None;
                }
            }

            // Preset dropdown button (`Shortcut 1`..`Shortcut 5` — `146×24`, `#3B3B3B`, radius `4`).
            let cmb_resp =
                ui.interact(layout.combo_rect, egui::Id::NULL.with("ed_sc_preset_cmb"), Sense::click());
            if cmb_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let cmb_bg = if cmb_resp.hovered() || draft.preset_menu_open {
                Color32::from_rgb(0x46, 0x46, 0x48)
            } else {
                Color32::from_rgb(0x3B, 0x3B, 0x3B)
            };
            ui.painter()
                .rect_filled(layout.combo_rect, CornerRadius::same(4), cmb_bg);
            let preset_label = format!("Shortcut {}", draft.active_preset + 1);
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(layout.combo_rect.min.x + 10.0, layout.combo_rect.center().y.round()),
                &preset_label,
                11.5,
                CtWeight::Regular,
                Color32::from_rgb(0xE0, 0xE0, 0xE0),
                cmb_bg,
            );
            let arrow_tex = if draft.preset_menu_open {
                editor_icons.menu_arrow_up.id()
            } else {
                editor_icons.menu_arrow_down.id()
            };
            ui.painter().image(
                arrow_tex,
                Rect::from_min_size(
                    Pos2::new(layout.combo_rect.max.x - 19.0, (layout.combo_rect.center().y - 4.0).round()),
                    Vec2::new(12.0, 8.0),
                ),
                uv,
                Color32::from_rgb(0xD8, 0xD8, 0xDA),
            );
            if cmb_resp.clicked() {
                toggle_preset_menu = true;
                draft.editing_id = None;
            }

            // Main shortcut list container (`#141414`, radius `6`).
            ui.painter()
                .rect_filled(layout.container_rect, CornerRadius::same(6), list_bg);

            // Vertical center divider (`1px`, `#303030`, aligned to container top+16 .. bottom-16).
            ui.painter().rect_filled(
                layout.divider_rect,
                CornerRadius::ZERO,
                Color32::from_rgb(0x30, 0x30, 0x30),
            );

            // Mouse wheel scroll inside container (`-0.2 * 240 = 48px` per notch matching QML).
            if layout.needs_scrollbar
                && ui.input(|i| {
                    i.pointer
                        .hover_pos()
                        .is_some_and(|p| layout.container_rect.contains(p))
                })
            {
                let wheel_dy = ui.input(|i| i.smooth_scroll_delta.y);
                if wheel_dy.abs() > 0.01 {
                    draft.scroll_y = (draft.scroll_y - wheel_dy).clamp(0.0, max_scroll);
                }
            }

            // Clipped 2-column FlowTopToBottom shortcut rows.
            let items: Vec<&ShortcutSpec> = SHORTCUT_CATALOG
                .iter()
                .filter(|s| s.tab == draft.tab)
                .collect();
            let dupes = draft.find_duplicates_in_tab(draft.tab);
            let half_w = layout.viewport_rect.width() * 0.5;
            let row_count = layout.row_count;
            let mut list_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(layout.viewport_rect)
                    .layout(egui::Layout::left_to_right(egui::Align::Min)),
            );
            list_ui.set_clip_rect(layout.viewport_rect);

            let pointer_pos = ui.input(|i| i.pointer.hover_pos());
            let mut pending_edit: Option<Option<&'static str>> = None;
            let mut pending_clear: Option<&'static str> = None;

            for (idx, spec) in items.iter().enumerate() {
                let col = idx / row_count;
                let row = idx % row_count;
                let cell_x = layout.viewport_rect.min.x + (col as f32) * half_w;
                let cell_y = layout.viewport_rect.min.y
                    + (row as f32) * ShortcutsDialogLayout::CELL_HEIGHT
                    - draft.scroll_y;
                let cell_rect = Rect::from_min_size(
                    Pos2::new(cell_x.round(), cell_y.round()),
                    Vec2::new(half_w.round(), ShortcutsDialogLayout::CELL_HEIGHT),
                );
                if cell_rect.max.y <= layout.viewport_rect.min.y
                    || cell_rect.min.y >= layout.viewport_rect.max.y
                {
                    continue;
                }

                // Clear gutter (`24px`) + right padding (`11px`) + input box (`110×30`).
                let elem_y = (cell_rect.center().y - ShortcutsDialogLayout::KEYBOX_HEIGHT * 0.5).round();
                let clear_rect = Rect::from_min_size(
                    Pos2::new(
                        cell_rect.max.x
                            - ShortcutsDialogLayout::CELL_RIGHT_PAD
                            - ShortcutsDialogLayout::CLEAR_GUTTER_WIDTH,
                        elem_y,
                    ),
                    Vec2::new(
                        ShortcutsDialogLayout::CLEAR_GUTTER_WIDTH,
                        ShortcutsDialogLayout::KEYBOX_HEIGHT,
                    ),
                );
                let input_rect = Rect::from_min_size(
                    Pos2::new(
                        clear_rect.min.x - ShortcutsDialogLayout::KEYBOX_INPUT_WIDTH,
                        elem_y,
                    ),
                    Vec2::new(
                        ShortcutsDialogLayout::KEYBOX_INPUT_WIDTH,
                        ShortcutsDialogLayout::KEYBOX_HEIGHT,
                    ),
                );
                let row_hit_rect = Rect::from_min_max(input_rect.min, clear_rect.max);

                let is_duped = dupes.contains(spec.id);
                let alert_w = if is_duped { 16.0 } else { 0.0 };
                let label_left = cell_rect.min.x + 24.0;
                let label_max_w = (input_rect.min.x - 8.0 - alert_w - label_left).max(90.0);
                paint_wrapped_shortcut_label(
                    &list_ui,
                    cleartype_text,
                    label_left,
                    cell_rect.center().y,
                    label_max_w,
                    spec.label,
                    Color32::from_rgb(0xCC, 0xCC, 0xCC),
                    list_bg,
                );
                if is_duped {
                    list_ui.painter().image(
                        editor_icons.shortcut_alert.id(),
                        Rect::from_min_size(
                            Pos2::new(input_rect.min.x - 16.0, (cell_rect.center().y - 6.0).round()),
                            Vec2::splat(12.0),
                        ),
                        uv,
                        Color32::WHITE,
                    );
                }

                let is_modifiable = spec.edit_mode != ShortcutEditMode::ReadOnly;
                let is_editing = draft.editing_id == Some(spec.id);
                let clipped_hit = row_hit_rect.intersect(layout.viewport_rect);
                let row_hovered = is_modifiable
                    && !draft.preset_menu_open
                    && pointer_pos.is_some_and(|p| clipped_hit.contains(p));

                let input_clip = input_rect.intersect(layout.viewport_rect);
                let input_resp = list_ui.interact(
                    input_clip,
                    egui::Id::NULL.with(("ed_sc_input", spec.id)),
                    if is_modifiable { Sense::click() } else { Sense::hover() },
                );
                if is_modifiable && input_resp.hovered() && !draft.preset_menu_open {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    if !is_editing {
                        hovered_tip = Some((
                            Pos2::new(input_rect.center().x, input_rect.max.y),
                            "Click to modify the shortcut key",
                        ));
                    }
                }
                if input_resp.clicked() && is_modifiable {
                    pending_edit = Some(if is_editing { None } else { Some(spec.id) });
                }

                // Hover border `#29292D` (`LVColor.Black4`) vs active focus border `#00C1CD`.
                if is_editing {
                    list_ui.painter().rect_stroke(
                        input_rect,
                        CornerRadius::same(4),
                        Stroke::new(1.0, rgb(EditorPalette::BRAND_CYAN)),
                        StrokeKind::Inside,
                    );
                } else if row_hovered {
                    list_ui.painter().rect_stroke(
                        input_rect,
                        CornerRadius::same(4),
                        Stroke::new(1.0, Color32::from_rgb(0x29, 0x29, 0x2D)),
                        StrokeKind::Inside,
                    );
                }

                // Keycap sequence inside `input_rect` (right-aligned).
                let keys = draft.current_map().get(spec.id);
                if !(is_editing && keys.is_empty()) {
                    paint_shortcut_keycaps(
                        &list_ui,
                        input_rect,
                        keys,
                        editor_icons,
                        cleartype_text,
                        list_bg,
                        uv,
                    );
                }

                // Clear `×` icon (`18×18` inside `24×30` gutter) shown on hover or active focus.
                if is_modifiable && (row_hovered || is_editing) {
                    let clear_clip = clear_rect.intersect(layout.viewport_rect);
                    let clear_resp = list_ui.interact(
                        clear_clip,
                        egui::Id::NULL.with(("ed_sc_clear", spec.id)),
                        Sense::click(),
                    );
                    let clear_tint = if clear_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        Color32::from_rgb(0x9C, 0x9C, 0xA2)
                    } else {
                        Color32::from_rgb(0x6C, 0x6C, 0x6C)
                    };
                    let icon_rect = Rect::from_center_size(clear_rect.center().round(), Vec2::splat(18.0));
                    list_ui
                        .painter()
                        .image(editor_icons.shortcut_clear.id(), icon_rect, uv, clear_tint);
                    if clear_resp.clicked() {
                        pending_clear = Some(spec.id);
                    }
                }
            }

            if let Some(next_edit) = pending_edit {
                draft.editing_id = next_edit;
            }
            if let Some(clear_id) = pending_clear {
                draft.clear_shortcut(clear_id);
            }

            // Custom 6px right-edge scrollbar (`#7D7D7D` pill, `AlwaysOn` for Timeline).
            if layout.needs_scrollbar {
                let track = layout.scroll_track_rect;
                let ratio = (layout.viewport_rect.height() / layout.total_content_h).clamp(0.08, 1.0);
                let thumb_h = (track.height() * ratio).max(32.0);
                let travel = (track.height() - thumb_h).max(1.0);
                let thumb_t = if max_scroll > 0.0 {
                    (draft.scroll_y / max_scroll).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let thumb_y = track.min.y + thumb_t * travel;
                let thumb_rect = Rect::from_min_size(
                    Pos2::new(track.min.x, thumb_y),
                    Vec2::new(track.width(), thumb_h),
                );
                let track_resp = ui.interact(
                    track.expand2(Vec2::new(3.0, 0.0)),
                    egui::Id::NULL.with("ed_sc_scrollbar"),
                    Sense::click_and_drag(),
                );
                if track_resp.dragged() {
                    let dy = ui.input(|i| i.pointer.delta().y);
                    draft.scroll_y = (draft.scroll_y + (dy / travel) * max_scroll).clamp(0.0, max_scroll);
                } else if track_resp.clicked() {
                    if let Some(p) = track_resp.interact_pointer_pos() {
                        let frac = ((p.y - thumb_h * 0.5 - track.min.y) / travel).clamp(0.0, 1.0);
                        draft.scroll_y = (frac * max_scroll).clamp(0.0, max_scroll);
                    }
                }
                let thumb_color = if track_resp.hovered() || track_resp.dragged() {
                    Color32::from_rgb(0x96, 0x96, 0x96)
                } else {
                    Color32::from_rgb(0x7D, 0x7D, 0x7D)
                };
                ui.painter().rect_filled(thumb_rect, CornerRadius::same(3), thumb_color);
            }

            // Footer buttons (`Reset` left, `Save` + `Cancel` right — `72×22`, radius `4`).
            let reset_resp =
                ui.interact(layout.reset_rect, egui::Id::NULL.with("ed_sc_reset"), Sense::click());
            let rbg = if reset_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x5C, 0x5C, 0x60)
            } else {
                Color32::from_rgb(0x4F, 0x4F, 0x4F)
            };
            ui.painter()
                .rect_filled(layout.reset_rect, CornerRadius::same(4), rbg);
            cleartype_text.paint_center_w(
                ui,
                layout.reset_rect.center().round(),
                "Reset",
                11.5,
                CtWeight::Regular,
                Color32::from_rgb(0xE2, 0xE4, 0xE6),
                rbg,
            );
            if reset_resp.clicked() {
                draft.reset_active_preset();
            }

            let save_enabled = draft.dirty;
            let save_resp = ui.interact(
                layout.save_rect,
                egui::Id::NULL.with("ed_sc_save"),
                if save_enabled { Sense::click() } else { Sense::hover() },
            );
            let sbg = if save_enabled {
                if save_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    Color32::from_rgb(0x0C, 0xCB, 0xD7)
                } else {
                    rgb(EditorPalette::BRAND_CYAN)
                }
            } else {
                Color32::from_rgb(0x00, 0x3A, 0x3D)
            };
            let sfg = if save_enabled {
                Color32::WHITE
            } else {
                Color32::from_rgb(0x4A, 0x4B, 0x4A)
            };
            ui.painter().rect_filled(layout.save_rect, CornerRadius::same(4), sbg);
            cleartype_text.paint_center_w(
                ui,
                layout.save_rect.center().round(),
                "Save",
                11.5,
                if save_enabled { CtWeight::SemiBold } else { CtWeight::Regular },
                sfg,
                sbg,
            );
            if save_enabled && save_resp.clicked() {
                save_dialog = true;
            }

            let cancel_resp =
                ui.interact(layout.cancel_rect, egui::Id::NULL.with("ed_sc_cancel"), Sense::click());
            let cbg = if cancel_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x5C, 0x5C, 0x60)
            } else {
                Color32::from_rgb(0x4F, 0x4F, 0x4F)
            };
            ui.painter()
                .rect_filled(layout.cancel_rect, CornerRadius::same(4), cbg);
            cleartype_text.paint_center_w(
                ui,
                layout.cancel_rect.center().round(),
                "Cancel",
                11.5,
                CtWeight::Regular,
                Color32::from_rgb(0xE2, 0xE4, 0xE6),
                cbg,
            );
            if cancel_resp.clicked() {
                close_dialog = true;
            }
        });

    if toggle_preset_menu {
        draft.preset_menu_open = !draft.preset_menu_open;
    }

    // Preset menu popup (`Shortcut 1`..`Shortcut 5`, `144×166`, `#303030`, cyan checkmark).
    if draft.preset_menu_open {
        let menu_w = 144.0;
        let row_h = 32.0;
        let menu_h = 6.0 + 5.0 * row_h; // 166
        let menu_pos = Pos2::new(
            (layout.combo_rect.min.x + 1.0).round(),
            (layout.combo_rect.max.y + 4.0).round(),
        );
        let menu_rect = Rect::from_min_size(menu_pos, Vec2::new(menu_w, menu_h));
        let mut selected_preset = None;
        egui::Area::new(egui::Id::NULL.with("ed_sc_preset_menu"))
            .order(egui::Order::Tooltip)
            .fixed_pos(menu_pos)
            .interactable(true)
            .show(ui.ctx(), |ui| {
                let (rect, _) = ui.allocate_exact_size(menu_rect.size(), Sense::hover());
                let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
                paint_lv_menu_surface(ui.painter(), rect, 6);
                for idx in 0..5 {
                    let row_rect = Rect::from_min_size(
                        Pos2::new(rect.min.x + 4.0, rect.min.y + 3.0 + (idx as f32) * row_h),
                        Vec2::new(rect.width() - 8.0, row_h),
                    );
                    let resp = ui.interact(
                        row_rect,
                        egui::Id::NULL.with(("ed_sc_preset_opt", idx)),
                        Sense::click(),
                    );
                    let rbg = if resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                        ui.painter().rect_filled(row_rect, CornerRadius::same(4), h);
                        h
                    } else {
                        menu_bg
                    };
                    if draft.active_preset == idx {
                        ui.painter().image(
                            editor_icons.menu_check_cyan.id(),
                            Rect::from_min_size(
                                Pos2::new(rect.min.x + 4.0, (row_rect.center().y - 14.0).round()),
                                Vec2::splat(28.0),
                            ),
                            uv,
                            Color32::WHITE,
                        );
                    }
                    let opt_text = format!("Shortcut {}", idx + 1);
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(rect.min.x + 34.0, row_rect.center().y.round()),
                        &opt_text,
                        11.5,
                        CtWeight::Regular,
                        Color32::from_rgb(0xE8, 0xE8, 0xEA),
                        rbg,
                    );
                    if resp.clicked() {
                        selected_preset = Some(idx);
                    }
                }
            });

        if let Some(idx) = selected_preset {
            draft.select_preset(idx);
        } else {
            let click_away = ui.input(|i| {
                i.pointer.primary_pressed()
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|p| !menu_rect.contains(p) && !layout.combo_rect.contains(p))
            });
            if click_away {
                draft.preset_menu_open = false;
            }
        }
    } else if let Some((tip_pos, tip_text)) = hovered_tip {
        paint_instant_lv_tooltip(ui, tip_pos, window_rect, tip_text, cleartype_text);
    }

    if let Some((msg, since)) = draft.conflict_toast.take() {
        ui_state.status_toast = Some((msg, since));
    }

    if save_dialog {
        if let Some(d) = ui_state.shortcuts_draft.take() {
            ui_state.shortcuts_state.active_preset = d.active_preset;
            ui_state.shortcuts_state.saved_presets = d.draft_presets;
        }
        ui_state.shortcuts_dialog_open = false;
    } else if close_dialog {
        ui_state.shortcuts_draft = None;
        ui_state.shortcuts_dialog_open = false;
    }
}

/// Paints a single- or two-line shortcut label centered vertically in the cell.
fn paint_wrapped_shortcut_label(
    ui: &egui::Ui,
    cleartype_text: &mut ClearTypeTextCache,
    left_x: f32,
    center_y: f32,
    max_w: f32,
    text: &str,
    fg: Color32,
    bg: Color32,
) {
    let size = 11.5;
    if cleartype_text.measure_width(ui, text, size, CtWeight::Regular, fg, bg) <= max_w {
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(left_x, center_y.round()),
            text,
            size,
            CtWeight::Regular,
            fg,
            bg,
        );
        return;
    }

    // Wrap cleanly into two lines at word boundary so labels like
    // `"Add keyframe on keyframe panel"` match CapCut's exact 2-line wrap.
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut split_at = words.len();
    for k in (1..words.len()).rev() {
        let candidate = words[..k].join(" ");
        if cleartype_text.measure_width(ui, &candidate, size, CtWeight::Regular, fg, bg) <= max_w {
            split_at = k;
            break;
        }
    }
    let line1 = words[..split_at].join(" ");
    let line2 = words[split_at..].join(" ");
    let half_gap = 6.5;
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(left_x, (center_y - half_gap).round()),
        &line1,
        size,
        CtWeight::Regular,
        fg,
        bg,
    );
    if !line2.is_empty() {
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(left_x, (center_y + half_gap).round()),
            &line2,
            size,
            CtWeight::Regular,
            fg,
            bg,
        );
    }
}

#[derive(Debug, Clone, Copy)]
enum KeycapKind<'a> {
    Pill(&'a str, f32),
    Icon(KeycapIcon),
    Glyph(&'a str, f32),
}

#[derive(Debug, Clone, Copy)]
enum KeycapIcon {
    LeftMouse,
    Left,
    Right,
    Up,
    Down,
    Plus,
    Minus,
    Wave,
}

fn classify_keycap_token(tok: &str) -> KeycapKind<'_> {
    match tok {
        "Ctrl" => KeycapKind::Pill("Ctrl", 24.0),
        "Shift" => KeycapKind::Pill("Shift", 32.0),
        "Alt" => KeycapKind::Pill("Alt", 23.0),
        "Space" => KeycapKind::Pill("Space", 35.0),
        "Home" => KeycapKind::Pill("Home", 35.0),
        "End" => KeycapKind::Pill("End", 26.0),
        "Esc" => KeycapKind::Pill("Esc", 23.0),
        "Tab" => KeycapKind::Pill("Tab", 26.0),
        "Enter" | "Return" => KeycapKind::Pill("Enter", 32.0),
        "Scroll" => KeycapKind::Pill("Scroll", 33.0),
        "Long press Ctrl" => KeycapKind::Pill("Long press Ctrl", 72.0),
        "Del" => KeycapKind::Pill("Del", 24.0),
        "Backspace" => KeycapKind::Pill("Backspace", 48.0),
        "LeftMouse" => KeycapKind::Icon(KeycapIcon::LeftMouse),
        "Left" => KeycapKind::Icon(KeycapIcon::Left),
        "Right" => KeycapKind::Icon(KeycapIcon::Right),
        "Up" => KeycapKind::Icon(KeycapIcon::Up),
        "Down" => KeycapKind::Icon(KeycapIcon::Down),
        "+" => KeycapKind::Icon(KeycapIcon::Plus),
        "-" => KeycapKind::Icon(KeycapIcon::Minus),
        "~" => KeycapKind::Icon(KeycapIcon::Wave),
        other => {
            let slot_w = if other.chars().count() <= 1 { 20.0 } else { 26.0 };
            KeycapKind::Glyph(other, slot_w)
        }
    }
}

/// Renders CapCut's right-aligned sequence of `#E5E5E5` pills, icon SVGs, and key glyphs.
fn paint_shortcut_keycaps(
    ui: &egui::Ui,
    input_rect: Rect,
    keys: &[String],
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    list_bg: Color32,
    uv: Rect,
) {
    if keys.is_empty() {
        return;
    }
    let pill_fill = Color32::from_rgb(0xE5, 0xE5, 0xE5);
    let total_w: f32 = keys
        .iter()
        .map(|k| match classify_keycap_token(k) {
            KeycapKind::Pill(_, w) | KeycapKind::Glyph(_, w) => w,
            KeycapKind::Icon(KeycapIcon::LeftMouse) => 22.0,
            KeycapKind::Icon(_) => 24.0,
        })
        .sum();
    let mut x = (input_rect.max.x - 4.0 - total_w).max(input_rect.min.x + 2.0);
    let cy = input_rect.center().y.round();

    for key in keys {
        match classify_keycap_token(key) {
            KeycapKind::Pill(text, slot_w) => {
                let pill_w = (slot_w - 6.0).max(16.0);
                let pill_rect = Rect::from_center_size(
                    Pos2::new((x + slot_w * 0.5).round(), cy),
                    Vec2::new(pill_w, 13.0),
                );
                ui.painter().rect_filled(pill_rect, CornerRadius::same(2), pill_fill);
                cleartype_text.paint_center_w(
                    ui,
                    pill_rect.center(),
                    text,
                    9.0,
                    CtWeight::Bold,
                    list_bg,
                    pill_fill,
                );
                x += slot_w;
            }
            KeycapKind::Icon(icon) => {
                let (tex, sz, slot_w) = match icon {
                    KeycapIcon::LeftMouse => (editor_icons.shortcut_left_mouse.id(), 22.0, 22.0),
                    KeycapIcon::Left => (editor_icons.shortcut_left.id(), 26.0, 24.0),
                    KeycapIcon::Right => (editor_icons.shortcut_right.id(), 26.0, 24.0),
                    KeycapIcon::Up => (editor_icons.shortcut_up.id(), 26.0, 24.0),
                    KeycapIcon::Down => (editor_icons.shortcut_down.id(), 26.0, 24.0),
                    KeycapIcon::Plus => (editor_icons.shortcut_plus.id(), 26.0, 24.0),
                    KeycapIcon::Minus => (editor_icons.shortcut_minus.id(), 26.0, 24.0),
                    KeycapIcon::Wave => (editor_icons.shortcut_wave.id(), 26.0, 24.0),
                };
                let ir = Rect::from_center_size(Pos2::new((x + slot_w * 0.5).round(), cy), Vec2::splat(sz));
                ui.painter().image(tex, ir, uv, Color32::WHITE);
                x += slot_w;
            }
            KeycapKind::Glyph(text, slot_w) => {
                let cx = (x + slot_w * 0.5).round();
                cleartype_text.paint_center_w(
                    ui,
                    Pos2::new(cx, cy),
                    text,
                    11.5,
                    CtWeight::SemiBold,
                    pill_fill,
                    list_bg,
                );
                x += slot_w;
            }
        }
    }
}

enum CapturedShortcut {
    Cancel,
    Clear,
    Assign(Vec<String>),
}

/// Captures a keyboard shortcut combination while a shortcut input box is active.
fn capture_shortcut_input(ui: &egui::Ui, edit_id: &'static str) -> Option<CapturedShortcut> {
    let spec = SHORTCUT_CATALOG.iter().find(|s| s.id == edit_id)?;
    ui.input(|i| {
        if i.key_pressed(Key::Escape) {
            return Some(CapturedShortcut::Cancel);
        }
        if spec.edit_mode == ShortcutEditMode::ModifierOnly {
            let suffix = spec.default_keys.last().copied().unwrap_or("Scroll");
            let mut mods = Vec::new();
            if i.modifiers.ctrl || i.modifiers.command {
                mods.push("Ctrl".to_owned());
            }
            if i.modifiers.shift {
                mods.push("Shift".to_owned());
            }
            if i.modifiers.alt {
                mods.push("Alt".to_owned());
            }
            if !mods.is_empty() && i.events.iter().any(|e| matches!(e, egui::Event::Key { pressed: true, .. })) {
                mods.push(suffix.to_owned());
                return Some(CapturedShortcut::Assign(mods));
            }
            return None;
        }
        if !i.modifiers.any() && i.key_pressed(Key::Backspace) {
            return Some(CapturedShortcut::Clear);
        }
        for event in &i.events {
            if let egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = event
            {
                if let Some(key_tok) = egui_key_to_capcut_token(*key) {
                    let mut seq = Vec::new();
                    if modifiers.ctrl || modifiers.command {
                        seq.push("Ctrl".to_owned());
                    }
                    if modifiers.alt {
                        seq.push("Alt".to_owned());
                    }
                    if modifiers.shift {
                        seq.push("Shift".to_owned());
                    }
                    seq.push(key_tok.to_owned());
                    return Some(CapturedShortcut::Assign(seq));
                }
            }
        }
        None
    })
}

fn egui_key_to_capcut_token(key: Key) -> Option<&'static str> {
    Some(match key {
        Key::A => "A",
        Key::B => "B",
        Key::C => "C",
        Key::D => "D",
        Key::E => "E",
        Key::F => "F",
        Key::G => "G",
        Key::H => "H",
        Key::I => "I",
        Key::J => "J",
        Key::K => "K",
        Key::L => "L",
        Key::M => "M",
        Key::N => "N",
        Key::O => "O",
        Key::P => "P",
        Key::Q => "Q",
        Key::R => "R",
        Key::S => "S",
        Key::T => "T",
        Key::U => "U",
        Key::V => "V",
        Key::W => "W",
        Key::X => "X",
        Key::Y => "Y",
        Key::Z => "Z",
        Key::Num0 => "0",
        Key::Num1 => "1",
        Key::Num2 => "2",
        Key::Num3 => "3",
        Key::Num4 => "4",
        Key::Num5 => "5",
        Key::Num6 => "6",
        Key::Num7 => "7",
        Key::Num8 => "8",
        Key::Num9 => "9",
        Key::Space => "Space",
        Key::Tab => "Tab",
        Key::Enter => "Enter",
        Key::Home => "Home",
        Key::End => "End",
        Key::Delete => "Del",
        Key::ArrowLeft => "Left",
        Key::ArrowRight => "Right",
        Key::ArrowUp => "Up",
        Key::ArrowDown => "Down",
        Key::OpenBracket => "[",
        Key::CloseBracket => "]",
        Key::Period => ".",
        Key::Comma => ",",
        Key::Semicolon => ";",
        Key::Plus | Key::Equals => "+",
        Key::Minus => "-",
        Key::Backtick => "~",
        Key::F1 => "F1",
        Key::F2 => "F2",
        Key::F3 => "F3",
        Key::F4 => "F4",
        Key::F5 => "F5",
        Key::F6 => "F6",
        Key::F7 => "F7",
        Key::F8 => "F8",
        Key::F9 => "F9",
        Key::F10 => "F10",
        Key::F11 => "F11",
        Key::F12 => "F12",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capcut_shortcuts_catalog_counts_and_layout_metrics_match_rea() {
        let win = Rect::from_min_size(Pos2::ZERO, Vec2::new(1440.0, 900.0));
        let tl = compute_shortcuts_dialog_layout(win, ShortcutTab::Timeline);
        let pl = compute_shortcuts_dialog_layout(win, ShortcutTab::Player);
        let ba = compute_shortcuts_dialog_layout(win, ShortcutTab::Basic);
        let ot = compute_shortcuts_dialog_layout(win, ShortcutTab::Other);

        assert_eq!(SHORTCUT_CATALOG.iter().filter(|s| s.tab == ShortcutTab::Timeline).count(), 82);
        assert_eq!(SHORTCUT_CATALOG.iter().filter(|s| s.tab == ShortcutTab::Player).count(), 8);
        assert_eq!(SHORTCUT_CATALOG.iter().filter(|s| s.tab == ShortcutTab::Basic).count(), 18);
        assert_eq!(SHORTCUT_CATALOG.iter().filter(|s| s.tab == ShortcutTab::Other).count(), 1);

        assert_eq!(tl.row_count, 41);
        assert_eq!(pl.row_count, 4);
        assert_eq!(ba.row_count, 9);
        assert_eq!(ot.row_count, 1);

        assert!((tl.dialog_rect.width() - 720.0).abs() < 0.01);
        assert!((tl.container_rect.height() - 500.0).abs() < 0.01);
        assert!((tl.dialog_rect.height() - 646.0).abs() < 0.01);
        assert!(tl.needs_scrollbar);

        assert!((pl.container_rect.height() - 192.0).abs() < 0.01);
        assert!((pl.dialog_rect.height() - 338.0).abs() < 0.01);
        assert!(!pl.needs_scrollbar);

        assert!((ba.container_rect.height() - 392.0).abs() < 0.01);
        assert!((ba.dialog_rect.height() - 538.0).abs() < 0.01);
        assert!(!ba.needs_scrollbar);

        assert!((ot.container_rect.height() - 72.0).abs() < 0.01);
        assert!((ot.dialog_rect.height() - 218.0).abs() < 0.01);
        assert!(!ot.needs_scrollbar);

        assert!((tl.tabbar_rect.width() - 280.0).abs() < 0.01);
        assert!((tl.combo_rect.width() - 146.0).abs() < 0.01);
        assert!((tl.reset_rect.width() - 72.0).abs() < 0.01);
        assert!((tl.save_rect.width() - 72.0).abs() < 0.01);
        assert!((tl.cancel_rect.width() - 72.0).abs() < 0.01);
    }

    #[test]
    fn capcut_default_bindings_and_editing_state_behave_accurately() {
        let state = ShortcutsState::default();
        let mut draft = ShortcutsDialogDraft::from_state(&state);
        assert!(!draft.dirty);
        assert_eq!(draft.current_map().get("tl_split"), ["C"]);
        assert_eq!(draft.current_map().get("tl_record_screen"), ["Ctrl", "Alt", "P"]);
        assert!(draft.current_map().get("tl_live_photo").is_empty());
        assert_eq!(draft.current_map().get("pl_cancel_align"), ["Long press Ctrl"]);
        assert_eq!(draft.current_map().get("ot_resize_text_center"), ["Alt", "LeftMouse"]);

        // Rebinding `"C"` to `Apply as a LIVE photo` clears `Split` automatically and marks dirty.
        let replaced = draft.assign_shortcut("tl_live_photo", vec!["C".to_owned()]);
        assert_eq!(replaced, Some("Split"));
        assert_eq!(draft.current_map().get("tl_live_photo"), ["C"]);
        assert!(draft.current_map().get("tl_split").is_empty());
        assert!(draft.dirty);

        // Switching preset to Shortcut 2 preserves Shortcut 1 draft cleanly and marks dirty.
        draft.select_preset(1);
        assert_eq!(draft.active_preset, 1);
        assert_eq!(draft.current_map().get("tl_split"), ["C"]);

        // Reset restores active preset defaults cleanly.
        draft.select_preset(0);
        draft.reset_active_preset();
        assert_eq!(draft.current_map().get("tl_split"), ["C"]);
        assert!(draft.current_map().get("tl_live_photo").is_empty());
    }
}
