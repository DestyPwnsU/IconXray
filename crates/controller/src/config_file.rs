//! `config.toml`: the user-facing settings file.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use flashlight_core::config::{FOG_DEFAULT_COLOR, FOG_DEFAULT_OPACITY_PCT, FogSettings, parse_color_rgb};
use flashlight_core::{Config, config::RevealMode};

/// Written when no config file exists yet.
pub const DEFAULT_TOML: &str = include_str!("default_config.toml");

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FileConfig {
    pub enabled: bool,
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
    /// Track the cursor anywhere on screen (reveal icons near it even over other windows).
    pub reveal_over_windows: bool,
    pub hotkey: String,
    pub twinkle: bool,
    pub twinkle_strength: u32,
    pub twinkle_speed_ms: u32,
    // Desktop fog layer (desktop only; opacity is hard-capped in core)
    pub fog: bool,
    pub halo: bool,
    pub fog_color: String,
    pub fog_opacity: u32,
    // Brief icon show when the desktop gains focus (for example after Win+D)
    pub peek_after_show_desktop: bool,
    pub peek_opacity: u32,
    pub peek_ms: u32,
    // App/settings behavior
    pub show_home_on_startup: bool,
    /// UI language code, or "auto" to follow the Windows UI language.
    pub language: String,
    // UI memory (local convenience)
    pub settings_window_x: i32,
    pub settings_window_y: i32,
}

impl Default for FileConfig {
    fn default() -> Self {
        let c = Config::default();
        Self {
            enabled: c.enabled,
            mode: c.mode.as_str().to_owned(),
            shape: c.shape.as_str().to_owned(),
            radius: c.radius_px,
            inner_radius: c.inner_radius_px,
            outer_radius: c.outer_radius_px,
            idle_opacity: c.idle_opacity_pct,
            max_opacity: c.max_opacity_pct,
            fade: c.fade,
            fade_in_ms: c.fade_in_ms,
            fade_out_ms: c.fade_out_ms,
            fade_fps: c.fade_fps,
            hide_after_idle_ms: c.hide_after_idle_ms,
            always_show_selected: c.always_show_selected,
            reveal_over_windows: c.reveal_over_windows,
            hotkey: "Ctrl+Alt+F".to_owned(),
            twinkle: c.twinkle,
            twinkle_strength: c.twinkle_strength_pct,
            twinkle_speed_ms: c.twinkle_speed_ms,
            fog: false,
            halo: false,
            fog_color: FOG_DEFAULT_COLOR.to_owned(),
            fog_opacity: FOG_DEFAULT_OPACITY_PCT,
            peek_after_show_desktop: c.peek_after_show_desktop,
            peek_opacity: c.peek_opacity_pct,
            peek_ms: c.peek_ms,
            show_home_on_startup: false,
            language: "auto".to_owned(),
            settings_window_x: 120,
            settings_window_y: 120,
        }
    }
}

impl FileConfig {
    pub fn parse(text: &str) -> Result<Self> {
        Ok(toml::from_str(text)?)
    }

    /// The settings the hook needs, clamped to valid ranges.
    pub fn core(&self) -> Config {
        Config {
            enabled: self.enabled,
            mode: RevealMode::parse(&self.mode),
            shape: flashlight_core::config::RevealShape::parse(&self.shape),
            radius_px: self.radius,
            inner_radius_px: self.inner_radius,
            outer_radius_px: self.outer_radius,
            idle_opacity_pct: self.idle_opacity,
            max_opacity_pct: self.max_opacity,
            fade: self.fade,
            fade_in_ms: self.fade_in_ms,
            fade_out_ms: self.fade_out_ms,
            fade_fps: self.fade_fps,
            hide_after_idle_ms: self.hide_after_idle_ms,
            always_show_selected: self.always_show_selected,
            reveal_over_windows: self.reveal_over_windows,
            twinkle: self.twinkle,
            twinkle_strength_pct: self.twinkle_strength,
            twinkle_speed_ms: self.twinkle_speed_ms,
            peek_after_show_desktop: self.peek_after_show_desktop,
            peek_opacity_pct: self.peek_opacity,
            peek_ms: self.peek_ms,
        }
        .sanitized()
    }

