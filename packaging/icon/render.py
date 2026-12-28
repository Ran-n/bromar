#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/28 00:32:15.341314
Revised: 2026/12/28 03:10:26.344298

Draws the game's icon and writes it to `assets/brand/`: an octopus that holds the world, as in the satirical war maps of
the nineteenth century. The globe is the game's own map. Also draws Breren's logo for light and for dark backgrounds, as
the game can't draw SVG files.

Run it from the repository root after changing a drawing. It needs Pillow, NumPy and CairoSVG.
In the small sizes the octopus fills more of the picture, so that its face can still be told.
"""

import base64
import io
import math
import struct
from pathlib import Path

import cairosvg
import numpy as np
from PIL import Image, ImageFilter

FOLDER = Path("assets/brand")
MAP = Path("assets/map/few.bin")
DETAILED = [48, 64, 128, 256]
# How much closer the small sizes look at the octopus.
CLOSER = {16: 1.5, 24: 1.35, 32: 1.2}
OUTLINE, SHADE, CUP, DIMPLE, SHINE, LID = "#8E1838", "#B92647", "#FFD9C0", "#E8909A", "#FFD0B4", "#7A1233"
SEA, LAND, NIGHT = (30, 157, 179), (255, 233, 184), (42, 20, 112)
# Where the globe is turned to, in degrees, and how many dots it is drawn with.
EAST, NORTH, GLOBE = 12, 34, 640
HEAD = "M250 14C344 10 404 72 402 150C401 188 378 210 364 232C346 262 304 280 256 280S166 262 148 232C134 210 111 188 112 152C114 74 164 18 250 14Z"
SPOTS = [(318, 58, 15), (350, 88, 10), (306, 92, 8), (366, 122, 7), (336, 118, 6)]
# Breren's own colours on a dark page, which its logo switches to with a media query that CairoSVG doesn't follow.
LOGO_ON_DARK = {"#33302e": "#b0a696", "#4a4542": "#a39d95", "#635d59": "#928878", "#6b4423": "#c9944f"}
LOGO_HIGH = 160

DEFS = f"""<clipPath id="plate"><rect width="512" height="512" rx="112"/></clipPath>
<radialGradient id="night" cx=".5" cy=".42" r=".75"><stop stop-color="#5A2FB0"/><stop offset="1" stop-color="#260E57"/></radialGradient>
<linearGradient id="skin" gradientUnits="userSpaceOnUse" x1="130" y1="20" x2="380" y2="460"><stop stop-color="#FF8468"/><stop offset=".45" stop-color="#FF5D52"/><stop offset="1" stop-color="#E03A55"/></linearGradient>
<radialGradient id="mantle" cx=".36" cy=".26" r=".85"><stop stop-color="#FF9A78"/><stop offset=".45" stop-color="#FF6254"/><stop offset="1" stop-color="#D9344F"/></radialGradient>
<radialGradient id="iris" cx=".5" cy=".75" r=".8"><stop stop-color="#FFC23C"/><stop offset="1" stop-color="#F0801F"/></radialGradient>
<clipPath id="head"><path d="{HEAD}"/></clipPath>"""


def read_map() -> np.ndarray:
    """The game's map of 41 regions, where 255 is the sea."""
    data = MAP.read_bytes()
    wide, high = struct.unpack("<HH", data[:4])
    runs = [np.full(struct.unpack("<H", data[at + 1 : at + 3])[0], data[at], np.uint8) for at in range(4, len(data), 3)]
    return np.concatenate(runs).reshape(high, wide)


def on_map(up: np.ndarray, turned: np.ndarray, shape: tuple) -> tuple:
    """The dots of places on the map, which `bromar-atlas` drew in the Natural Earth projection."""
    high, wide = shape
    scale, p2, p4 = wide / 5.48, up**2, up**4
    stretch = 0.8707 - 0.131979 * p2 + p4 * (-0.013791 + p4 * (0.003971 * p2 - 0.001529 * p4))
    rise = up * (1.007226 + p2 * (0.015085 + p4 * (-0.044475 + 0.028874 * p2 - 0.005916 * p4)))
    column = np.clip(wide / 2 + turned * stretch * scale, 0, wide - 1).astype(int)
    row = np.clip(high / 2 + scale * 0.21 - rise * scale, 0, high - 1).astype(int)
    return row, column


