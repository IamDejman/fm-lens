"""Draws the app icon in fm-lens/ from the mark.

The mark (app/src/assets/brand/fm-lens-symbol.png) is an ink disc with its blade lines cut out, made to sit on white.
The icon sets it on an ink tile instead, as the app's rail is ink: the disc joins the tile and keeps a white rim, the
lines and the ball turn white and the one blade keeps the green. macOS gets the tile with its margin, Windows and the
plain images get it edge to edge. At 48 pixels and under a small cut drops the rim and draws the mark larger with
heavier lines.

Needs Pillow, and macOS for iconutil. From app/:

    python3 src-tauri/icons/make-icon.py
"""

import subprocess
import tempfile
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter

HERE = Path(__file__).resolve().parent
MARK = HERE.parents[1] / "src/assets/brand/fm-lens-symbol.png"
OUT = HERE / "fm-lens"

CANVAS = 1024
SCALE = 2  # drawn at twice the size and scaled down, for smooth edges
INK = (14, 16, 32)  # --strip
WHITE = (255, 255, 255)
GREEN = (69, 213, 11)  # --accent

# The largest size the small cut is used for.
SMALL_MAX = 48


def ramp(low: int, high: int):
    """A point table that stretches low..high to the full range."""
    return lambda v: max(0, min(255, round((v - low) * 255 / (high - low))))


def smooth(mask: Image.Image) -> Image.Image:
    """The mask with the artwork's ragged edges rounded off."""
    return mask.filter(ImageFilter.GaussianBlur(3)).point(ramp(96, 160))


def layers(small: bool) -> tuple[Image.Image, Image.Image, tuple[int, int, int, int]]:
    """The mark as two masks, all that is lit and the green blade alone, and the box of its disc."""
    mark = Image.open(MARK).convert("RGBA")
    r, g, b, a = mark.split()

    # The disc with its cuts filled: everything the outside cannot reach.
    disc = a.point(lambda v: 255 if v >= 128 else 0)
    ImageDraw.floodfill(disc, (0, 0), 128)
    disc = disc.point(lambda v: 0 if v == 128 else 255)
    box = disc.getbbox()

    # The cuts, kept off the rim so its soft edge does not light up.
    lines = ImageChops.multiply(disc.filter(ImageFilter.MinFilter(13)), ImageChops.invert(a))
    if small:
        lines = lines.filter(ImageFilter.MaxFilter(9))
    else:
        # The rim of the disc, as heavy as the lines.
        lines = ImageChops.lighter(lines, ImageChops.subtract(disc, disc.filter(ImageFilter.MinFilter(39))))
    white = ImageChops.multiply(ImageChops.darker(ImageChops.darker(r, g), b).point(ramp(60, 200)), a)
    green = ImageChops.multiply(ImageChops.subtract(g, ImageChops.lighter(r, b)).point(ramp(40, 160)), a)
    lit = ImageChops.lighter(ImageChops.lighter(lines, white), green)
    return smooth(lit), smooth(green), box


def draw(body: int, radius: int, small: bool) -> Image.Image:
    """The icon at CANVAS pixels, a tile `body` wide with the mark at its centre: the full mark, or the small cut."""
    size = CANVAS * SCALE
    lit, green, (x0, y0, x1, y1) = layers(small)
    # The small cut has no rim to show, so its disc runs past the tile.
    factor = body * (1.08 if small else 0.8) * SCALE / max(x1 - x0, y1 - y0)
    scaled = (round(lit.width * factor), round(lit.height * factor))
    # Where the artwork goes so that its disc is centred.
    at = (round(size / 2 - (x0 + x1) / 2 * factor), round(size / 2 - (y0 + y1) / 2 * factor))

    def placed(mask: Image.Image) -> Image.Image:
        sheet = Image.new("L", (size, size), 0)
        sheet.paste(mask.resize(scaled, Image.LANCZOS), at)
        return sheet

    image = Image.new("RGB", (size, size), INK)
    image.paste(WHITE, mask=placed(lit))
    image.paste(GREEN, mask=placed(green))

    tile = Image.new("L", (size, size), 0)
    edge = (size - body * SCALE) // 2
    ImageDraw.Draw(tile).rounded_rectangle((edge, edge, size - edge - 1, size - edge - 1), radius * SCALE, fill=255)
    image.putalpha(tile)
    return image.resize((CANVAS, CANVAS), Image.LANCZOS)


def cuts(body: int, radius: int):
    """A function giving the icon at any size for a tile of this body: the full mark, or the small cut."""
    full, small = draw(body, radius, small=False), draw(body, radius, small=True)
    return lambda px: (small if px <= SMALL_MAX else full).resize((px, px), Image.LANCZOS)


def main() -> None:
    # Windows and the plain images: the tile edge to edge.
    bleed = cuts(body=1024, radius=230)
    for name, px in {"32x32.png": 32, "64x64.png": 64, "128x128.png": 128, "128x128@2x.png": 256, "icon.png": 512}.items():
        bleed(px).save(OUT / name)
    ico_sizes = [16, 24, 32, 48, 64, 128, 256]
    bleed(256).save(OUT / "icon.ico", sizes=[(px, px) for px in ico_sizes], append_images=[bleed(px) for px in ico_sizes])

    # macOS: the icon body is 824 of 1024, centred.
    mac = cuts(body=824, radius=185)
    with tempfile.TemporaryDirectory() as folder:
        iconset = Path(folder) / "icon.iconset"
        iconset.mkdir()
        for points in (16, 32, 128, 256, 512):
            mac(points).save(iconset / f"icon_{points}x{points}.png")
            mac(points * 2).save(iconset / f"icon_{points}x{points}@2x.png")
        subprocess.run(["iconutil", "-c", "icns", str(iconset), "-o", str(OUT / "icon.icns")], check=True)


if __name__ == "__main__":
    main()
