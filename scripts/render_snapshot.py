#!/usr/bin/env python3
"""Render ANTUMBRA_TUI snapshots (JSON from `ANTUMBRA_SNAPSHOT=...`) to PNG.

Usage:
    ANTUMBRA_SNAPSHOT=out cargo run -p antumbra
    python3 scripts/render_snapshot.py out out/*.json
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

MENLO = "/System/Library/Fonts/Menlo.ttc"
CJK = "/System/Library/Fonts/Hiragino Sans GB.ttc"

FONT_SIZE = 15
PADDING = 18
RADIUS = 12


def load_fonts(size: int):
    regular = ImageFont.truetype(MENLO, size, index=0)
    bold = ImageFont.truetype(MENLO, size, index=1)
    cjk = ImageFont.truetype(CJK, size, index=0)
    return regular, bold, cjk


def render(snapshot: dict) -> Image.Image:
    rows = snapshot["rows"]
    regular, bold, cjk = load_fonts(FONT_SIZE)

    cell_w = round(regular.getlength("M"))
    cell_h = FONT_SIZE + 4

    width = snapshot["width"] * cell_w + PADDING * 2
    height = snapshot["height"] * cell_h + PADDING * 2

    img = Image.new("RGB", (width, height), (6, 7, 12))
    draw = ImageDraw.Draw(img)

    # Vertical offset so glyphs sit nicely inside their cell.
    baseline = (cell_h - FONT_SIZE) / 2 - 2

    for y, row in enumerate(rows):
        x = 0
        for cell in row:
            span = 2 if cell["wide"] else 1
            px = PADDING + x * cell_w
            py = PADDING + y * cell_h

            draw.rectangle(
                [px, py, px + span * cell_w, py + cell_h],
                fill=tuple(cell["bg"]),
            )

            ch = cell["ch"]
            if ch.strip():
                if cell["wide"]:
                    bbox = draw.textbbox((0, 0), ch, font=cjk)
                    text_w = bbox[2] - bbox[0]
                    offset = (span * cell_w - text_w) / 2 - bbox[0]
                    draw.text(
                        (px + offset, py + baseline),
                        ch,
                        font=cjk,
                        fill=tuple(cell["fg"]),
                    )
                else:
                    font = bold if cell["bold"] else regular
                    draw.text(
                        (px, py + baseline),
                        ch,
                        font=font,
                        fill=tuple(cell["fg"]),
                    )

            x += span

    # Rounded frame around the "terminal".
    frame = Image.new("RGBA", img.size, (0, 0, 0, 0))
    frame_draw = ImageDraw.Draw(frame)
    frame_draw.rounded_rectangle(
        [0, 0, width - 1, height - 1],
        radius=RADIUS,
        outline=(41, 45, 66, 255),
        width=1,
    )
    return Image.alpha_composite(img.convert("RGBA"), frame).convert("RGB")


def main(argv: list[str]) -> int:
    if len(argv) < 2:
        print(__doc__)
        return 1

    for arg in argv[1:]:
        path = Path(arg)
        if not path.is_file():
            continue

        snapshot = json.loads(path.read_text())
        image = render(snapshot)
        out = path.with_suffix(".png")
        image.save(out)
        print(f"{out} ({image.width}x{image.height})")

    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
