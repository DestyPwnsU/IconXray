//! User custom presets stored locally in `presets.toml` next to `config.toml`.
//!
//! Only look/reveal settings are stored: master switch, hotkey, language, autostart behavior and window position
//! are machine-local and are never part of a preset. Every loaded preset is sanitized through the same core
//! clamps as the config file, so a corrupt or hand-edited file cannot push values out of range.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::config_file::FileConfig;

/// Current presets file format version. Other versions are ignored (safe default: no presets).
pub const VERSION: u32 = 1;
/// Longest accepted preset name in characters.
pub const MAX_NAME_LEN: usize = 40;
/// Most presets kept; extra saves are ignored instead of growing without limit.
pub const MAX_PRESETS: usize = 50;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomPreset {
    pub name: String,
    pub mode: String,
    pub shape: String,
    pub radius: u32,
    pub inner_radius: u32,
    pub outer_radius: u32,
    pub idle_opacity: u32,
    pub max_opacity: u32,
    pub fade: bool,
    pub fade_in_ms: u32,
    pub fade_out_ms: u32,
    pub fade_fps: u32,
    pub hide_after_idle_ms: u32,
    pub always_show_selected: bool,
    pub reveal_over_windows: bool,
    pub twinkle: bool,
    pub twinkle_strength: u32,
    pub twinkle_speed_ms: u32,
    pub fog: bool,
    pub halo: bool,
    pub fog_color: String,
    pub fog_opacity: u32,
    pub peek_after_show_desktop: bool,
    pub peek_opacity: u32,
    pub peek_ms: u32,
}

