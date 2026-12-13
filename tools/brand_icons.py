#!/usr/bin/env python3
"""Makes every app icon and logo picture from flowplay's two brand pictures.

    python3 tools/brand_icons.py

Reads assets/brand/source/flowplay-brand.png (the identity sheet) and
assets/brand/source/flowplay-icon.jpg (the app icon), and writes:

- assets/brand/symbol.png      the play symbol alone, on transparency (the app draws it)
- assets/brand/wordmark.png    "flowplay" in white on transparency (the app tints it)
- assets/icon/icon.png, .ico   the desktop icon
- site/badge/classic.png       the icon filled to the edges, for round badges
- android/res/...              launcher (adaptive) foreground, notification icon,
                               Android 12 splash and the TV banner

Needs Pillow and NumPy. Run it again after changing a source picture.
"""

from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parent.parent
SHEET = ROOT / "assets/brand/source/flowplay-brand.png"
ICON = ROOT / "assets/brand/source/flowplay-icon.jpg"
# The rounded square in the icon picture (left, top, right, bottom).
TILE_BOX = (257, 172, 769, 695)

DARK = (8, 17, 31)  # Fundo Dark #08111F
LIGHT = (245, 247, 250)  # Fundo Light #F5F7FA
LIME = (198, 255, 61)  # Verde Limão #C6FF3D