    /// Fog layer settings, clamped by core (the hard 25 % cap lives there). An unreadable color falls back to black.
    pub fn fog(&self) -> FogSettings {
        FogSettings {
            enabled: self.fog,
            halo: self.halo,
            color_rgb: parse_color_rgb(&self.fog_color).unwrap_or(0),
            opacity_pct: self.fog_opacity,
        }
        .sanitized()
    }

    /// Writes the clamped fog values back into the file model (used after loading and after the settings window).
    pub fn normalize_fog(&mut self) {
        let fog = self.fog();
        self.fog_color = fog.color_hex();
        self.fog_opacity = fog.opacity_pct;
    }
}

/// `%APPDATA%\IconXray\config.toml` (falls back to legacy Desktop Flashlight path for migration).
pub fn default_path() -> Result<PathBuf> {
    let appdata = std::env::var_os("APPDATA").context("APPDATA is not set")?;
    let new_path = PathBuf::from(&appdata).join("IconXray").join("config.toml");
    if new_path.exists() {
        return Ok(new_path);
    }
    let legacy = PathBuf::from(appdata).join("DesktopFlashlight").join("config.toml");
    if legacy.exists() {
        return Ok(legacy);
    }
    Ok(new_path)
}

fn migrate_legacy_text(text: &str) -> Option<String> {
    // Legacy Desktop Flashlight configs don't have IconXray fields. Preserve their behavior.
    let value: toml::Value = toml::from_str(text).ok()?;
    let tbl = value.as_table()?;
    if tbl.contains_key("mode") || tbl.contains_key("inner_radius") || tbl.contains_key("max_opacity") {
        return None;
    }
    let radius = tbl.get("radius").and_then(|v| v.as_integer()).unwrap_or(160).max(0) as u32;
    let idle = tbl.get("idle_opacity").and_then(|v| v.as_integer()).unwrap_or(0).max(0) as u32;
    let mut cfg = FileConfig::default();
    // Keep old behavior as flashlight mode (single radius) with prior values.
    cfg.mode = "flashlight".to_owned();
    cfg.shape = "circle".to_owned();
    cfg.radius = radius;
    cfg.inner_radius = (radius / 2).max(20);
    cfg.outer_radius = radius.max(cfg.inner_radius);
    cfg.idle_opacity = idle.min(100);
    cfg.max_opacity = 100;
    if let Some(v) = tbl.get("enabled").and_then(|v| v.as_bool()) {
        cfg.enabled = v;
    }
    if let Some(v) = tbl.get("fade").and_then(|v| v.as_bool()) {
        cfg.fade = v;
    }
    if let Some(v) = tbl.get("fade_in_ms").and_then(|v| v.as_integer()) {
        cfg.fade_in_ms = v.max(0) as u32;
    }
    if let Some(v) = tbl.get("fade_out_ms").and_then(|v| v.as_integer()) {
        cfg.fade_out_ms = v.max(0) as u32;
    }
    if let Some(v) = tbl.get("fade_fps").and_then(|v| v.as_integer()) {
        cfg.fade_fps = v.max(0) as u32;
    }
    if let Some(v) = tbl.get("hide_after_idle_ms").and_then(|v| v.as_integer()) {
        cfg.hide_after_idle_ms = v.max(0) as u32;
    }
    if let Some(v) = tbl.get("always_show_selected").and_then(|v| v.as_bool()) {
        cfg.always_show_selected = v;
    }
    if let Some(v) = tbl.get("hotkey").and_then(|v| v.as_str()) {
        cfg.hotkey = v.to_owned();
    }
    // Preserve unknown legacy comments not possible; emit clean config.
    let mut out = String::from(
        "# IconXray settings (migrated from Desktop Flashlight).\n# Review values in Settings. Original file was kept.\n\n",
    );
    out.push_str(&toml::to_string_pretty(&cfg).ok()?);
    Some(out)
}

