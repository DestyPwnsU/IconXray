//! Per-item target alpha.

use crate::config::{Config, RevealMode};
use crate::geometry::{Point, Rect};

/// Item fully drawn.
pub const OPAQUE: u8 = 255;
/// Item not drawn; the wallpaper shows through.
pub const HIDDEN: u8 = 0;

/// What decides an item's target alpha.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ItemState {
    /// Always drawn: selected, being renamed, or any item while a drag runs.
    pub forced: bool,
    /// The item's bounds lie within the reveal radius (flashlight mode).
    pub near_cursor: bool,
    /// The mouse has rested longer than `hide_after_idle_ms`.
    pub idle: bool,
    /// Distance from cursor to nearest icon edge in physical px; u32::MAX when no cursor.
    pub distance_px: u32,
    /// Stable-ish per-icon index used for gentle desynced twinkle.
    pub item_index: u32,
    /// Monotonic time for animation (ms).
    pub now_ms: u64,
}

/// True if `rect` lies within `radius_px` of the cursor. No cursor (not over the desktop) means false.
pub fn near_cursor(cursor: Option<Point>, rect: Rect, radius_px: u32) -> bool {
    cursor.is_some_and(|p| rect.within_radius(p, radius_px))
}

pub fn near_cursor_shape(cursor: Option<Point>, rect: Rect, radius_px: u32, shape: u8) -> bool {
    cursor.is_some_and(|p| rect.within_radius_shape(p, radius_px, shape))
}

pub fn cursor_distance(cursor: Option<Point>, rect: Rect) -> u32 {
    cursor_distance_shape(cursor, rect, 0)
}

pub fn cursor_distance_shape(cursor: Option<Point>, rect: Rect, shape: u8) -> u32 {
    match cursor {
        Some(p) => {
            let d = rect.distance_sq_shape(p, shape);
            let d = d.min(u64::from(u32::MAX));
            (d as f64).sqrt().round() as u32
        }
        None => u32::MAX,
    }
}

pub fn pct_to_alpha(pct: u32) -> u8 {
    let pct = pct.min(100);
    ((pct * 255 + 50) / 100) as u8
}

/// How clear the fog layer is at `point` for a cursor at `cursor`: 0 = full fog, 100 = fully clear.
///
/// Mirrors the icon reveal so the fog hole and the icons agree: X-Ray clears fully inside `inner_radius_px` and
/// fades back to full fog at `outer_radius_px` (same quadratic ease as the icon alpha); Flashlight clears fully
/// inside `radius_px` and has a short soft edge.
pub fn fog_clear_pct(config: &Config, cursor: Point, point: Point) -> u32 {
    let origin = Rect::new(cursor.x, cursor.y, cursor.x, cursor.y);
    let dist = (origin.distance_sq_shape(point, config.shape.index()) as f64).sqrt();
    let ramp = |from: f64, to: f64| -> u32 {
        if dist <= from {
            100
        } else if to <= from || dist >= to {
            0
        } else {
            let t = (dist - from) / (to - from);
            (100.0 * (1.0 - t * t)).round() as u32
        }
    };
    match config.mode {
        RevealMode::Xray => {
            let inner = f64::from(config.inner_radius_px);
            let outer = f64::from(config.outer_radius_px.max(config.inner_radius_px));
            ramp(inner, outer)
        }
        RevealMode::Flashlight => {
            let radius = f64::from(config.radius_px);
            let feather = (radius * 0.25).max(24.0);
            ramp(radius, radius + feather)
        }
    }
}

/// True when `point` lies on the visible boundary ring of the reveal shape around `cursor`.
///
/// The ring follows the same shape metric as the fog hole and icon reveal: X-Ray uses the outer radius, Flashlight
/// uses its radius. Width is fixed in physical pixels so the halo stays a thin cue, never a big overlay.
pub fn halo_ring(config: &Config, cursor: Point, point: Point) -> bool {
    let origin = Rect::new(cursor.x, cursor.y, cursor.x, cursor.y);
    let dist = (origin.distance_sq_shape(point, config.shape.index()) as f64).sqrt();
    let boundary = match config.mode {
        RevealMode::Xray => f64::from(config.outer_radius_px.max(config.inner_radius_px)),
        RevealMode::Flashlight => f64::from(config.radius_px),
    };
    (dist - boundary).abs() <= f64::from(crate::config::HALO_HALF_WIDTH_PX)
}

