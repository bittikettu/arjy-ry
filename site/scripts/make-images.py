"""Derive the web images in src/assets/img/ from the brand logo img/arjy-logo.png.

Run again if the logo changes:  python site/scripts/make-images.py
"""
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "site" / "src" / "assets" / "img"
BLACK = (17, 22, 27, 255)  # tactical black #11161B

logo = Image.open(ROOT / "img" / "arjy-logo.png").convert("RGBA")
OUT.mkdir(parents=True, exist_ok=True)

def resized(size):
    return logo.resize((size, size), Image.LANCZOS)

resized(640).save(OUT / "arjy-logo-640.webp", quality=86, method=6)
resized(320).save(OUT / "arjy-logo-320.webp", quality=86, method=6)
resized(128).save(OUT / "arjy-logo-128.webp", quality=90, method=6)
resized(32).save(OUT / "favicon-32.png", optimize=True)

touch = Image.new("RGBA", (180, 180), BLACK)
touch.alpha_composite(resized(164), (8, 8))
touch.convert("RGB").save(OUT / "apple-touch-icon.png", optimize=True)

# Link preview (Open Graph): the patch centred on tactical black.
og = Image.new("RGBA", (1200, 630), BLACK)
og.alpha_composite(resized(540), (330, 45))
og.convert("RGB").save(OUT / "og-image.jpg", quality=85, optimize=True)
