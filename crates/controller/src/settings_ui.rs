//! Bare-bones but friendlier Win32 settings window for IconXray.

#![allow(unsafe_op_in_unsafe_fn)]

use std::cell::RefCell;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{DEFAULT_GUI_FONT, DeleteObject, GetStockObject, HGDIOBJ, ScreenToClient};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{TBM_SETPOS, TBM_SETRANGE, TRACKBAR_CLASSW, WC_BUTTONW, WC_COMBOBOXW, WC_STATICW};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    BS_AUTOCHECKBOX, CB_ADDSTRING, CB_GETCURSEL, CB_RESETCONTENT, CB_SETCURSEL, CBS_DROPDOWNLIST, CREATESTRUCTW,
    CreateWindowExW, DefWindowProcW, DestroyWindow, EN_KILLFOCUS, GW_CHILD, GW_HWNDNEXT, GetClientRect, GetDlgCtrlID,
    GetDlgItem, GetWindow, GetWindowLongPtrW, GetWindowRect, GetWindowTextLengthW, GetWindowTextW, HMENU, IDC_ARROW,
    IsWindowVisible, KillTimer, LoadCursorW, MINMAXINFO, PostMessageW, RegisterClassW, SPI_GETWORKAREA, SW_HIDE,
    SW_SHOW, SW_SHOWNORMAL, SWP_NOACTIVATE, SWP_NOZORDER, SendMessageW, SetForegroundWindow, SetTimer,
    SetWindowLongPtrW, SetWindowPos, SetWindowTextW, ShowWindow, SystemParametersInfoW, WINDOW_STYLE, WM_APP, WM_CLOSE,
    WM_COMMAND, WM_CREATE, WM_DESTROY, WM_GETMINMAXINFO, WM_HSCROLL, WM_NCDESTROY, WM_SETFONT, WM_SIZE, WM_TIMER,
    WNDCLASSW, WS_CAPTION, WS_CHILD, WS_EX_TOOLWINDOW, WS_MAXIMIZEBOX, WS_SYSMENU, WS_TABSTOP, WS_THICKFRAME,
    WS_VISIBLE,
};

use windows::core::{PCWSTR, w};

use flashlight_core::config::{FOG_OPACITY_MAX_PCT, FOG_OPACITY_MIN_PCT};

use crate::config_file::{self, FileConfig};
use crate::i18n::{self, Key};
use crate::presets::{self, CustomPreset};

pub const WM_SETTINGS_SAVED: u32 = WM_APP + 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Home,
    FineTune,
    Settings,
    About,
}

const CLASS_NAME: PCWSTR = w!("IconXray.Settings");

/// Design-space canvas of every tab layout (all controls are placed inside it).
const DESIGN_W: i32 = 760;
const DESIGN_H: i32 = 700;
const MIN_WINDOW_W: i32 = 520;
const MIN_WINDOW_H: i32 = 380;
const WINDOW_W: i32 = 760;
const WINDOW_H: i32 = 760;
/// Font pixel heights at scale 1; both fonts are recreated smaller or larger on resize.
const FONT_PX: i32 = 13;
const BIG_FONT_PX: i32 = 18;

const ID_TAB_HOME: i32 = 90;
const ID_TAB_SETTINGS: i32 = 91;
const ID_TAB_ABOUT: i32 = 92;
const ID_TAB_FINETUNE: i32 = 93;
const ID_LBL_FINETUNE_HDR: i32 = 323;
const ID_FOG: i32 = 125;
const ID_HALO: i32 = 142;
const ID_CUSTOM_NAME: i32 = 143;
const ID_CUSTOM_LIST: i32 = 144;
const ID_CUSTOM_SAVE: i32 = 145;
const ID_CUSTOM_APPLY: i32 = 146;
const ID_CUSTOM_DELETE: i32 = 147;
const ID_CUSTOM_RENAME: i32 = 148;
const ID_FOG_OPACITY: i32 = 126;
const ID_FOG_COLOR: i32 = 127;
const ID_PEEK: i32 = 128;
const ID_PEEK_OPACITY: i32 = 129;
const ID_PEEK_MS: i32 = 141;
const ID_LBL_CUSTOM: i32 = 328;
const ID_LBL_CUSTOM_NAME: i32 = 329;
const ID_LBL_FOG_OPACITY_NAME: i32 = 324;
const ID_LBL_FOG_COLOR: i32 = 325;
const ID_LBL_PEEK_OPACITY_NAME: i32 = 326;
const ID_LBL_PEEK_MS_NAME: i32 = 327;
const ID_LBL_FOG_OPACITY: i32 = 212;
const ID_LBL_PEEK_OPACITY: i32 = 213;
const ID_LBL_PEEK_MS: i32 = 214;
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
const ID_REVEAL_WINDOWS: i32 = 137;
const ID_LANGUAGE: i32 = 140;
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
const ID_LBL_LANGUAGE: i32 = 320;
const ID_LBL_FOOTER_TIP: i32 = 321;
const ID_LBL_SETTINGS_TIP: i32 = 322;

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
    language: i18n::Language,
    language_code: String,
    preset: i32,
    /// Regular UI font; recreated on resize and deleted when the window is destroyed.
    font: HGDIOBJ,
    /// Larger font for the Home preset buttons; recreated on resize and deleted when the window is destroyed.
    big_font: HGDIOBJ,
    /// Current font pixel heights, so fonts are only recreated when the size really changes.
    font_px: i32,
    big_px: i32,
    /// Child controls with their control id and design-space rectangle.
    children: Vec<(HWND, i32, RECT)>,
    /// True after the initial layout was captured (before that, resizes are ignored).
    layout_ready: bool,
}

thread_local! {
    static UI_HWND: RefCell<Option<isize>> = const { RefCell::new(None) };
}

pub fn show(parent: HWND, config_path: std::path::PathBuf, cfg: &FileConfig, autostart: bool, tab: Tab) {
    unsafe {
        if let Some(hwnd) = UI_HWND.with(|c| *c.borrow()) {
            let hwnd = HWND(hwnd as *mut _);
            if IsWindowVisible(hwnd).as_bool() {
                set_config_language(hwnd, &cfg.language);
                refresh_texts(hwnd);
                let _ = ShowWindow(hwnd, SW_SHOW);
                let _ = SetForegroundWindow(hwnd);
                set_tab(hwnd, tab);
                return;
            }
        }
        let _ = create_window(parent, config_path, cfg.clone(), autostart, tab);
    }
}