/// Reads `path`, writing the commented defaults there first if it does not exist.
pub fn load_or_create(path: &Path) -> Result<FileConfig> {
    if !path.exists() {
        // Migrate legacy config if present (copy/translate, keep legacy untouched).
        let appdata = std::env::var_os("APPDATA");
        if let Some(appdata) = appdata {
            let legacy = PathBuf::from(&appdata).join("DesktopFlashlight").join("config.toml");
            if legacy.exists() && legacy != path {
                if let Some(dir) = path.parent() {
                    std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
                }
                let legacy_text = std::fs::read_to_string(&legacy).unwrap_or_default();
                if let Some(migrated) = migrate_legacy_text(&legacy_text) {
                    std::fs::write(path, migrated)
                        .with_context(|| format!("migrating legacy config {}", legacy.display()))?;
                    log::info!(
                        "Migrated legacy Desktop Flashlight config from {} to {}",
                        legacy.display(),
                        path.display()
                    );
                } else {
                    std::fs::copy(&legacy, path)
                        .with_context(|| format!("migrating legacy config {}", legacy.display()))?;
                    log::info!("Copied legacy config from {} to {}", legacy.display(), path.display());
                }
            }
        }
    }
    if !path.exists() {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        }
        std::fs::write(path, DEFAULT_TOML).with_context(|| format!("writing {}", path.display()))?;
        log::info!("Created default config at {}", path.display());
    }
    let text = std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    FileConfig::parse(&text).with_context(|| format!("parsing {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_default_file_matches_defaults() {
        assert_eq!(FileConfig::parse(DEFAULT_TOML).unwrap(), FileConfig::default());
    }

    #[test]
    fn migrates_legacy_flashlight_config_preserving_behavior() {
        let legacy = r#"
enabled = true
radius = 220
idle_opacity = 15
fade = false
fade_in_ms = 50
fade_out_ms = 60
fade_fps = 30
hide_after_idle_ms = 0
always_show_selected = false
hotkey = "Ctrl+Alt+X"
"#;
        let migrated = migrate_legacy_text(legacy).expect("should migrate");
        let cfg = FileConfig::parse(&migrated).unwrap();
        assert_eq!(cfg.mode, "flashlight");
        assert_eq!(cfg.radius, 220);
        assert_eq!(cfg.idle_opacity, 15);
        assert_eq!(cfg.max_opacity, 100);
        assert!(!cfg.fade);
        assert_eq!(cfg.hotkey, "Ctrl+Alt+X");
        assert!(!cfg.always_show_selected);
    }

    #[test]
    fn missing_keys_use_defaults() {
        let c = FileConfig::parse("radius = 90").unwrap();
        assert_eq!(c.radius, 90);
        assert_eq!(c.core().radius_px, 90);
        assert!(c.enabled);
        assert_eq!(c.language, "auto");
    }

    #[test]
    fn reveal_over_windows_defaults_on_and_can_be_disabled() {
        assert!(FileConfig::default().reveal_over_windows);
        assert!(FileConfig::parse("").unwrap().core().reveal_over_windows);
        assert!(
            !FileConfig::parse("reveal_over_windows = false")
                .unwrap()
                .core()
                .reveal_over_windows
        );
    }

    #[test]
    fn typo_is_an_error() {
        let err = FileConfig::parse("raduis = 90").unwrap_err();
        assert!(format!("{err:#}").contains("raduis"), "{err:#}");
    }

    #[test]
    fn fog_and_peek_defaults_are_off_and_safe() {
        let c = FileConfig::default();
        assert!(!c.fog);
        assert!(!c.halo);
        assert!(!c.fog().halo);
        assert!(!c.peek_after_show_desktop);
        let halo = FileConfig::parse("halo = true").unwrap().fog();
        assert!(halo.halo);
        assert!(halo.is_active(), "halo alone needs the overlay layer");
        let fog = c.fog();
        assert_eq!(fog.opacity_pct, FOG_DEFAULT_OPACITY_PCT);
        assert_eq!(fog.color_hex(), "#000000");
    }

    #[test]
    fn fog_opacity_cannot_exceed_the_hard_cap() {
        let c = FileConfig::parse("fog = true\nfog_opacity = 100\nfog_color = \"#112233\"").unwrap();
        let fog = c.fog();
        assert!(fog.enabled);
        assert_eq!(fog.opacity_pct, flashlight_core::config::FOG_OPACITY_MAX_PCT);
        assert_eq!(fog.color_rgb, 0x112233);
        let bad = FileConfig::parse("fog_color = \"not a color\"").unwrap().fog();
        assert_eq!(bad.color_rgb, 0, "bad color falls back to black");
    }

    #[test]
    fn out_of_range_values_are_clamped() {
        let c = FileConfig::parse("radius = 99999999\nidle_opacity = 400")
            .unwrap()
            .core();
        assert_eq!(c.radius_px, flashlight_core::config::MAX_RADIUS_PX);
        assert_eq!(c.idle_opacity_pct, 100);
    }
}
