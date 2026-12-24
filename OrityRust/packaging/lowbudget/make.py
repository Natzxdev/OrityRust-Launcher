#!/usr/bin/env python3
# Copyright © 2026 Modification by Natzxdev and Ority team (https://github.com/Natzxdev/OrityRust-Launcher) from Starling (https://github.com/starling-client/starling).
# Licensed under the PolyForm Shield License 1.0.0 with the Starling Additional Terms (see LICENSE); code that predates that licence stays MIT (see LICENSES/).
"""OrityRust's setup skin: what the menus are drawn with while the game files are being set up
on a phone (the game's own are what is missing). Flat navy, rounded blue buttons, the Geist font,
and our own words for the labels (strings.json).

    python3 packaging/lowbudget/make.py      # writes packaging/lowbudget/pack (needs Pillow)
"""
import json
import shutil
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
OUT = HERE / "pack"
# Texture pixels to a GUI unit: sharp on a phone at any GUI scale.
K = 4
PAPER = (10, 20, 38)
PLATE = (24, 48, 86)
RIM = (74, 144, 226)
ACCENT = (86, 196, 255)
MUTED = (110, 128, 156)
WHITE = (232, 240, 250)
FONT = HERE.parents[1] / "crates" / "horizon-theme" / "fonts" / "Geist-Regular.ttf"
# Takes of each button and of each letter.
BUTTON_TAKES = 4
LETTER_TAKES = 5
# The writing on a pressed button (its plate is bright).
PRESSED_LABEL = "041020"


