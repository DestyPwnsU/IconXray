//! Bare-bones but friendlier Win32 settings window for IconXray.

#![allow(unsafe_op_in_unsafe_fn)]

use std::cell::RefCell;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{DEFAULT_GUI_FONT, GetStockObject, HGDIOBJ};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{TBM_SETPOS, TBM_SETRANGE, TRACKBAR_CLASSW, WC_BUTTONW, WC_COMBOBOXW, WC_STATICW};
use windows::Win32::UI::WindowsAndMessaging::{
    BS_AUTOCHECKBOX, CB_ADDSTRING, CB_GETCURSEL, CB_SETCURSEL, CBS_DROPDOWNLIST, CREATESTRUCTW,
    CreateWindowExW, DefWindowProcW, DestroyWindow, EN_KILLFOCUS, GetDlgItem, GetWindowLongPtrW, GetWindowRect,
    GetWindowTextLengthW, GetWindowTextW, HMENU, IDC_ARROW,
    IsWindowVisible, KillTimer, LoadCursorW, PostMessageW, RegisterClassW, SendMessageW, SetForegroundWindow,
    SetTimer, SetWindowLongPtrW, SetWindowTextW, ShowWindow, SW_HIDE, SW_SHOW, SW_SHOWNORMAL, WINDOW_STYLE, WM_APP,
    WM_CLOSE, WM_COMMAND, WM_CREATE, WM_DESTROY, WM_HSCROLL, WM_NCDESTROY, WM_SETFONT, WM_TIMER, WNDCLASSW,
    WS_CAPTION, WS_CHILD, WS_EX_TOOLWINDOW, WS_SYSMENU, WS_TABSTOP, WS_VISIBLE,
};
use windows::Win32::UI::Shell::ShellExecuteW;

use windows::core::{PCWSTR, w};

use crate::config_file::{self, FileConfig};

pub const WM_SETTINGS_SAVED: u32 = WM_APP + 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab { Home, Settings, About }

const CLASS_NAME: PCWSTR = w!("IconXray.Settings");

const ID_TAB_HOME: i32 = 90;
const ID_TAB_SETTINGS: i32 = 91;
const ID_TAB_ABOUT: i32 = 92;
const ID_MODE: i32 = 100;
const ID_SHAPE: i32 = 117;
const ID_INNER: i32 = 101;
const ID_OUTER: i32 = 102;
const ID_RADIUS: i32 = 103;
const ID_IDLE_OPACITY: i32 = 104;
const ID_MAX_OPACITY: i32 = 105;
const ID_FADE: i32 = 106;
const ID_FADE_IN: i32 = 107;
const ID_FADE_OUT: i32 = 108;
const ID_FADE_FPS: i32 = 109;
const ID_HIDE_IDLE: i32 = 110;
const ID_HOTKEY: i32 = 111;
const ID_ALWAYS_SELECTED: i32 = 112;
const ID_AUTOSTART: i32 = 113;
const ID_TWINKLE: i32 = 114;
const ID_TWINKLE_STRENGTH: i32 = 115;
const ID_TWINKLE_SPEED: i32 = 116;
const ID_CANCEL: i32 = 121;
const ID_ABOUT: i32 = 122;
const ID_OPEN_CONFIG: i32 = 123;
const ID_OPEN_LOGS: i32 = 124;
const ID_PRESET_XRAY: i32 = 130;
const ID_PRESET_FLASHLIGHT: i32 = 131;
const ID_PRESET_GHOST: i32 = 132;
const ID_PRESET_TWINKLE: i32 = 133;
const ID_PRESET_PINPOINT: i32 = 134;
const ID_PRESET_DESC: i32 = 135;
const ID_START_IN_TRAY: i32 = 136;
const ID_OPEN_GITHUB: i32 = 138;
const ID_LBL_HDR: i32 = 300;
const ID_LBL_MODE: i32 = 301;
const ID_LBL_SHAPE: i32 = 302;
const ID_LBL_INNER_NAME: i32 = 303;
const ID_LBL_OUTER_NAME: i32 = 304;
const ID_LBL_RADIUS_NAME: i32 = 305;
const ID_LBL_IDLE_NAME: i32 = 306;
const ID_LBL_MAX_NAME: i32 = 307;
const ID_LBL_FADE_IN_NAME: i32 = 308;
const ID_LBL_FADE_OUT_NAME: i32 = 309;
const ID_LBL_FPS_NAME: i32 = 310;
const ID_LBL_HIDE_NAME: i32 = 311;
const ID_LBL_TWINKLE_STRENGTH_NAME: i32 = 312;
const ID_LBL_TWINKLE_SPEED_NAME: i32 = 313;
const ID_LBL_HOTKEY: i32 = 314;
const ID_LBL_SETTINGS_HDR: i32 = 315;
const ID_LBL_SETTINGS_NOTE: i32 = 316;
const ID_LBL_ABOUT_BODY: i32 = 317;
const ID_LBL_ABOUT_LICENSE: i32 = 318;
const ID_LBL_ABOUT_VERSION: i32 = 319;

const ID_LBL_INNER: i32 = 201;
const ID_LBL_OUTER: i32 = 202;
const ID_LBL_RADIUS: i32 = 203;
const ID_LBL_IDLE: i32 = 204;
const ID_LBL_MAX: i32 = 205;
const ID_LBL_FADE_IN: i32 = 206;
const ID_LBL_FADE_OUT: i32 = 207;
const ID_LBL_FPS: i32 = 208;
const ID_LBL_HIDE: i32 = 209;
const ID_LBL_TWINKLE_STRENGTH: i32 = 210;
const ID_LBL_TWINKLE_SPEED: i32 = 211;

