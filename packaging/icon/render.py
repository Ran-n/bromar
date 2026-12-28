#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/28 00:32:15.341314
Revised: 2026/12/28 00:36:54.019458

Draws the game's icon and writes it to `assets/brand/`: a banner planted on an island, with the borders of the conquered
land spreading outwards. Also draws Breren's logo for light and for dark backgrounds, as the game can't draw SVG files.

Run it from the repository root after changing a drawing. It needs Pillow and CairoSVG.
The small sizes have a drawing of their own, with fewer and thicker shapes, or they would be a blur.
"""

import io
import math
from pathlib import Path

import cairosvg
from PIL import Image

FOLDER = Path("assets/brand")
DETAILED = [48, 64, 128, 256]
SIMPLE = [16, 24, 32]
RED, TEAL, GOLD, PAPER, INK = "#C4543E", "#3A7A8C", "#D6A442", "#E2D4B0", "#2B1C17"
SHALLOWS = "#5F9AA3"
PLATE = '<rect x="16" y="16" width="480" height="480" rx="104"'
SMALL_PLATE = '<rect width="512" height="512" rx="112"'
# Breren's own colours on a dark page, which its logo switches to with a media query that CairoSVG doesn't follow.
LOGO_ON_DARK = {"#33302e": "#b0a696", "#4a4542": "#a39d95", "#635d59": "#928878", "#6b4423": "#c9944f"}
LOGO_HIGH = 160


def wobble(angle: float, seed: float) -> float:
    """How far a coast or border strays from an ellipse at an angle."""
    return 1 + 0.05 * (math.sin(3 * angle + seed) + 0.7 * math.sin(5 * angle + 2.1 * seed) + 0.4 * math.sin(2 * angle))


def land(centre: tuple, radii: tuple, seed: float, style: str) -> str:
    """An uneven ellipse, as a path."""
    points = []
    for step in range(72):
        angle = math.tau * step / 72
        far = wobble(angle, seed)
        x = centre[0] + radii[0] * far * math.cos(angle)
        y = centre[1] + radii[1] * far * math.sin(angle)
        points.append(f"{x:.0f} {y:.0f}")
    return f'<path d="M{"L".join(points)}Z" {style}/>'


def framed(plate: str, shapes: list[str]) -> str:
    """The drawing on its rounded plate of sea."""
    return "\n".join(
        [
            '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512">',
            f'<clipPath id="plate">{plate}/></clipPath>',
            f'<g clip-path="url(#plate)"><rect width="512" height="512" fill="{TEAL}"/>',
            *shapes,
            "</g>",
            "</svg>\n",
        ]
    )


def detailed() -> str:
    """The icon from 48 pixels up, and the source file."""
    ink = f'stroke="{INK}" stroke-width="10" stroke-linejoin="round" stroke-linecap="round"'
    borders = "M208 380L40 300M208 380L40 460M208 380L196 500M208 380L350 490M208 380L500 392M208 380L350 260"
    banner = "M190 96C256 62 306 132 426 92L376 176L426 262C306 302 256 234 190 268Z"
    return framed(
        PLATE,
        [
            f'<clipPath id="island">{land((250, 384), (196, 92), 1.3, "")}</clipPath>',
            land((250, 384), (232, 118), 1.3, f'fill="{SHALLOWS}"'),
            land((250, 384), (196, 92), 1.3, f'fill="{PAPER}"'),
            f'<path d="{borders}" fill="none" clip-path="url(#island)" {ink}/>',
            land((250, 384), (196, 92), 1.3, f'fill="none" {ink}'),
            land((208, 380), (108, 50), 2.4, f'fill="{GOLD}" {ink}'),
            land((192, 380), (48, 22), 4, f'fill="{RED}" {ink}'),
            f'<path d="{banner}" fill="{RED}" stroke="{PAPER}" stroke-width="16" stroke-linejoin="round"/>',
            f'<path d="M190 72V380" stroke="{INK}" stroke-width="28" stroke-linecap="round"/>',
            f'<circle cx="190" cy="66" r="22" fill="{GOLD}" stroke="{INK}" stroke-width="10"/>',
            f'{PLATE} fill="none" stroke="{INK}" stroke-width="20"/>',
        ],
    )


def simple() -> str:
    """The icon up to 32 pixels."""
    return framed(
        SMALL_PLATE,
        [
            land((256, 416), (216, 80), 1.3, f'fill="{PAPER}"'),
            land((192, 412), (104, 44), 2.4, f'fill="{GOLD}"'),
            f'<path d="M184 80H448L384 176L448 272H184Z" fill="{RED}" stroke="{PAPER}" stroke-width="20"/>',
            f'<path d="M176 64V400" stroke="{INK}" stroke-width="48" stroke-linecap="round"/>',
        ],
    )


def picture(drawing: str, wide: int, high: int) -> Image.Image:
    """A drawing in one size, drawn larger first for smoother edges."""
    large = cairosvg.svg2png(drawing.encode(), output_width=wide * 4, output_height=high * 4)
    return Image.open(io.BytesIO(large)).convert("RGBA").resize((wide, high), Image.LANCZOS)


def write_icon() -> None:
    """The icon's source, its picture, and the file with every size."""
    (FOLDER / "bromar.svg").write_text(detailed(), encoding="utf-8", newline="\n")
    sizes = {size: picture(simple(), size, size) for size in SIMPLE}
    sizes |= {size: picture(detailed(), size, size) for size in DETAILED}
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
