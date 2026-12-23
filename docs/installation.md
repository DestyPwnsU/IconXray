# Installation

[← Back to README](../README.md)

There is no installer. Download a prebuilt zip or build from source.

## Download

Check the [releases](https://github.com/DestyPwnsU/IconXray/releases) for a zip, or build from source below. A
release zip contains `IconXray.exe`, `iconxray_hook.dll` and `playground.exe`. Extract it to any folder you keep
(for example `%LOCALAPPDATA%\Programs\IconXray`) and run `IconXray.exe`. Keep the DLL next to the exe. The files are
unsigned, so Windows SmartScreen may ask for confirmation on first start (**More info** → **Run anyway**).

### Checksums and unsigned builds

Release files are **not code-signed** yet (Windows SmartScreen may warn; see [Antivirus](safety-and-recovery.md#antivirus)).
To check a download, compare its SHA-256 with the checksum published on the release page:

```powershell
Get-FileHash .\IconXray.zip -Algorithm SHA256
```

A mismatch means the file is not the published build; do not run it. Signing with a paid certificate is planned
but not done; until then, building from source is the safest option.

## Requirements

- Windows 10 or 11, **x64**. Explorer is a 64-bit process and the hook DLL must match; ARM64 is not supported.
- No administrator rights. Everything runs as your user.
- To build from source: Rust **1.91 or newer** with the MSVC toolchain (`x86_64-pc-windows-msvc`), which needs the
  Visual Studio Build Tools ("Desktop development with C++").

## Build

```
cargo build --workspace --release
```

`target\release` then contains:

| File | Purpose |
| --- | --- |
| `IconXray.exe` | The app you start: tray icon and settings window |
| `iconxray_hook.dll` | Loaded into Explorer by `IconXray.exe`; must stay next to it |
| `playground.exe` | Test window with dummy icons; never touches Explorer |

Build the whole workspace: `IconXray.exe` refuses to start if `iconxray_hook.dll` is missing next to it.

## Files on disk

| Path | Written by | Contents |
| --- | --- | --- |
| `%APPDATA%\IconXray\config.toml` | `IconXray.exe` (first start and settings window) | Your settings; see [Configuration](configuration.md) |
| `%APPDATA%\IconXray\presets.toml` | `IconXray.exe` (Home tab custom presets) | Your saved custom presets |
| `%LOCALAPPDATA%\IconXray\bin\flashlight_hook-<hash>.dll` | `IconXray.exe` | Copy of the hook DLL that Explorer loads, named by content hash (the file name keeps its historical `flashlight_hook-` prefix) |
| `%LOCALAPPDATA%\IconXray\controller.log` | `IconXray.exe` | Tray app log, rewritten on each start |
| `%LOCALAPPDATA%\IconXray\hook.log` | The DLL inside Explorer | Attach, detach and error events |

The DLL is copied because Explorer keeps a loaded DLL locked until it restarts. A content-named copy lets a rebuilt
DLL load fresh while an older copy is still held; older copies are deleted on the next start when possible.

**Registry:** only when you turn on **Start with Windows** in Settings, a value named `IconXray` is written under
`HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`, containing the quoted path of `IconXray.exe`
followed by `--tray`. Turning it off removes the value. If you move `IconXray.exe`, turn it off and on again so the
entry points at the new location.

## Uninstall

1. Turn off **Start with Windows** in Settings (or delete the `IconXray` value from the Run key above).
2. Tray menu → **Exit**.
3. Restart Explorer (Task Manager → **Windows Explorer** → **Restart**) so no DLL copy is held.
4. Delete `%APPDATA%\IconXray`, `%LOCALAPPDATA%\IconXray` and the folder with `IconXray.exe` and
   `iconxray_hook.dll`.