struct UiState {
    parent: HWND,
    config_path: std::path::PathBuf,
    tab: Tab,
}

thread_local! {
    static UI_HWND: RefCell<Option<isize>> = const { RefCell::new(None) };
}

pub fn show(parent: HWND, config_path: std::path::PathBuf, cfg: &FileConfig, autostart: bool, tab: Tab) {
    unsafe {
        if let Some(hwnd) = UI_HWND.with(|c| *c.borrow()) {
            let hwnd = HWND(hwnd as *mut _);
            if IsWindowVisible(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_SHOW);
                let _ = SetForegroundWindow(hwnd);
                set_tab(hwnd, tab);
                return;
            }
        }
        let _ = create_window(parent, config_path, cfg.clone(), autostart, tab);
    }
}

unsafe fn create_window(parent: HWND, config_path: std::path::PathBuf, cfg: FileConfig, autostart: bool, tab: Tab) -> windows::core::Result<HWND> {
    let instance = GetModuleHandleW(None)?;
    let class = WNDCLASSW {
        lpfnWndProc: Some(wndproc),
        hInstance: instance.into(),
        lpszClassName: CLASS_NAME,
        hCursor: LoadCursorW(None, IDC_ARROW)?,
        hbrBackground: windows::Win32::Graphics::Gdi::HBRUSH((6) as *mut _),
        ..Default::default()
    };
    let _ = RegisterClassW(&class);

    let x = if cfg.settings_window_x == 0 { 120 } else { cfg.settings_window_x };
    let y0 = if cfg.settings_window_y == 0 { 120 } else { cfg.settings_window_y };
    let state = Box::new(UiState { parent, config_path, tab });
    let hwnd = CreateWindowExW(
        WS_EX_TOOLWINDOW,
        CLASS_NAME,
        w!("IconXray"),
        WS_CAPTION | WS_SYSMENU | WINDOW_STYLE(WS_VISIBLE.0),
        x,
        y0,
        730,
        720,
        None,
        None,
        Some(instance.into()),
        Some(Box::into_raw(state) as *const _),
    )?;

    let font = GetStockObject(DEFAULT_GUI_FONT);
    let lx = 16i32;
    let cx = 250i32;
    let vw = 280i32;
    let vx = 545i32;
    let rh = 30i32;
    let panel_y = 44i32;

    // Tabs stay fixed at the top.
    button(hwnd, font, ID_TAB_HOME, "Home", lx, 12, 90, 28);
    button(hwnd, font, ID_TAB_SETTINGS, "Settings", lx + 98, 12, 90, 28);
    button(hwnd, font, ID_TAB_ABOUT, "About", lx + 196, 12, 90, 28);

    // ---- Home panel --------------------------------------------------------------------------------------
    let mut y = panel_y;
    label(hwnd, font, "Home - pick a preset, then fine-tune. Changes save automatically.", lx, y, 680, 20, ID_LBL_HDR);
    y += 24;
    button(hwnd, font, ID_PRESET_XRAY, "X-Ray", lx, y, 90, 28);
    button(hwnd, font, ID_PRESET_FLASHLIGHT, "Flashlight", lx + 98, y, 100, 28);
    button(hwnd, font, ID_PRESET_GHOST, "Ghost", lx + 206, y, 80, 28);
    button(hwnd, font, ID_PRESET_TWINKLE, "Twinkle", lx + 294, y, 90, 28);
    button(hwnd, font, ID_PRESET_PINPOINT, "Pinpoint Snap", lx + 392, y, 120, 28);
    y += 32;
    label(hwnd, font, preset_desc(0), lx, y, 680, 34, ID_PRESET_DESC);
    y += 38;

    label(hwnd, font, "Reveal style (advanced)", lx, y, 200, 20, ID_LBL_MODE);
    let mode_combo = combo(hwnd, font, ID_MODE, cx, y - 2, 220, 120);
    add_combo(mode_combo, "X-Ray (soft gradient)");
    add_combo(mode_combo, "Flashlight (classic)");
    let mode_sel = if cfg.mode.eq_ignore_ascii_case("flashlight") { 1 } else { 0 };
    SendMessageW(mode_combo, CB_SETCURSEL, Some(WPARAM(mode_sel)), Some(LPARAM(0)));
    y += rh;

    label(hwnd, font, "Reveal shape", lx, y, 200, 20, ID_LBL_SHAPE);
    let shape_combo = combo(hwnd, font, ID_SHAPE, cx, y - 2, 220, 160);
    add_combo(shape_combo, "Circle");
    add_combo(shape_combo, "Square");
    add_combo(shape_combo, "Diamond");
    add_combo(shape_combo, "Triangle");
    add_combo(shape_combo, "Star");
    let shape_sel = match cfg.shape.to_ascii_lowercase().as_str() { "square" => 1, "diamond" => 2, "triangle" => 3, "star" => 4, _ => 0 };
    SendMessageW(shape_combo, CB_SETCURSEL, Some(WPARAM(shape_sel)), Some(LPARAM(0)));
    y += rh;

    slider_row(hwnd, font, "Inner clear zone", lx, cx, vw, vx, y, ID_INNER, ID_LBL_INNER, 0, 600, cfg.inner_radius as i32, "px", ID_LBL_INNER_NAME);
    y += rh;
    slider_row(hwnd, font, "Outer fade zone", lx, cx, vw, vx, y, ID_OUTER, ID_LBL_OUTER, 20, 1000, cfg.outer_radius as i32, "px", ID_LBL_OUTER_NAME);
    y += rh;
    slider_row(hwnd, font, "Flashlight radius", lx, cx, vw, vx, y, ID_RADIUS, ID_LBL_RADIUS, 20, 1000, cfg.radius as i32, "px", ID_LBL_RADIUS_NAME);
    y += rh;
    slider_row(hwnd, font, "Rest visibility (min)", lx, cx, vw, vx, y, ID_IDLE_OPACITY, ID_LBL_IDLE, 0, 100, cfg.idle_opacity as i32, "%", ID_LBL_IDLE_NAME);
    y += rh;
    slider_row(hwnd, font, "Reveal visibility (max)", lx, cx, vw, vx, y, ID_MAX_OPACITY, ID_LBL_MAX, 1, 100, cfg.max_opacity as i32, "%", ID_LBL_MAX_NAME);
    y += rh;

    checkbox(hwnd, font, ID_FADE, "Smooth fade animation", lx, y, 220, 22, cfg.fade);
    checkbox(hwnd, font, ID_TWINKLE, "Gentle twinkle when revealed", cx, y, 260, 22, cfg.twinkle);
    y += rh;
    slider_row(hwnd, font, "Fade in", lx, cx, vw, vx, y, ID_FADE_IN, ID_LBL_FADE_IN, 0, 2000, cfg.fade_in_ms as i32, "ms", ID_LBL_FADE_IN_NAME);
    y += rh;
    slider_row(hwnd, font, "Fade out", lx, cx, vw, vx, y, ID_FADE_OUT, ID_LBL_FADE_OUT, 0, 4000, cfg.fade_out_ms as i32, "ms", ID_LBL_FADE_OUT_NAME);
    y += rh;
    slider_row(hwnd, font, "Smoothness (FPS)", lx, cx, vw, vx, y, ID_FADE_FPS, ID_LBL_FPS, 10, 100, cfg.fade_fps as i32, "fps", ID_LBL_FPS_NAME);
    y += rh;
    slider_row(hwnd, font, "Hide after idle", lx, cx, vw, vx, y, ID_HIDE_IDLE, ID_LBL_HIDE, 0, 10000, cfg.hide_after_idle_ms as i32, "ms", ID_LBL_HIDE_NAME);
    y += rh;
    slider_row(hwnd, font, "Twinkle amount", lx, cx, vw, vx, y, ID_TWINKLE_STRENGTH, ID_LBL_TWINKLE_STRENGTH, 0, 100, cfg.twinkle_strength as i32, "%", ID_LBL_TWINKLE_STRENGTH_NAME);
    y += rh;
    slider_row(hwnd, font, "Twinkle speed", lx, cx, vw, vx, y, ID_TWINKLE_SPEED, ID_LBL_TWINKLE_SPEED, 200, 5000, cfg.twinkle_speed_ms as i32, "ms", ID_LBL_TWINKLE_SPEED_NAME);

    // ---- Settings panel (same area; only one panel is visible at a time) ----------------------------------
    let mut sy = panel_y;
    label(hwnd, font, "Settings - app behavior and shortcuts", lx, sy, 680, 20, ID_LBL_SETTINGS_HDR);
    sy += 28;
    label(hwnd, font, "Hotkey", lx, sy + 4, 120, 20, ID_LBL_HOTKEY);
    let hot = edit_text(hwnd, font, ID_HOTKEY, cx, sy, 220, 24, &cfg.hotkey);
    let _ = hot;
    sy += rh;
    checkbox(hwnd, font, ID_AUTOSTART, "Start with Windows", lx, sy, 260, 22, autostart);
    sy += 30;
    checkbox(hwnd, font, ID_START_IN_TRAY, "Start in tray on startup", lx, sy, 260, 22, !cfg.show_home_on_startup);
    sy += 30;
    checkbox(hwnd, font, ID_ALWAYS_SELECTED, "Keep selected icons visible", lx, sy, 280, 22, cfg.always_show_selected);
    sy += 38;
    label(hwnd, font, "Changes save automatically. Start in tray applies to Start with Windows; launching IconXray yourself always opens Home.", lx, sy, 660, 40, ID_LBL_SETTINGS_NOTE);

    // ---- About panel -------------------------------------------------------------------------------------
    let mut ay = panel_y;
    label(hwnd, font, "IconXray reveals the real desktop icons near your cursor. Free and open source (MIT).", lx, ay, 660, 40, ID_LBL_ABOUT_BODY);
    ay += 54;
    label(hwnd, font, "Based on Desktop Flashlight by LeagueRaINi (MIT). IconXray is a free MIT spinoff by DestyPwnsU.", lx, ay, 660, 40, ID_LBL_ABOUT_LICENSE);
    ay += 54;
    label(hwnd, font, "Status: early beta - no formal version yet.", lx, ay, 660, 20, ID_LBL_ABOUT_VERSION);
    ay += 34;
    button(hwnd, font, ID_OPEN_GITHUB, "Visit GitHub", lx, ay, 130, 28);

    // ---- Shared footer (visible on every tab) ------------------------------------------------------------
    let fy = 600i32;
    button(hwnd, font, ID_CANCEL, "Close", lx, fy, 90, 30);
    button(hwnd, font, ID_OPEN_CONFIG, "Open config file", lx + 100, fy, 140, 30);
    button(hwnd, font, ID_OPEN_LOGS, "Open logs", lx + 250, fy, 110, 30);
    button(hwnd, font, ID_ABOUT, "About", lx + 370, fy, 90, 30);
    label(hwnd, font, "Tip: changes save automatically. Ghost keeps icons faintly visible. Pinpoint Snap is a tight instant reveal. Pick any shape you like.", lx, fy + 40, 660, 30, 0);

    set_tab(hwnd, tab);
    let _ = ShowWindow(hwnd, SW_SHOW);
    let _ = SetForegroundWindow(hwnd);
    UI_HWND.with(|c| *c.borrow_mut() = Some(hwnd.0 as isize));
    Ok(hwnd)
}

