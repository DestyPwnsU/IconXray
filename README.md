<p align="center"><img src="assets/icon/png/icon-128.png" alt="IconXray icon" width="96"></p>

# IconXray

IconXray is a Windows desktop utility that keeps real desktop icons hidden until your cursor approaches, then reveals them smoothly. It's for people who want a clean desktop (especially on OLED) without losing normal desktop icon behavior.

> **Independent spinoff (MIT):** IconXray is based on [Desktop Flashlight](https://github.com/LeagueRaINi/desktop-flashlight) by [LeagueRaINi](https://github.com/LeagueRaINi).  
> Original project and core concept: Desktop Flashlight (MIT). IconXray is an independent rebrand/spinoff with its own changes and direction.  
> Not affiliated with or endorsed by LeagueRaINi or Wallpaper Engine.

![IconXray preview](assets/preview/preview.gif)

## Download

Get the portable zip from the [latest release](https://github.com/DestyPwnsU/IconXray/releases/latest):

1. Download `IconXray-v1.0.0-win64.zip` and `SHA256SUMS.txt`.
2. Check the zip hash: `Get-FileHash .\IconXray-v1.0.0-win64.zip -Algorithm SHA256` (must match `SHA256SUMS.txt`).
3. Extract the zip to any folder you keep (for example `%LOCALAPPDATA%\Programs\IconXray`).
4. Run `IconXray.exe`. Keep `iconxray_hook.dll` in the same folder.

No installer and no admin rights. Windows 10/11 x64 only. The files are **unsigned**, so Windows SmartScreen or your antivirus may warn you. See [docs/installation.md](docs/installation.md) for uninstall and [docs/safety-and-recovery.md](docs/safety-and-recovery.md) for recovery steps.

## What it does

- Reveals real desktop icons near your cursor (X-Ray gradient or classic flashlight radius).
- Smooth fade behavior (configurable). Real desktop behavior stays intact: double-click, right-click, rename, drag/drop, selection, Win+D.
- Tray app controls: enable/disable, settings, open logs, start with Windows, exit.
- Fails safe: **Exit** restores icons immediately.

## Settings (UI)

Launching `IconXray.exe` opens **Home** immediately. Start with Windows uses `--tray` and stays in the notification area; left-click the tray icon to open **Home**. Right-click for quick actions (Enable/Disable, Settings, Logs, Exit).

Current controls/presets include:
- Home tab: a simple preset picker with big buttons (**X-Ray**, **Flashlight**, **Ghost**, **Twinkle**, **Pinpoint Snap**), a short description of the chosen look, **Fine-tune** in the tab bar, and **Custom presets** (save, apply, rename, delete your own looks, stored locally in `presets.toml`)
- Fine-tune tab: every setting in one place: reveal shape/style, radii, opacity/fade/twinkle and idle controls
- Settings tab: hotkey, language selector, Start with Windows, start in tray on startup, selected-icon visibility, config/log shortcuts; the Settings tab uses a gear icon
- About tab: license/legal attribution and GitHub link
- Reveal shapes: circle, square, diamond, triangle, star
- Opacity controls: rest visibility (min) and reveal visibility (max)
- Fade animation controls (speed/timing/FPS)
- Hide-after-idle option
- Hotkey, Start with Windows
- Gentle twinkle option (per-icon sparkle while revealed)
- Optional desktop fog layer: a subtle desktop-only tint that clears around the cursor (opacity hard-capped at 25 %; off by default), plus an optional thin cursor halo that shows the reveal shape
- Optional brief icon show after Win+D (off by default)

Settings save and apply automatically as you change them; there is no Save & Apply button.

Settings window position is remembered.

### Languages

The UI ships with the Roblox platform language set: English, Arabic, Chinese (Simplified/Traditional), French,
German, Hindi, Indonesian, Italian, Japanese, Korean, Polish, Brazilian Portuguese, Spanish, Thai, Turkish and
Vietnamese. On first run, `language = "auto"` follows the Windows UI language and falls back to English. Choose
**System default** or any specific language in Settings; the choice is saved and applied immediately. Any string
missing from a translation falls back to English. Translations are community-style and corrections are welcome.

## Status

Version 1.0.0. Windows 10/11 x64. Portable app (no installer). Built from the Desktop Flashlight MIT codebase.

## Quick start (source build)

Requires Rust 1.91 or newer with the MSVC toolchain.

```powershell
cargo build --workspace --release
```

Run `target\release\IconXray.exe` (keep `iconxray_hook.dll` in the same folder). `playground.exe` is a safe test window that never touches Explorer. See [docs/development.md](docs/development.md).

## Config

Settings are saved to `%APPDATA%\IconXray\config.toml`.  
Legacy Desktop Flashlight config is migrated when found (the original file is kept).

## Known limits

- Reveal tracks the cursor anywhere on screen by default, so icons near the cursor reveal even when another window is in front. Turn off **Reveal icons when cursor is over other windows** in Settings to reveal only while the cursor is over the desktop background.
- Icons appear only after the mouse moves over the desktop. After Win+D the desktop shows without icons until you move the mouse (unless **Show icons briefly after Win+D** is on).
- This tool hooks Explorer's desktop icon ListView (inside Explorer). That is inherently invasive.
- Full list: [docs/limitations.md](docs/limitations.md).

## Safety / recovery

- **Exit the tray app** to detach and restore icons.
- **If icons ever stay hidden/stuck:** restart Windows Explorer (Task Manager -> Windows Explorer -> Restart), or run:
  - `taskkill /f /im explorer.exe && start explorer.exe`
- Unsigned hook DLLs/executables may trigger antivirus/SmartScreen warnings. Build from source if you want to inspect what you run.
- Use at your own risk; test carefully.

## Attribution & license

- Based on **Desktop Flashlight** by **LeagueRaINi**: https://github.com/LeagueRaINi/desktop-flashlight
- Licensed under the MIT License. See [LICENSE](LICENSE).
- Original copyright notice is preserved in [LICENSE](LICENSE).
- Icon font: Barlow ExtraBold (SIL OFL 1.1). See [assets/icon/fonts/OFL.txt](assets/icon/fonts/OFL.txt).

If you redistribute this project or substantial portions of it, keep the MIT copyright and license notice.
