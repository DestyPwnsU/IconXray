//! Settings the hook needs to make drawing decisions.
//!
//! The controller parses the user's TOML file into this struct; the hook receives it through shared memory.

/// Largest accepted radius in pixels.
pub const MAX_RADIUS_PX: u32 = 10_000;
/// Largest accepted fade or idle duration in milliseconds.
pub const MAX_DURATION_MS: u32 = 60_000;
/// Accepted fade frame rates. Windows timers cannot fire faster than every 10 ms.
pub const MIN_FADE_FPS: u32 = 10;
pub const MAX_FADE_FPS: u32 = 100;
/// DPI of a monitor at 100 % scaling; `radius` is given in pixels at this DPI.
pub const BASE_DPI: u32 = 96;

/// Hard safety cap for the desktop fog layer: it can never dim the desktop more than this, whatever the input.
pub const FOG_OPACITY_MAX_PCT: u32 = 25;
/// Lowest accepted fog opacity (the fog layer is either off or at least this visible).
pub const FOG_OPACITY_MIN_PCT: u32 = 1;
/// Fog color used when the configured color cannot be read (`#RRGGBB`).
pub const FOG_DEFAULT_COLOR: &str = "#000000";
/// Default fog opacity in percent.
pub const FOG_DEFAULT_OPACITY_PCT: u32 = 15;

/// Parses `#RRGGBB` (or `RRGGBB`) into `0x00RRGGBB`.
pub fn parse_color_rgb(s: &str) -> Option<u32> {
    let t = s.trim().trim_start_matches('#');
    if t.len() != 6 || !t.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(t, 16).ok().map(|v| v & 0x00FF_FFFF)
}

/// Alpha byte of the optional cursor halo: a fixed 25 % ring (hard-capped like the fog).
pub const HALO_ALPHA: u8 = 64;
/// Halo ring width in physical pixels on each side of the reveal boundary.
pub const HALO_HALF_WIDTH_PX: u32 = 2;

/// Settings for the optional desktop fog layer. All callers pass through [`FogSettings::sanitized`], so the
/// hard opacity cap holds for the settings window, the config file and any other source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FogSettings {
    pub enabled: bool,
    /// Optional thin ring around the cursor that shows the reveal shape and size (works with or without fog).
    pub halo: bool,
    pub color_rgb: u32,
    pub opacity_pct: u32,
}

impl Default for FogSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            halo: false,
            color_rgb: 0,
            opacity_pct: FOG_DEFAULT_OPACITY_PCT,
        }
    }
}

impl FogSettings {
    pub fn sanitized(self) -> Self {
        Self {
            enabled: self.enabled,
            halo: self.halo,
            color_rgb: self.color_rgb & 0x00FF_FFFF,
            opacity_pct: self.opacity_pct.clamp(FOG_OPACITY_MIN_PCT, FOG_OPACITY_MAX_PCT),
        }
    }

    /// True when the overlay window is needed (fog or halo on).
    pub fn is_active(&self) -> bool {
        self.enabled || self.halo
    }

    /// `#RRGGBB` form of the color.
    pub fn color_hex(&self) -> String {
        format!("#{:06X}", self.color_rgb & 0x00FF_FFFF)
    }