unsafe fn slider_row(parent: HWND, font: HGDIOBJ, name: &str, lx: i32, cx: i32, vw: i32, vx: i32, y: i32, id: i32, val_id: i32, min: i32, max: i32, value: i32, suffix: &str, name_id: i32) {
    label(parent, font, name, lx, y + 4, 220, 20, name_id);
    let slider = CreateWindowExW(Default::default(), TRACKBAR_CLASSW, PCWSTR::null(), WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(0x0001), cx, y, vw, 30, Some(parent), Some(HMENU(id as *mut _)), None, None).unwrap_or_default();
    let _ = SendMessageW(slider, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1)));
    let _ = SendMessageW(slider, TBM_SETRANGE, Some(WPARAM(1)), Some(LPARAM(((min as u16 as u32) | ((max as u16 as u32) << 16)) as isize)));
    let v = value.clamp(min, max);
    let _ = SendMessageW(slider, TBM_SETPOS, Some(WPARAM(1)), Some(LPARAM(v as isize)));
    let txt = format!("{} {}", v, suffix);
    label(parent, font, &txt, vx, y + 4, 120, 20, val_id);
}

unsafe fn label(parent: HWND, font: HGDIOBJ, text: &str, x: i32, y: i32, w_: i32, h: i32, id: i32) -> HWND {
    let textw = to_wide(text);
    let hwnd = CreateWindowExW(Default::default(), WC_STATICW, PCWSTR(textw.as_ptr()), WS_CHILD | WS_VISIBLE, x, y, w_, h, Some(parent), Some(HMENU(id as *mut _)), None, None).unwrap_or_default();
    let _ = SendMessageW(hwnd, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1)));
    hwnd
}
unsafe fn edit_text(parent: HWND, font: HGDIOBJ, id: i32, x: i32, y: i32, w_: i32, h: i32, value: &str) -> HWND {
    let hwnd = CreateWindowExW(windows::Win32::UI::WindowsAndMessaging::WS_EX_CLIENTEDGE, windows::Win32::UI::Controls::WC_EDITW, PCWSTR::null(), WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(windows::Win32::UI::WindowsAndMessaging::ES_AUTOHSCROLL as u32), x, y, w_, h, Some(parent), Some(HMENU(id as *mut _)), None, None).unwrap_or_default();
    let _ = SendMessageW(hwnd, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1)));
    set_text(hwnd, value);
    hwnd
}
unsafe fn checkbox(parent: HWND, font: HGDIOBJ, id: i32, text: &str, x: i32, y: i32, w_: i32, h: i32, checked: bool) {
    let textw = to_wide(text);
    let hwnd = CreateWindowExW(Default::default(), WC_BUTTONW, PCWSTR(textw.as_ptr()), WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32), x, y, w_, h, Some(parent), Some(HMENU(id as *mut _)), None, None).unwrap_or_default();
    let _ = SendMessageW(hwnd, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1)));
    let _ = SendMessageW(hwnd, windows::Win32::UI::WindowsAndMessaging::BM_SETCHECK, Some(WPARAM(if checked {1} else {0})), Some(LPARAM(0)));
}
unsafe fn button(parent: HWND, font: HGDIOBJ, id: i32, text: &str, x: i32, y: i32, w_: i32, h: i32) {
    let textw = to_wide(text);
    let hwnd = CreateWindowExW(Default::default(), WC_BUTTONW, PCWSTR(textw.as_ptr()), WS_CHILD | WS_VISIBLE | WS_TABSTOP, x, y, w_, h, Some(parent), Some(HMENU(id as *mut _)), None, None).unwrap_or_default();
    let _ = SendMessageW(hwnd, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1)));
}
unsafe fn combo(parent: HWND, font: HGDIOBJ, id: i32, x: i32, y: i32, w_: i32, h: i32) -> HWND {
    let hwnd = CreateWindowExW(Default::default(), WC_COMBOBOXW, PCWSTR::null(), WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(CBS_DROPDOWNLIST as u32), x, y, w_, h, Some(parent), Some(HMENU(id as *mut _)), None, None).unwrap_or_default();
    let _ = SendMessageW(hwnd, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1)));
    hwnd
}
unsafe fn add_combo(hwnd: HWND, text: &str) {
    let textw = to_wide(text);
    let _ = SendMessageW(hwnd, CB_ADDSTRING, Some(WPARAM(0)), Some(LPARAM(textw.as_ptr() as isize)));
}