unsafe fn create_window(
    parent: HWND,
    config_path: std::path::PathBuf,
    cfg: FileConfig,
    autostart: bool,
    tab: Tab,
) -> windows::core::Result<HWND> {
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

    let x0 = if cfg.settings_window_x == 0 {
        120
    } else {
        cfg.settings_window_x
    };
    let y00 = if cfg.settings_window_y == 0 {
        120
    } else {
        cfg.settings_window_y
    };
    let (x, y0, w0, h0) = clamp_window_rect(x0, y00, WINDOW_W, WINDOW_H);
    let lang = i18n::parse(&cfg.language);
    let font = ui_font(FONT_PX, 400);
    let big_font = ui_font(BIG_FONT_PX, 600);
    let state = Box::new(UiState {
        parent,
        config_path,
        tab,
        language: lang,
        language_code: cfg.language.clone(),
        preset: 0,
        font,
        big_font,
        font_px: FONT_PX,
        big_px: BIG_FONT_PX,
        children: Vec::new(),
        layout_ready: false,
    });
    let hwnd = CreateWindowExW(
        WS_EX_TOOLWINDOW,
        CLASS_NAME,
        w!("IconXray"),
        WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_MAXIMIZEBOX | WINDOW_STYLE(WS_VISIBLE.0),
        x,
        y0,
        w0,
        h0,
        None,
        None,
        Some(instance.into()),
        Some(Box::into_raw(state) as *const _),
    )?;

    let lx = 16i32;
    let cx = 250i32;
    let vw = 280i32;
    let vx = 545i32;
    let rh = 30i32;
    let panel_y = 44i32;

    // Tabs stay fixed at the top. The gear makes Settings recognizable without relying on the word alone.
    button(hwnd, font, ID_TAB_HOME, i18n::tr(lang, Key::TabHome), lx, 12, 100, 28);
    button(
        hwnd,
        font,
        ID_TAB_FINETUNE,
        i18n::tr(lang, Key::TabFineTune),
        lx + 106,
        12,
        130,
        28,
    );
    button(
        hwnd,
        font,
        ID_TAB_SETTINGS,
        &settings_tab_text(lang),
        lx + 242,
        12,
        150,
        28,
    );
    button(
        hwnd,
        font,
        ID_TAB_ABOUT,
        i18n::tr(lang, Key::TabAbout),
        lx + 398,
        12,
        100,
        28,
    );

    // ---- Home panel: simple, big preset buttons ----------------------------------------------------------
    let mut y = panel_y;
    label(hwnd, font, i18n::tr(lang, Key::HomeHeader), lx, y, 680, 40, ID_LBL_HDR);
    y += 44;
    const PRESET_W: i32 = 210;
    const PRESET_H: i32 = 64;
    const PRESET_GAP: i32 = 12;
    button(
        hwnd,
        big_font,
        ID_PRESET_XRAY,
        i18n::tr(lang, Key::PresetXray),
        lx,
        y,
        PRESET_W,
        PRESET_H,
    );
    button(
        hwnd,
        big_font,
        ID_PRESET_FLASHLIGHT,
        i18n::tr(lang, Key::PresetFlashlight),
        lx + PRESET_W + PRESET_GAP,
        y,
        PRESET_W,
        PRESET_H,
    );
    button(
        hwnd,
        big_font,
        ID_PRESET_GHOST,
        i18n::tr(lang, Key::PresetGhost),
        lx + 2 * (PRESET_W + PRESET_GAP),
        y,
        PRESET_W,
        PRESET_H,
    );
    y += PRESET_H + PRESET_GAP;
    button(
        hwnd,
        big_font,
        ID_PRESET_TWINKLE,
        i18n::tr(lang, Key::PresetTwinkle),
        lx,
        y,
        PRESET_W,
        PRESET_H,
    );
    button(
        hwnd,
        big_font,
        ID_PRESET_PINPOINT,
        i18n::tr(lang, Key::PresetPinpoint),
        lx + PRESET_W + PRESET_GAP,
        y,
        PRESET_W,
        PRESET_H,
    );
    y += PRESET_H + 18;
    label(hwnd, font, preset_desc(lang, 0), lx, y, 680, 44, ID_PRESET_DESC);
    y += 52;
    // ---- Home: custom presets saved on this PC ------------------------------------------------------------
    y += 12;
    label(
        hwnd,
        font,
        i18n::tr(lang, Key::CustomPresets),
        lx,
        y,
        680,
        20,
        ID_LBL_CUSTOM,
    );
    y += 24;
    label(
        hwnd,
        font,
        i18n::tr(lang, Key::CustomName),
        lx,
        y + 4,
        100,
        20,
        ID_LBL_CUSTOM_NAME,
    );
    edit_text(hwnd, font, ID_CUSTOM_NAME, lx + 106, y, 140, 24, "");
    button(
        hwnd,
        font,
        ID_CUSTOM_SAVE,
        i18n::tr(lang, Key::CustomSave),
        lx + 256,
        y,
        130,
        26,
    );
    button(
        hwnd,
        font,
        ID_CUSTOM_RENAME,
        i18n::tr(lang, Key::CustomRename),
        lx + 394,
        y,
        110,
        26,
    );
    button(
        hwnd,
        font,
        ID_CUSTOM_DELETE,
        i18n::tr(lang, Key::CustomDelete),
        lx + 512,
        y,
        110,
        26,
    );
    y += 34;
    combo(hwnd, font, ID_CUSTOM_LIST, lx, y, 300, 200);
    button(
        hwnd,
        font,
        ID_CUSTOM_APPLY,
        i18n::tr(lang, Key::CustomApply),
        lx + 310,
        y - 1,
        110,
        26,
    );

    // ---- Fine-tune panel: every control in one place ------------------------------------------------------
    let mut y = panel_y;
    label(
        hwnd,
        font,
        i18n::tr(lang, Key::FineTuneHeader),
        lx,
        y,
        680,
        20,
        ID_LBL_FINETUNE_HDR,
    );
    y += 28;

    label(
        hwnd,
        font,
        i18n::tr(lang, Key::RevealStyle),
        lx,
        y,
        200,
        20,
        ID_LBL_MODE,
    );
    let mode_combo = combo(hwnd, font, ID_MODE, cx, y - 2, 220, 120);
    add_combo(mode_combo, i18n::tr(lang, Key::ModeXray));
    add_combo(mode_combo, i18n::tr(lang, Key::ModeFlashlight));
    let mode_sel = if cfg.mode.eq_ignore_ascii_case("flashlight") {
        1
    } else {
        0
    };
    SendMessageW(mode_combo, CB_SETCURSEL, Some(WPARAM(mode_sel)), Some(LPARAM(0)));
    y += rh;

    label(
        hwnd,
        font,
        i18n::tr(lang, Key::RevealShape),
        lx,
        y,
        200,
        20,
        ID_LBL_SHAPE,
    );
    let shape_combo = combo(hwnd, font, ID_SHAPE, cx, y - 2, 220, 160);
    add_combo(shape_combo, i18n::tr(lang, Key::ShapeCircle));
    add_combo(shape_combo, i18n::tr(lang, Key::ShapeSquare));
    add_combo(shape_combo, i18n::tr(lang, Key::ShapeDiamond));
    add_combo(shape_combo, i18n::tr(lang, Key::ShapeTriangle));
    add_combo(shape_combo, i18n::tr(lang, Key::ShapeStar));
    let shape_sel = match cfg.shape.to_ascii_lowercase().as_str() {
        "square" => 1,
        "diamond" => 2,
        "triangle" => 3,
        "star" => 4,
        _ => 0,
    };
    SendMessageW(shape_combo, CB_SETCURSEL, Some(WPARAM(shape_sel)), Some(LPARAM(0)));
    y += rh;

    slider_row(
        hwnd,
        font,
        i18n::tr(lang, Key::InnerClear),
        lx,
        cx,
        vw,
        vx,
        y,
        ID_INNER,
        ID_LBL_INNER,
        0,
        600,
        cfg.inner_radius as i32,
        "px",
        ID_LBL_INNER_NAME,
    );
    y += rh;
    slider_row(
        hwnd,
        font,
        i18n::tr(lang, Key::OuterFade),
        lx,
        cx,
        vw,
        vx,
        y,
        ID_OUTER,
        ID_LBL_OUTER,
        20,
        1000,
        cfg.outer_radius as i32,
        "px",
        ID_LBL_OUTER_NAME,
    );
    y += rh;
    slider_row(
        hwnd,
        font,
        i18n::tr(lang, Key::FlashlightRadius),
        lx,
        cx,
        vw,
        vx,
        y,
        ID_RADIUS,
        ID_LBL_RADIUS,
        20,
        1000,
        cfg.radius as i32,
        "px",
        ID_LBL_RADIUS_NAME,
    );
    y += rh;
    slider_row(
        hwnd,
        font,
        i18n::tr(lang, Key::RestVisibility),
        lx,
        cx,
        vw,
        vx,
        y,
        ID_IDLE_OPACITY,
        ID_LBL_IDLE,
        0,
        100,
        cfg.idle_opacity as i32,
        "%",
        ID_LBL_IDLE_NAME,
    );
    y += rh;
    slider_row(
        hwnd,
        font,
        i18n::tr(lang, Key::RevealVisibility),
        lx,
        cx,
        vw,
        vx,
        y,
        ID_MAX_OPACITY,
        ID_LBL_MAX,
        1,
        100,
        cfg.max_opacity as i32,
        "%",
        ID_LBL_MAX_NAME,
    );
    y += rh;

    checkbox(
        hwnd,
        font,
        ID_FADE,
        i18n::tr(lang, Key::SmoothFade),
        lx,
        y,
        220,
        22,
        cfg.fade,
    );
    checkbox(
        hwnd,
        font,
        ID_TWINKLE,
        i18n::tr(lang, Key::GentleTwinkle),
        cx,
        y,
        260,
        22,
        cfg.twinkle,
    );
    y += rh;
    slider_row(
        hwnd,
        font,
        i18n::tr(lang, Key::FadeIn),
        lx,
        cx,
        vw,
        vx,
        y,
        ID_FADE_IN,
        ID_LBL_FADE_IN,
        0,
        2000,
        cfg.fade_in_ms as i32,
        "ms",
        ID_LBL_FADE_IN_NAME,
    );
    y += rh;
    slider_row(
        hwnd,
        font,
        i18n::tr(lang, Key::FadeOut),
        lx,
        cx,
        vw,
        vx,
        y,
        ID_FADE_OUT,
        ID_LBL_FADE_OUT,
        0,
        4000,
        cfg.fade_out_ms as i32,
        "ms",
        ID_LBL_FADE_OUT_NAME,
    );
    y += rh;
    slider_row(
        hwnd,
        font,
        i18n::tr(lang, Key::Smoothness),
        lx,
        cx,
        vw,
        vx,
        y,
        ID_FADE_FPS,
        ID_LBL_FPS,
        10,
        100,
        cfg.fade_fps as i32,
        "fps",
        ID_LBL_FPS_NAME,
    );
    y += rh;
    slider_row(
        hwnd,
        font,
        i18n::tr(lang, Key::HideAfterIdle),
        lx,
        cx,
        vw,
        vx,
        y,
        ID_HIDE_IDLE,
        ID_LBL_HIDE,
        0,
        10000,
        cfg.hide_after_idle_ms as i32,
        "ms",
        ID_LBL_HIDE_NAME,
    );
    y += rh;
    slider_row(
        hwnd,
        font,
        i18n::tr(lang, Key::TwinkleAmount),
        lx,
        cx,
        vw,
        vx,
        y,
        ID_TWINKLE_STRENGTH,
        ID_LBL_TWINKLE_STRENGTH,
        0,
        100,
        cfg.twinkle_strength as i32,
        "%",
        ID_LBL_TWINKLE_STRENGTH_NAME,
    );
    y += rh;
    slider_row(
        hwnd,
        font,
        i18n::tr(lang, Key::TwinkleSpeed),
        lx,
        cx,
        vw,
        vx,
        y,
        ID_TWINKLE_SPEED,
        ID_LBL_TWINKLE_SPEED,
        200,
        5000,
        cfg.twinkle_speed_ms as i32,
        "ms",
        ID_LBL_TWINKLE_SPEED_NAME,
    );
    y += rh;

    // Desktop fog layer: hard-capped opacity, desktop only.
    checkbox(hwnd, font, ID_FOG, i18n::tr(lang, Key::FogOn), lx, y, 230, 22, cfg.fog);
    checkbox(
        hwnd,
        font,
        ID_HALO,
        i18n::tr(lang, Key::HaloOn),
        cx,
        y,
        280,
        22,
        cfg.halo,
    );
    y += rh;
    slider_row(
        hwnd,
        font,
        i18n::tr(lang, Key::FogOpacity),
        lx,
        cx,
        vw,
        vx,
        y,
        ID_FOG_OPACITY,
        ID_LBL_FOG_OPACITY,
        FOG_OPACITY_MIN_PCT as i32,
        FOG_OPACITY_MAX_PCT as i32,
        cfg.fog_opacity as i32,
        "%",
        ID_LBL_FOG_OPACITY_NAME,
    );
    y += rh;
    label(
        hwnd,
        font,
        i18n::tr(lang, Key::FogColor),
        lx,
        y + 4,
        220,
        20,
        ID_LBL_FOG_COLOR,
    );
    edit_text(hwnd, font, ID_FOG_COLOR, cx, y, 120, 24, &cfg.fog_color);

    // ---- Settings panel (same area; only one panel is visible at a time) ----------------------------------
    let mut sy = panel_y;
    label(
        hwnd,
        font,
        i18n::tr(lang, Key::SettingsHeader),
        lx,
        sy,
        680,
        20,
        ID_LBL_SETTINGS_HDR,
    );
    sy += 28;
    label(
        hwnd,
        font,
        i18n::tr(lang, Key::Hotkey),
        lx,
        sy + 4,
        120,
        20,
        ID_LBL_HOTKEY,
    );
    let hot = edit_text(hwnd, font, ID_HOTKEY, cx, sy, 220, 24, &cfg.hotkey);
    let _ = hot;
    sy += rh;
    label(
        hwnd,
        font,
        i18n::tr(lang, Key::Language),
        lx,
        sy + 4,
        120,
        20,
        ID_LBL_LANGUAGE,
    );
    let lang_combo = combo(hwnd, font, ID_LANGUAGE, cx, sy, 220, 220);
    for index in 0..i18n::Language::CODES.len() {
        add_combo(lang_combo, &i18n::combo_label(lang, index));
    }
    SendMessageW(
        lang_combo,
        CB_SETCURSEL,
        Some(WPARAM(i18n::index_for_code(&cfg.language))),
        Some(LPARAM(0)),
    );
    sy += rh;
    checkbox(
        hwnd,
        font,
        ID_AUTOSTART,
        i18n::tr(lang, Key::StartWithWindows),
        lx,
        sy,
        260,
        22,
        autostart,
    );
    sy += 30;
    checkbox(
        hwnd,
        font,
        ID_START_IN_TRAY,
        i18n::tr(lang, Key::StartInTray),
        lx,
        sy,
        280,
        22,
        !cfg.show_home_on_startup,
    );
    sy += 30;
    checkbox(
        hwnd,
        font,
        ID_ALWAYS_SELECTED,
        i18n::tr(lang, Key::KeepSelected),
        lx,
        sy,
        300,
        22,
        cfg.always_show_selected,
    );
    sy += 30;
    checkbox(
        hwnd,
        font,
        ID_REVEAL_WINDOWS,
        i18n::tr(lang, Key::RevealOverWindows),
        lx,
        sy,
        460,
        22,
        cfg.reveal_over_windows,
    );
    sy += 30;
    checkbox(
        hwnd,
        font,
        ID_PEEK,
        i18n::tr(lang, Key::PeekAfterShowDesktop),
        lx,
        sy,
        420,
        22,
        cfg.peek_after_show_desktop,
    );
    sy += rh;
    slider_row(
        hwnd,
        font,
        i18n::tr(lang, Key::PeekOpacity),
        lx,
        cx,
        vw,
        vx,
        sy,
        ID_PEEK_OPACITY,
        ID_LBL_PEEK_OPACITY,
        1,
        100,
        cfg.peek_opacity as i32,
        "%",
        ID_LBL_PEEK_OPACITY_NAME,
    );
    sy += rh;
    slider_row(
        hwnd,
        font,
        i18n::tr(lang, Key::PeekDuration),
        lx,
        cx,
        vw,
        vx,
        sy,
        ID_PEEK_MS,
        ID_LBL_PEEK_MS,
        200,
        10000,
        cfg.peek_ms as i32,
        "ms",
        ID_LBL_PEEK_MS_NAME,
    );
    sy += 38;
    label(
        hwnd,
        font,
        i18n::tr(lang, Key::SettingsNote),
        lx,
        sy,
        680,
        44,
        ID_LBL_SETTINGS_NOTE,
    );
    sy += 48;
    label(
        hwnd,
        font,
        i18n::tr(lang, Key::FooterTip),
        lx,
        sy,
        680,
        30,
        ID_LBL_SETTINGS_TIP,
    );

    // ---- About panel -------------------------------------------------------------------------------------
    let mut ay = panel_y;
    label(
        hwnd,
        font,
        i18n::tr(lang, Key::AboutBody),
        lx,
        ay,
        680,
        40,
        ID_LBL_ABOUT_BODY,
    );
    ay += 54;
    label(
        hwnd,
        font,
        i18n::tr(lang, Key::AboutLicense),
        lx,
        ay,
        680,
        40,
        ID_LBL_ABOUT_LICENSE,
    );
    ay += 54;
    label(
        hwnd,
        font,
        &about_status_text(lang),
        lx,
        ay,
        680,
        20,
        ID_LBL_ABOUT_VERSION,
    );
    ay += 34;
    button(
        hwnd,
        font,
        ID_OPEN_GITHUB,
        i18n::tr(lang, Key::VisitGithub),
        lx,
        ay,
        150,
        28,
    );

    // ---- Shared footer (visible on every tab) ------------------------------------------------------------
    let fy = 600i32;
    button(hwnd, font, ID_CANCEL, i18n::tr(lang, Key::Close), lx, fy, 90, 30);
    button(
        hwnd,
        font,
        ID_OPEN_CONFIG,
        i18n::tr(lang, Key::OpenConfig),
        lx + 100,
        fy,
        160,
        30,
    );
    button(
        hwnd,
        font,
        ID_OPEN_LOGS,
        i18n::tr(lang, Key::OpenLogs),
        lx + 270,
        fy,
        120,
        30,
    );
    button(
        hwnd,
        font,
        ID_ABOUT,
        i18n::tr(lang, Key::AboutButton),
        lx + 400,
        fy,
        100,
        30,
    );
    label(
        hwnd,
        font,
        i18n::tr(lang, Key::FooterTip),
        lx,
        fy + 40,
        680,
        44,
        ID_LBL_FOOTER_TIP,
    );

    reload_custom_combo(hwnd, Some(0));
    set_tab(hwnd, tab);
    init_layout(hwnd);
    let _ = ShowWindow(hwnd, SW_SHOW);
    let _ = SetForegroundWindow(hwnd);
    UI_HWND.with(|c| *c.borrow_mut() = Some(hwnd.0 as isize));
    Ok(hwnd)
}

