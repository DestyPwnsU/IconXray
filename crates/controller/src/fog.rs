//! Optional desktop fog layer: a click-through, non-activating layered window that tints the desktop and clears
//! around the cursor in the same shape as the icon reveal.
//!
//! Safety rules (see TODO 11 / `docs/plans/11-fog-overlay-and-cursor-halo.md`):
//! - Never topmost: the window is placed at the bottom of the z-order, so it can only sit above the desktop and
//!   never over normal windows or the taskbar. If Windows refuses to order it there, the fog is simply not seen.
//! - Click-through and no-activate styles: it never takes focus or mouse input.
//! - Opacity is hard-capped in `flashlight_core::config::FogSettings` (25 % maximum); this module only draws the
//!   sanitized value.
//! - Any failure (window, bitmap, redraw) turns the layer off and logs a warning; the desktop stays normal.
//! - Off by default: no window, no timer and no GDI objects exist while the setting is off.

use flashlight_core::config::{Config, FogSettings, HALO_ALPHA};
use flashlight_core::draw::{fog_clear_pct, halo_ring};
use flashlight_core::Point;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION, CreateCompatibleDC,
    CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, HBITMAP, HDC, HGDIOBJ, ReleaseDC, SelectObject,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForSystem;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetCursorPos, GetSystemMetrics, HTTRANSPARENT, HWND_BOTTOM,
    MA_NOACTIVATE, RegisterClassW, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, SW_SHOWNOACTIVATE, SetWindowPos, ShowWindow, ULW_ALPHA,
    UpdateLayeredWindow, WM_MOUSEACTIVATE, WM_NCHITTEST, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::{PCWSTR, w};

const CLASS_NAME: PCWSTR = w!("IconXray.Fog");

/// Cursor poll interval while the fog is visible (about 30 checks per second).
pub const POLL_MS: u32 = 33;

/// Ticks between z-order re-checks while the cursor is still (about once per second).
const REASSERT_TICKS: u32 = 30;

#[derive(Default)]
pub struct FogLayer {
    hwnd: Option<HWND>,
    fog: FogSettings,
    reveal: Config,
    dpi: u32,
    memdc: HDC,
    bitmap: HBITMAP,
    old_bitmap: HGDIOBJ,
    pixels: *mut u32,
    width: i32,
    height: i32,
    origin_x: i32,
    origin_y: i32,
    last_cursor: Option<(i32, i32)>,
    dirty: bool,
    ticks: u32,
}

impl FogLayer {
    pub fn new() -> Self {
        Self::default()
    }

    /// True while the fog window exists.
    pub fn is_active(&self) -> bool {
        self.hwnd.is_some()
    }

    /// Applies new settings. Creates or updates the layer when enabled, removes it when disabled.
    /// Every value is clamped here again, so a bad config can never raise the opacity above the hard cap.
    pub fn update(&mut self, fog: FogSettings, reveal: Config) {
        let fog = fog.sanitized();
        if !fog.is_active() {
            self.off();
            return;
        }
        self.fog = fog;
        self.reveal = reveal;
        self.dpi = unsafe { GetDpiForSystem() }.max(96);
        if self.hwnd.is_none() {
            // SAFETY: creation uses only our own class and handles; every failure path cleans up.
            let created = unsafe { self.create() };
            if let Err(e) = created {
                log::warn!("Fog layer unavailable: {e}");
                self.off();
                return;
            }
        }
        self.dirty = true;
        self.redraw();
    }

    /// Removes the window and frees every GDI object. Safe to call more than once.
    pub fn off(&mut self) {
        if let Some(hwnd) = self.hwnd.take() {
            // SAFETY: our own window; destroy removes it from the screen at once.
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
        }
        // SAFETY: each handle was created by us and is released once.
        unsafe {
            if !self.old_bitmap.0.is_null() && !self.memdc.0.is_null() {
                let _ = SelectObject(self.memdc, self.old_bitmap);
            }
            if !self.bitmap.0.is_null() {
                let _ = DeleteObject(HGDIOBJ(self.bitmap.0));
            }
            if !self.memdc.0.is_null() {
                let _ = DeleteDC(self.memdc);
            }
        }
        self.bitmap = HBITMAP::default();
        self.old_bitmap = HGDIOBJ::default();
        self.memdc = HDC::default();
        self.pixels = std::ptr::null_mut();
        self.last_cursor = None;
        self.dirty = false;
    }

    /// Polled about 30 times a second while the fog is visible. Redraws only when the cursor moved.
    pub fn tick(&mut self) {
        let Some(hwnd) = self.hwnd else { return };
        let mut p = POINT::default();
        // SAFETY: out-pointer to a local.
        let cursor = unsafe { GetCursorPos(&mut p) }.is_ok().then_some((p.x, p.y));
        self.ticks = self.ticks.wrapping_add(1);
        let reassert = self.ticks % REASSERT_TICKS == 0;
        if cursor != self.last_cursor || self.dirty || reassert {
            self.push_bottom(hwnd);
            self.redraw();
        }
    }