fn to_wide(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

unsafe fn show_ctrl(parent: HWND, id: i32, show: bool) {
    if let Ok(h) = GetDlgItem(Some(parent), id) {
        let _ = ShowWindow(h, if show { SW_SHOW } else { SW_HIDE });
    }
}
fn preset_desc(id: i32) -> &'static str {
    match id {
        ID_PRESET_XRAY => "X-Ray: soft gradient reveal around your cursor. Balanced default for everyday use.",
        ID_PRESET_FLASHLIGHT => "Flashlight: classic circular reveal with the original Desktop Flashlight feel.",
        ID_PRESET_GHOST => "Ghost: icons stay faintly visible at rest (15%-50%) for a subtle desktop look.",
        ID_PRESET_TWINKLE => "Twinkle: gentle per-icon sparkle while revealed. No mouse movement needed.",
        ID_PRESET_PINPOINT => "Pinpoint Snap: tight circle, instant reveal near the cursor to avoid accidental reveals.",
        _ => "Pick a preset, then fine-tune any setting. Presets are starting points (you can change shape/settings after).",
    }
}
unsafe fn set_tab(hwnd: HWND, tab: Tab) {
    let home = tab == Tab::Home;
    let settings = tab == Tab::Settings;
    let about = tab == Tab::About;
    for id in [
        ID_LBL_HDR, ID_PRESET_XRAY, ID_PRESET_FLASHLIGHT, ID_PRESET_GHOST, ID_PRESET_TWINKLE, ID_PRESET_PINPOINT, ID_PRESET_DESC,
        ID_LBL_MODE, ID_MODE, ID_LBL_SHAPE, ID_SHAPE,
        ID_INNER, ID_OUTER, ID_RADIUS, ID_IDLE_OPACITY, ID_MAX_OPACITY, ID_FADE, ID_FADE_IN, ID_FADE_OUT, ID_FADE_FPS, ID_HIDE_IDLE,
        ID_TWINKLE, ID_TWINKLE_STRENGTH, ID_TWINKLE_SPEED,
        ID_LBL_INNER, ID_LBL_OUTER, ID_LBL_RADIUS, ID_LBL_IDLE, ID_LBL_MAX, ID_LBL_FADE_IN, ID_LBL_FADE_OUT, ID_LBL_FPS, ID_LBL_HIDE,
        ID_LBL_TWINKLE_STRENGTH, ID_LBL_TWINKLE_SPEED,
        ID_LBL_INNER_NAME, ID_LBL_OUTER_NAME, ID_LBL_RADIUS_NAME, ID_LBL_IDLE_NAME, ID_LBL_MAX_NAME, ID_LBL_FADE_IN_NAME,
        ID_LBL_FADE_OUT_NAME, ID_LBL_FPS_NAME, ID_LBL_HIDE_NAME, ID_LBL_TWINKLE_STRENGTH_NAME, ID_LBL_TWINKLE_SPEED_NAME,
    ] { show_ctrl(hwnd, id, home); }
    for id in [ID_LBL_SETTINGS_HDR, ID_LBL_HOTKEY, ID_HOTKEY, ID_AUTOSTART, ID_START_IN_TRAY, ID_ALWAYS_SELECTED, ID_LBL_SETTINGS_NOTE] {
        show_ctrl(hwnd, id, settings);
    }
    for id in [ID_LBL_ABOUT_BODY, ID_LBL_ABOUT_LICENSE, ID_OPEN_GITHUB, ID_LBL_ABOUT_VERSION] { show_ctrl(hwnd, id, about); }
    let title = match tab { Tab::Home => "IconXray - Home", Tab::Settings => "IconXray - Settings", Tab::About => "IconXray - About" };
    set_text(hwnd, title);
    let ptr = GetWindowLongPtrW(hwnd, windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA) as *mut UiState;
    if !ptr.is_null() { (*ptr).tab = tab; }
}

