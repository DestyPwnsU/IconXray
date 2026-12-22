"""Render the IconXray icon SVGs to PNGs, pack iconxray.ico and draw preview.png.

The artwork is in icon.svg (32 px and up) and icon-small.svg (16-24 px, simplified
mark). Both use the bundled Barlow ExtraBold font (SIL OFL 1.1, see fonts/OFL.txt).

Usage:  python assets/icon/build_icon.py
Needs:  pillow, resvg-py (resvg_py loads the bundled font from fonts/).
"""

import io
import struct
import sys
from pathlib import Path

import resvg_py
from PIL import Image, ImageFilter

ICON = Path(__file__).resolve().parent
FONT = ICON / "fonts" / "Barlow-ExtraBold.ttf"
SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256]
SMALL_MAX = 24  # sizes up to this use the simplified mark
DOWNSCALE_MAX = 32  # sizes up to this are supersampled 8x and downscaled
FULL_SVG = (ICON / "icon.svg").read_text(encoding="utf-8")
SMALL_SVG = (ICON / "icon-small.svg").read_text(encoding="utf-8")


def rasterize(svg: str, size: int) -> Image.Image:
    png = bytes(
        resvg_py.svg_to_bytes(
            svg_string=svg,
            width=size,
            height=size,
            font_files=[str(FONT)],
            skip_system_fonts=True,
        )
    )
    return Image.open(io.BytesIO(png)).convert("RGBA")


def render(size: int) -> Image.Image:
    svg = SMALL_SVG if size <= SMALL_MAX else FULL_SVG
    if size > DOWNSCALE_MAX:
        return rasterize(svg, size)
    im = rasterize(svg, size * 8).resize((size, size), Image.LANCZOS)
    alpha = im.getchannel("A")
    im = im.convert("RGB").filter(ImageFilter.UnsharpMask(radius=0.6, percent=60, threshold=0))
    im.putalpha(alpha)
    return im


def dib(im: Image.Image) -> bytes:
    """32-bit BGRA DIB (BITMAPINFOHEADER + bottom-up XOR pixels + 1bpp AND mask)."""
    w, h = im.size
    hdr = struct.pack("<IiiHHIIiiII", 40, w, h * 2, 1, 32, 0, 0, 0, 0, 0, 0)
    px = im.tobytes("raw", "BGRA", 0, -1)  # bottom-up rows
    stride = ((w + 31) // 32) * 4
    alpha = im.getchannel("A").transpose(Image.FLIP_TOP_BOTTOM).tobytes()
    mask = bytearray()
    for y in range(h):
        row = bytearray(stride)
        for x in range(w):
            if alpha[y * w + x] == 0:
                row[x // 8] |= 0x80 >> (x % 8)
        mask += row
    return hdr + px + bytes(mask)


def main() -> None:
    out_png = ICON / "png"
    out_png.mkdir(exist_ok=True)
    images, blobs = {}, []
    for s in SIZES:
        im = render(s)
        images[s] = im
        buf = io.BytesIO()
        im.save(buf, "PNG", optimize=True)
        (out_png / f"icon-{s}.png").write_bytes(buf.getvalue())
        blobs.append(buf.getvalue() if s >= 256 else dib(im))  # PNG entry for 256, BMP below

    # ICO: ICONDIR + ICONDIRENTRY[n] + image data
    n = len(SIZES)
    ico = bytearray(struct.pack("<HHH", 0, 1, n))
    offset = 6 + 16 * n
    for s, blob in zip(SIZES, blobs):
        b = 0 if s >= 256 else s
        ico += struct.pack("<BBBBHHII", b, b, 0, 0, 1, 32, len(blob), offset)
        offset += len(blob)
    for blob in blobs:
        ico += blob
    (ICON / "iconxray.ico").write_bytes(bytes(ico))

    # preview: all sizes at 1:1 on a dark and a light strip, plus 16/24/32 enlarged (nearest)
    pad, zoom = 16, 4
    small = [16, 24, 32]
    row_w = pad + sum(s + pad for s in SIZES) + sum(s * zoom + pad for s in small)
    row_h = 256 + 2 * pad
    sheet = Image.new("RGBA", (row_w, row_h * 2))
    for i, bg in enumerate(((28, 28, 28, 255), (243, 243, 243, 255))):
        strip = Image.new("RGBA", (row_w, row_h), bg)
        x = pad
        for s in SIZES:
            strip.alpha_composite(images[s], (x, row_h - pad - s))
            x += s + pad
        for s in small:
            big = images[s].resize((s * zoom, s * zoom), Image.NEAREST)
            strip.alpha_composite(big, (x, row_h - pad - s * zoom))
            x += s * zoom + pad
        sheet.alpha_composite(strip, (0, i * row_h))
    sheet.save(ICON / "preview.png", optimize=True)
    print("ok", len(ico), "bytes")


if __name__ == "__main__":
    sys.exit(main())