#[allow(clippy::too_many_arguments)]
unsafe fn slider_row(
    parent: HWND,
    font: HGDIOBJ,
    name: &str,
    lx: i32,
    cx: i32,
    vw: i32,
    vx: i32,
    y: i32,
    id: i32,
    val_id: i32,
    min: i32,
    max: i32,
    value: i32,
    suffix: &str,
    name_id: i32,
) {
    label(parent, font, name, lx, y + 4, 220, 20, name_id);
    let slider = CreateWindowExW(
        Default::default(),
        TRACKBAR_CLASSW,
        PCWSTR::null(),
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(0x0001),
        cx,
        y,
        vw,
        30,
        Some(parent),
        Some(HMENU(id as *mut _)),
        None,
        None,
    )
    .unwrap_or_default();
    let _ = SendMessageW(slider, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1)));
    let _ = SendMessageW(
        slider,
        TBM_SETRANGE,
        Some(WPARAM(1)),
        Some(LPARAM(((min as u16 as u32) | ((max as u16 as u32) << 16)) as isize)),
    );
    let v = value.clamp(min, max);
    let _ = SendMessageW(slider, TBM_SETPOS, Some(WPARAM(1)), Some(LPARAM(v as isize)));
    let txt = format!("{} {}", v, suffix);
    label(parent, font, &txt, vx, y + 4, 120, 20, val_id);
}