unsafe fn set_text(hwnd: HWND, s: &str) {
    let w = to_wide(s);
    let _ = SetWindowTextW(hwnd, PCWSTR(w.as_ptr()));
}
unsafe fn get_text(parent: HWND, id: i32) -> String {
    let hwnd = GetDlgItem(Some(parent), id).unwrap_or_default();
    let len = GetWindowTextLengthW(hwnd);
    let mut buf = vec![0u16; (len + 1) as usize];
    let got = GetWindowTextW(hwnd, &mut buf);
    String::from_utf16_lossy(&buf[..got as usize])
}
unsafe fn get_check(parent: HWND, id: i32) -> bool {
    let hwnd = GetDlgItem(Some(parent), id).unwrap_or_default();
    SendMessageW(hwnd, windows::Win32::UI::WindowsAndMessaging::BM_GETCHECK, Some(WPARAM(0)), Some(LPARAM(0))).0 == 1
}
unsafe fn get_combo(parent: HWND, id: i32) -> i32 {
    let hwnd = GetDlgItem(Some(parent), id).unwrap_or_default();
    SendMessageW(hwnd, CB_GETCURSEL, Some(WPARAM(0)), Some(LPARAM(0))).0 as i32
}
unsafe fn get_slider(parent: HWND, id: i32) -> u32 {
    let hwnd = GetDlgItem(Some(parent), id).unwrap_or_default();
    SendMessageW(hwnd, windows::Win32::UI::WindowsAndMessaging::WM_USER, Some(WPARAM(0)), Some(LPARAM(0))).0 as u32
}
unsafe fn set_slider(parent: HWND, id: i32, val: i32) {
    let hwnd = GetDlgItem(Some(parent), id).unwrap_or_default();
    let _ = SendMessageW(hwnd, TBM_SETPOS, Some(WPARAM(1)), Some(LPARAM(val as isize)));
}
unsafe fn set_check(parent: HWND, id: i32, checked: bool) {
    let hwnd = GetDlgItem(Some(parent), id).unwrap_or_default();
    let _ = SendMessageW(hwnd, windows::Win32::UI::WindowsAndMessaging::BM_SETCHECK, Some(WPARAM(if checked {1} else {0})), Some(LPARAM(0)));
}
unsafe fn set_combo(parent: HWND, id: i32, sel: i32) {
    let hwnd = GetDlgItem(Some(parent), id).unwrap_or_default();
    let _ = SendMessageW(hwnd, CB_SETCURSEL, Some(WPARAM(sel as usize)), Some(LPARAM(0)));
}

