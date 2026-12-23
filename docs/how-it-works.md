# How it works

[← Back to README](../README.md)

Two processes cooperate. `IconXray.exe` is a small tray app with a settings window; `iconxray_hook.dll` runs inside
Explorer on the desktop's UI thread and decides, icon by icon, whether and how Explorer draws it. Nothing is drawn
on top of the desktop, so clicks, drag and drop and live wallpapers work unchanged.

```mermaid
flowchart LR
    subgraph C[IconXray.exe]
        cfg[config.toml] --> ctl[controller]
    end
    subgraph E[explorer.exe, desktop UI thread]
        hook[iconxray_hook.dll] --> lv[desktop ListView]
        hook --> dv[SHELLDLL_DefView]
    end
    ctl -- "shared memory: settings" --> hook
    ctl -- "ATTACH / DETACH / RELOAD messages" --> lv
    ctl -- "SetWindowsHookEx (one thread)" --> hook
```

## Finding the desktop

The desktop icons are a `SysListView32` named `FolderView` inside a `SHELLDLL_DefView`. Where that DefView lives
differs between Windows builds, so the finder tries each known layout in order and checks class names at every step:

1. directly under `Progman`;
2. under a top-level `WorkerW`;
3. under a `WorkerW` child of `Progman` (Windows 11 24H2 and later).

If none matches, it fails with the name of the step instead of guessing. `IconXray.exe inspect` shows which layout
was found.

## Getting into Explorer

When IconXray is enabled, `IconXray.exe`:

1. copies `iconxray_hook.dll` (next to the exe) to
   `%LOCALAPPDATA%\IconXray\bin\flashlight_hook-<first 12 hex of SHA-256>.dll` (the copy keeps its historical
   `flashlight_hook-` name);
2. sends DETACH to the ListView, in case an earlier run left a hook attached;
3. writes the settings and its own process ID to the named shared memory `Local\IconXray.Config.v1`;
4. installs a `WH_GETMESSAGE` hook on **only the desktop ListView's thread** (`SetWindowsHookExW`), which makes
   Windows load the DLL into Explorer;
5. posts the registered ATTACH message to the ListView and waits until the ListView carries the
   `IconXray.Attached` window property.

When the hook procedure sees ATTACH, the DLL checks the window classes, pins itself in memory, reads the settings,
opens the controller process for a liveness watchdog and subclasses the ListView and its parent
(`SetWindowSubclass`). It uses documented APIs only: no remote threads, no code patching.

Three registered window messages make up the protocol: `IconXray.Attach.v1`, `IconXray.Detach.v1` and
`IconXray.Reload.v1`.

## Deciding what is drawn

The ListView asks its parent how to draw each icon (`NM_CUSTOMDRAW`). The DLL answers per icon:

| Icon alpha | Answer |
| --- | --- |
| 0 (hidden) | `CDRF_SKIPDEFAULT`: Explorer does not draw it; the wallpaper shows |
| 255 (lit) | Explorer draws it normally |
| in between (fading) | Explorer draws it, then the DLL blends the background back over it (below) |

An icon's target alpha is 255 when its bounds lie within the reveal area of the cursor (and the mouse has not been
idle for `hide_after_idle_ms`), or when it is forced visible: selected, being renamed, or any icon during a drag.
Otherwise it is `idle_opacity`. Explorer's own drawing is always called for icons that are drawn, so its own
effects (selection highlight, cut items, hover) keep working.

## Fading

The ListView has no per-icon opacity, so the DLL fakes it:

1. Before Explorer draws a fading icon, the wallpaper behind it is already in the drawing surface; the DLL copies
   that rectangle (plus a 4 px margin for label shadows) into a cached memory bitmap.
2. Explorer draws the icon.
3. The DLL blends the saved background back over it with opacity `255 − alpha`, giving
   `icon × alpha + background × (1 − alpha)`.

Each icon has a current and a target alpha. A timer steps all fades by the real elapsed time at `fade_fps`
(60 per second by default) and repaints only icons whose visible alpha changed.

When IconXray first attaches, every icon starts fully drawn and fades to its target at a calm pace: the fade-out
takes at least 1.2 s (longer if `fade_out_ms` is higher), so icons do not vanish in one frame. Icons that are added
later, for example a file saved to the desktop, take their first target at once so they never flash.

## Timing and CPU use

Most work is driven by events on Explorer's desktop thread. The one exception is the optional global cursor check
(`reveal_over_windows`, on by default), which reads the cursor position on a light timer so icons near the cursor can
reveal even when another window is in front:

| Situation | Work |
| --- | --- |
| Mouse over another window or a game, global cursor tracking off | None; the desktop receives no mouse messages |
| Mouse anywhere on screen, global cursor tracking on, nothing animating | About 30 cheap `GetCursorPos` reads per second (33 ms timer); no refresh or repaint unless the position changed. Skipped while the opacity range is flat (rest visibility equals reveal visibility) |
| Mouse still on the desktop, no fade running, global cursor tracking off | None; the animation timer is stopped |
| Mouse moving over the desktop | At most one recomputation per frame, however fast the mouse reports |
| Icons fading | Explorer repaints the fading icons at `fade_fps` |
| Always (inside Explorer) | A 2-second check that `IconXray.exe` is still running, and one number comparison per message the desktop thread receives |
| Always (tray app) | A 5-second check that the desktop is still attached; otherwise idle in its message loop |

Measured in the playground (40 icons): one recomputation costs about 70 µs, because each ListView query costs
about 1.4 µs of message dispatch. Capped at one per frame, that is under half a percent of one CPU core while
moving, regardless of the mouse's polling rate. On a real desktop, moving the mouse quickly back and forth over the
icons cost Explorer about 5 % CPU with IconXray and about 4.3 % without it: most of that is Explorer's own
hover highlighting.

## Stopping

DETACH (sent by the controller on exit, or triggered by the watchdog when the controller dies) kills the timers,
removes both subclasses and the property, and repaints every icon. The DLL then stays loaded but inert until
Explorer restarts; see [Safety and recovery](safety-and-recovery.md) for why.

## The tray app

`IconXray.exe` is a GUI-subsystem program with a hidden top-level window and a message loop; everything runs on
its main thread. The settings window (Home, Settings and About tabs) shares that thread and is opened from the
tray icon or on launch.

- **Fog layer:** when the optional `fog` setting is on and IconXray is enabled, the tray app creates one
  click-through, non-activating layered window that covers the virtual screen and sits at the bottom of the
  z-order: above the desktop, never above normal windows or the taskbar. It is never topmost. The app polls the
  cursor about 30 times a second only while the layer is visible, and redraws the fog with a hole in the current
  reveal shape. Opacity is hard-capped at 25 % in `flashlight-core`. The optional cursor halo uses the same layer
  (it can be on with fog off): a fixed thin white ring on the reveal boundary, capped at 25 % as well. Any
  creation or redraw failure removes the layer and logs a warning; the desktop stays normal.
- **Brief Win+D show:** the hook treats a desktop focus gain (`WM_SETFOCUS`) with no mouse button held as the
  show-desktop action and raises every icon's target to `peek_opacity` (never above the reveal cap) for `peek_ms`,
  then returns to the normal reveal rules. Mouse movement, clicks, drags, config changes and losing focus end it
  early. The timer is only armed while a brief show is running.
- **Settings file:** `%APPDATA%\IconXray\config.toml`. The settings window reads and writes it, so editing the file
  by hand is optional. A legacy Desktop Flashlight config is migrated on first start; the original file is kept.
- **Tray icon:** `Shell_NotifyIconW`, with the app icon embedded in the executable. Notifications use the same icon.
  Left-click opens Home; right-click opens the menu.
- **Settings hot reload:** a file watcher (`notify`) watches the settings folder and posts a message to the window;
  after a 300 ms pause in changes, the file is parsed. Valid settings go to the shared memory and the DLL gets
  RELOAD; an invalid file is reported and ignored.
- **Hotkey:** registered with `global-hotkey` on the same thread; a press toggles Enabled.
- **Enabled / disabled:** enabling attaches; disabling detaches and unhooks completely, so nothing of the tool runs
  inside Explorer while off.
- **Explorer restarts:** the window receives the `TaskbarCreated` broadcast when the taskbar comes back. If the old
  desktop is gone, the tray icon is re-added and attaching is retried every 500 ms until the new desktop appears.
  A 5-second health check catches the case where the broadcast is missed.
- **Crash-loop guard:** if Explorer restarts within 30 s of an attach three times in a row, the app stops attaching,
  shows a notification pointing to the logs, and waits until you re-enable it.
- **Single instance:** a named mutex `Local\IconXray.Controller.v1`.
- **Autostart:** an opt-in value `IconXray` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, set to
  `"<path>\IconXray.exe" --tray`.