#[allow(clippy::too_many_arguments)]
unsafe fn label(parent: HWND, font: HGDIOBJ, text: &str, x: i32, y: i32, w_: i32, h: i32, id: i32) -> HWND {
    let textw = to_wide(text);
    let hwnd = CreateWindowExW(
        Default::default(),
        WC_STATICW,
        PCWSTR(textw.as_ptr()),
        WS_CHILD | WS_VISIBLE,
        x,
        y,
        w_,
        h,
        Some(parent),
        Some(HMENU(id as *mut _)),
        None,
        None,
    )
    .unwrap_or_default();
    let _ = SendMessageW(hwnd, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1)));
    hwnd
}
#[allow(clippy::too_many_arguments)]
unsafe fn edit_text(parent: HWND, font: HGDIOBJ, id: i32, x: i32, y: i32, w_: i32, h: i32, value: &str) -> HWND {
    let hwnd = CreateWindowExW(
        windows::Win32::UI::WindowsAndMessaging::WS_EX_CLIENTEDGE,
        windows::Win32::UI::Controls::WC_EDITW,
        PCWSTR::null(),
        WS_CHILD
            | WS_VISIBLE
            | WS_TABSTOP
            | WINDOW_STYLE(windows::Win32::UI::WindowsAndMessaging::ES_AUTOHSCROLL as u32),
        x,
        y,
        w_,
        h,
        Some(parent),
        Some(HMENU(id as *mut _)),
        None,
        None,
    )
    .unwrap_or_default();
    let _ = SendMessageW(hwnd, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1)));
    set_text(hwnd, value);
    hwnd
}
#[allow(clippy::too_many_arguments)]
unsafe fn checkbox(parent: HWND, font: HGDIOBJ, id: i32, text: &str, x: i32, y: i32, w_: i32, h: i32, checked: bool) {
    let textw = to_wide(text);
    let hwnd = CreateWindowExW(
        Default::default(),
        WC_BUTTONW,
        PCWSTR(textw.as_ptr()),
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
        x,
        y,
        w_,
        h,
        Some(parent),
        Some(HMENU(id as *mut _)),
        None,
        None,
    )
    .unwrap_or_default();
    let _ = SendMessageW(hwnd, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1)));
    let _ = SendMessageW(
        hwnd,
        windows::Win32::UI::WindowsAndMessaging::BM_SETCHECK,
        Some(WPARAM(if checked { 1 } else { 0 })),
        Some(LPARAM(0)),
    );
}
#[allow(clippy::too_many_arguments)]
unsafe fn button(parent: HWND, font: HGDIOBJ, id: i32, text: &str, x: i32, y: i32, w_: i32, h: i32) {
    let textw = to_wide(text);
    let hwnd = CreateWindowExW(
        Default::default(),
        WC_BUTTONW,
        PCWSTR(textw.as_ptr()),
        WS_CHILD | WS_VISIBLE | WS_TABSTOP,
        x,
        y,
        w_,
        h,
        Some(parent),
        Some(HMENU(id as *mut _)),
        None,
        None,
    )
    .unwrap_or_default();
    let _ = SendMessageW(hwnd, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1)));
}
unsafe fn combo(parent: HWND, font: HGDIOBJ, id: i32, x: i32, y: i32, w_: i32, h: i32) -> HWND {
    let hwnd = CreateWindowExW(
        Default::default(),
        WC_COMBOBOXW,
        PCWSTR::null(),
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
        x,
        y,
        w_,
        h,
        Some(parent),
        Some(HMENU(id as *mut _)),
        None,
        None,
    )
    .unwrap_or_default();
    let _ = SendMessageW(hwnd, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1)));
    hwnd
}
unsafe fn add_combo(hwnd: HWND, text: &str) {
    let textw = to_wide(text);
    let _ = SendMessageW(
        hwnd,
        CB_ADDSTRING,
        Some(WPARAM(0)),
        Some(LPARAM(textw.as_ptr() as isize)),
    );
}