/// Opacity of items away from the cursor / at rest.
/// Note: fade controls animation, not the target opacity. Min/max opacity caps still apply.
pub fn idle_alpha(config: &Config) -> u8 {
    pct_to_alpha(config.idle_opacity_pct)
}

pub fn active_alpha(config: &Config) -> u8 {
    pct_to_alpha(config.max_opacity_pct.max(config.idle_opacity_pct))
}

fn lerp_alpha(a: u8, b: u8, t_num: u32, t_den: u32) -> u8 {
    if t_den == 0 {
        return b;
    }
    let a = i32::from(a);
    let b = i32::from(b);
    let t_num = t_num.min(t_den) as i32;
    let t_den = t_den as i32;
    let v = a + ((b - a) * t_num + t_den / 2) / t_den;
    v.clamp(0, 255) as u8
}

fn twinkle_factor(config: &Config, state: ItemState) -> i32 {
    if !config.twinkle || config.twinkle_strength_pct == 0 {
        return 0;
    }
    // Fast, lively, per-icon desynced twinkle. Mixed waves so icons don't blink in unison.
    let idx = state.item_index as u64;
    let t = state.now_ms as f64;
    let speed = (config.twinkle_speed_ms.max(200) as f64) / 1000.0;
    // base frequencies (Hz-ish), varied per icon
    let f1 = (0.90 / speed) * (0.75 + ((idx % 7) as f64) * 0.09);
    let f2 = (1.70 / speed) * (0.70 + ((idx % 5) as f64) * 0.11);
    let f3 = (2.60 / speed) * (0.80 + ((idx % 3) as f64) * 0.10);
    let p1 = (idx.wrapping_mul(37) % 628) as f64 / 100.0;
    let p2 = (idx.wrapping_mul(91) % 628) as f64 / 100.0;
    let p3 = (idx.wrapping_mul(53) % 628) as f64 / 100.0;
    let s = (t * 0.001 * std::f64::consts::TAU * f1 + p1).sin() * 0.55
        + (t * 0.001 * std::f64::consts::TAU * f2 + p2).sin() * 0.30
        + (t * 0.001 * std::f64::consts::TAU * f3 + p3).sin() * 0.15;
    // occasional soft sparkle pop per icon (deterministic, desynced)
    let pop_period = 900 + (idx % 9) * 170;
    let phase = (state.now_ms.wrapping_add(idx * 131)) % pop_period;
    let pop = if phase < 90 {
        (1.0 - (phase as f64 / 90.0)) * 0.35
    } else {
        0.0
    };
    let v = (s + pop).clamp(-1.0, 1.0);
    (v * 500.0) as i32
}

/// The alpha an item should settle at.
pub fn target_alpha(config: &Config, state: ItemState) -> u8 {
    if !config.enabled {
        return OPAQUE;
    }
    let max_a = active_alpha(config);
    if state.forced {
        return max_a;
    }
    let idle_a = idle_alpha(config);
    if state.idle {
        return idle_a;
    }

    let mut base = match config.mode {
        RevealMode::Flashlight => {
            if state.near_cursor {
                max_a
            } else {
                idle_a
            }
        }
        RevealMode::Xray => {
            let inner = config.inner_radius_px;
            let outer = config.outer_radius_px.max(inner);
            let d = state.distance_px;
            if d <= inner {
                max_a
            } else if d >= outer {
                idle_a
            } else {
                // Gradient: inner -> max, outer -> idle.
                let span = outer - inner;
                let t = d - inner;
                // smoothstep-ish feel via quadratic ease; cheap integer math
                // t_norm in 0..1
                let eased_num = t * t; // 0..span^2
                let eased_den = span * span;
                lerp_alpha(max_a, idle_a, eased_num, eased_den)
            }
        }
    };

    // Twinkle while revealed/near reveal (not when fully hidden at rest). Keep gentle and capped.
    let reveal_band = max_a.saturating_sub(idle_a);
    if config.twinkle && base > idle_a && reveal_band > 0 {
        let strength = config.twinkle_strength_pct.min(100) as i32;
        // Stronger near fully revealed, softer near edge.
        let proximity = ((base as i32 - idle_a as i32) * 100) / (reveal_band as i32);
        let delta = (twinkle_factor(config, state) * strength * reveal_band as i32 * proximity) / (500 * 100 * 100);
        let v = (base as i32 + delta).clamp(idle_a as i32, max_a as i32);
        base = v as u8;
    }

    base
}