unsafe fn update_value_labels(hwnd: HWND) {
    let pairs = [
        (ID_INNER, ID_LBL_INNER, "px"),
        (ID_OUTER, ID_LBL_OUTER, "px"),
        (ID_RADIUS, ID_LBL_RADIUS, "px"),
        (ID_IDLE_OPACITY, ID_LBL_IDLE, "%"),
        (ID_MAX_OPACITY, ID_LBL_MAX, "%"),
        (ID_FADE_IN, ID_LBL_FADE_IN, "ms"),
        (ID_FADE_OUT, ID_LBL_FADE_OUT, "ms"),
        (ID_FADE_FPS, ID_LBL_FPS, "fps"),
        (ID_HIDE_IDLE, ID_LBL_HIDE, "ms"),
        (ID_TWINKLE_STRENGTH, ID_LBL_TWINKLE_STRENGTH, "%"),
        (ID_TWINKLE_SPEED, ID_LBL_TWINKLE_SPEED, "ms"),
    ];
    for (slider, label_id, suffix) in pairs {
        let v = get_slider(hwnd, slider);
        let text = format!("{} {}", v, suffix);
        if let Ok(lbl) = GetDlgItem(Some(hwnd), label_id) {
            set_text(lbl, &text);
        }
    }
}

unsafe fn apply_preset(hwnd: HWND, preset: i32) {
    if let Ok(lbl) = GetDlgItem(Some(hwnd), ID_PRESET_DESC) { set_text(lbl, preset_desc(preset)); }
    match preset {
        ID_PRESET_XRAY => {
            set_combo(hwnd, ID_MODE, 0);
            set_slider(hwnd, ID_INNER, 20);
            set_slider(hwnd, ID_OUTER, 240);
            set_slider(hwnd, ID_RADIUS, 180);
            set_slider(hwnd, ID_IDLE_OPACITY, 0);
            set_slider(hwnd, ID_MAX_OPACITY, 100);
            set_check(hwnd, ID_FADE, true);
            set_slider(hwnd, ID_FADE_IN, 120);
            set_slider(hwnd, ID_FADE_OUT, 400);
            set_slider(hwnd, ID_FADE_FPS, 60);
            set_slider(hwnd, ID_HIDE_IDLE, 1500);
            set_check(hwnd, ID_TWINKLE, false);
            set_slider(hwnd, ID_TWINKLE_STRENGTH, 25);
            set_slider(hwnd, ID_TWINKLE_SPEED, 1400);
        }
        ID_PRESET_FLASHLIGHT => {
            set_combo(hwnd, ID_MODE, 1);
            set_slider(hwnd, ID_RADIUS, 160);
            set_slider(hwnd, ID_INNER, 80);
            set_slider(hwnd, ID_OUTER, 180);
            set_slider(hwnd, ID_IDLE_OPACITY, 0);
            set_slider(hwnd, ID_MAX_OPACITY, 100);
            set_check(hwnd, ID_FADE, true);
            set_slider(hwnd, ID_FADE_IN, 120);
            set_slider(hwnd, ID_FADE_OUT, 400);
            set_slider(hwnd, ID_FADE_FPS, 60);
            set_slider(hwnd, ID_HIDE_IDLE, 1500);
            set_check(hwnd, ID_TWINKLE, false);
            set_slider(hwnd, ID_TWINKLE_STRENGTH, 15);
            set_slider(hwnd, ID_TWINKLE_SPEED, 1400);
        }
        ID_PRESET_GHOST => {
            set_combo(hwnd, ID_MODE, 0);
            set_slider(hwnd, ID_INNER, 30);
            set_slider(hwnd, ID_OUTER, 260);
            set_slider(hwnd, ID_RADIUS, 180);
            set_slider(hwnd, ID_IDLE_OPACITY, 15); // always somewhat visible
            set_slider(hwnd, ID_MAX_OPACITY, 50);  // never too solid
            set_check(hwnd, ID_FADE, true);
            set_slider(hwnd, ID_FADE_IN, 180);
            set_slider(hwnd, ID_FADE_OUT, 700);
            set_slider(hwnd, ID_FADE_FPS, 60);
            set_slider(hwnd, ID_HIDE_IDLE, 0);
            set_check(hwnd, ID_TWINKLE, false);
            set_slider(hwnd, ID_TWINKLE_STRENGTH, 10);
            set_slider(hwnd, ID_TWINKLE_SPEED, 1800);
        }
        ID_PRESET_TWINKLE => {
            set_combo(hwnd, ID_MODE, 0);
            set_slider(hwnd, ID_INNER, 25);
            set_slider(hwnd, ID_OUTER, 260);
            set_slider(hwnd, ID_RADIUS, 190);
            set_slider(hwnd, ID_IDLE_OPACITY, 0);
            set_slider(hwnd, ID_MAX_OPACITY, 100);
            set_check(hwnd, ID_FADE, true);
            set_slider(hwnd, ID_FADE_IN, 140);
            set_slider(hwnd, ID_FADE_OUT, 550);
            set_slider(hwnd, ID_FADE_FPS, 60);
            set_slider(hwnd, ID_HIDE_IDLE, 1500);
            set_check(hwnd, ID_TWINKLE, true);
            set_slider(hwnd, ID_TWINKLE_STRENGTH, 55);
            set_slider(hwnd, ID_TWINKLE_SPEED, 700);
        }
        ID_PRESET_PINPOINT => {
            // Tight precision snap: small circle, instant reveal, no accidental nearby reveals.
            set_combo(hwnd, ID_MODE, 1);
            set_combo(hwnd, ID_SHAPE, 0);
            set_slider(hwnd, ID_RADIUS, 72);
            set_slider(hwnd, ID_INNER, 20);
            set_slider(hwnd, ID_OUTER, 90);
            set_slider(hwnd, ID_IDLE_OPACITY, 0);
            set_slider(hwnd, ID_MAX_OPACITY, 100);
            set_check(hwnd, ID_FADE, false);
            set_slider(hwnd, ID_FADE_IN, 0);
            set_slider(hwnd, ID_FADE_OUT, 0);
            set_slider(hwnd, ID_FADE_FPS, 60);
            set_slider(hwnd, ID_HIDE_IDLE, 0);
            set_check(hwnd, ID_TWINKLE, false);
            set_slider(hwnd, ID_TWINKLE_STRENGTH, 0);
            set_slider(hwnd, ID_TWINKLE_SPEED, 1400);
        }
        _ => {}
    }
    update_value_labels(hwnd);
}

