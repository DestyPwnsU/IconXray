<p align="center"><img src="assets/icon/png/icon-128.png" alt="IconXray icon" width="96"></p>

# IconXray

IconXray is a Windows desktop utility that keeps real desktop icons hidden until your cursor approaches, then reveals them smoothly (flashlight/X-Ray style). It is made for people who want a clean desktop (especially on OLED) without losing normal desktop icon behavior.

> **Independent spinoff (MIT):** IconXray is based on [Desktop Flashlight](https://github.com/LeagueRaINi/desktop-flashlight) by [LeagueRaINi](https://github.com/LeagueRaINi).  
> Original project and core concept: Desktop Flashlight (MIT). IconXray is an independent rebrand/spinoff with its own changes and direction.  
> Not affiliated with or endorsed by LeagueRaINi or Wallpaper Engine.

## What it does

- Hides desktop icons when you?re not using them, reveals icons near the mouse cursor.
- Smooth fade behavior (configurable). Real desktop behavior stays intact: double-click, right-click, rename, drag/drop, selection, Win+D.
- No overlay window and no constant polling; work happens on desktop mouse/fade events.
- Tray app controls: enable/disable, open settings, open log folder, start with Windows, exit.
- Fails safe: **Exit** restores icons immediately.

## Status

Early spinoff baseline (Windows 10/11 x64). Built from the Desktop Flashlight MIT codebase and being reworked into IconXray.

## Quick start (source build)

```powershell
cargo build --release -p flashlight-controller
cargo build --release -p flashlight-hook
```

Run `target\release\flashlight.exe` (keep `flashlight_hook.dll` in the same folder).

## Safety / recovery

This tool works by hooking Explorer's desktop icon ListView (inside Explorer). That is inherently invasive.

- **Exit the tray app** to detach and restore icons.
- **If icons ever stay hidden/stuck:** restart Windows Explorer (Task Manager -> Windows Explorer -> Restart), or run:
  - `taskkill /f /im explorer.exe && start explorer.exe`
- Unsigned hook DLLs/executables may trigger antivirus/SmartScreen warnings. Build from source if you want to inspect what you run.
- Use at your own risk; test carefully.

## Settings

Settings are currently stored in a TOML config file (Desktop Flashlight-compatible for now). A proper IconXray settings UI is planned.

## Attribution & license

- Based on **Desktop Flashlight** by **LeagueRaINi**: https://github.com/LeagueRaINi/desktop-flashlight
- Licensed under the MIT License. See [LICENSE](LICENSE).
- Original copyright notice is preserved in [LICENSE](LICENSE).

If you redistribute this project or substantial portions of it, keep the MIT copyright and license notice.