    fn push_bottom(&self, hwnd: HWND) {
        // SAFETY: plain z-order call on our own window; never activates it.
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_BOTTOM),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }

    unsafe fn create(&mut self) -> windows::core::Result<()> {
        // SAFETY: querying our own module handle.
        let instance = unsafe { GetModuleHandleW(None) }?;
        let class = WNDCLASSW {
            lpfnWndProc: Some(fog_proc),
            hInstance: instance.into(),
            lpszClassName: CLASS_NAME,
            ..Default::default()
        };
        // SAFETY: class registration is idempotent for our own class name.
        let _ = unsafe { RegisterClassW(&class) };
        let (x, y, w, h) = virtual_bounds();
        if w <= 0 || h <= 0 {
            return Err(windows::core::Error::new(
                windows::Win32::Foundation::E_FAIL,
                "empty virtual screen",
            ));
        }
        // SAFETY: our own class, no parent, no menu, no activation.
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                CLASS_NAME,
                w!("IconXray fog"),
                WS_POPUP,
                x,
                y,
                w,
                h,
                None,
                None,
                Some(instance.into()),
                None,
            )
        }?;

        // SAFETY: every handle is created and checked below; on error everything is released again.
        let built = unsafe { build_surface(w, h) };
        let (memdc, bitmap, old_bitmap, pixels) = match built {
            Ok(surface) => surface,
            Err(e) => {
                let _ = unsafe { DestroyWindow(hwnd) };
                return Err(e);
            }
        };
        self.hwnd = Some(hwnd);
        self.memdc = memdc;
        self.bitmap = bitmap;
        self.old_bitmap = old_bitmap;
        self.pixels = pixels.cast::<u32>();
        self.width = w;
        self.height = h;
        self.origin_x = x;
        self.origin_y = y;
        self.last_cursor = None;
        self.dirty = true;

        // SAFETY: show without activating and place directly above the desktop, below every normal window.
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_BOTTOM),
                x,
                y,
                w,
                h,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
        Ok(())
    }

    /// Paints the whole layer: constant fog everywhere, cleared around the cursor in the reveal shape.
    fn redraw(&mut self) {
        let Some(hwnd) = self.hwnd else { return };
        if self.pixels.is_null() || self.width <= 0 || self.height <= 0 {
            return;
        }
        let fog = self.fog.sanitized();
        // Halo can be on without fog; then the layer is fully transparent except for the ring.
        let alpha = if fog.enabled { u32::from(fog.alpha_byte()) } else { 0 };
        let r = (fog.color_rgb >> 16) & 0xFF;
        let g = (fog.color_rgb >> 8) & 0xFF;
        let b = fog.color_rgb & 0xFF;
        let base = if alpha > 0 { premultiplied(r, g, b, alpha) } else { 0 };
        let halo_pixel = premultiplied(255, 255, 255, u32::from(HALO_ALPHA));
        let len = (self.width as usize) * (self.height as usize);
        // SAFETY: `pixels` points to a DIB of `width * height` 32-bit pixels that lives as long as `self`.
        let buffer = unsafe { std::slice::from_raw_parts_mut(self.pixels, len) };
        buffer.fill(base);

        let mut p = POINT::default();
        // SAFETY: out-pointer to a local.
        let cursor = unsafe { GetCursorPos(&mut p) }
            .ok()
            .map(|()| Point::new(p.x, p.y));
        self.last_cursor = cursor.map(|c| (c.x, c.y));
        self.dirty = false;

        if let Some(cursor) = cursor
            && (alpha > 0 || fog.halo)
        {
            let scaled = Config {
                radius_px: Config::scale_radius_px(self.reveal.radius_px, self.dpi),
                inner_radius_px: Config::scale_radius_px(self.reveal.inner_radius_px, self.dpi),
                outer_radius_px: Config::scale_radius_px(self.reveal.outer_radius_px, self.dpi),
                ..self.reveal
            };
            let reach = match scaled.mode {
                flashlight_core::config::RevealMode::Xray => scaled.outer_radius_px,
                flashlight_core::config::RevealMode::Flashlight => {
                    scaled.radius_px + (scaled.radius_px / 4).max(24)
                }
            };
            let cx = cursor.x - self.origin_x;
            let cy = cursor.y - self.origin_y;
            let reach = i64::from(reach) + 2;
            let x0 = (i64::from(cx) - reach).clamp(0, i64::from(self.width)) as i32;
            let x1 = (i64::from(cx) + reach + 1).clamp(0, i64::from(self.width)) as i32;
            let y0 = (i64::from(cy) - reach).clamp(0, i64::from(self.height)) as i32;
            let y1 = (i64::from(cy) + reach + 1).clamp(0, i64::from(self.height)) as i32;
            for y in y0..y1 {
                let sy = self.origin_y + y;
                let row = (y as usize) * (self.width as usize);
                for x in x0..x1 {
                    let screen = Point::new(self.origin_x + x, sy);
                    // The halo ring stays on top of the fog hole so the reveal boundary is always visible.
                    if fog.halo && halo_ring(&scaled, cursor, screen) {
                        buffer[row + x as usize] = halo_pixel;
                        continue;
                    }
                    if alpha > 0 {
                        let clear = fog_clear_pct(&scaled, cursor, screen);
                        if clear > 0 {
                            let a = (alpha * (100 - clear.min(100)) + 50) / 100;
                            buffer[row + x as usize] = premultiplied(r, g, b, a);
                        }
                    }
                }
            }
        }

        // SAFETY: the bitmap is selected into `memdc` and holds `width x height` premultiplied pixels.
        let result = unsafe {
            let dst = POINT {
                x: self.origin_x,
                y: self.origin_y,
            };
            let size = SIZE {
                cx: self.width,
                cy: self.height,
            };
            let src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            UpdateLayeredWindow(
                hwnd,
                None,
                Some(&dst),
                Some(&size),
                Some(self.memdc),
                Some(&src),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
        };
        if let Err(e) = result {
            log::warn!("Fog layer redraw failed, turning it off: {e}");
            self.off();
        }
    }
}