/// Segoe UI at the given height and weight; falls back to the stock UI font.
unsafe fn ui_font(height: i32, weight: i32) -> HGDIOBJ {
    use windows::Win32::Graphics::Gdi::{
        CLIP_DEFAULT_PRECIS, CreateFontW, DEFAULT_CHARSET, DEFAULT_QUALITY, FF_DONTCARE, OUT_DEFAULT_PRECIS,
        VARIABLE_PITCH,
    };
    let f = CreateFontW(
        height,
        0,
        0,
        0,
        weight,
        0,
        0,
        0,
        DEFAULT_CHARSET,
        OUT_DEFAULT_PRECIS,
        CLIP_DEFAULT_PRECIS,
        DEFAULT_QUALITY,
        u32::from(VARIABLE_PITCH.0) | u32::from(FF_DONTCARE.0),
        w!("Segoe UI"),
    );
    if f.0.is_null() {
        GetStockObject(DEFAULT_GUI_FONT)
    } else {
        HGDIOBJ(f.0)
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

unsafe fn show_ctrl(parent: HWND, id: i32, show: bool) {
    if let Ok(h) = GetDlgItem(Some(parent), id) {
        let _ = ShowWindow(h, if show { SW_SHOW } else { SW_HIDE });
    }
}
fn settings_tab_text(lang: i18n::Language) -> String {
    // U+2699 renders with the default Windows UI font; the label remains for clarity and accessibility.
    format!("\u{2699} {}", i18n::tr(lang, Key::TabSettings))
}

fn preset_desc(lang: i18n::Language, id: i32) -> &'static str {
    match id {
        ID_PRESET_XRAY => i18n::tr(lang, Key::DescXray),
        ID_PRESET_FLASHLIGHT => i18n::tr(lang, Key::DescFlashlight),
        ID_PRESET_GHOST => i18n::tr(lang, Key::DescGhost),
        ID_PRESET_TWINKLE => i18n::tr(lang, Key::DescTwinkle),
        ID_PRESET_PINPOINT => i18n::tr(lang, Key::DescPinpoint),
        _ => i18n::tr(lang, Key::DescDefault),
    }
}

unsafe fn state_ptr(hwnd: HWND) -> *mut UiState {
    GetWindowLongPtrW(hwnd, windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA) as *mut UiState
}

unsafe fn current_language(hwnd: HWND) -> i18n::Language {
    let ptr = state_ptr(hwnd);
    if ptr.is_null() { i18n::detect() } else { (*ptr).language }
}

unsafe fn current_language_code(hwnd: HWND) -> String {
    let ptr = state_ptr(hwnd);
    if ptr.is_null() {
        "auto".to_owned()
    } else {
        (*ptr).language_code.clone()
    }
}

unsafe fn current_tab(hwnd: HWND) -> Tab {
    let ptr = state_ptr(hwnd);
    if ptr.is_null() { Tab::Home } else { (*ptr).tab }
}

unsafe fn current_preset(hwnd: HWND) -> i32 {
    let ptr = state_ptr(hwnd);
    if ptr.is_null() { 0 } else { (*ptr).preset }
}

unsafe fn set_config_language(hwnd: HWND, code: &str) {
    let ptr = state_ptr(hwnd);
    if !ptr.is_null() {
        (*ptr).language_code = code.to_owned();
        (*ptr).language = i18n::parse(code);
    }
}

/// Applies a language changed outside the UI (config edit or hot reload).
pub fn apply_config_language(cfg: &FileConfig) {
    unsafe {
        if let Some(raw) = UI_HWND.with(|c| *c.borrow()) {
            let hwnd = HWND(raw as *mut _);
            set_config_language(hwnd, &cfg.language);
            refresh_texts(hwnd);
        }
    }
}

unsafe fn set_combo_items(hwnd: HWND, id: i32, items: &[&str], selected: usize) {
    let Ok(combo) = GetDlgItem(Some(hwnd), id) else { return };
    let _ = SendMessageW(combo, CB_RESETCONTENT, Some(WPARAM(0)), Some(LPARAM(0)));
    for item in items {
        add_combo(combo, item);
    }
    let index = selected.min(items.len().saturating_sub(1));
    set_combo(hwnd, id, index as i32);
}

unsafe fn refresh_texts(hwnd: HWND) {
    let lang = current_language(hwnd);
    let pairs = [
        (ID_LBL_HDR, Key::HomeHeader),
        (ID_LBL_FINETUNE_HDR, Key::FineTuneHeader),
        (ID_LBL_CUSTOM, Key::CustomPresets),
        (ID_LBL_CUSTOM_NAME, Key::CustomName),
        (ID_CUSTOM_SAVE, Key::CustomSave),
        (ID_CUSTOM_RENAME, Key::CustomRename),
        (ID_CUSTOM_DELETE, Key::CustomDelete),
        (ID_CUSTOM_APPLY, Key::CustomApply),
        (ID_PRESET_XRAY, Key::PresetXray),
        (ID_PRESET_FLASHLIGHT, Key::PresetFlashlight),
        (ID_PRESET_GHOST, Key::PresetGhost),
        (ID_PRESET_TWINKLE, Key::PresetTwinkle),
        (ID_PRESET_PINPOINT, Key::PresetPinpoint),
        (ID_LBL_MODE, Key::RevealStyle),
        (ID_LBL_SHAPE, Key::RevealShape),
        (ID_LBL_INNER_NAME, Key::InnerClear),
        (ID_LBL_OUTER_NAME, Key::OuterFade),
        (ID_LBL_RADIUS_NAME, Key::FlashlightRadius),
        (ID_LBL_IDLE_NAME, Key::RestVisibility),
        (ID_LBL_MAX_NAME, Key::RevealVisibility),
        (ID_FADE, Key::SmoothFade),
        (ID_TWINKLE, Key::GentleTwinkle),
        (ID_LBL_FADE_IN_NAME, Key::FadeIn),
        (ID_LBL_FADE_OUT_NAME, Key::FadeOut),
        (ID_LBL_FPS_NAME, Key::Smoothness),
        (ID_LBL_HIDE_NAME, Key::HideAfterIdle),
        (ID_LBL_TWINKLE_STRENGTH_NAME, Key::TwinkleAmount),
        (ID_LBL_TWINKLE_SPEED_NAME, Key::TwinkleSpeed),
        (ID_FOG, Key::FogOn),
        (ID_HALO, Key::HaloOn),
        (ID_LBL_FOG_OPACITY_NAME, Key::FogOpacity),
        (ID_LBL_FOG_COLOR, Key::FogColor),
        (ID_PEEK, Key::PeekAfterShowDesktop),
        (ID_LBL_PEEK_OPACITY_NAME, Key::PeekOpacity),
        (ID_LBL_PEEK_MS_NAME, Key::PeekDuration),
        (ID_LBL_SETTINGS_HDR, Key::SettingsHeader),
        (ID_LBL_HOTKEY, Key::Hotkey),
        (ID_LBL_LANGUAGE, Key::Language),
        (ID_AUTOSTART, Key::StartWithWindows),
        (ID_START_IN_TRAY, Key::StartInTray),
        (ID_ALWAYS_SELECTED, Key::KeepSelected),
        (ID_REVEAL_WINDOWS, Key::RevealOverWindows),
        (ID_LBL_SETTINGS_NOTE, Key::SettingsNote),
        (ID_LBL_SETTINGS_TIP, Key::FooterTip),
        (ID_LBL_ABOUT_BODY, Key::AboutBody),
        (ID_LBL_ABOUT_LICENSE, Key::AboutLicense),
        (ID_OPEN_GITHUB, Key::VisitGithub),
        (ID_CANCEL, Key::Close),
        (ID_OPEN_CONFIG, Key::OpenConfig),
        (ID_OPEN_LOGS, Key::OpenLogs),
        (ID_ABOUT, Key::AboutButton),
        (ID_LBL_FOOTER_TIP, Key::FooterTip),
    ];
    for (id, key) in pairs {
        if let Ok(ctrl) = GetDlgItem(Some(hwnd), id) {
            set_text(ctrl, i18n::tr(lang, key));
        }
    }
    if let Ok(tab) = GetDlgItem(Some(hwnd), ID_TAB_HOME) {
        set_text(tab, i18n::tr(lang, Key::TabHome));
    }
    if let Ok(tab) = GetDlgItem(Some(hwnd), ID_TAB_FINETUNE) {
        set_text(tab, i18n::tr(lang, Key::TabFineTune));
    }
    if let Ok(tab) = GetDlgItem(Some(hwnd), ID_TAB_SETTINGS) {
        set_text(tab, &settings_tab_text(lang));
    }
    if let Ok(tab) = GetDlgItem(Some(hwnd), ID_TAB_ABOUT) {
        set_text(tab, i18n::tr(lang, Key::TabAbout));
    }
    if let Ok(lbl) = GetDlgItem(Some(hwnd), ID_LBL_ABOUT_VERSION) {
        set_text(lbl, &about_status_text(lang));
    }
    if let Ok(desc) = GetDlgItem(Some(hwnd), ID_PRESET_DESC) {
        set_text(desc, preset_desc(lang, current_preset(hwnd)));
    }
    reload_custom_combo(hwnd, current_custom_index(hwnd));

    let mode_sel = get_combo(hwnd, ID_MODE).max(0) as usize;
    set_combo_items(
        hwnd,
        ID_MODE,
        &[i18n::tr(lang, Key::ModeXray), i18n::tr(lang, Key::ModeFlashlight)],
        mode_sel,
    );
    let shape_sel = get_combo(hwnd, ID_SHAPE).max(0) as usize;
    set_combo_items(
        hwnd,
        ID_SHAPE,
        &[
            i18n::tr(lang, Key::ShapeCircle),
            i18n::tr(lang, Key::ShapeSquare),
            i18n::tr(lang, Key::ShapeDiamond),
            i18n::tr(lang, Key::ShapeTriangle),
            i18n::tr(lang, Key::ShapeStar),
        ],
        shape_sel,
    );

    let labels: Vec<String> = (0..i18n::Language::CODES.len())
        .map(|i| i18n::combo_label(lang, i))
        .collect();
    let label_refs: Vec<&str> = labels.iter().map(String::as_str).collect();
    let lang_sel = i18n::index_for_code(&current_language_code(hwnd));
    set_combo_items(hwnd, ID_LANGUAGE, &label_refs, lang_sel);

    set_tab(hwnd, current_tab(hwnd));
}

unsafe fn select_language(hwnd: HWND) {
    let index = get_combo(hwnd, ID_LANGUAGE).max(0) as usize;
    let code = i18n::code_for_index(index).to_owned();
    set_config_language(hwnd, &code);
    save_from_hwnd(hwnd);
    refresh_texts(hwnd);
}

unsafe fn set_tab(hwnd: HWND, tab: Tab) {
    let home = tab == Tab::Home;
    let fine = tab == Tab::FineTune;
    let settings = tab == Tab::Settings;
    let about = tab == Tab::About;
    for id in [
        ID_LBL_HDR,
        ID_PRESET_XRAY,
        ID_PRESET_FLASHLIGHT,
        ID_PRESET_GHOST,
        ID_PRESET_TWINKLE,
        ID_PRESET_PINPOINT,
        ID_PRESET_DESC,
        ID_LBL_CUSTOM,
        ID_LBL_CUSTOM_NAME,
        ID_CUSTOM_NAME,
        ID_CUSTOM_SAVE,
        ID_CUSTOM_RENAME,
        ID_CUSTOM_DELETE,
        ID_CUSTOM_LIST,
        ID_CUSTOM_APPLY,
    ] {
        show_ctrl(hwnd, id, home);
    }
    for id in [
        ID_LBL_FINETUNE_HDR,
        ID_LBL_MODE,
        ID_MODE,
        ID_LBL_SHAPE,
        ID_SHAPE,
        ID_INNER,
        ID_OUTER,
        ID_RADIUS,
        ID_IDLE_OPACITY,
        ID_MAX_OPACITY,
        ID_FADE,
        ID_FADE_IN,
        ID_FADE_OUT,
        ID_FADE_FPS,
        ID_HIDE_IDLE,
        ID_TWINKLE,
        ID_TWINKLE_STRENGTH,
        ID_TWINKLE_SPEED,
        ID_LBL_INNER,
        ID_LBL_OUTER,
        ID_LBL_RADIUS,
        ID_LBL_IDLE,
        ID_LBL_MAX,
        ID_LBL_FADE_IN,
        ID_LBL_FADE_OUT,
        ID_LBL_FPS,
        ID_LBL_HIDE,
        ID_LBL_TWINKLE_STRENGTH,
        ID_LBL_TWINKLE_SPEED,
        ID_LBL_INNER_NAME,
        ID_LBL_OUTER_NAME,
        ID_LBL_RADIUS_NAME,
        ID_LBL_IDLE_NAME,
        ID_LBL_MAX_NAME,
        ID_LBL_FADE_IN_NAME,
        ID_LBL_FADE_OUT_NAME,
        ID_LBL_FPS_NAME,
        ID_LBL_HIDE_NAME,
        ID_LBL_TWINKLE_STRENGTH_NAME,
        ID_LBL_TWINKLE_SPEED_NAME,
        ID_FOG,
        ID_HALO,
        ID_FOG_OPACITY,
        ID_LBL_FOG_OPACITY,
        ID_LBL_FOG_OPACITY_NAME,
        ID_FOG_COLOR,
        ID_LBL_FOG_COLOR,
    ] {
        show_ctrl(hwnd, id, fine);
    }
    for id in [
        ID_LBL_SETTINGS_HDR,
        ID_LBL_HOTKEY,
        ID_HOTKEY,
        ID_LBL_LANGUAGE,
        ID_LANGUAGE,
        ID_AUTOSTART,
        ID_START_IN_TRAY,
        ID_ALWAYS_SELECTED,
        ID_REVEAL_WINDOWS,
        ID_PEEK,
        ID_PEEK_OPACITY,
        ID_LBL_PEEK_OPACITY,
        ID_LBL_PEEK_OPACITY_NAME,
        ID_PEEK_MS,
        ID_LBL_PEEK_MS,
        ID_LBL_PEEK_MS_NAME,
        ID_LBL_SETTINGS_NOTE,
        ID_LBL_SETTINGS_TIP,
    ] {
        show_ctrl(hwnd, id, settings);
    }
    for id in [
        ID_LBL_ABOUT_BODY,
        ID_LBL_ABOUT_LICENSE,
        ID_OPEN_GITHUB,
        ID_LBL_ABOUT_VERSION,
    ] {
        show_ctrl(hwnd, id, about);
    }
    let lang = current_language(hwnd);
    let title = match tab {
        Tab::Home => i18n::tr(lang, Key::TitleHome),
        Tab::FineTune => i18n::tr(lang, Key::TitleFineTune),
        Tab::Settings => i18n::tr(lang, Key::TitleSettings),
        Tab::About => i18n::tr(lang, Key::TitleAbout),
    };
    set_text(hwnd, title);
    let ptr = state_ptr(hwnd);
    if !ptr.is_null() {
        (*ptr).tab = tab;
    }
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
    SendMessageW(
        hwnd,
        windows::Win32::UI::WindowsAndMessaging::BM_GETCHECK,
        Some(WPARAM(0)),
        Some(LPARAM(0)),
    )
    .0 == 1
}
unsafe fn get_combo(parent: HWND, id: i32) -> i32 {
    let hwnd = GetDlgItem(Some(parent), id).unwrap_or_default();
    SendMessageW(hwnd, CB_GETCURSEL, Some(WPARAM(0)), Some(LPARAM(0))).0 as i32
}
unsafe fn get_slider(parent: HWND, id: i32) -> u32 {
    let hwnd = GetDlgItem(Some(parent), id).unwrap_or_default();
    SendMessageW(
        hwnd,
        windows::Win32::UI::WindowsAndMessaging::WM_USER,
        Some(WPARAM(0)),
        Some(LPARAM(0)),
    )
    .0 as u32
}
unsafe fn set_slider(parent: HWND, id: i32, val: i32) {
    let hwnd = GetDlgItem(Some(parent), id).unwrap_or_default();
    let _ = SendMessageW(hwnd, TBM_SETPOS, Some(WPARAM(1)), Some(LPARAM(val as isize)));
}
unsafe fn set_check(parent: HWND, id: i32, checked: bool) {
    let hwnd = GetDlgItem(Some(parent), id).unwrap_or_default();
    let _ = SendMessageW(
        hwnd,
        windows::Win32::UI::WindowsAndMessaging::BM_SETCHECK,
        Some(WPARAM(if checked { 1 } else { 0 })),
        Some(LPARAM(0)),
    );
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
        (ID_FOG_OPACITY, ID_LBL_FOG_OPACITY, "%"),
        (ID_PEEK_OPACITY, ID_LBL_PEEK_OPACITY, "%"),
        (ID_PEEK_MS, ID_LBL_PEEK_MS, "ms"),
    ];
    for (slider, label_id, suffix) in pairs {
        let v = get_slider(hwnd, slider);
        let text = format!("{} {}", v, suffix);
        if let Ok(lbl) = GetDlgItem(Some(hwnd), label_id) {
            set_text(lbl, &text);
        }
    }
}