unsafe fn save(parent: HWND, state: &UiState) {
    let mut cfg = config_file::load_or_create(&state.config_path).unwrap_or_default();
    cfg.mode = if get_combo(parent, ID_MODE) == 1 { "flashlight".to_owned() } else { "xray".to_owned() };
    cfg.shape = match get_combo(parent, ID_SHAPE) { 1 => "square".to_owned(), 2 => "diamond".to_owned(), 3 => "triangle".to_owned(), 4 => "star".to_owned(), _ => "circle".to_owned() };
    cfg.inner_radius = get_slider(parent, ID_INNER);
    cfg.outer_radius = get_slider(parent, ID_OUTER);
    cfg.radius = get_slider(parent, ID_RADIUS);
    cfg.idle_opacity = get_slider(parent, ID_IDLE_OPACITY).min(100);
    cfg.max_opacity = get_slider(parent, ID_MAX_OPACITY).min(100);
    cfg.fade = get_check(parent, ID_FADE);
    cfg.fade_in_ms = get_slider(parent, ID_FADE_IN);
    cfg.fade_out_ms = get_slider(parent, ID_FADE_OUT);
    cfg.fade_fps = get_slider(parent, ID_FADE_FPS);
    cfg.hide_after_idle_ms = get_slider(parent, ID_HIDE_IDLE);
    cfg.hotkey = get_text(parent, ID_HOTKEY).trim().to_owned();
    cfg.always_show_selected = get_check(parent, ID_ALWAYS_SELECTED);
    cfg.twinkle = get_check(parent, ID_TWINKLE);
    cfg.twinkle_strength = get_slider(parent, ID_TWINKLE_STRENGTH);
    cfg.twinkle_speed_ms = get_slider(parent, ID_TWINKLE_SPEED);
    cfg.show_home_on_startup = !get_check(parent, ID_START_IN_TRAY);

    // remember window position
    let mut rc = RECT::default();
    let _ = GetWindowRect(parent, &mut rc);
    cfg.settings_window_x = rc.left;
    cfg.settings_window_y = rc.top;

    // normalize via core sanitization
    let core = cfg.core();
    cfg.mode = core.mode.as_str().to_owned();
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

    let want_autostart = get_check(parent, ID_AUTOSTART);
    let _ = crate::autostart::set(want_autostart);

    if let Some(dir) = state.config_path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let content = toml::to_string_pretty(&cfg).unwrap_or_else(|_| config_file::DEFAULT_TOML.to_owned());
    match std::fs::write(&state.config_path, content) {
        Ok(()) => {
            let _ = PostMessageW(Some(state.parent), WM_SETTINGS_SAVED, WPARAM(0), LPARAM(0));
            // reflect sanitized values
            set_slider(parent, ID_INNER, cfg.inner_radius as i32);
            set_slider(parent, ID_OUTER, cfg.outer_radius as i32);
            set_slider(parent, ID_RADIUS, cfg.radius as i32);
            set_slider(parent, ID_IDLE_OPACITY, cfg.idle_opacity as i32);
            set_slider(parent, ID_MAX_OPACITY, cfg.max_opacity as i32);
            set_combo(parent, ID_SHAPE, match cfg.shape.as_str() { "square" => 1, "diamond" => 2, "triangle" => 3, "star" => 4, _ => 0 });
            update_value_labels(parent);
        }
        Err(e) => {
            let msg = to_wide(&format!("Could not save settings:\n{e}"));
            let title = to_wide("IconXray");
            let _ = windows::Win32::UI::WindowsAndMessaging::MessageBoxW(Some(parent), PCWSTR(msg.as_ptr()), PCWSTR(title.as_ptr()), windows::Win32::UI::WindowsAndMessaging::MB_OK | windows::Win32::UI::WindowsAndMessaging::MB_ICONERROR);
        }
    }
}