def symbol() -> Image.Image:
    """The loose symbol from the sheet's light card, keyed off its background."""
    im = Image.open(SHEET).convert("RGB").crop((1245, 590, 1640, 1010))
    a = np.asarray(im).astype(np.float32)
    bg = np.array(LIGHT, np.float32)
    chroma = a.max(-1) - a.min(-1)
    local = np.asarray(Image.fromarray(np.clip(chroma, 0, 255).astype(np.uint8)).filter(ImageFilter.MaxFilter(15))).astype(np.float32)
    alpha = np.clip((chroma - 9) / np.maximum(local - 9, 30), 0, 1)
    alpha[chroma < 9] = 0
    # Inside the outline it's all symbol (its white highlights too): close the outline,
    # fill it, and keep the soft key only along the edge.
    mask = Image.fromarray(((alpha > 0.15) * 255).astype(np.uint8)).filter(ImageFilter.MaxFilter(17)).filter(ImageFilter.MinFilter(17))
    ImageDraw.floodfill(mask, (0, 0), 128)
    inside = np.asarray(mask) != 128
    core = np.asarray(Image.fromarray((inside * 255).astype(np.uint8)).filter(ImageFilter.MinFilter(5))) > 0
    out_alpha = np.where(core, 1.0, alpha)
    colour = (a - (1 - alpha[..., None]) * bg) / np.maximum(alpha[..., None], 1e-3)
    colour = np.where(core[..., None], a, np.clip(colour, 0, 255))
    sym = Image.fromarray(np.dstack([colour, out_alpha * 255]).astype(np.uint8), "RGBA")
    sym = sym.crop(sym.getbbox())
    w, h = sym.size
    side = max(w, h)
    sq = Image.new("RGBA", (side, side))
    sq.paste(sym, ((side - w) // 2, (side - h) // 2))
    return sq


def wordmark() -> Image.Image:
    """"flowplay" from the sheet's title, as white with the letters' coverage for alpha."""
    a = np.asarray(Image.open(SHEET).convert("RGB").crop((418, 180, 936, 318))).astype(np.float32)
    bg = float(np.mean(DARK))
    alpha = np.clip((a.mean(-1) - bg) / (255 - bg), 0, 1)
    out = Image.fromarray(np.dstack([np.full(alpha.shape + (3,), 255.0), alpha * 255]).astype(np.uint8), "RGBA")
    return out.crop(out.getbbox())


def gradient(size, top, bottom) -> Image.Image:
    w, h = size
    t = np.linspace(0, 1, h)[:, None, None]
    rows = np.array(top, np.float32) * (1 - t) + np.array(bottom, np.float32) * t
    return Image.fromarray(np.repeat(rows, w, axis=1).astype(np.uint8), "RGB").convert("RGBA")


def glow(sym: Image.Image, size: int, radius: float, strength: float) -> Image.Image:
    """The lime haze around the play, as on the icon."""
    halo = Image.new("RGBA", sym.size, LIME + (0,))
    halo.putalpha(sym.getchannel("A").point(lambda v: int(v * strength)))
    pad = int(radius * 3)
    canvas = Image.new("RGBA", (sym.width + 2 * pad, sym.height + 2 * pad))
    canvas.alpha_composite(halo, (pad, pad))
    return canvas.filter(ImageFilter.GaussianBlur(radius)), pad


def place(canvas: Image.Image, sym: Image.Image, width: float, centre, haze: float = 0.55):
    """Draws the symbol `width` px wide centred on `centre` (its optical centre: a play
    sits a little right of the middle), with its glow."""
    s = sym.resize((int(width), int(width)), Image.LANCZOS)
    cx, cy = centre
    cx += width * 0.04
    if haze > 0:
        halo, pad = glow(s, width, width * 0.09, haze)
        canvas.alpha_composite(halo, (int(cx - width / 2 - pad), int(cy - width / 2 - pad)))
    canvas.alpha_composite(s, (int(cx - width / 2), int(cy - width / 2)))


def tile(size: int, corners: bool = True) -> Image.Image:
    """The app icon itself, from the icon picture: its rounded square, cut out of the
    background around it. `corners`: cut its corners round (desktop); else the whole
    square (a badge or launcher cuts it to its own shape)."""
    art = Image.open(ICON).convert("RGBA").crop(TILE_BOX)
    big = size * 4
    face = art.resize((big, big), Image.LANCZOS)
    if corners:
        mask = Image.new("L", (big, big))
        inset = big * 0.006
        ImageDraw.Draw(mask).rounded_rectangle((inset, inset, big - 1 - inset, big - 1 - inset), radius=big * 0.215, fill=255)
        face.putalpha(mask)
    return face.resize((size, size), Image.LANCZOS)


def main():
    sym = symbol()
    word = wordmark()
    brand = ROOT / "assets/brand"
    brand.mkdir(parents=True, exist_ok=True)
    sym.resize((384, 384), Image.LANCZOS).save(brand / "symbol.png", optimize=True)
    word.save(brand / "wordmark.png", optimize=True)

    # Desktop: a rounded square with a little room around it, as icons are drawn.
    icon = Image.new("RGBA", (256, 256))
    icon.alpha_composite(tile(240), (8, 8))
    icon.save(ROOT / "assets/icon/icon.png", optimize=True)
    sizes = [16, 24, 32, 48, 64, 128, 256]
    frames = [Image.new("RGBA", (s, s)) for s in sizes]
    for f, s in zip(frames, sizes):
        pad = max(1, s // 32)
        f.alpha_composite(tile(s - 2 * pad), (pad, pad))
    frames[-1].save(ROOT / "assets/icon/icon.ico", sizes=[(s, s) for s in sizes], append_images=frames[:-1])
    tile(128, corners=False).save(ROOT / "site/badge/classic.png", optimize=True)

    res = ROOT / "android/res"
    # Adaptive launcher icon: the background is a gradient drawable (app_icon_bg.xml); this
    # is the foreground, 108 dp at 4x, the play inside the 66 dp that every mask keeps.
    fg = Image.new("RGBA", (432, 432))
    place(fg, sym, 432 * 0.42, (216, 216), haze=0.8)
    fg.save(res / "drawable-nodpi/app_icon_fg.png", optimize=True)
    # The notification's small icon: the play's outline in white; Android colours it.
    small = Image.new("RGBA", (96, 96), (255, 255, 255, 0))
    s = sym.resize((76, 76), Image.LANCZOS)
    white = Image.new("RGBA", s.size, (255, 255, 255, 0))
    white.putalpha(s.getchannel("A"))
    small.alpha_composite(white, (12, 10))
    small.save(res / "drawable-nodpi/notify_icon.png", optimize=True)
    # Android 12's splash: drawn 288 dp at 4x and cut to a 192 dp circle on the app's colour.
    splash = Image.new("RGBA", (1152, 1152))
    place(splash, sym, 1152 * 0.36, (576, 576))
    splash.save(res / "drawable-nodpi/splash_icon.png", optimize=True)
    # The TV launcher's banner: the icon and the name, with the tagline under it.
    banner = gradient((640, 360), (14, 24, 40), DARK)
    halo = Image.new("RGBA", (640, 360))
    ImageDraw.Draw(halo).ellipse((40, 60, 300, 300), fill=LIME + (40,))
    banner.alpha_composite(halo.filter(ImageFilter.GaussianBlur(60)))
    banner.alpha_composite(tile(168), (64, 96))
    w = word.resize((int(word.width * 76 / word.height), 76), Image.LANCZOS)
    banner.alpha_composite(w, (262, 120))
    font = ImageFont.truetype(str(ROOT / "assets/fonts/DMSans-Medium.ttf"), 28)
    ImageDraw.Draw(banner).text((266, 212), "PLAY FLUIDO", font=font, fill=(143, 200, 214, 255))
    banner.convert("RGB").save(res / "drawable-xhdpi/tv_banner.png", optimize=True)

    # The flowplay theme's card in Settings › Appearance: its navy, its glow, the symbol.
    card = gradient((480, 300), (12, 30, 48), DARK)
    halo = Image.new("RGBA", (480, 300))
    ImageDraw.Draw(halo).ellipse((260, -120, 620, 160), fill=(22, 198, 208, 46))
    ImageDraw.Draw(halo).ellipse((60, 40, 300, 280), fill=LIME + (34,))
    card.alpha_composite(halo.filter(ImageFilter.GaussianBlur(50)))
    place(card, sym, 120, (150, 150), haze=0.7)
    w = word.resize((int(word.width * 52 / word.height), 52), Image.LANCZOS)
    card.alpha_composite(w, (222, 124))
    card.convert("RGB").save(ROOT / "assets/themes/covers/flowplay.jpg", quality=90)


if __name__ == "__main__":
    main()
