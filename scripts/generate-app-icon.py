#!/usr/bin/env python3
from __future__ import annotations

import shutil
import struct
import subprocess
from io import BytesIO
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter


ROOT = Path(__file__).resolve().parents[1]
SUPPORT_DIR = ROOT / "Support"
SOURCE_PNG = SUPPORT_DIR / "AppIcon.png"
ICNS_PATH = SUPPORT_DIR / "AppIcon.icns"
ICONSET_DIR = SUPPORT_DIR / "AppIcon.iconset"

CANVAS = 1024
SIZES = [
    (16, 1),
    (16, 2),
    (32, 1),
    (32, 2),
    (128, 1),
    (128, 2),
    (256, 1),
    (256, 2),
    (512, 1),
    (512, 2),
]
ICNS_PNG_TYPES = [
    (16, b"icp4"),
    (32, b"icp5"),
    (64, b"icp6"),
    (128, b"ic07"),
    (256, b"ic08"),
    (512, b"ic09"),
    (1024, b"ic10"),
]


def rounded_mask(size: int, radius: int) -> Image.Image:
    mask = Image.new("L", (size, size), 0)
    draw = ImageDraw.Draw(mask)
    draw.rounded_rectangle((0, 0, size, size), radius=radius, fill=255)
    return mask


def lerp_channel(a: int, b: int, t: float) -> int:
    return int(a + (b - a) * t)


def mix(c1: tuple[int, int, int], c2: tuple[int, int, int], t: float) -> tuple[int, int, int]:
    return tuple(lerp_channel(a, b, t) for a, b in zip(c1, c2))


def vertical_gradient(size: int) -> Image.Image:
    top = (47, 219, 255)
    mid = (10, 132, 255)
    bottom = (8, 44, 143)
    image = Image.new("RGB", (size, size))
    pixels = image.load()

    for y in range(size):
        t = y / (size - 1)
        if t < 0.46:
            color = mix(top, mid, t / 0.46)
        else:
            color = mix(mid, bottom, (t - 0.46) / 0.54)

        for x in range(size):
            # Subtle left-to-right cooling keeps the icon from reading as a flat tile.
            x_t = x / (size - 1)
            shade = int((x_t - 0.5) * 22)
            pixels[x, y] = tuple(max(0, min(255, channel - shade)) for channel in color)

    return image


def draw_arrow(
    draw: ImageDraw.ImageDraw,
    start: tuple[int, int],
    end: tuple[int, int],
    width: int,
    color: tuple[int, int, int, int],
    head: int,
) -> None:
    sx, sy = start
    ex, ey = end
    draw.line((sx, sy, ex, ey), fill=color, width=width)

    dx = ex - sx
    dy = ey - sy
    if abs(dx) > abs(dy):
        if dx > 0:
            points = [(ex, ey), (ex - head, ey - head), (ex - head, ey + head)]
        else:
            points = [(ex, ey), (ex + head, ey - head), (ex + head, ey + head)]
    else:
        if dy > 0:
            points = [(ex, ey), (ex - head, ey - head), (ex + head, ey - head)]
        else:
            points = [(ex, ey), (ex - head, ey + head), (ex + head, ey + head)]

    draw.polygon(points, fill=color)


