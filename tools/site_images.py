#!/usr/bin/env python3
"""Makes the website's icons and sharing picture from flowplay's brand pictures.

    python3 tools/site_images.py

Uses the same sources and helpers as tools/brand_icons.py, and writes:

- site/favicon.ico, site/favicon-32.png   the browser tab icon
- site/apple-touch-icon.png               the icon an iPhone saves to its home screen
- site/icon-192.png, site/icon-512.png    the web manifest's icons
- site/img/brand/symbol.webp, wordmark.png the symbol and lettering the page shows
- site/og.png                             the picture a shared link shows (1200 x 630)

Needs Pillow and NumPy. Run it again after changing a source picture or a screenshot.
"""

import shutil

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

from brand_icons import DARK, LIME, ROOT, gradient, place, symbol, tile, wordmark

SITE = ROOT / "site"
CYAN = (22, 198, 208)
GREEN = (57, 230, 92)


def rounded(im: Image.Image, radius: int) -> Image.Image:
    mask = Image.new("L", im.size)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, im.width - 1, im.height - 1), radius=radius, fill=255)
    out = im.convert("RGBA")
    out.putalpha(mask)
    return out


def og(sym: Image.Image, word: Image.Image) -> Image.Image:
    """The link preview: the symbol and name on the left, a phone with the real app on the right."""
    w, h = 1200, 630
    card = gradient((w, h), (12, 28, 46), DARK)
    haze = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(haze)
    d.ellipse((700, -260, 1400, 380), fill=CYAN + (60,))
    d.ellipse((-120, 220, 520, 820), fill=LIME + (34,))
    card.alpha_composite(haze.filter(ImageFilter.GaussianBlur(90)))
    # Soft waves along the bottom, as on the brand sheet.
    waves = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(waves)
    x = np.linspace(0, w, 400)
    for i, colour in enumerate((LIME, GREEN, CYAN)):
        y = 520 + i * 18 + 26 * np.sin(x / 170 + i * 0.9)
        d.line(list(zip(x, y)), fill=colour + (90,), width=3)
    card.alpha_composite(waves.filter(ImageFilter.GaussianBlur(1)))

    place(card, sym, 120, (130, 150), haze=0.7)
    lw = word.resize((int(word.width * 92 / word.height), 92), Image.LANCZOS)
    card.alpha_composite(lw, (210, 104))
    d = ImageDraw.Draw(card)
    bold = ImageFont.truetype(str(ROOT / "assets/fonts/Inter-ExtraBold.ttf"), 58)
    medium = ImageFont.truetype(str(ROOT / "assets/fonts/Inter-Medium.ttf"), 30)
    d.text((72, 262), "Play fluido.", font=bold, fill=(255, 255, 255))
    d.text((72, 336), "Música com os amigos, de graça,", font=medium, fill=(196, 210, 226))
    d.text((72, 376), "no celular, na TV e no PC.", font=medium, fill=(196, 210, 226))
    # The "Grátis" pill: gradient, dark text (never white on the brand colours).
    pill_w, pill_h = 196, 58
    t = np.linspace(0, 1, pill_w)[None, :, None]
    stops = np.array([LIME, GREEN, CYAN], np.float32)
    row = np.where(t < 0.5, stops[0] * (1 - t * 2) + stops[1] * t * 2, stops[1] * (2 - t * 2) + stops[2] * (t * 2 - 1))
    pill = Image.fromarray(np.repeat(row, pill_h, axis=0).astype(np.uint8), "RGB")
    card.alpha_composite(rounded(pill, pill_h // 2), (72, 440))
    pill_font = ImageFont.truetype(str(ROOT / "assets/fonts/Inter-ExtraBold.ttf"), 28)
    d.text((72 + pill_w / 2, 440 + pill_h / 2), "Grátis", font=pill_font, fill=(17, 24, 39), anchor="mm")

    # The phone: the real Friends feed in a dark frame, tilted a little.
    shot = Image.open(SITE / "img/shots/ph-feed.webp").convert("RGB")
    sw = 300
    shot = shot.resize((sw, int(shot.height * sw / shot.width)), Image.LANCZOS)
    frame = Image.new("RGBA", (sw + 24, shot.height + 24))
    ImageDraw.Draw(frame).rounded_rectangle((0, 0, frame.width - 1, frame.height - 1), radius=52, fill=(20, 34, 55, 255), outline=(60, 80, 106, 255), width=2)
    frame.alpha_composite(rounded(shot, 40), (12, 12))
    frame = frame.rotate(-6, resample=Image.BICUBIC, expand=True)
    shadow = Image.new("RGBA", frame.size)
    shadow.putalpha(frame.getchannel("A").point(lambda v: int(v * 0.55)))
    shadow = shadow.filter(ImageFilter.GaussianBlur(24))
    card.alpha_composite(shadow, (790, 86))
    card.alpha_composite(frame, (770, 60))
    return card.convert("RGB")


def main():
    sym = symbol()
    word = wordmark()
    brand = SITE / "img/brand"
    brand.mkdir(parents=True, exist_ok=True)
    Image.open(ROOT / "assets/brand/symbol.png").save(brand / "symbol.webp", quality=92, method=6)
    shutil.copyfile(ROOT / "assets/brand/wordmark.png", brand / "wordmark.png")

    sizes = [16, 32, 48]
    frames = [tile(s) for s in sizes]
    frames[-1].save(SITE / "favicon.ico", sizes=[(s, s) for s in sizes], append_images=frames[:-1])
    tile(32).save(SITE / "favicon-32.png", optimize=True)
    # iOS rounds the corners itself and shows black where it's transparent.
    tile(180, corners=False).convert("RGB").save(SITE / "apple-touch-icon.png", optimize=True)
    tile(192).save(SITE / "icon-192.png", optimize=True)
    tile(512).save(SITE / "icon-512.png", optimize=True)
    og(sym, word).save(SITE / "og.png", optimize=True)


if __name__ == "__main__":
    main()