impl Drop for FogLayer {
    fn drop(&mut self) {
        self.off();
    }
}

/// Premultiplied pixel in DIB byte order (blue, green, red, alpha) as one little-endian `u32`.
fn premultiplied(r: u32, g: u32, b: u32, a: u32) -> u32 {
    let a = a.min(255);
    let pr = (r * a + 127) / 255;
    let pg = (g * a + 127) / 255;
    let pb = (b * a + 127) / 255;
    pb | (pg << 8) | (pr << 16) | (a << 24)
}

fn virtual_bounds() -> (i32, i32, i32, i32) {
    // SAFETY: plain system metric queries.
    unsafe {
        (
            GetSystemMetrics(SM_XVIRTUALSCREEN),
            GetSystemMetrics(SM_YVIRTUALSCREEN),
            GetSystemMetrics(SM_CXVIRTUALSCREEN),
            GetSystemMetrics(SM_CYVIRTUALSCREEN),
        )
    }
}

type Surface = (HDC, HBITMAP, HGDIOBJ, *mut std::ffi::c_void);

/// Creates the memory DC and the top-down 32-bit DIB section for a `w x h` layer.
unsafe fn build_surface(w: i32, h: i32) -> windows::core::Result<Surface> {
    // SAFETY: plain GDI setup; partial results are cleaned up on error.
    unsafe {
        let screen_dc = GetDC(None);
        if screen_dc.0.is_null() {
            return Err(windows::core::Error::new(
                windows::Win32::Foundation::E_FAIL,
                "GetDC failed",
            ));
        }
        let memdc = CreateCompatibleDC(Some(screen_dc));
        if memdc.0.is_null() {
            let _ = ReleaseDC(None, screen_dc);
            return Err(windows::core::Error::new(
                windows::Win32::Foundation::E_FAIL,
                "CreateCompatibleDC failed",
            ));
        }
        let mut bmi = BITMAPINFO::default();
        bmi.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        };
        let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
        let bitmap = match CreateDIBSection(Some(screen_dc), &bmi, DIB_RGB_COLORS, &mut bits, None, 0) {
            Ok(b) if !bits.is_null() => b,
            Ok(_) => {
                let _ = DeleteDC(memdc);
                let _ = ReleaseDC(None, screen_dc);
                return Err(windows::core::Error::new(
                    windows::Win32::Foundation::E_FAIL,
                    "CreateDIBSection returned no pixels",
                ));
            }
            Err(e) => {
                let _ = DeleteDC(memdc);
                let _ = ReleaseDC(None, screen_dc);
                return Err(e);
            }
        };
        let _ = ReleaseDC(None, screen_dc);
        let old = SelectObject(memdc, HGDIOBJ(bitmap.0));
        Ok((memdc, bitmap, old, bits))
    }
}

unsafe extern "system" fn fog_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        // Belt and braces next to WS_EX_TRANSPARENT: never take a click or the focus.
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        // SAFETY: default handling with our own arguments.
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn premultiplied_pixel_layout_matches_dib_bytes() {
        // Black fog at 25 %: blue=green=red=0, alpha=64.
        assert_eq!(premultiplied(0, 0, 0, 64), 0x4000_0000);
        // White at 100 % is opaque white.
        assert_eq!(premultiplied(255, 255, 255, 255), 0xFFFF_FFFF);
        // Red at ~50 % is premultiplied: r=128, g=b=0, alpha=128.
        assert_eq!(premultiplied(255, 0, 0, 128), 0x8080_0000);
        // Alpha above 255 is clamped.
        assert_eq!(premultiplied(255, 255, 255, 999), 0xFFFF_FFFF);
    }

    #[test]
    fn fog_is_off_until_enabled() {
        let mut fog = FogLayer::new();
        fog.update(FogSettings::default(), Config::default());
        assert!(!fog.is_active());
        fog.update(
            FogSettings {
                halo: true,
                ..FogSettings::default()
            },
            Config::default(),
        );
        assert!(fog.is_active(), "halo alone creates the layer");
        fog.off();
        assert!(!fog.is_active());
    }
}
