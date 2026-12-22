//! Layout of the shared-memory block the controller writes and the hook reads.

use crate::config::{Config, RevealMode};

/// Bump when the field layout of [`SharedConfig`] changes.
pub const LAYOUT_VERSION: u32 = 7;

/// The `#[repr(C)]` struct stored in the `Local\IconXray.Config.v1` mapping.
///
/// `seq` is odd while the controller is writing; readers retry until they see the same even value before and after
/// copying.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SharedConfig {
    pub layout_version: u32,
    pub seq: u32,
    pub enabled: u32,
    pub radius_px: u32,
    pub idle_opacity_pct: u32,
    pub fade_in_ms: u32,
    pub fade_out_ms: u32,
    pub hide_after_idle_ms: u32,
    pub always_show_selected: u32,
    pub fade: u32,
    pub controller_pid: u32,
    pub fade_fps: u32,
    // v3+
    pub mode: u32, // 0 = xray, 1 = flashlight
    pub inner_radius_px: u32,
    pub outer_radius_px: u32,
    pub max_opacity_pct: u32,
    // v4+
    pub twinkle: u32,
    pub twinkle_strength_pct: u32,
    pub twinkle_speed_ms: u32,
    // v5+
    pub shape: u32, // 0 circle,1 square,2 diamond,3 triangle,4 star
    // v6+
    pub reveal_over_windows: u32,
    // v7+
    pub peek_after_show_desktop: u32,
    pub peek_opacity_pct: u32,
    pub peek_ms: u32,
}

const _: () = assert!(size_of::<SharedConfig>() == 24 * 4);

/// The block was written by an incompatible build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayoutMismatch {
    pub found: u32,
}

impl std::fmt::Display for LayoutMismatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "shared config layout {} does not match expected layout {LAYOUT_VERSION}",
            self.found
        )
    }
}

impl std::error::Error for LayoutMismatch {}

impl SharedConfig {
    pub fn new(config: &Config, controller_pid: u32) -> Self {
        let c = config.sanitized();
        Self {
            layout_version: LAYOUT_VERSION,
            seq: 0,
            enabled: c.enabled.into(),
            radius_px: c.radius_px,
            idle_opacity_pct: c.idle_opacity_pct,
            fade_in_ms: c.fade_in_ms,
            fade_out_ms: c.fade_out_ms,
            hide_after_idle_ms: c.hide_after_idle_ms,
            always_show_selected: c.always_show_selected.into(),
            fade: c.fade.into(),
            controller_pid,
            fade_fps: c.fade_fps,
            mode: match c.mode {
                RevealMode::Xray => 0,
                RevealMode::Flashlight => 1,
            },
            inner_radius_px: c.inner_radius_px,
            outer_radius_px: c.outer_radius_px,
            max_opacity_pct: c.max_opacity_pct,
            twinkle: c.twinkle.into(),
            twinkle_strength_pct: c.twinkle_strength_pct,
            twinkle_speed_ms: c.twinkle_speed_ms,
            shape: match c.shape {
                crate::config::RevealShape::Circle => 0,
                crate::config::RevealShape::Square => 1,
                crate::config::RevealShape::Diamond => 2,
                crate::config::RevealShape::Triangle => 3,
                crate::config::RevealShape::Star => 4,
            },
            reveal_over_windows: c.reveal_over_windows.into(),
            peek_after_show_desktop: c.peek_after_show_desktop.into(),
            peek_opacity_pct: c.peek_opacity_pct,
            peek_ms: c.peek_ms,
        }
    }

    /// Decodes the settings, rejecting blocks from an incompatible build.
    pub fn config(&self) -> Result<Config, LayoutMismatch> {
        if self.layout_version != LAYOUT_VERSION {
            return Err(LayoutMismatch {
                found: self.layout_version,
            });
        }
        Ok(Config {
            enabled: self.enabled != 0,
            mode: if self.mode == 1 {
                RevealMode::Flashlight
            } else {
                RevealMode::Xray
            },
            radius_px: self.radius_px,
            inner_radius_px: self.inner_radius_px,
            outer_radius_px: self.outer_radius_px,
            idle_opacity_pct: self.idle_opacity_pct,
            max_opacity_pct: self.max_opacity_pct,
            fade: self.fade != 0,
            fade_in_ms: self.fade_in_ms,
            fade_out_ms: self.fade_out_ms,
            fade_fps: self.fade_fps,
            hide_after_idle_ms: self.hide_after_idle_ms,
            always_show_selected: self.always_show_selected != 0,
            reveal_over_windows: self.reveal_over_windows != 0,
            peek_after_show_desktop: self.peek_after_show_desktop != 0,
            peek_opacity_pct: self.peek_opacity_pct,
            peek_ms: self.peek_ms,
            twinkle: self.twinkle != 0,
            twinkle_strength_pct: self.twinkle_strength_pct,
            twinkle_speed_ms: self.twinkle_speed_ms,
            shape: match self.shape {
                1 => crate::config::RevealShape::Square,
                2 => crate::config::RevealShape::Diamond,
                3 => crate::config::RevealShape::Triangle,
                4 => crate::config::RevealShape::Star,
                _ => crate::config::RevealShape::Circle,
            },
        }
        .sanitized())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_config() {
        let cfg = Config {
            enabled: false,
            mode: RevealMode::Flashlight,
            shape: crate::config::RevealShape::Star,
            radius_px: 222,
            inner_radius_px: 50,
            outer_radius_px: 120,
            idle_opacity_pct: 15,
            max_opacity_pct: 90,
            fade: false,
            fade_in_ms: 1,
            fade_out_ms: 2,
            fade_fps: 30,
            hide_after_idle_ms: 0,
            always_show_selected: false,
            reveal_over_windows: false,
            twinkle: true,
            twinkle_strength_pct: 40,
            twinkle_speed_ms: 900,
            peek_after_show_desktop: true,
            peek_opacity_pct: 55,
            peek_ms: 2500,
        };
        let shared = SharedConfig::new(&cfg, 4242);
        assert_eq!(shared.controller_pid, 4242);
        assert_eq!(shared.config(), Ok(cfg));
    }

    #[test]
    fn rejects_other_layouts() {
        let shared = SharedConfig {
            layout_version: LAYOUT_VERSION + 1,
            ..SharedConfig::new(&Config::default(), 1)
        };
        assert_eq!(
            shared.config(),
            Err(LayoutMismatch {
                found: LAYOUT_VERSION + 1
            })
        );
    }

    #[test]
    fn zeroed_block_is_rejected() {
        // A mapping created but never written must not be read as "radius 0, disabled".
        assert!(SharedConfig::default().config().is_err());
    }

    #[test]
    fn decoding_clamps_hostile_values() {
        let shared = SharedConfig {
            radius_px: u32::MAX,
            idle_opacity_pct: 1000,
            max_opacity_pct: 1000,
            ..SharedConfig::new(&Config::default(), 1)
        };
        let cfg = shared.config().unwrap();
        assert_eq!(cfg.radius_px, crate::config::MAX_RADIUS_PX);
        assert_eq!(cfg.idle_opacity_pct, 100);
        assert_eq!(cfg.max_opacity_pct, 100);
    }
}
