# IconXray icon

## Design

A two-tone rounded tile with transparent corners: the top half is near-black and
the bottom half is white. The wordmark reads **Icon** (white on black) above
**Xray** (black on white). The big **I** and **X** carry each line; **con** and
**ray** are smaller and tightly set. The split tile keeps the icon readable on
both dark and light taskbars.

Sizes 16, 20 and 24 px use `icon-small.svg`, a simplified mark with just the big
**I** and **X**, so the icon stays readable in the tray and Explorer small views.
Sizes 32 px and up use `icon.svg` with the full wordmark. Sizes up to 32 px are
rendered at 8× the target size, reduced with a Lanczos filter and lightly
sharpened (unsharp mask on the colour channels; alpha is left as is).

## Font

The wordmark uses **Barlow ExtraBold** by The Barlow Project Authors
(https://github.com/jpt/barlow), licensed under the SIL Open Font License 1.1.
The font file and its license are bundled in `fonts/`.

## Files

| File | What it is |
| --- | --- |
| `icon.svg` | Full wordmark artwork (256×256 viewBox), used for 32 px and up |
| `icon-small.svg` | Simplified I/X mark (256×256 viewBox), used for 16–24 px |
| `fonts/Barlow-ExtraBold.ttf` | Bundled wordmark font (SIL OFL 1.1) |
| `fonts/OFL.txt` | Font license text |
| `png/icon-<size>.png` | Rendered RGBA PNGs: 16, 20, 24, 32, 40, 48, 64, 128, 256 |
| `iconxray.ico` | Windows icon with all nine sizes, 32-bit with alpha. 16–128 are stored as BMP/DIB with an AND mask; 256 is stored as PNG |
| `preview.png` | All sizes at 1:1 on a dark and a light strip, plus 16/24/32 px enlarged 4× |
| `build_icon.py` | Renders the SVGs to the PNGs, packs `iconxray.ico` and draws `preview.png` |

## Regenerating

Install the build dependencies and run the script from the repository root:

```sh
python -m pip install pillow resvg-py==0.5.0
python assets/icon/build_icon.py
```

The SVGs are the source of truth. Rendering uses [resvg](https://github.com/linebender/resvg)
through `resvg-py` with the bundled font (`skip_system_fonts=True`, so no
system-installed font is needed). The ICO container is written by hand.