def globe() -> str:
    """The world as a ball, as an image for an SVG file."""
    world = read_map()
    y, x = np.mgrid[0:GLOBE, 0:GLOBE]
    x, y = (x + 0.5) / GLOBE * 2 - 1, 1 - (y + 0.5) / GLOBE * 2
    inside = x**2 + y**2 <= 1
    near = np.sqrt(np.clip(1 - x**2 - y**2, 0, 1))
    tilt, middle = math.radians(NORTH), math.radians(EAST - 11)
    up = np.arcsin(np.clip(y * math.cos(tilt) + near * math.sin(tilt), -1, 1))
    turned = middle + np.arctan2(x, near * math.cos(tilt) - y * math.sin(tilt))
    turned = (turned + math.pi) % math.tau - math.pi
    coast = Image.fromarray(np.where(world[on_map(up, turned, world.shape)] == 255, 0, 255).astype(np.uint8))
    coast = np.asarray(coast.filter(ImageFilter.GaussianBlur(GLOBE * 0.01)), float) / 255
    land = np.clip((coast - 0.5) * 24 + 0.5, 0, 1)[..., None]
    light = np.clip(near * 0.75 - x * 0.25 + y * 0.3 + 0.12, 0, 1)[..., None]
    colour = (np.array(SEA) * (1 - land) + np.array(LAND) * land) * (0.55 + 0.5 * light) + np.array(NIGHT) * 0.3 * (
        1 - light
    )
    dots = np.dstack([np.clip(colour, 0, 255), inside * 255]).astype(np.uint8)
    file = io.BytesIO()
    Image.fromarray(dots, "RGBA").save(file, "PNG", optimize=True)
    return "data:image/png;base64," + base64.b64encode(file.getvalue()).decode()


def through(points: list[tuple]) -> np.ndarray:
    """A smooth line through points (Catmull-Rom)."""
    p = np.array([points[0], *points, points[-1]], float)
    p[0], p[-1] = 2 * p[1] - p[2], 2 * p[-2] - p[-3]
    t = np.linspace(0, 1, 40, endpoint=False)[:, None]
    parts = [
        0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3)
        for a, b, c, d in zip(p, p[1:], p[2:], p[3:])
    ]
    return np.vstack([*parts, p[-2]])


def curled(line: np.ndarray, turn: int, radius: float) -> np.ndarray:
    """The line with a spiral at its end, in dots at even distances."""
    ahead, place = line[-1] - line[-2], line[-1].copy()
    angle, done, whole, more = math.atan2(ahead[1], ahead[0]), 0.0, 1.09 * math.tau, []
    while done < whole:
        step = 2 / (radius * (1 - 0.8 * done / whole))
        done, angle = done + step, angle + turn * step
        place = place + 2 * np.array([math.cos(angle), math.sin(angle)])
        more.append(place)
    line = np.vstack([line, more])
    along = np.r_[0, np.cumsum(np.hypot(*np.diff(line, axis=0).T))]
    even = np.arange(0, along[-1], 1.5)
    return np.c_[np.interp(even, along, line[:, 0]), np.interp(even, along, line[:, 1])]


def path(points: np.ndarray) -> str:
    return "M" + "L".join(f"{x:.1f} {y:.1f}" for x, y in points) + "Z"


def cups(line: np.ndarray, across: np.ndarray, half: np.ndarray) -> str:
    """Suckers along the inner side of an arm, smaller towards its tip."""
    drawn, at = [], int(len(line) * 0.2)
    while at < len(line) - 3 and half[at] * 0.31 > 1.7:
        radius = half[at] * 0.31
        x, y = line[at] + across[at] * half[at] * 0.6
        drawn.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{radius:.1f}" fill="{CUP}"/>')
        drawn.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{radius * 0.42:.1f}" fill="{DIMPLE}"/>')
        at += max(3, int(radius * 1.63))
    return "".join(drawn)


def arm(line: np.ndarray, thick: float, side: int) -> str:
    """An arm along a line, thinner towards its tip, with the suckers on one side."""
    ahead = np.gradient(line, axis=0)
    ahead /= np.hypot(*ahead.T)[:, None]
    across = np.c_[-ahead[:, 1], ahead[:, 0]] * side
    half = (9 + (thick - 9) * (1 - np.linspace(0, 1, len(line))) ** 0.9) / 2
    wide = half[:, None]
    round_tip = np.linspace(0, math.pi, 14)[1:-1, None]
    tip = line[-1] - across[-1] * half[-1] * np.cos(round_tip) + ahead[-1] * half[-1] * np.sin(round_tip)
    shape = np.vstack([line - across * wide, tip, (line + across * wide)[::-1]])

    def band(one, two):
        return path(np.vstack([line + across * wide * one, (line + across * wide * two)[::-1]]))

    return "".join(
        [
            f'<path d="{path(shape + [0, 10])}" fill="#10042A" opacity=".4"/>',
            f'<path d="{path(shape)}" fill="none" stroke="{OUTLINE}" stroke-width="7" stroke-linejoin="round"/>',
            f'<path d="{path(shape)}" fill="url(#skin)"/>',
            f'<path d="{band(0.22, 0.97)}" fill="{SHADE}"/>',
            f'<path d="{band(-0.8, -0.52)}" fill="#FFA083" opacity=".55"/>',
            cups(line, across, half),
        ]
    )


def arms(points: list[tuple], thick: float, curl: tuple) -> str:
    """An arm on the left and the same one on the right."""
    left = curled(through(points), *curl)
    return arm(left, thick, 1) + arm(left * [-1, 1] + [512, 0], thick, -1)


