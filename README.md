<p align="center"><img src="assets/icon/png/icon-128.png" alt="IconXray icon" width="112"></p>

<h1 align="center">IconXray</h1>

<p align="center"><b>A clean desktop that comes alive when you need it.</b><br>
Real desktop icons stay hidden until your cursor gets close, then fade in smoothly.</p>

<p align="center">
  <a href="https://github.com/DestyPwnsU/IconXray/releases/latest"><img src="https://img.shields.io/badge/DOWNLOAD%20LATEST-v1.0.1-111111?style=for-the-badge" alt="Download latest release (v1.0.1)"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D4?style=for-the-badge" alt="Windows 10/11 x64">
  <img src="https://img.shields.io/badge/license-MIT-2ea44f?style=for-the-badge" alt="MIT License">
</p>

<p align="center"><img width="400" height="225" alt="IconXray 1.0.1" src="https://github.com/user-attachments/assets/7d40acda-b33b-40d7-bbb5-457bfbec5dec" /></p>

## Support IconXray

IconXray is free and open source. If it makes your desktop better, you can support its development with a donation on GitHub. Donations are optional and every feature stays free.

<p align="center">
  <a href="https://github.com/sponsors/DestyPwnsU"><img src="https://img.shields.io/badge/SPONSOR-github.com%2Fsponsors%2FDestyPwnsU-ea4aaa?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="Sponsor DestyPwnsU on GitHub"></a>
</p>

## Why you'll like it

- **A tidy desktop at rest.** Icons fade away so your wallpaper and widgets can shine.
- **They come back when you reach for them.** Move the cursor near an icon and it fades in. Move away and it fades out. Rest the mouse and they all settle back down.
- **Nothing about your desktop breaks.** These are still your real icons. Double-click, right-click, rename (F2), drag and drop, selection, and Win+D all work as usual.
- **Great for OLED and dark setups.** Keep icons hidden without turning them off.
- **Your wallpaper and live wallpapers stay untouched.** IconXray does not draw on top of your desktop.
- **Fails safe.** Choose **Exit** (or turn it off) and every icon is restored at once.

## Features

- **Two reveal styles:** X-Ray gradient or classic flashlight radius, with **circle, square, diamond, triangle, and star** shapes.
- **Five one-click presets:** X-Ray, Flashlight, Ghost, Twinkle, and Pinpoint Snap. Save your own looks as **custom presets**.
- **Full control in Fine-tune:** sizes, rest and reveal opacity, fade speed and smoothness, twinkle, hide-after-idle.
- **Desktop fog layer** (optional): a soft tint over the desktop only (max 25 %) that clears around the cursor in your reveal shape.
- **Cursor halo** (optional): a thin ring showing the reveal shape and size.
- **Win+D brief show** (optional): icons peek back for a moment after Win+D.
- **Global hotkey** (default `Ctrl+Alt+F`), **Start with Windows**, tray menu, and a safe `playground.exe` test window.
- **17 UI languages:** English, Arabic, Chinese (Simplified/Traditional), French, German, Hindi, Indonesian, Italian, Japanese, Korean, Polish, Brazilian Portuguese, Spanish, Thai, Turkish, and Vietnamese.
- **Auto-save settings.** No Apply button. The window remembers its place.

## Download and run

⬇️ **Latest version: v1.0.1.** **[Download v1.0.1](https://github.com/DestyPwnsU/IconXray/releases/latest)** (portable zip, no installer).

1. Download `IconXray-v1.0.1-win64.zip` and `SHA256SUMS.txt`.
2. Check the zip hash: `Get-FileHash .\IconXray-v1.0.1-win64.zip -Algorithm SHA256` (must match `SHA256SUMS.txt`).
3. Extract the zip to any folder you keep (for example `%LOCALAPPDATA%\Programs\IconXray`).
4. Run `IconXray.exe`. Keep `iconxray_hook.dll` in the same folder.

No installer and no admin rights. Windows 10/11 x64 only. The files are **unsigned**, so Windows SmartScreen or your antivirus may warn you. See [docs/installation.md](docs/installation.md) for uninstall and [docs/safety-and-recovery.md](docs/safety-and-recovery.md) for recovery steps.

## How it feels to use it

Launching `IconXray.exe` opens **Home** right away. Start with Windows starts silently in the tray (`--tray`); left-click the tray icon to open **Home**, right-click for quick actions.

- **Home:** big preset buttons, a short description of the chosen look, and **Custom presets** (save, apply, rename, delete; stored locally in `presets.toml`).
- **Fine-tune:** every look setting in one place.
- **Settings:** hotkey, language, Start with Windows, start in tray, selected-icon visibility, reveal over other windows, and shortcuts to config/logs.
- **About:** version and links.

Any change saves and applies immediately. Settings live in `%APPDATA%\IconXray\config.toml`. A legacy Desktop Flashlight config is migrated when found (the original file is kept).

## Known limits

- Reveal tracks the cursor anywhere on screen by default, so icons near the cursor reveal even when another window is in front. Turn off **Reveal icons when cursor is over other windows** in Settings to reveal only over the desktop background.
- Icons appear only after the mouse moves over the desktop. After Win+D the desktop shows without icons until you move the mouse (unless **Show icons briefly after Win+D** is on).
- This tool hooks Explorer's desktop icon ListView (inside Explorer). That is inherently invasive.
- Full list: [docs/limitations.md](docs/limitations.md).

## Safety and recovery

- **Exit the tray app** to detach and restore icons.
- **If icons ever stay hidden:** restart Windows Explorer (Task Manager -> Windows Explorer -> Restart), or run `taskkill /f /im explorer.exe && start explorer.exe`.
- Unsigned hook DLLs/executables may trigger antivirus/SmartScreen warnings. Build from source if you want to inspect what you run.
- Use at your own risk; test carefully.

## Build from source

Requires Rust 1.91 or newer with the MSVC toolchain.

```powershell
cargo build --workspace --release
```

Run `target\release\IconXray.exe` (keep `iconxray_hook.dll` in the same folder). `playground.exe` is a safe test window that never touches Explorer. More in [docs/development.md](docs/development.md).

## Credits and license

- **Based on Desktop Flashlight by LeagueRaINi (MIT):** https://github.com/LeagueRaINi/desktop-flashlight
- IconXray is an independent spinoff with its own changes and direction. It is **not** the original project and is **not** affiliated with or endorsed by LeagueRaINi or Wallpaper Engine.
- Licensed under the MIT License. See [LICENSE](LICENSE). The original copyright notice is preserved in [LICENSE](LICENSE).
- Icon font: Barlow ExtraBold (SIL OFL 1.1). See [assets/icon/fonts/OFL.txt](assets/icon/fonts/OFL.txt).

If you redistribute this project or substantial portions of it, keep the MIT copyright and license notice.
