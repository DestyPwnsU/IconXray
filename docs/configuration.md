# Configuration

[← Back to README](../README.md)

Settings live in `%APPDATA%\IconXray\config.toml`. IconXray writes the file with commented defaults on first start;
`IconXray.exe --config PATH` reads another file. A legacy Desktop Flashlight config is migrated when found, and the
original is kept. The settings window saves changes as soon as you make them, so editing the file is optional.

Custom presets (Home tab) are saved next to the config file as `presets.toml`. They are versioned TOML and contain
only look settings (mode, shape, radii, opacities, fade, idle, twinkle, fog, halo, Win+D brief show). Your hotkey,
language, startup options and window position are never part of a preset. A corrupt or unknown-version presets file
is ignored with a warning, so it cannot stop the app from starting.

## Settings

| Key | Default | Meaning |
| --- | --- | --- |
| `enabled` | `true` | Master switch. The tray menu and hotkey toggle it at runtime |
| `mode` | `"flashlight"` | `"flashlight"` (single radius) or `"xray"` (soft gradient) |
| `shape` | `"circle"` | `circle`, `square`, `diamond`, `triangle` or `star` |
| `radius` | `160` | Flashlight radius in logical pixels, measured from cursor to nearest icon edge |
| `inner_radius` | `20` | X-Ray zone fully revealed around the cursor |
| `outer_radius` | `240` | X-Ray zone that fades out to rest visibility |
| `idle_opacity` | `0` | Rest visibility away from the cursor, in percent |
| `max_opacity` | `100` | Reveal visibility cap, in percent |
| `fade` | `true` | Animate transitions; `false` snaps instantly |
| `fade_in_ms` | `120` | Fade-in duration |
| `fade_out_ms` | `400` | Fade-out duration |
| `fade_fps` | `60` | Animation frame rate (10–100) |
| `hide_after_idle_ms` | `1500` | Hide revealed icons after the mouse rests; `0` keeps them revealed |
| `always_show_selected` | `true` | Keep selected icons visible while the desktop is active |
| `reveal_over_windows` | `true` | Track the cursor anywhere on screen, so icons near it reveal even when another window is in front. While on, the hook reads the cursor position about 30 times a second when nothing is animating |
| `hotkey` | `"Ctrl+Alt+F"` | Global toggle hotkey; `""` disables it |
| `twinkle` | `false` | Gentle per-icon sparkle while revealed |
| `twinkle_strength` | `25` | Twinkle amount, in percent |
| `twinkle_speed_ms` | `1400` | Twinkle cycle duration (higher = slower) |
| `fog` | `false` | Desktop fog layer: a subtle colored tint over the desktop only (never over normal windows) that clears around the cursor in the reveal shape. Off by default |
| `halo` | `false` | Thin ring around the cursor that shows the reveal shape and size. Works with or without fog; fixed 25 % white ring, never a setting above that |
| `fog_color` | `"#000000"` | Fog color as `#RRGGBB`; an unreadable value falls back to black |
| `fog_opacity` | `15` | Fog opacity in percent. **Hard-capped at 25**: any value above 25 (file, settings window or other input) is clamped to 25 |
| `peek_after_show_desktop` | `false` | Show icons briefly when the desktop gains focus, for example after Win+D. Off by default |
| `peek_opacity` | `80` | Visibility of that brief show, in percent (never above `max_opacity`) |
| `peek_ms` | `1800` | How long the brief show lasts, in ms (200–10000). Moving or clicking the mouse ends it early |
| `show_home_on_startup` | `false` | Open Home on autostart. Manual launches always open Home |
| `language` | `"auto"` | `auto` follows Windows; or a code such as `en`, `de`, `ja`, `pt-br` |
| `settings_window_x` / `settings_window_y` | `120` / `120` | Remembered settings-window position |

Missing keys use defaults. Values outside supported ranges are clamped. Unknown keys are an error, so a typo like
`raduis` is reported instead of being silently ignored. If a saved file has an error, a notification says so and the
previous settings stay in effect.

## Hotkey format

`hotkey` is modifiers joined by `+` and one key: `Ctrl`, `Alt`, `Shift`, `Super` (Windows key), plus keys such as
`A`–`Z`, `0`–`9`, `F1`–`F24`, `Space`, `Home`, `End`. Examples: `"Ctrl+Alt+F"`, `"Ctrl+Shift+F12"`. If another
program already uses the combination, a notification says so.

## Language codes

`"auto"` detects the Windows UI language and falls back to English. The shipped codes are:

`en`, `ar`, `zh-cn`, `zh-tw`, `fr`, `de`, `hi`, `id`, `it`, `ja`, `ko`, `pl`, `pt-br`, `es`, `th`, `tr`, `vi`.

Changing `language` in the file applies to the open UI on the next reload; changing it in Settings applies immediately.

## Examples

Ghost look (faint at rest, never fully solid):

```toml
idle_opacity = 15
max_opacity = 50
```

Instant reveal with no animation:

```toml
fade = false
fade_in_ms = 0
fade_out_ms = 0
```

Start silently at logon in Japanese:

```toml
show_home_on_startup = false
language = "ja"
```
