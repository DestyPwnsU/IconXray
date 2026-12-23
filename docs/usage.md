# Usage

[← Back to README](../README.md)

## Starting

```
IconXray.exe [--config PATH] [-v]
IconXray.exe --tray
```

Double-click `IconXray.exe` (or run it from a terminal) and the **Home** window opens. The app also sits in the
notification area until you choose **Exit**. `--tray` starts silently in the notification area without opening Home;
**Start with Windows** uses it. Launching `IconXray.exe` a second time brings the running Home window forward.

- On first start it writes a commented default config to `%APPDATA%\IconXray\config.toml`. A legacy Desktop
  Flashlight config is migrated when found; the original file is kept.
- `--config PATH` uses another settings file.
- Started from a terminal, it also prints its log there (`-v` for debug output). The terminal prompt returns at
  once; Ctrl+C in that terminal exits the app cleanly.

## Window and tray

The window has four tabs:

| Tab | Contents |
| --- | --- |
| **Home** | Simple preset picker: big buttons for X-Ray, Flashlight, Ghost, Twinkle and Pinpoint Snap, a short description of the chosen look, a **Fine-tune...** button, and **Custom presets** to save, apply, rename or delete your own looks |
| **Fine-tune** | Every setting in one place: reveal style, shape, radii, opacity, fade, twinkle and idle controls |
| **Settings** | Hotkey, language, Start with Windows, Start in tray on startup, keep selected icons visible, reveal over other windows, and shortcuts to the config file and logs |
| **About** | Short description, license/attribution and a link to GitHub |

Every change saves automatically; there is no Save & Apply button. The window remembers its position.

- **Left-click** the tray icon: opens **Home**.
- **Right-click** the tray icon:

| Item | Effect |
| --- | --- |
| **Open IconXray** | Opens **Home** |
| **Enabled** | Turns IconXray on or off. Off fully detaches from Explorer: every icon is drawn normally and nothing of the tool runs inside Explorer |
| **Settings...** | Opens the **Settings** tab |
| **Open log folder** | Opens `%LOCALAPPDATA%\IconXray` |
| **Exit** | Gives every icon back and quits |

The tooltip shows "IconXray (off)" while disabled. **Ctrl+Alt+F** (configurable in Settings) toggles Enabled from
anywhere.

Problems are reported as notifications from the tray icon: invalid settings (the previous settings stay in
effect), a hotkey that is invalid or taken by another program, a failed attach, or the crash-loop guard turning the
tool off. Clicking a notification opens the log folder.

## What you should see

- When IconXray attaches, icons first fade smoothly from fully visible to their rest visibility (at least 1.2 s;
  longer if **Fade out** is set higher). They do not vanish in one frame. This is only a gentle start: icons near
  the cursor are revealed at once, and any mouse movement ends the slow fade and returns to normal timing. Turn
  off **Smooth fade animation** to switch instantly.
- Icons within the reveal area of the cursor fade in; the others fade out.
- With **Reveal icons when cursor is over other windows** on (default), the cursor is tracked anywhere on screen:
  icons near it can reveal even when the mouse is over another window or the taskbar. Turn the option off in
  Settings to fade all icons out whenever the cursor leaves the desktop background. Icons that are covered by a
  window still reveal behind it; you just cannot see them.
- After the mouse rests for `hide_after_idle_ms` (1.5 s by default), the lit icons fade out too; moving again
  brings them back.
- While you work on the desktop, selected icons (click, Ctrl+A, Shift+arrows), the icon being renamed (F2) and
  every icon during a drag stay fully visible. Once another window is active (for example the folder you just
  opened), selected icons fade like the others; click the desktop again and they reappear.
- **Desktop fog layer** (optional, off by default; Fine-tune tab): a subtle colored tint over the desktop only,
  never over normal windows or the taskbar. It clears around the cursor in the current reveal shape so you can
  see where the reveal area is. Choose its color and opacity (1–25 %; the 25 % cap cannot be exceeded). The
  optional **cursor halo** draws a thin ring on the reveal boundary so you can see the shape and size even with
  fog off. Both disappear at once when IconXray is turned off or exits.
- **Custom presets** (Home tab): type a name and click **Save current** to store the current look; pick it in the
  list and click **Apply** to restore it later. **Rename** changes the selected preset's name (type the new name
  first) and **Delete** removes it. Presets are stored in `%APPDATA%\IconXray\presets.toml`, survive restarts and
  updates, and never change your hotkey, language or startup options.
- **Show icons briefly after Win+D** (optional, off by default; Settings tab): when the desktop gains focus
  without a mouse click, for example after Win+D, icons show at the chosen brief visibility for a short time and
  then fade back. Moving or clicking the mouse ends it early; it never goes above your reveal visibility cap.

## Stopping

| How | Result |
| --- | --- |
| Tray menu → **Exit** | Every icon is redrawn immediately |
| Logging off or shutting down | The icons are given back before the process ends |
| `IconXray.exe` killed (Task Manager) | The DLL inside Explorer notices within 2 s and restores the icons itself |

## Explorer restarts

When Explorer restarts (crash, Task Manager restart, some updates), the tray icon comes back and IconXray
re-attaches within a few seconds. If Explorer restarts within 30 s of an attach three times in a row, IconXray
assumes it is the cause, turns itself off and shows a notification; re-enable it from the tray menu.

## `IconXray.exe inspect`

```
IconXray.exe inspect
```

Read-only diagnostics, printed to the terminal it was started from; changes nothing on the desktop. Prints:

- the window handles found on the way to the desktop icons (Progman, WorkerW, `SHELLDLL_DefView`,
  `SysListView32`) and which layout your Windows build uses;
- the owning process and thread, the ListView's styles;
- every icon: index, rectangle in client and screen coordinates, size and name.

Use it when IconXray cannot find the desktop, or to confirm the reported rectangles match where your icons sit.

## Playground

```
playground.exe [--radius PX] [--idle-opacity PCT] [--fade-in MS] [--fade-out MS] [--fade-fps FPS] [--idle-ms MS] [--no-fade]
```

A normal window with its own icon ListView and 40 dummy icons over a checkerboard "wallpaper". It runs exactly the
same drawing code that runs inside Explorer, but never touches Explorer, so it is the safe place to try settings.
The ListView uses the same styles as the desktop (double buffering, transparent background), and Ctrl+A works like
on the desktop. `playground.exe --help` lists the defaults.

## Logs

| Source | Where |
| --- | --- |
| Tray app | `%LOCALAPPDATA%\IconXray\controller.log` (rewritten on each start); also the terminal if started from one |
| Hook DLL (inside Explorer) | `%LOCALAPPDATA%\IconXray\hook.log` and `OutputDebugString` (view with Sysinternals DebugView) |

The DLL only logs rare events (attach, detach, refused attach, errors), never per frame.