impl Default for CustomPreset {
    fn default() -> Self {
        Self::from_config(&FileConfig::default())
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PresetFile {
    pub version: u32,
    #[serde(default)]
    pub presets: Vec<CustomPreset>,
}

/// Trims a user-typed name, rejects empty names and limits the length.
pub fn clean_name(name: &str) -> Option<String> {
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    let limited: String = name.chars().take(MAX_NAME_LEN).collect();
    let limited = limited.trim().to_owned();
    (!limited.is_empty()).then_some(limited)
}

impl CustomPreset {
    /// Captures the preset fields of `cfg`; machine-local fields are left out.
    pub fn from_config(cfg: &FileConfig) -> Self {
        Self {
            name: String::new(),
            mode: cfg.mode.clone(),
            shape: cfg.shape.clone(),
            radius: cfg.radius,
            inner_radius: cfg.inner_radius,
            outer_radius: cfg.outer_radius,
            idle_opacity: cfg.idle_opacity,
            max_opacity: cfg.max_opacity,
            fade: cfg.fade,
            fade_in_ms: cfg.fade_in_ms,
            fade_out_ms: cfg.fade_out_ms,
            fade_fps: cfg.fade_fps,
            hide_after_idle_ms: cfg.hide_after_idle_ms,
            always_show_selected: cfg.always_show_selected,
            reveal_over_windows: cfg.reveal_over_windows,
            twinkle: cfg.twinkle,
            twinkle_strength: cfg.twinkle_strength,
            twinkle_speed_ms: cfg.twinkle_speed_ms,
            fog: cfg.fog,
            halo: cfg.halo,
            fog_color: cfg.fog_color.clone(),
            fog_opacity: cfg.fog_opacity,
            peek_after_show_desktop: cfg.peek_after_show_desktop,
            peek_opacity: cfg.peek_opacity,
            peek_ms: cfg.peek_ms,
        }
    }

    /// Copies the preset fields into `cfg`. Machine-local fields (`enabled`, `hotkey`, `language`,
    /// `show_home_on_startup`, window position) stay as they are.
    pub fn apply_to(&self, cfg: &mut FileConfig) {
        cfg.mode = self.mode.clone();
        cfg.shape = self.shape.clone();
        cfg.radius = self.radius;
        cfg.inner_radius = self.inner_radius;
        cfg.outer_radius = self.outer_radius;
        cfg.idle_opacity = self.idle_opacity;
        cfg.max_opacity = self.max_opacity;
        cfg.fade = self.fade;
        cfg.fade_in_ms = self.fade_in_ms;
        cfg.fade_out_ms = self.fade_out_ms;
        cfg.fade_fps = self.fade_fps;
        cfg.hide_after_idle_ms = self.hide_after_idle_ms;
        cfg.always_show_selected = self.always_show_selected;
        cfg.reveal_over_windows = self.reveal_over_windows;
        cfg.twinkle = self.twinkle;
        cfg.twinkle_strength = self.twinkle_strength;
        cfg.twinkle_speed_ms = self.twinkle_speed_ms;
        cfg.fog = self.fog;
        cfg.halo = self.halo;
        cfg.fog_color = self.fog_color.clone();
        cfg.fog_opacity = self.fog_opacity;
        cfg.peek_after_show_desktop = self.peek_after_show_desktop;
        cfg.peek_opacity = self.peek_opacity;
        cfg.peek_ms = self.peek_ms;
    }

    /// Clamps every value with the core sanitize rules (radii, opacities, fog cap, peek range, color).
    pub fn sanitized(self) -> Self {
        let mut cfg = FileConfig::default();
        self.apply_to(&mut cfg);
        let core = cfg.core();
        cfg.mode = core.mode.as_str().to_owned();
        cfg.shape = core.shape.as_str().to_owned();
        cfg.radius = core.radius_px;
        cfg.inner_radius = core.inner_radius_px;
        cfg.outer_radius = core.outer_radius_px;
        cfg.idle_opacity = core.idle_opacity_pct;
        cfg.max_opacity = core.max_opacity_pct;
        cfg.fade_in_ms = core.fade_in_ms;
        cfg.fade_out_ms = core.fade_out_ms;
        cfg.fade_fps = core.fade_fps;
        cfg.hide_after_idle_ms = core.hide_after_idle_ms;
        cfg.twinkle_strength = core.twinkle_strength_pct;
        cfg.twinkle_speed_ms = core.twinkle_speed_ms;
        cfg.peek_opacity = core.peek_opacity_pct;
        cfg.peek_ms = core.peek_ms;
        cfg.normalize_fog();
        let mut out = Self::from_config(&cfg);
        out.name = self.name;
        out
    }
}

/// `presets.toml` next to the active config file.
pub fn path_for(config_path: &Path) -> PathBuf {
    config_path.with_file_name("presets.toml")
}

/// Loads saved presets. Missing, unreadable, corrupt or wrong-version files give an empty list (with a log
/// warning where it helps), never an error that could break the app.
pub fn load(config_path: &Path) -> Vec<CustomPreset> {
    let path = path_for(config_path);
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
        Err(e) => {
            log::warn!("Could not read {}: {e}", path.display());
            return Vec::new();
        }
    };
    let file: PresetFile = match toml::from_str(&text) {
        Ok(f) => f,
        Err(e) => {
            log::warn!("Ignoring {}: {e}", path.display());
            return Vec::new();
        }
    };
    if file.version != VERSION {
        log::warn!(
            "Ignoring {}: unsupported version {} (expected {VERSION})",
            path.display(),
            file.version
        );
        return Vec::new();
    }
    file.presets
        .into_iter()
        .filter_map(|p| {
            let name = clean_name(&p.name)?;
            Some(CustomPreset { name, ..p }.sanitized())
        })
        .take(MAX_PRESETS)
        .collect()
}

/// Writes the presets list to `presets.toml`.
pub fn save(config_path: &Path, presets: &[CustomPreset]) -> anyhow::Result<()> {
    let path = path_for(config_path);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let file = PresetFile {
        version: VERSION,
        presets: presets.iter().take(MAX_PRESETS).cloned().collect(),
    };
    std::fs::write(&path, toml::to_string_pretty(&file)?)?;
    Ok(())
}

/// Adds `preset` or replaces the existing preset with the same name (case-insensitive). Returns its index.
pub fn upsert(list: &mut Vec<CustomPreset>, preset: CustomPreset) -> usize {
    if let Some(pos) = list.iter().position(|p| p.name.eq_ignore_ascii_case(&preset.name)) {
        list[pos] = preset;
        return pos;
    }
    if list.len() >= MAX_PRESETS {
        return list.len().saturating_sub(1);
    }
    list.push(preset);
    list.len() - 1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_config(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("iconxray-presets-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("config.toml")
    }

    #[test]
    fn captures_and_applies_only_preset_fields() {
        let cfg = FileConfig {
            hotkey: "Ctrl+Alt+Q".to_owned(),
            language: "de".to_owned(),
            show_home_on_startup: true,
            settings_window_x: 333,
            fog: true,
            halo: true,
            fog_opacity: 20,
            shape: "star".to_owned(),
            ..Default::default()
        };
        let preset = CustomPreset {
            name: "Mine".to_owned(),
            ..CustomPreset::from_config(&cfg)
        };
        let mut target = FileConfig {
            hotkey: "Ctrl+Alt+Z".to_owned(),
            language: "fr".to_owned(),
            settings_window_x: 77,
            ..Default::default()
        };
        preset.apply_to(&mut target);
        assert_eq!(target.hotkey, "Ctrl+Alt+Z", "hotkey is not part of a preset");
        assert_eq!(target.language, "fr");
        assert_eq!(target.settings_window_x, 77);
        assert!(target.fog);
        assert!(target.halo);
        assert_eq!(target.fog_opacity, 20);
        assert_eq!(target.shape, "star");
    }

    #[test]
    fn sanitizes_hostile_values() {
        let p = CustomPreset {
            name: "Bad".to_owned(),
            radius: u32::MAX,
            inner_radius: 5000,
            outer_radius: 10,
            idle_opacity: 500,
            max_opacity: 500,
            fog_opacity: 100,
            fog_color: "not a color".to_owned(),
            peek_opacity: 900,
            peek_ms: 0,
            twinkle_strength: 900,
            ..CustomPreset::default()
        }
        .sanitized();
        assert_eq!(p.radius, flashlight_core::config::MAX_RADIUS_PX);
        assert!(p.outer_radius >= p.inner_radius);
        assert_eq!(p.idle_opacity, 100);
        assert_eq!(p.max_opacity, 100);
        assert_eq!(p.fog_opacity, flashlight_core::config::FOG_OPACITY_MAX_PCT);
        assert_eq!(p.fog_color, "#000000");
        assert_eq!(p.peek_opacity, 100);
        assert_eq!(p.peek_ms, 200);
        assert_eq!(p.twinkle_strength, 100);
        assert_eq!(p.name, "Bad");
    }

    #[test]
    fn names_are_trimmed_limited_and_never_empty() {
        assert_eq!(clean_name("  Hello  "), Some("Hello".to_owned()));
        assert_eq!(clean_name("   "), None);
        assert_eq!(clean_name(""), None);
        let long = "x".repeat(100);
        assert_eq!(clean_name(&long).unwrap().chars().count(), MAX_NAME_LEN);
    }

    #[test]
    fn save_and_load_round_trip_and_corrupt_files_are_empty() {
        let config = temp_config("roundtrip");
        assert!(load(&config).is_empty(), "missing file is fine");
        let mut list = Vec::new();
        let preset = CustomPreset {
            name: "Night".to_owned(),
            mode: "xray".to_owned(),
            shape: "diamond".to_owned(),
            fog: true,
            halo: true,
            fog_opacity: 22,
            ..CustomPreset::default()
        };
        let index = upsert(&mut list, preset.clone());
        assert_eq!(index, 0);
        // Same name replaces instead of duplicating (case-insensitive).
        let index = upsert(
            &mut list,
            CustomPreset {
                name: "night".to_owned(),
                fade: false,
                ..preset.clone()
            },
        );
        assert_eq!(index, 0);
        assert_eq!(list.len(), 1);
        save(&config, &list).unwrap();
        let loaded = load(&config);
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].name, "night");
        assert!(!loaded[0].fade);

        std::fs::write(path_for(&config), "this is not toml [[[").unwrap();
        assert!(load(&config).is_empty(), "corrupt file gives no presets");
        std::fs::write(path_for(&config), "version = 99\npresets = []\n").unwrap();
        assert!(load(&config).is_empty(), "unknown version is ignored");
        let _ = std::fs::remove_dir_all(config.parent().unwrap());
    }
}