def eye(side: int, raised: float) -> str:
    """An eye under a heavy lid. `side` is 1 on the left and -1 on the right."""
    x = 256 - side * 62
    out, middle, inner = x - side * 80, x + side * 4, x + side * 70
    lid = [128 - raised, 130 - raised, 168 - raised * 0.4]
    look = x + side * 9
    brow = f"M{x - side * 52} {137 - raised}Q{x + side * 2} {131 - raised} {x + side * 47} {159 - raised * 0.4}"
    return f"""<clipPath id="open{side}"><path d="M{out} {lid[0]}Q{middle} {lid[1]} {inner} {lid[2]}V270H{out}Z"/></clipPath>
<clipPath id="ball{side}"><ellipse cx="{x}" cy="177" rx="49" ry="47"/></clipPath>
<g clip-path="url(#open{side})"><ellipse cx="{x}" cy="181" rx="53" ry="51" fill="{OUTLINE}" opacity=".55"/>
<g clip-path="url(#ball{side})"><rect x="{x - 60}" y="100" width="120" height="140" fill="#FFF9EE"/>
<circle cx="{look}" cy="187" r="29" fill="url(#iris)"/><ellipse cx="{look}" cy="187" rx="17" ry="20" fill="#1B0A3C"/>
<path d="M{out} {lid[0]}Q{middle} {lid[1]} {inner} {lid[2]}V{lid[2] + 13}Q{middle} {lid[1] + 13} {out} {lid[0] + 13}Z" fill="#6E1030" opacity=".3"/>
<circle cx="{look - 10}" cy="177" r="8.5" fill="#fff"/><circle cx="{look + 9}" cy="198" r="4" fill="#fff" opacity=".8"/></g></g>
<path d="{brow}" fill="none" stroke="{LID}" stroke-width="13" stroke-linecap="round"/>"""


def head() -> str:
    """The head, with one brow raised over a crooked smile."""
    spots = "".join(f'<ellipse cx="{x}" cy="{y}" rx="{r}" ry="{r * 0.8}"/>' for x, y, r in SPOTS)
    return f"""<path d="{HEAD}" transform="translate(0 11)" fill="#6E1030" opacity=".6"/>
<path d="{HEAD}" fill="none" stroke="{OUTLINE}" stroke-width="7"/><path d="{HEAD}" fill="url(#mantle)"/>
<g clip-path="url(#head)"><path d="M150 96C166 56 204 34 244 32C250 32 252 42 245 44C208 52 184 72 170 102C164 114 146 108 150 96Z" fill="{SHINE}" opacity=".85"/>
<g fill="{SHADE}" opacity=".45">{spots}</g></g>
{eye(1, 0)}
{eye(-1, 13)}
<path d="M218 242Q258 264 300 232" fill="none" stroke="{LID}" stroke-width="10" stroke-linecap="round"/>
<path d="M293 226Q303 229 306 239" fill="none" stroke="{LID}" stroke-width="8" stroke-linecap="round"/>"""


def icon(earth: str, closer: float) -> str:
    """The octopus that holds the world, on its rounded plate."""
    return f"""<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 512 512">
<defs>{DEFS}</defs>
<g clip-path="url(#plate)"><rect width="512" height="512" fill="url(#night)"/>
<g transform="translate(256 30) scale({closer}) translate(-256 -30)"><circle cx="256" cy="370" r="186" fill="#7A48DC" opacity=".28"/>
{arms([(160, 214), (104, 250), (58, 236)], 50, (1, 37))}
<image x="95" y="211" width="322" height="322" xlink:href="{earth}"/>
{arms([(166, 236), (92, 296), (62, 372), (92, 440)], 58, (-1, 31))}
{arms([(214, 262), (178, 316), (180, 372)], 50, (-1, 27))}
{head()}</g></g></svg>
"""


def picture(drawing: str, wide: int, high: int) -> Image.Image:
    """A drawing in one size, drawn larger first for smoother edges."""
    large = cairosvg.svg2png(drawing.encode(), output_width=wide * 4, output_height=high * 4)
    return Image.open(io.BytesIO(large)).convert("RGBA").resize((wide, high), Image.LANCZOS)


def write_icon() -> None:
    """The icon's source, its picture, and the file with every size."""
    earth = globe()
    detailed = icon(earth, 1.0)
    (FOLDER / "bromar.svg").write_text(detailed, encoding="utf-8", newline="\n")
    sizes = {size: picture(icon(earth, closer), size, size) for size, closer in CLOSER.items()}
    sizes |= {size: picture(detailed, size, size) for size in DETAILED}
    sizes[256].save(FOLDER / "bromar-256.png")
    others = [image for size, image in sizes.items() if size != 256]
    sizes[256].save(FOLDER / "bromar.ico", sizes=[(size, size) for size in sizes], append_images=others)


def write_logo() -> None:
    """Breren's logo in the colours of each background."""
    light = (FOLDER / "breren-logo.svg").read_text(encoding="utf-8")
    light = light[: light.index("@media")] + light[light.index("</style>") :]
    dark = light
    for before, after in LOGO_ON_DARK.items():
        dark = dark.replace(before, after)
    for name, drawing in {"light": light, "dark": dark}.items():
        picture(drawing, LOGO_HIGH, LOGO_HIGH).save(FOLDER / f"breren-logo-{name}.png")


if __name__ == "__main__":
    write_icon()
    write_logo()