fn about_status_text(lang: i18n::Language) -> String {
    format!("v{} - {}", env!("CARGO_PKG_VERSION"), i18n::tr(lang, Key::AboutStatus))
}

unsafe fn config_path_of(hwnd: HWND) -> Option<std::path::PathBuf> {
    let ptr = state_ptr(hwnd);
    if ptr.is_null() {
        None
    } else {
        Some((*ptr).config_path.clone())
    }
}

unsafe fn current_custom_index(hwnd: HWND) -> Option<usize> {
    let sel = get_combo(hwnd, ID_CUSTOM_LIST);
    (sel >= 0).then_some(sel as usize)
}

unsafe fn reload_custom_combo(hwnd: HWND, select: Option<usize>) {
    let Some(path) = config_path_of(hwnd) else { return };
    let list = presets::load(&path);
    let names: Vec<String> = list.iter().map(|p| p.name.clone()).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    set_combo_items(hwnd, ID_CUSTOM_LIST, &refs, select.unwrap_or(0));
}

unsafe fn set_custom_desc(hwnd: HWND, text: &str) {
    if let Ok(desc) = GetDlgItem(Some(hwnd), ID_PRESET_DESC) {
        set_text(desc, text);
    }
}

/// Copies a custom preset's values into the (possibly hidden) Fine-tune and Settings controls.
unsafe fn apply_custom_to_controls(hwnd: HWND, p: &CustomPreset) {
    set_combo(
        hwnd,
        ID_MODE,
        if p.mode.eq_ignore_ascii_case("flashlight") {
            1
        } else {
            0
        },
    );
    set_combo(
        hwnd,
        ID_SHAPE,
        match p.shape.to_ascii_lowercase().as_str() {
            "square" => 1,
            "diamond" => 2,
            "triangle" => 3,
            "star" => 4,
            _ => 0,
        },
    );
    set_slider(hwnd, ID_INNER, p.inner_radius as i32);
    set_slider(hwnd, ID_OUTER, p.outer_radius as i32);
    set_slider(hwnd, ID_RADIUS, p.radius as i32);
    set_slider(hwnd, ID_IDLE_OPACITY, p.idle_opacity as i32);
    set_slider(hwnd, ID_MAX_OPACITY, p.max_opacity as i32);
    set_check(hwnd, ID_FADE, p.fade);
    set_slider(hwnd, ID_FADE_IN, p.fade_in_ms as i32);
    set_slider(hwnd, ID_FADE_OUT, p.fade_out_ms as i32);
    set_slider(hwnd, ID_FADE_FPS, p.fade_fps as i32);
    set_slider(hwnd, ID_HIDE_IDLE, p.hide_after_idle_ms as i32);
    set_check(hwnd, ID_TWINKLE, p.twinkle);
    set_slider(hwnd, ID_TWINKLE_STRENGTH, p.twinkle_strength as i32);
    set_slider(hwnd, ID_TWINKLE_SPEED, p.twinkle_speed_ms as i32);
    set_check(hwnd, ID_ALWAYS_SELECTED, p.always_show_selected);
    set_check(hwnd, ID_REVEAL_WINDOWS, p.reveal_over_windows);
    set_check(hwnd, ID_FOG, p.fog);
    set_check(hwnd, ID_HALO, p.halo);
    set_slider(hwnd, ID_FOG_OPACITY, p.fog_opacity as i32);
    if let Ok(edit) = GetDlgItem(Some(hwnd), ID_FOG_COLOR) {
        set_text(edit, &p.fog_color);
    }
    set_check(hwnd, ID_PEEK, p.peek_after_show_desktop);
    set_slider(hwnd, ID_PEEK_OPACITY, p.peek_opacity as i32);
    set_slider(hwnd, ID_PEEK_MS, p.peek_ms as i32);
    update_value_labels(hwnd);
}

unsafe fn custom_save(hwnd: HWND) {
    let lang = current_language(hwnd);
    let Some(name) = presets::clean_name(&get_text(hwnd, ID_CUSTOM_NAME)) else {
        set_custom_desc(hwnd, i18n::tr(lang, Key::CustomEmpty));
        return;
    };
    let Some(path) = config_path_of(hwnd) else { return };
    // Save the controls first, so the preset stores exactly what is on screen (and respects the clamps).
    let _ = KillTimer(Some(hwnd), TIMER_AUTOSAVE);
    save_from_hwnd(hwnd);
    let Ok(cfg) = config_file::load_or_create(&path) else {
        return;
    };
    let mut list = presets::load(&path);
    let preset = CustomPreset {
        name,
        ..CustomPreset::from_config(&cfg).sanitized()
    };
    let index = presets::upsert(&mut list, preset);
    if let Err(e) = presets::save(&path, &list) {
        log::warn!("Could not save presets: {e}");
    }
    if let Ok(edit) = GetDlgItem(Some(hwnd), ID_CUSTOM_NAME) {
        set_text(edit, "");
    }
    reload_custom_combo(hwnd, Some(index));
    set_custom_desc(hwnd, i18n::tr(lang, Key::DescCustom));
}