def widget(units, state="normal", fill=1.0, inset=(1.0, 1.0)):
    """A widget's texture `units` GUI units large: a flat rounded plate with a thin rim."""
    w, h = units[0] * K, units[1] * K
    img = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img, "RGBA")
    face, rim = {"normal": (PLATE, RIM), "pressed": (ACCENT, WHITE), "disabled": (PLATE, MUTED)}[state]
    alpha = 110 if state == "disabled" else round(255 * max(fill, 0.55))
    x0, y0 = inset[0] * K, inset[1] * K
    radius = min(4 * K, (min(w - 2 * x0, h - 2 * y0)) / 2)
    draw.rounded_rectangle((x0, y0, w - x0 - 1, h - y0 - 1), radius=radius,
                           fill=face + (alpha,), outline=rim + (alpha,), width=max(1, K // 2))
    return img


def nine_slice(path, units, border):
    path.with_name(path.name + ".mcmeta").write_text(json.dumps({"gui": {"scaling": {
        "type": "nine_slice", "width": units[0], "height": units[1],
        "border": {"left": border[0], "top": border[1], "right": border[0], "bottom": border[1]},
        "stretch_inner": True}}}, indent=2) + "\n", encoding="utf-8")


def save(img, rel):
    path = OUT / "assets" / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    img.save(path, optimize=True)
    return path


def paper(size):
    """The flat navy behind the menus."""
    return Image.new("RGBA", (size, size), PAPER + (255,))


def separator():
    """A thin line 32 GUI units long."""
    img = Image.new("RGBA", (32 * K, 2 * K), (0, 0, 0, 0))
    ImageDraw.Draw(img, "RGBA").rectangle((0, K // 2, 32 * K, K), fill=RIM + (190,))
    return img


def letters():
    """Every ASCII letter in Geist: a sheet of 16 by 6 cells, 8 by 10 GUI units each, white."""
    px = 6  # sheet pixels to a GUI unit
    cw, ch = 8 * px, 10 * px
    chars = [chr(c) for c in range(32, 128)]
    rows = ["".join(chars[i:i + 16]).replace("\x7f", "\u0000") for i in range(0, 96, 16)]
    sheet = Image.new("RGBA", (16 * cw, 6 * ch), (0, 0, 0, 0))
    font = ImageFont.truetype(str(FONT), 54)
    for i, c in enumerate(chars):
        if c in (" ", "\x7f"):
            continue
        # Drawn wide first, then narrowed if needed: a glyph must stay inside its cell.
        wide = Image.new("RGBA", (cw * 2, ch), (0, 0, 0, 0))
        ImageDraw.Draw(wide).text((4, 8 * px), c, font=font, fill=(255, 255, 255, 255), anchor="ls")
        box = wide.getbbox()
        if not box:
            continue
        glyph = wide.crop((box[0], 0, box[2], ch))
        if glyph.width > cw - 6:
            glyph = glyph.resize((cw - 6, ch), Image.LANCZOS)
        sheet.alpha_composite(glyph, ((i % 16) * cw + 2, (i // 16) * ch))
    return sheet, rows


def main():
    if OUT.exists():
        shutil.rmtree(OUT)
    (OUT / "assets").mkdir(parents=True)
    (OUT / "pack.mcmeta").write_text(json.dumps({"pack": {
        "pack_format": 97, "description": "OrityRust setup skin"}}, indent=2) + "\n", encoding="utf-8")
    sprites = "minecraft/textures/gui/sprites/widget/"
    # Buttons: the game picks a take by position, so every take is the same plate.
    for take in range(BUTTON_TAKES):
        suffix = "" if take == 0 else f"_{take}"
        for state, name in (("normal", "button"), ("pressed", "button_highlighted"), ("disabled", "button_disabled")):
            p = save(widget((200, 20), state), f"{sprites}{name}{suffix}.png")
            nine_slice(p, (200, 20), (6, 5))
    for state, name in (("normal", "slider"), ("pressed", "slider_highlighted")):
        p = save(widget((200, 20), "normal", fill=0.85 if state == "pressed" else 0.55), f"{sprites}{name}.png")
        nine_slice(p, (200, 20), (6, 5))
    for state, name in (("normal", "slider_handle"), ("pressed", "slider_handle_highlighted")):
        p = save(widget((8, 20), "pressed", inset=(0.8, 0.8)), f"{sprites}{name}.png")
        nine_slice(p, (8, 20), (2, 5))
    for state, name in (("normal", "text_field"), ("pressed", "text_field_highlighted")):
        p = save(widget((200, 20), "normal", fill=0.85 if state == "pressed" else 0.55), f"{sprites}{name}.png")
        nine_slice(p, (200, 20), (6, 5))
    for name, fill in (("scroller", 1.0), ("scroller_background", 0.55)):
        p = save(widget((6, 32), "pressed" if name == "scroller" else "normal", fill=fill, inset=(0.5, 0.5)),
                 f"{sprites}{name}.png")
        nine_slice(p, (6, 32), (2, 4))
    for name in ("menu_background", "menu_list_background"):
        save(paper(256), f"minecraft/textures/gui/{name}.png")
    for name in ("header_separator", "footer_separator"):
        save(separator(), f"minecraft/textures/gui/{name}.png")
    # The letters: every take is the same sheet; take 0 is the default font.
    takes = []
    sheet, rows = letters()
    for take in range(LETTER_TAKES):
        save(sheet, f"minecraft/textures/font/hand_{take}.png")
        provider = {"type": "bitmap", "file": f"minecraft:font/hand_{take}.png", "height": 10, "ascent": 8,
                    "chars": rows}
        if take:
            font = {"providers": [{"type": "space", "advances": {" ": 4}}, provider]}
            path = OUT / "assets" / "starling" / "font" / f"hand_{take}.json"
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(json.dumps(font, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
            takes.append(f"starling:hand_{take}")
    default = {"providers": [{"type": "space", "advances": {" ": 4}},
                             {"type": "bitmap", "file": "minecraft:font/hand_0.png", "height": 10, "ascent": 8,
                              "chars": rows}],
               "starling:variants": takes}
    path = OUT / "assets" / "minecraft" / "font" / "default.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(default, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    strings = json.loads((HERE / "strings.json").read_text(encoding="utf-8"))
    path = OUT / "assets" / "minecraft" / "lang" / "en_us.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(strings, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    path = OUT / "assets" / "starling" / "skin.json"
    path.write_text(json.dumps({"button_takes": BUTTON_TAKES, "pressed_label": PRESSED_LABEL}, indent=1) + "\n",
                    encoding="utf-8")
    print(OUT)


if __name__ == "__main__":
    main()
