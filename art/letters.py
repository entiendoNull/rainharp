"""Bake locally rendered Mac glyphs and ornaments. Adapted from Rimewatch."""

from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

im = Image.new("L", (1024, 1024))
draw = ImageDraw.Draw(im)
advance = bytearray()
for family, file in enumerate(["Georgia", "Arial Bold"]):
    font = ImageFont.truetype(f"/System/Library/Fonts/Supplemental/{file}.ttf", 42)
    for i in range(96):
        c = chr(i + 32)
        draw.text(
            (64 * (i % 16) + 5, family * 384 + 64 * (i // 16) + 46),
            c,
            anchor="ls",
            fill=255,
            font=font,
        )
        advance.append(round(font.getlength(c)))
for i in range(8):
    tile = Image.new("L", (128, 128))
    d = ImageDraw.Draw(tile)
    if i == 0:
        for x in range(128):
            for y in range(128):
                tile.putpixel(
                    (x, y),
                    round(
                        255
                        * max(0, 1 - ((x - 64) / 64) ** 4) ** 2
                        * max(0, 1 - ((y - 64) / 64) ** 2) ** 2
                    ),
                )
    if i in (1, 2, 3):
        d.polygon(
            [(64, 2), (118, 64), (64, 126), (10, 64)],
            fill=255 if i == 1 else None,
            outline=255,
            width=6,
        )
        if i == 3:
            d.ellipse((26, 26, 102, 102), outline=255, width=3)
            d.polygon(
                [(64, 16), (70, 56), (94, 64), (70, 72), (64, 112), (58, 72), (34, 64), (58, 56)],
                fill=255,
            )
    if i == 4:
        d.ellipse((6, 6, 122, 122), outline=255, width=8)
    if i == 5:
        for a in range(0, 360, 90):
            d.arc((6, 6, 122, 122), a + 21, a + 69, 255, width=7)
    if i == 6:
        d.ellipse((5, 5, 123, 123), fill=255)
    if i == 7:
        d.rounded_rectangle((4, 4, 124, 124), 20, outline=255, width=5)
    im.paste(tile, (128 * i, 768))
Path("assets/letters.bin").write_bytes(advance + im.tobytes())