const TIMER_AUTOSAVE: usize = 1;
const AUTOSAVE_MS: u32 = 350;

unsafe fn schedule_autosave(hwnd: HWND) {
    // Debounce rapid slider changes; harmless for checkboxes/combos.
    let _ = KillTimer(Some(hwnd), TIMER_AUTOSAVE);
    let _ = SetTimer(Some(hwnd), TIMER_AUTOSAVE, AUTOSAVE_MS, None);
}

unsafe fn save_from_hwnd(hwnd: HWND) {
    let ptr = GetWindowLongPtrW(hwnd, windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA) as *mut UiState;
    if ptr.is_null() { return; }
    let state = &*ptr;
    save(hwnd, state);
}

unsafe fn persist_window_pos(hwnd: HWND) {
    // Save position on close too (best effort).
    let ptr = GetWindowLongPtrW(hwnd, windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA) as *mut UiState;
    if ptr.is_null() { return; }
    let state = &*ptr;
    if let Ok(mut cfg) = config_file::load_or_create(&state.config_path) {
        let mut rc = RECT::default();
        if GetWindowRect(hwnd, &mut rc).is_ok() {
            cfg.settings_window_x = rc.left;
            cfg.settings_window_y = rc.top;
            if let Some(dir) = state.config_path.parent() { let _ = std::fs::create_dir_all(dir); }
            if let Ok(content) = toml::to_string_pretty(&cfg) {
                let _ = std::fs::write(&state.config_path, content);
            }
        }
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => {
            let cs = &*(lp.0 as *const CREATESTRUCTW);
            let state = cs.lpCreateParams as *mut UiState;
            SetWindowLongPtrW(hwnd, windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA, state as isize);
            LRESULT(0)
        }
        WM_HSCROLL => {
            update_value_labels(hwnd);
            schedule_autosave(hwnd);
            LRESULT(0)
        }
        WM_TIMER => {
            if wp.0 == TIMER_AUTOSAVE {
                let _ = KillTimer(Some(hwnd), TIMER_AUTOSAVE);
                save_from_hwnd(hwnd);
                return LRESULT(0);
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_COMMAND => {
            let id = (wp.0 & 0xffff) as i32;
            let code = ((wp.0 >> 16) & 0xffff) as u16;
            let ptr = GetWindowLongPtrW(hwnd, windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA) as *mut UiState;
            if !ptr.is_null() {
                let state = &*ptr;
                match id {
                    ID_CANCEL => { let _ = DestroyWindow(hwnd); }
                    ID_OPEN_CONFIG => { let _ = crate::app::open_path(&state.config_path); }
                    ID_OPEN_LOGS => { if let Some(dir) = flashlight_win::log::data_dir() { let _ = crate::app::open_path(&dir); } }
                    ID_TAB_HOME => { set_tab(hwnd, Tab::Home); }
                    ID_TAB_SETTINGS => { set_tab(hwnd, Tab::Settings); }
                    ID_TAB_ABOUT | ID_ABOUT => { set_tab(hwnd, Tab::About); }
                    ID_OPEN_GITHUB => {
                        let url = to_wide("https://github.com/DestyPwnsU/IconXray");
                        let _ = ShellExecuteW(None, w!("open"), PCWSTR(url.as_ptr()), None, None, SW_SHOWNORMAL);
                    }
                    ID_PRESET_XRAY | ID_PRESET_FLASHLIGHT | ID_PRESET_GHOST | ID_PRESET_TWINKLE | ID_PRESET_PINPOINT => {
                        apply_preset(hwnd, id);
                        let _ = KillTimer(Some(hwnd), TIMER_AUTOSAVE);
                        save_from_hwnd(hwnd);
                    }
                    ID_MODE | ID_SHAPE => {
                        // CBN_SELCHANGE
                        if code as u32 == windows::Win32::UI::WindowsAndMessaging::CBN_SELCHANGE { save_from_hwnd(hwnd); }
                    }
                    ID_FADE | ID_TWINKLE | ID_ALWAYS_SELECTED | ID_AUTOSTART | ID_START_IN_TRAY => {
                        save_from_hwnd(hwnd);
                    }
                    ID_HOTKEY => {
                        // Save when the user leaves the field to avoid partial-hotkey noise while typing.
                        if u32::from(code) == EN_KILLFOCUS {
                            let _ = KillTimer(Some(hwnd), TIMER_AUTOSAVE);
                            save_from_hwnd(hwnd);
                        }
                    }
                    _ => {}
                }
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            let _ = KillTimer(Some(hwnd), TIMER_AUTOSAVE);
            save_from_hwnd(hwnd);
            persist_window_pos(hwnd);
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            let ptr = GetWindowLongPtrW(hwnd, windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA) as *mut UiState;
            if !ptr.is_null() {
                SetWindowLongPtrW(hwnd, windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA, 0);
                drop(Box::from_raw(ptr));
            }
            UI_HWND.with(|c| *c.borrow_mut() = None);
            LRESULT(0)
        }
        WM_NCDESTROY => LRESULT(0),
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
