# Known limitations

[← Back to README](../README.md)

- Icons appear only after the mouse moves over the desktop. After Win+D, for example, the desktop shows without
  icons until you move the mouse.
- Fade state is kept per icon position in the list. When icons are re-sorted, a fade can briefly continue on the
  wrong icon until the next update.
- With several monitors at different scaling, the radius follows the monitor under the cursor; icons on the
  neighbouring monitor near the border use that same radius.
- After changing display scaling, the radius adapts on the next mouse move.
- With **Reveal icons when cursor is over other windows** on, icons behind a foreground window still reveal when
  the cursor is near them; you just cannot see them until the window moves.
- The optional fog layer only covers the desktop and is never topmost. On a Windows build that does not keep a
  bottom-ordered window above the desktop, the fog is simply not visible; it never covers apps. It uses the system
  DPI for its hole size, so on monitors with mixed scaling the hole size follows the main monitor.
- The optional Win+D brief show reacts to the desktop gaining focus without a mouse click. Win+M or other
  shortcuts that do not focus the desktop do not trigger it. Clicking the desktop background does not trigger it.
- `iconxray_hook.dll` is unsigned; some antivirus products may flag it (see
  [Safety and recovery](safety-and-recovery.md#antivirus)).

## Out of scope

ARM64 builds, code signing, an installer, hiding icon labels separately from icons, and any change to the
wallpaper itself.

Found a problem? Please open an issue with the output of `IconXray.exe inspect` and the logs from
`%LOCALAPPDATA%\IconXray`.