unsafe fn custom_apply(hwnd: HWND) {
    let Some(path) = config_path_of(hwnd) else { return };
    let Some(index) = current_custom_index(hwnd) else {
        return;
    };
    let list = presets::load(&path);
    let Some(preset) = list.get(index) else { return };
    apply_custom_to_controls(hwnd, preset);
    let ptr = state_ptr(hwnd);
    if !ptr.is_null() {
        (*ptr).preset = 0;
    }
    let _ = KillTimer(Some(hwnd), TIMER_AUTOSAVE);
    save_from_hwnd(hwnd);
    set_custom_desc(hwnd, i18n::tr(current_language(hwnd), Key::DescCustom));
}

unsafe fn custom_delete(hwnd: HWND) {
    let Some(path) = config_path_of(hwnd) else { return };
    let Some(index) = current_custom_index(hwnd) else {
        return;
    };
    let mut list = presets::load(&path);
    if index >= list.len() {
        return;
    }
    list.remove(index);
    if let Err(e) = presets::save(&path, &list) {
        log::warn!("Could not save presets: {e}");
    }
    let next = if list.is_empty() { 0 } else { index.min(list.len() - 1) };
    reload_custom_combo(hwnd, Some(next));
}

unsafe fn custom_rename(hwnd: HWND) {
    let Some(path) = config_path_of(hwnd) else { return };
    let Some(index) = current_custom_index(hwnd) else {
        return;
    };
    let Some(new_name) = presets::clean_name(&get_text(hwnd, ID_CUSTOM_NAME)) else {
        set_custom_desc(hwnd, i18n::tr(current_language(hwnd), Key::CustomEmpty));
        return;
    };
    let mut list = presets::load(&path);
    if index >= list.len() {
        return;
    }
    // Do not silently overwrite another preset with the same name.
    if list
        .iter()
        .enumerate()
        .any(|(i, p)| i != index && p.name.eq_ignore_ascii_case(&new_name))
    {
        return;
    }
    list[index].name = new_name;
    if let Err(e) = presets::save(&path, &list) {
        log::warn!("Could not save presets: {e}");
    }
    if let Ok(edit) = GetDlgItem(Some(hwnd), ID_CUSTOM_NAME) {
        set_text(edit, "");
    }
    reload_custom_combo(hwnd, Some(index));
}

unsafe fn apply_preset(hwnd: HWND, preset: i32) {
    let ptr = state_ptr(hwnd);
    if !ptr.is_null() {
        (*ptr).preset = preset;
    }
    let lang = current_language(hwnd);
    if let Ok(lbl) = GetDlgItem(Some(hwnd), ID_PRESET_DESC) {
        set_text(lbl, preset_desc(lang, preset));
    }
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
            set_slider(hwnd, ID_MAX_OPACITY, 50); // never too solid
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
            // Tight precision snap: instant reveal near the cursor. The shape is left as chosen.
            set_combo(hwnd, ID_MODE, 1);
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
    cfg.mode = if get_combo(parent, ID_MODE) == 1 {
        "flashlight".to_owned()
    } else {
        "xray".to_owned()
    };
    cfg.shape = match get_combo(parent, ID_SHAPE) {
        1 => "square".to_owned(),
        2 => "diamond".to_owned(),
        3 => "triangle".to_owned(),
        4 => "star".to_owned(),
        _ => "circle".to_owned(),
    };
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
    cfg.reveal_over_windows = get_check(parent, ID_REVEAL_WINDOWS);
    cfg.twinkle = get_check(parent, ID_TWINKLE);
    cfg.twinkle_strength = get_slider(parent, ID_TWINKLE_STRENGTH);
    cfg.twinkle_speed_ms = get_slider(parent, ID_TWINKLE_SPEED);
    cfg.show_home_on_startup = !get_check(parent, ID_START_IN_TRAY);
    cfg.language = i18n::code_for_index(get_combo(parent, ID_LANGUAGE).max(0) as usize).to_owned();
    cfg.fog = get_check(parent, ID_FOG);
    cfg.halo = get_check(parent, ID_HALO);
    cfg.fog_color = get_text(parent, ID_FOG_COLOR).trim().to_owned();
    cfg.fog_opacity = get_slider(parent, ID_FOG_OPACITY);
    cfg.peek_after_show_desktop = get_check(parent, ID_PEEK);
    cfg.peek_opacity = get_slider(parent, ID_PEEK_OPACITY);
    cfg.peek_ms = get_slider(parent, ID_PEEK_MS);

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
    cfg.peek_opacity = core.peek_opacity_pct;
    cfg.peek_ms = core.peek_ms;
    cfg.normalize_fog();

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
            set_slider(parent, ID_FOG_OPACITY, cfg.fog_opacity as i32);
            if let Ok(edit) = GetDlgItem(Some(parent), ID_FOG_COLOR) {
                set_text(edit, &cfg.fog_color);
            }
            set_slider(parent, ID_PEEK_OPACITY, cfg.peek_opacity as i32);
            set_slider(parent, ID_PEEK_MS, cfg.peek_ms as i32);
            set_combo(
                parent,
                ID_SHAPE,
                match cfg.shape.as_str() {
                    "square" => 1,
                    "diamond" => 2,
                    "triangle" => 3,
                    "star" => 4,
                    _ => 0,
                },
            );
            update_value_labels(parent);
        }
        Err(e) => {
            let msg = to_wide(&format!("{}:\n{e}", i18n::tr(state.language, Key::CouldNotSave)));
            let title = to_wide("IconXray");
            let _ = windows::Win32::UI::WindowsAndMessaging::MessageBoxW(
                Some(parent),
                PCWSTR(msg.as_ptr()),
                PCWSTR(title.as_ptr()),
                windows::Win32::UI::WindowsAndMessaging::MB_OK | windows::Win32::UI::WindowsAndMessaging::MB_ICONERROR,
            );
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
    if ptr.is_null() {
        return;
    }
    let state = &*ptr;
    save(hwnd, state);
}

unsafe fn persist_window_pos(hwnd: HWND) {
    // Save position on close too (best effort).
    let ptr = GetWindowLongPtrW(hwnd, windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA) as *mut UiState;
    if ptr.is_null() {
        return;
    }
    let state = &*ptr;
    if let Ok(mut cfg) = config_file::load_or_create(&state.config_path) {
        let mut rc = RECT::default();
        if GetWindowRect(hwnd, &mut rc).is_ok() {
            cfg.settings_window_x = rc.left;
            cfg.settings_window_y = rc.top;
            if let Some(dir) = state.config_path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Ok(content) = toml::to_string_pretty(&cfg) {
                let _ = std::fs::write(&state.config_path, content);
            }
        }
    }
}

/// Fit a restored window position and size inside the primary monitor work area.
unsafe fn clamp_window_rect(x: i32, y: i32, w: i32, h: i32) -> (i32, i32, i32, i32) {
    let mut wa = RECT::default();
    if SystemParametersInfoW(
        SPI_GETWORKAREA,
        0,
        Some(&mut wa as *mut _ as *mut core::ffi::c_void),
        Default::default(),
    )
    .is_err()
    {
        return (x, y, w, h);
    }
    let aw = wa.right - wa.left;
    let ah = wa.bottom - wa.top;
    if aw <= 0 || ah <= 0 {
        return (x, y, w, h);
    }
    let cw = w.min(aw);
    let ch = h.min(ah);
    let cx = x.clamp(wa.left, (wa.right - cw).max(wa.left));
    let cy = y.clamp(wa.top, (wa.bottom - ch).max(wa.top));
    (cx, cy, cw, ch)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Label,
    Edit,
    Check,
    Button,
    BigButton,
    Combo,
    Slider,
}