    /// Layer alpha byte (0-255) for the capped opacity.
    pub fn alpha_byte(&self) -> u8 {
        let pct = self.opacity_pct.clamp(FOG_OPACITY_MIN_PCT, FOG_OPACITY_MAX_PCT);
        ((pct * 255 + 50) / 100) as u8
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RevealMode {
    /// Single-radius reveal: inside radius = revealed, outside = idle opacity.
    Flashlight,
    /// Two-radius reveal: inner = fully revealed, outer = idle opacity, between = gradient.
    Xray,
}

impl RevealMode {
    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "flashlight" | "flash" | "classic" => Self::Flashlight,
            _ => Self::Xray,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Flashlight => "flashlight",
            Self::Xray => "xray",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RevealShape {
    Circle,
    Square,
    Diamond,
    Triangle,
    Star,
}

impl RevealShape {
    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "square" | "box" => Self::Square,
            "diamond" => Self::Diamond,
            "triangle" => Self::Triangle,
            "star" => Self::Star,
            _ => Self::Circle,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Circle => "circle",
            Self::Square => "square",
            Self::Diamond => "diamond",
            Self::Triangle => "triangle",
            Self::Star => "star",
        }
    }
    /// Index used by the geometry shape metrics (0 circle, 1 square, 2 diamond, 3 triangle, 4 star).
    pub fn index(self) -> u8 {
        match self {
            Self::Circle => 0,
            Self::Square => 1,
            Self::Diamond => 2,
            Self::Triangle => 3,
            Self::Star => 4,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    /// When false every icon is drawn normally.
    pub enabled: bool,
    /// Reveal mode.
    pub mode: RevealMode,
    /// Reveal shape around the cursor.
    pub shape: RevealShape,
    /// Flashlight radius (logical px). Also used as legacy/fallback radius.
    pub radius_px: u32,
    /// X-Ray inner radius (logical px): fully revealed at or inside this distance.
    pub inner_radius_px: u32,
    /// X-Ray outer radius (logical px): idle opacity at or beyond this distance.
    pub outer_radius_px: u32,
    /// Opacity of icons at rest/outside reveal, 0-100 %. 0 = fully transparent.
    pub idle_opacity_pct: u32,
    /// Maximum opacity when revealed/forced, 0-100 %. 100 = fully opaque.
    pub max_opacity_pct: u32,
    /// Fade between states instead of switching hard.
    pub fade: bool,
    pub fade_in_ms: u32,
    pub fade_out_ms: u32,
    /// Frames per second while icons fade. Lower values cost Explorer less redrawing, but fades look less smooth.
    pub fade_fps: u32,
    /// Hide lit icons after the mouse rests this long; 0 keeps them lit.
    pub hide_after_idle_ms: u32,
    /// Selected icons are always drawn.
    pub always_show_selected: bool,
    /// Track the cursor anywhere on screen, so icons near it reveal even when another window is in front.
    pub reveal_over_windows: bool,
    /// Gentle opacity sparkle while icons are revealed.
    pub twinkle: bool,
    /// Twinkle amount (0-100). Higher = more visible pulse.
    pub twinkle_strength_pct: u32,
    /// Twinkle speed in ms for a full cycle (lower = faster). Clamped.
    pub twinkle_speed_ms: u32,
    /// Show icons briefly when the desktop gains focus (for example after Win+D).
    pub peek_after_show_desktop: bool,
    /// Visibility of the brief show after Win+D, 0-100 %.
    pub peek_opacity_pct: u32,
    /// How long the brief show lasts, in ms.
    pub peek_ms: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: true,
            mode: RevealMode::Flashlight, // original/default preset
            shape: RevealShape::Circle,
            radius_px: 160,
            inner_radius_px: 20,
            outer_radius_px: 240,
            idle_opacity_pct: 0,
            max_opacity_pct: 100,
            fade: true,
            fade_in_ms: 120,
            fade_out_ms: 400,
            fade_fps: 60,
            hide_after_idle_ms: 1500,
            always_show_selected: true,
            reveal_over_windows: true,
            twinkle: false,
            twinkle_strength_pct: 25,
            twinkle_speed_ms: 1400,
            peek_after_show_desktop: false,
            peek_opacity_pct: 80,
            peek_ms: 1800,
        }
    }
}

impl Config {
    /// Clamps every field into its accepted range.
    pub fn sanitized(self) -> Self {
        let inner = self.inner_radius_px.min(MAX_RADIUS_PX);
        let outer = self.outer_radius_px.min(MAX_RADIUS_PX).max(inner);
        Self {
            radius_px: self.radius_px.min(MAX_RADIUS_PX),
            inner_radius_px: inner,
            outer_radius_px: outer,
            idle_opacity_pct: self.idle_opacity_pct.min(100),
            max_opacity_pct: self.max_opacity_pct.min(100).max(self.idle_opacity_pct.min(100)),
            fade_in_ms: self.fade_in_ms.min(MAX_DURATION_MS),
            fade_out_ms: self.fade_out_ms.min(MAX_DURATION_MS),
            fade_fps: self.fade_fps.clamp(MIN_FADE_FPS, MAX_FADE_FPS),
            hide_after_idle_ms: self.hide_after_idle_ms.min(MAX_DURATION_MS),
            twinkle_strength_pct: self.twinkle_strength_pct.min(100),
            twinkle_speed_ms: self.twinkle_speed_ms.clamp(200, 10_000),
            peek_opacity_pct: self.peek_opacity_pct.min(100),
            peek_ms: self.peek_ms.clamp(200, 10_000),
            ..self
        }
    }

    /// Animation timer interval for `fade_fps`.
    pub fn frame_ms(&self) -> u32 {
        1000 / self.fade_fps.clamp(MIN_FADE_FPS, MAX_FADE_FPS)
    }

    /// Scale a logical-pixel radius to physical pixels for `dpi` (96 = 100 % scaling).
    pub fn scale_radius_px(radius_px: u32, dpi: u32) -> u32 {
        let dpi = if dpi == 0 { BASE_DPI } else { dpi };
        let scaled = (u64::from(radius_px) * u64::from(dpi) + u64::from(BASE_DPI / 2)) / u64::from(BASE_DPI);
        u32::try_from(scaled).unwrap_or(u32::MAX)
    }

    /// `radius_px` (logical pixels) in physical pixels on a monitor with `dpi`.
    pub fn radius_for_dpi(&self, dpi: u32) -> u32 {
        Self::scale_radius_px(self.radius_px, dpi)
    }