def build_icon() -> Image.Image:
    icon = Image.new("RGBA", (CANVAS, CANVAS), (0, 0, 0, 0))

    shadow = Image.new("RGBA", (CANVAS, CANVAS), (0, 0, 0, 0))
    shadow_draw = ImageDraw.Draw(shadow)
    shadow_draw.rounded_rectangle((82, 92, 942, 952), radius=214, fill=(0, 21, 75, 100))
    shadow = shadow.filter(ImageFilter.GaussianBlur(28))
    icon.alpha_composite(shadow)

    tile = vertical_gradient(CANVAS).convert("RGBA")
    tile_mask = rounded_mask(CANVAS - 132, 206)
    tile_layer = Image.new("RGBA", (CANVAS, CANVAS), (0, 0, 0, 0))
    tile_layer.paste(tile.resize((CANVAS - 132, CANVAS - 132)), (66, 58), tile_mask)
    icon.alpha_composite(tile_layer)

    shine = Image.new("RGBA", (CANVAS, CANVAS), (0, 0, 0, 0))
    shine_draw = ImageDraw.Draw(shine)
    shine_draw.rounded_rectangle((118, 96, 906, 430), radius=180, fill=(255, 255, 255, 34))
    shine = shine.filter(ImageFilter.GaussianBlur(18))
    icon.alpha_composite(shine)

    draw = ImageDraw.Draw(icon)

    # Display frame.
    draw.rounded_rectangle((198, 240, 826, 706), radius=72, fill=(246, 251, 255, 250))
    draw.rounded_rectangle((226, 274, 798, 660), radius=48, fill=(8, 37, 102, 255))

    # Layout guides on the screen.
    guide = (74, 213, 255, 135)
    draw.line((512, 292, 512, 642), fill=guide, width=12)
    draw.line((244, 467, 780, 467), fill=guide, width=12)
    draw.rounded_rectangle((250, 298, 774, 636), radius=36, outline=(119, 232, 255, 90), width=8)

    # Four resize arrows.
    arrow = (255, 255, 255, 248)
    draw_arrow(draw, (480, 467), (346, 467), 44, arrow, 48)
    draw_arrow(draw, (544, 467), (678, 467), 44, arrow, 48)
    draw_arrow(draw, (512, 435), (512, 336), 44, arrow, 48)
    draw_arrow(draw, (512, 499), (512, 598), 44, arrow, 48)
    draw.ellipse((468, 423, 556, 511), fill=(255, 255, 255, 248))
    draw.ellipse((492, 447, 532, 487), fill=(8, 37, 102, 255))

    # Stand/base, kept simple so the silhouette survives at small icon sizes.
    draw.rounded_rectangle((462, 706, 562, 782), radius=20, fill=(230, 242, 252, 250))
    draw.rounded_rectangle((354, 778, 670, 842), radius=34, fill=(242, 249, 255, 250))
    draw.rounded_rectangle((392, 792, 632, 822), radius=15, fill=(183, 219, 246, 170))

    rim = Image.new("RGBA", (CANVAS, CANVAS), (0, 0, 0, 0))
    rim_draw = ImageDraw.Draw(rim)
    rim_draw.rounded_rectangle((69, 61, 955, 947), radius=212, outline=(255, 255, 255, 42), width=6)
    icon.alpha_composite(rim)

    return icon


def write_iconset(source: Image.Image) -> None:
    if ICONSET_DIR.exists():
        shutil.rmtree(ICONSET_DIR)
    ICONSET_DIR.mkdir(parents=True)

    for points, scale in SIZES:
        pixels = points * scale
        suffix = "" if scale == 1 else "@2x"
        output = ICONSET_DIR / f"icon_{points}x{points}{suffix}.png"
        resized = source.resize((pixels, pixels), Image.Resampling.LANCZOS)
        resized.save(output)


def write_icns(source: Image.Image) -> None:
    chunks: list[bytes] = []
    for pixels, icon_type in ICNS_PNG_TYPES:
        resized = source.resize((pixels, pixels), Image.Resampling.LANCZOS)
        buffer = BytesIO()
        resized.save(buffer, format="PNG")
        payload = buffer.getvalue()
        chunks.append(icon_type + struct.pack(">I", len(payload) + 8) + payload)

    body = b"".join(chunks)
    ICNS_PATH.write_bytes(b"icns" + struct.pack(">I", len(body) + 8) + body)


def main() -> None:
    SUPPORT_DIR.mkdir(exist_ok=True)
    source = build_icon()
    source.save(SOURCE_PNG)
    write_iconset(source)
    try:
        subprocess.run(
            ["iconutil", "-c", "icns", str(ICONSET_DIR), "-o", str(ICNS_PATH)],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
    except subprocess.CalledProcessError:
        write_icns(source)
    finally:
        shutil.rmtree(ICONSET_DIR)

    print(f"Wrote {SOURCE_PNG}")
    print(f"Wrote {ICNS_PATH}")


if __name__ == "__main__":
    main()