fn kind_for(id: i32) -> Kind {
    match id {
        ID_CUSTOM_LIST | ID_MODE | ID_SHAPE | ID_LANGUAGE => Kind::Combo,
        ID_CUSTOM_NAME | ID_FOG_COLOR | ID_HOTKEY => Kind::Edit,
        ID_INNER | ID_OUTER | ID_RADIUS | ID_IDLE_OPACITY | ID_MAX_OPACITY | ID_FADE_IN | ID_FADE_OUT | ID_FADE_FPS
        | ID_HIDE_IDLE | ID_TWINKLE_STRENGTH | ID_TWINKLE_SPEED | ID_FOG_OPACITY | ID_PEEK_OPACITY | ID_PEEK_MS => {
            Kind::Slider
        }
        ID_PRESET_XRAY | ID_PRESET_FLASHLIGHT | ID_PRESET_GHOST | ID_PRESET_TWINKLE | ID_PRESET_PINPOINT => {
            Kind::BigButton
        }
        ID_FADE | ID_TWINKLE | ID_ALWAYS_SELECTED | ID_AUTOSTART | ID_START_IN_TRAY | ID_FOG | ID_HALO | ID_PEEK
        | ID_REVEAL_WINDOWS => Kind::Check,
        200..=329 => Kind::Label,
        _ => Kind::Button,
    }
}

/// Record each child control's design-space rectangle, then lay everything out for the current size.
unsafe fn init_layout(hwnd: HWND) {
    let ptr = state_ptr(hwnd);
    if ptr.is_null() {
        return;
    }
    let mut children: Vec<(HWND, i32, RECT)> = Vec::new();
    let mut child = GetWindow(hwnd, GW_CHILD).unwrap_or_default();
    while !child.0.is_null() {
        let mut rc = RECT::default();
        if GetWindowRect(child, &mut rc).is_ok() {
            let mut tl = POINT { x: rc.left, y: rc.top };
            let mut br = POINT {
                x: rc.right,
                y: rc.bottom,
            };
            let _ = ScreenToClient(hwnd, &mut tl);
            let _ = ScreenToClient(hwnd, &mut br);
            children.push((
                child,
                GetDlgCtrlID(child),
                RECT {
                    left: tl.x,
                    top: tl.y,
                    right: br.x,
                    bottom: br.y,
                },
            ));
        }
        child = GetWindow(child, GW_HWNDNEXT).unwrap_or_default();
    }
    let state = &mut *ptr;
    state.children = children;
    state.layout_ready = true;
    relayout(hwnd);
}

/// Scale every control and both fonts uniformly so the whole canvas fits the client area.
unsafe fn relayout(hwnd: HWND) {
    let ptr = state_ptr(hwnd);
    if ptr.is_null() || !(*ptr).layout_ready {
        return;
    }
    let mut rc = RECT::default();
    if GetClientRect(hwnd, &mut rc).is_err() {
        return;
    }
    let cw = (rc.right - rc.left).max(1);
    let ch = (rc.bottom - rc.top).max(1);
    // Uniform scale: nothing is stretched or smushed, and nothing leaves the client area.
    let s = (cw as f32 / DESIGN_W as f32).min(ch as f32 / DESIGN_H as f32).max(0.1);
    let font_px = ((FONT_PX as f32 * s).round() as i32).max(8);
    let big_px = ((BIG_FONT_PX as f32 * s).round() as i32).max(10);
    let state = &mut *ptr;
    let font_changed = font_px != state.font_px || big_px != state.big_px;
    if font_changed {
        let new_font = ui_font(font_px, 400);
        let new_big = ui_font(big_px, 600);
        let old_font = state.font;
        let old_big = state.big_font;
        state.font = new_font;
        state.big_font = new_big;
        state.font_px = font_px;
        state.big_px = big_px;
        for &(child, id, _) in &state.children {
            let f = if kind_for(id) == Kind::BigButton {
                state.big_font
            } else {
                state.font
            };
            let _ = SendMessageW(child, WM_SETFONT, Some(WPARAM(f.0 as usize)), Some(LPARAM(1)));
        }
        if !old_font.0.is_null() {
            let _ = DeleteObject(old_font);
        }
        if !old_big.0.is_null() {
            let _ = DeleteObject(old_big);
        }
    }
    let ox = ((cw as f32 - DESIGN_W as f32 * s) / 2.0).round() as i32;
    for &(child, id, base) in &state.children {
        let x = ox + (base.left as f32 * s).round() as i32;
        let y = (base.top as f32 * s).round() as i32;
        let w = ((base.right - base.left) as f32 * s).round().max(1.0) as i32;
        let h0 = ((base.bottom - base.top) as f32 * s).round().max(1.0) as i32;
        // Small floors keep control chrome (check box, slider thumb, text) usable when scaled down.
        let kind = kind_for(id);
        let h = match kind {
            Kind::Label => h0.max(font_px + 3),
            Kind::Edit => h0.max(font_px + 6),
            Kind::Check => h0.max(13),
            Kind::Button => h0.max(font_px + 8),
            Kind::BigButton => h0.max(big_px + 10),
            Kind::Combo => h0.max(90),
            Kind::Slider => h0.max(18),
        };
        let _ = SetWindowPos(child, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_GETMINMAXINFO => {
            let mmi = &mut *(lp.0 as *mut MINMAXINFO);
            mmi.ptMinTrackSize.x = MIN_WINDOW_W;
            mmi.ptMinTrackSize.y = MIN_WINDOW_H;
            LRESULT(0)
        }
        WM_SIZE => {
            relayout(hwnd);
            LRESULT(0)
        }
        WM_CREATE => {
            let cs = &*(lp.0 as *const CREATESTRUCTW);
            let state = cs.lpCreateParams as *mut UiState;
            SetWindowLongPtrW(
                hwnd,
                windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA,
                state as isize,
            );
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
                    ID_CANCEL => {
                        let _ = DestroyWindow(hwnd);
                    }
                    ID_OPEN_CONFIG => {
                        crate::app::open_path(&state.config_path);
                    }
                    ID_OPEN_LOGS => {
                        if let Some(dir) = flashlight_win::log::data_dir() {
                            crate::app::open_path(&dir);
                        }
                    }
                    ID_TAB_HOME => {
                        set_tab(hwnd, Tab::Home);
                    }
                    ID_TAB_FINETUNE => {
                        set_tab(hwnd, Tab::FineTune);
                    }
                    ID_TAB_SETTINGS => {
                        set_tab(hwnd, Tab::Settings);
                    }
                    ID_TAB_ABOUT | ID_ABOUT => {
                        set_tab(hwnd, Tab::About);
                    }
                    ID_OPEN_GITHUB => {
                        let url = to_wide("https://github.com/DestyPwnsU/IconXray");
                        let _ = ShellExecuteW(None, w!("open"), PCWSTR(url.as_ptr()), None, None, SW_SHOWNORMAL);
                    }
                    ID_PRESET_XRAY | ID_PRESET_FLASHLIGHT | ID_PRESET_GHOST | ID_PRESET_TWINKLE
                    | ID_PRESET_PINPOINT => {
                        apply_preset(hwnd, id);
                        let _ = KillTimer(Some(hwnd), TIMER_AUTOSAVE);
                        save_from_hwnd(hwnd);
                    }
                    ID_CUSTOM_SAVE => custom_save(hwnd),
                    ID_CUSTOM_APPLY => custom_apply(hwnd),
                    ID_CUSTOM_DELETE => custom_delete(hwnd),
                    ID_CUSTOM_RENAME => custom_rename(hwnd),
                    ID_CUSTOM_LIST => {
                        if code as u32 == windows::Win32::UI::WindowsAndMessaging::CBN_SELCHANGE
                            && let Ok(desc) = GetDlgItem(Some(hwnd), ID_PRESET_DESC)
                            && get_combo(hwnd, ID_CUSTOM_LIST) >= 0
                        {
                            set_text(desc, i18n::tr(current_language(hwnd), Key::DescCustom));
                        }
                    }
                    ID_MODE | ID_SHAPE => {
                        // CBN_SELCHANGE
                        if code as u32 == windows::Win32::UI::WindowsAndMessaging::CBN_SELCHANGE {
                            save_from_hwnd(hwnd);
                        }
                    }
                    ID_LANGUAGE => {
                        if code as u32 == windows::Win32::UI::WindowsAndMessaging::CBN_SELCHANGE {
                            select_language(hwnd);
                        }
                    }
                    ID_FADE | ID_TWINKLE | ID_ALWAYS_SELECTED | ID_REVEAL_WINDOWS | ID_AUTOSTART | ID_START_IN_TRAY
                    | ID_FOG | ID_HALO | ID_PEEK => {
                        save_from_hwnd(hwnd);
                    }
                    // Save when the user leaves the field to avoid partial-hotkey noise while typing.
                    ID_HOTKEY | ID_FOG_COLOR if u32::from(code) == EN_KILLFOCUS => {
                        let _ = KillTimer(Some(hwnd), TIMER_AUTOSAVE);
                        save_from_hwnd(hwnd);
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
                let state = Box::from_raw(ptr);
                if !state.font.0.is_null() {
                    let _ = DeleteObject(state.font);
                }
                if !state.big_font.0.is_null() {
                    let _ = DeleteObject(state.big_font);
                }
                drop(state);
            }
            UI_HWND.with(|c| *c.borrow_mut() = None);
            LRESULT(0)
        }
        WM_NCDESTROY => LRESULT(0),
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