    pub fn inner_radius_for_dpi(&self, dpi: u32) -> u32 {
        Self::scale_radius_px(self.inner_radius_px, dpi)
    }

    pub fn outer_radius_for_dpi(&self, dpi: u32) -> u32 {
        Self::scale_radius_px(self.outer_radius_px, dpi)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitized_clamps_out_of_range_values() {
        let c = Config {
            radius_px: u32::MAX,
            idle_opacity_pct: 250,
            max_opacity_pct: 250,
            fade_in_ms: u32::MAX,
            fade_out_ms: 70_000,
            hide_after_idle_ms: u32::MAX,
            inner_radius_px: 500,
            outer_radius_px: 100,
            ..Config::default()
        }
        .sanitized();
        assert_eq!(c.radius_px, MAX_RADIUS_PX);
        assert_eq!(c.idle_opacity_pct, 100);
        assert_eq!(c.max_opacity_pct, 100);
        assert_eq!(c.fade_in_ms, MAX_DURATION_MS);
        assert_eq!(c.fade_out_ms, MAX_DURATION_MS);
        assert_eq!(c.hide_after_idle_ms, MAX_DURATION_MS);
        assert!(c.outer_radius_px >= c.inner_radius_px);
    }

    #[test]
    fn fade_fps_is_clamped_and_converted_to_a_timer_interval() {
        let at = |fade_fps| Config {
            fade_fps,
            ..Config::default()
        };
        assert_eq!(at(60).frame_ms(), 16);
        assert_eq!(at(30).frame_ms(), 33);
        assert_eq!(at(0).sanitized().fade_fps, MIN_FADE_FPS);
        assert_eq!(at(0).frame_ms(), 100);
        assert_eq!(at(1000).frame_ms(), 10);
    }

    #[test]
    fn radius_scales_with_monitor_dpi() {
        let c = Config::default();
        assert_eq!(c.radius_for_dpi(96), 160);
        assert_eq!(c.radius_for_dpi(120), 200, "125 %");
        assert_eq!(c.radius_for_dpi(144), 240, "150 %");
        assert_eq!(c.radius_for_dpi(192), 320, "200 %");
        assert_eq!(c.radius_for_dpi(0), 160, "unknown DPI counts as 100 %");
        let huge = Config {
            radius_px: u32::MAX,
            ..c
        };
        assert_eq!(huge.radius_for_dpi(480), u32::MAX, "saturates instead of overflowing");
    }

    #[test]
    fn sanitized_keeps_valid_values() {
        let c = Config::default();
        assert_eq!(c.sanitized(), c);
    }

    #[test]
    fn peek_values_are_clamped() {
        let c = Config {
            peek_after_show_desktop: true,
            peek_opacity_pct: 500,
            peek_ms: 0,
            ..Config::default()
        }
        .sanitized();
        assert!(c.peek_after_show_desktop);
        assert_eq!(c.peek_opacity_pct, 100);
        assert_eq!(c.peek_ms, 200);
    }

    #[test]
    fn fog_opacity_has_a_hard_cap() {
        let over = FogSettings {
            enabled: true,
            color_rgb: 0x123456,
            opacity_pct: 100,
            ..FogSettings::default()
        }
        .sanitized();
        assert_eq!(over.opacity_pct, FOG_OPACITY_MAX_PCT);
        assert_eq!(over.alpha_byte(), 64, "25 % of 255, rounded");
        assert_eq!(over.color_hex(), "#123456");
        let zero = FogSettings {
            opacity_pct: 0,
            ..FogSettings::default()
        }
        .sanitized();
        assert_eq!(zero.opacity_pct, FOG_OPACITY_MIN_PCT);
        let huge = FogSettings {
            color_rgb: u32::MAX,
            ..FogSettings::default()
        }
        .sanitized();
        assert_eq!(huge.color_rgb, 0x00FF_FFFF);
        assert!(!FogSettings::default().sanitized().enabled, "off by default");
        assert!(!FogSettings::default().sanitized().halo, "halo off by default");
        assert!(
            HALO_ALPHA <= FogSettings::default().alpha_byte().max(64),
            "halo stays under the 25 % cap"
        );
        let halo_only = FogSettings {
            halo: true,
            ..FogSettings::default()
        }
        .sanitized();
        assert!(halo_only.is_active());
        assert!(!FogSettings::default().sanitized().is_active());
    }

    #[test]
    fn color_parser_accepts_hex_and_rejects_garbage() {
        assert_eq!(parse_color_rgb("#000000"), Some(0));
        assert_eq!(parse_color_rgb(" 1A2b3C "), Some(0x1A2B3C));
        assert_eq!(parse_color_rgb("#ffffff"), Some(0xFFFFFF));
        assert_eq!(parse_color_rgb(""), None);
        assert_eq!(parse_color_rgb("#12345"), None);
        assert_eq!(parse_color_rgb("#GGGGGG"), None);
        assert_eq!(parse_color_rgb("#1234567"), None);
    }
}