/// True once the mouse has rested at least `hide_after_idle_ms`; never when that is 0 or the mouse never moved.
pub fn is_idle(config: &Config, ms_since_last_move: Option<u64>) -> bool {
    config.hide_after_idle_ms > 0 && ms_since_last_move.is_some_and(|ms| ms >= u64::from(config.hide_after_idle_ms))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ICON: Rect = Rect::new(0, 0, 80, 100);

    fn near() -> ItemState {
        ItemState {
            near_cursor: true,
            distance_px: 0,
            ..Default::default()
        }
    }

    fn base_flashlight() -> Config {
        Config {
            mode: RevealMode::Flashlight,
            ..Config::default()
        }
    }

    #[test]
    fn near_cursor_uses_radius() {
        assert!(near_cursor(Some(Point::new(200, 50)), ICON, 120));
        assert!(!near_cursor(Some(Point::new(201, 50)), ICON, 120));
        assert!(!near_cursor(None, ICON, 10_000));
    }

    #[test]
    fn near_items_are_opaque_others_use_idle_opacity() {
        let cfg = Config {
            idle_opacity_pct: 20,
            mode: RevealMode::Flashlight,
            ..Config::default()
        };
        assert_eq!(target_alpha(&cfg, near()), OPAQUE);
        assert_eq!(target_alpha(&cfg, ItemState::default()), 51);
    }

    #[test]
    fn idle_hides_near_items_but_not_forced_ones() {
        let cfg = base_flashlight();
        let idle_near = ItemState { idle: true, ..near() };
        assert_eq!(target_alpha(&cfg, idle_near), HIDDEN);
        let idle_forced = ItemState {
            forced: true,
            idle: true,
            near_cursor: false,
            distance_px: 999,
            ..Default::default()
        };
        assert_eq!(target_alpha(&cfg, idle_forced), OPAQUE);
    }

    #[test]
    fn disabled_draws_everything() {
        let cfg = Config {
            enabled: false,
            mode: RevealMode::Flashlight,
            ..Config::default()
        };
        assert_eq!(target_alpha(&cfg, ItemState::default()), OPAQUE);
    }

    #[test]
    fn fade_false_still_respects_opacity_caps() {
        // fade controls animation timing (snap), not opacity caps/min visibility.
        let cfg = Config {
            fade: false,
            idle_opacity_pct: 60,
            max_opacity_pct: 100,
            mode: RevealMode::Flashlight,
            ..Config::default()
        };
        assert_eq!(target_alpha(&cfg, ItemState::default()), 153);
        let revealed = ItemState {
            near_cursor: true,
            distance_px: 0,
            ..Default::default()
        };
        assert_eq!(target_alpha(&cfg, revealed), OPAQUE);
    }

    #[test]
    fn idle_opacity_maps_to_full_alpha_range() {
        let at = |pct| {
            idle_alpha(&Config {
                idle_opacity_pct: pct,
                ..Config::default()
            })
        };
        assert_eq!((at(0), at(50), at(100)), (0, 128, 255));
    }

    #[test]
    fn idle_threshold() {
        let cfg = Config {
            hide_after_idle_ms: 1500,
            ..Config::default()
        };
        assert!(!is_idle(&cfg, Some(1499)));
        assert!(is_idle(&cfg, Some(1500)));
        assert!(!is_idle(&cfg, None));
        let never = Config {
            hide_after_idle_ms: 0,
            ..cfg
        };
        assert!(!is_idle(&never, Some(u64::MAX)));
    }

    #[test]
    fn xray_gradient_inner_outer() {
        let cfg = Config {
            mode: RevealMode::Xray,
            inner_radius_px: 100,
            outer_radius_px: 200,
            idle_opacity_pct: 0,
            max_opacity_pct: 100,
            fade: true,
            ..Config::default()
        };
        let at = |d| {
            target_alpha(
                &cfg,
                ItemState {
                    distance_px: d,
                    near_cursor: d <= 200,
                    ..Default::default()
                },
            )
        };
        assert_eq!(at(0), 255);
        assert_eq!(at(100), 255);
        assert_eq!(at(200), 0);
        let mid = at(150);
        assert!(mid > 0 && mid < 255, "mid={mid}");
        // closer should be more visible
        assert!(at(120) > at(180));
    }

    #[test]
    fn opacity_caps_apply() {
        let cfg = Config {
            mode: RevealMode::Xray,
            inner_radius_px: 10,
            outer_radius_px: 20,
            idle_opacity_pct: 10, // ghost floor
            max_opacity_pct: 80,
            fade: true,
            ..Config::default()
        };
        let far = target_alpha(
            &cfg,
            ItemState {
                distance_px: 100,
                ..Default::default()
            },
        );
        let near = target_alpha(
            &cfg,
            ItemState {
                distance_px: 0,
                near_cursor: true,
                ..Default::default()
            },
        );
        assert!((25..=26).contains(&far), "far={far}"); // ~10%
        assert!(near == 204, "near={near}"); // 80%
        assert!(near > far);
    }

    #[test]
    fn halo_ring_sits_on_the_reveal_boundary() {
        let cursor = Point::new(0, 0);
        let xray = Config {
            mode: RevealMode::Xray,
            inner_radius_px: 20,
            outer_radius_px: 100,
            ..Config::default()
        };
        assert!(halo_ring(&xray, cursor, Point::new(100, 0)));
        assert!(halo_ring(&xray, cursor, Point::new(0, 99)));
        assert!(!halo_ring(&xray, cursor, Point::new(0, 0)));
        assert!(!halo_ring(&xray, cursor, Point::new(150, 0)));
        let flash = Config {
            mode: RevealMode::Flashlight,
            radius_px: 160,
            ..Config::default()
        };
        assert!(halo_ring(&flash, cursor, Point::new(160, 0)));
        assert!(!halo_ring(&flash, cursor, Point::new(80, 0)));
        let square = Config {
            mode: RevealMode::Flashlight,
            shape: crate::config::RevealShape::Square,
            radius_px: 160,
            ..Config::default()
        };
        assert!(halo_ring(&square, cursor, Point::new(140, 160)), "top edge");
        assert!(halo_ring(&square, cursor, Point::new(160, 100)), "right edge");
        assert!(!halo_ring(&square, cursor, Point::new(100, 100)), "inside the square");
        assert!(!halo_ring(&square, cursor, Point::new(190, 190)), "outside the square");
    }

    #[test]
    fn fog_hole_follows_the_reveal_settings() {
        let cursor = Point::new(0, 0);
        let xray = Config {
            mode: RevealMode::Xray,
            inner_radius_px: 20,
            outer_radius_px: 100,
            ..Config::default()
        };
        assert_eq!(fog_clear_pct(&xray, cursor, Point::new(0, 0)), 100);
        assert_eq!(fog_clear_pct(&xray, cursor, Point::new(15, 0)), 100);
        assert_eq!(fog_clear_pct(&xray, cursor, Point::new(100, 0)), 0);
        assert_eq!(fog_clear_pct(&xray, cursor, Point::new(500, 0)), 0);
        let mid = fog_clear_pct(&xray, cursor, Point::new(60, 0));
        assert!(mid > 50 && mid < 100, "soft gradient inside the outer radius: {mid}");

        let flash = Config {
            mode: RevealMode::Flashlight,
            radius_px: 160,
            ..Config::default()
        };
        assert_eq!(fog_clear_pct(&flash, cursor, Point::new(150, 0)), 100);
        assert_eq!(fog_clear_pct(&flash, cursor, Point::new(500, 0)), 0);
        assert!(fog_clear_pct(&flash, cursor, Point::new(180, 0)) > 0, "short soft edge");
    }
}
