"""Make closed-eye and happy-eye fronts, plus picker portraits, from the cutouts."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter

DIR = Path(__file__).resolve().parent.parent / "assets/mascots"
# Eye spans as (left, right, lash height, bottom) and a clear patch of cheek, in canvas pixels.
FACES = {
    "original": [(188, 234, 201, 225), (276, 325, 201, 225), (255, 221)],
    "blazer": [(185, 235, 200, 221), (274, 324, 200, 221), (255, 216)],
    "buns": [(184, 231, 175, 199), (274, 323, 175, 199), (254, 202)],
    "bob": [(183, 233, 182, 203), (279, 328, 182, 203), (257, 205)],
    "ponytail": [(178, 229, 178, 200), (275, 326, 178, 200), (248, 204)],
}
S = 4
for name, (left, right, cheek) in FACES.items():
    front = Image.open(DIR / f"{name}_front.png")
    # Lids sit in the shade of the fringe, so they are a touch darker than the cheek.
    tone = tuple(int(v * k) for v, k in zip(front.getpixel(cheek)[:3], (0.965, 0.95, 0.945)))
    for mood in ("closed", "happy"):
        cover = Image.new("L", (front.width * S, front.height * S), 0)
        ink = Image.new("L", cover.size, 0)
        c, d = ImageDraw.Draw(cover), ImageDraw.Draw(ink)
        for x0, x1, lash, low in (left, right):
            c.rounded_rectangle([x0 * S, (lash - 7) * S, x1 * S, (low + 1) * S], radius=9 * S, fill=255)
            mid, half = (x0 + x1) / 2, (x1 - x0) / 2 - 4
            points = []
            for i in range(41):
                t = i / 20 - 1
                bow = (1 - t * t) * 9
                points.append(((mid + t * half) * S, ((low - 11 + bow) if mood == "closed" else (low - 3 - bow * 1.3)) * S))
            for i, (x, y) in enumerate(points):
                r = (1.1 + 1.3 * (1 - abs(i / 20 - 1) ** 2)) * S
                d.ellipse([x - r, y - r, x + r, y + r], fill=255)
        cover = cover.resize(front.size, Image.LANCZOS).filter(ImageFilter.GaussianBlur(2.2))
        ink = ink.resize(front.size, Image.LANCZOS)
        rgb = front.convert("RGB")
        rgb.paste(tone, mask=cover)
        rgb.paste((38, 28, 30), mask=ink)
        out = rgb.convert("RGBA"); out.putalpha(front.getchannel("A"))
        out.save(DIR / f"{name}_{mood}.png")
    top = front.getbbox()[1]
    front.crop((105, top, 405, top + 300)).resize((128, 128), Image.LANCZOS).save(DIR / f"{name}_icon.png")
