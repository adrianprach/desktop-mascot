"""Cut the characters out of art/character-sheet.webp into assets/mascots/. Needs Pillow and numpy."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter
import numpy as np

ROOT = Path(__file__).resolve().parent.parent
UP = 3
NAMES = ["original", "blazer", "buns", "bob", "ponytail"]
ROWS = [(192, 534), (543, 888), (899, 1250), (1261, 1613), (1623, 1975)]
VIEWS = {"front": (380, 540), "side": (690, 826), "back": (965, 1130)}
CANVAS = (170, 352)  # sheet pixels; feet centred on the bottom edge

sheet = Image.open(ROOT / "art/character-sheet.webp").convert("RGB")
pix = np.array(sheet).astype(int)
guide = np.median(pix[:, 590:680].max(2), axis=1)  # guide lines are the same along a row


EDGE = 27      # brighter than this is the figure; the background and its faint rim are darker
INK_WIDTH = 4  # outline drawn around the figure, in output pixels
INK = np.array([24, 18, 22])


def regions(mask):
    """Connected areas of a mask, as index arrays."""
    h, w = mask.shape
    todo = mask.copy()
    found = []
    for y0, x0 in np.argwhere(mask):
        if not todo[y0, x0]: continue
        todo[y0, x0] = False
        stack, ys, xs = [(y0, x0)], [], []
        while stack:
            y, x = stack.pop()
            ys.append(y); xs.append(x)
            for v, u in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
                if 0 <= v < h and 0 <= u < w and todo[v, u]:
                    todo[v, u] = False
                    stack.append((v, u))
        found.append((np.array(ys), np.array(xs)))
    return found


def grow(mask, radius):
    out = mask.copy()
    h, w = mask.shape
    for dy in range(-radius, radius + 1):
        for dx in range(-radius, radius + 1):
            if (dy or dx) and dy * dy + dx * dx <= radius * radius + 1:
                out[max(0, dy):h + min(0, dy), max(0, dx):w + min(0, dx)] |= mask[max(0, -dy):h - max(0, dy), max(0, -dx):w - max(0, dx)]
    return out


def erase_guides(cell, g):
    """Paint the guide lines out, using the rows above and below each one."""
    cell = cell.astype(float).copy()
    lined = g > 2.5
    y = 0
    while y < len(g):
        if not lined[y]: y += 1; continue
        end = y
        while end < len(g) and lined[end]: end += 1
        above = cell[max(0, y - 1)]
        below = cell[min(len(g) - 1, end)]
        for row in range(y, end):
            k = (row - y + 1) / (end - y + 1)
            fill = above * (1 - k) + below * k
            # At the figure's edge, side with the background so no stub of line is left.
            edge = np.minimum(above.max(1), below.max(1)) < EDGE
            darker = np.where((above.max(1) < below.max(1))[:, None], above, below)
            fill = np.where(edge[:, None], darker, fill)
            # Soles are nearly as dark as the line they stand on, so match that one strictly.
            near, grey = (14, 9) if row > len(g) * 0.9 else (24, 14)
            guide_like = (np.abs(cell[row].max(1) - g[row]) < near) & (np.ptp(cell[row], axis=1) < grey)
            guide_like |= (np.abs(cell[row].max(1) - g[row]) < 24) & (np.ptp(cell[row], axis=1) < 5)
            cell[row][guide_like] = fill[guide_like]
        y = end
    return cell


def cut(row, view):
    (y0, y1), (x0, x1) = row, VIEWS[view]
    drawn = pix[y0:y1, x0:x1]  # colours; the drawing covers the guides inside the figure
    cell = erase_guides(drawn, guide[y0:y1])  # shape
    size = ((x1 - x0) * UP, (y1 - y0) * UP)
    # Clipping first keeps the edge in the same place whatever colour is inside it.
    field = Image.fromarray(np.clip(cell.max(2), 0, EDGE * 2).astype("uint8")).resize(size, Image.BICUBIC)
    field = np.array(field.filter(ImageFilter.GaussianBlur(1.1))).astype(float)
    level = np.array(Image.fromarray(np.clip(cell.max(2), 0, 255).astype("uint8")).resize(size, Image.BICUBIC))
    body = field > EDGE
    # Drop specks, keep the figure and any loose strands of hair right beside it.
    parts = sorted(regions(body), key=lambda r: -len(r[0]))
    main = np.zeros_like(body); main[parts[0]] = True
    near = grow(main, INK_WIDTH * 2)
    for part in parts[1:]:
        if near[part].any() and len(part[0]) > 140: main[part] = True
    # Iron out wobbles in the edge, but leave thin strands of hair alone.
    smooth = np.array(Image.fromarray(main.astype("uint8") * 255).filter(ImageFilter.GaussianBlur(3.2))) > 127
    main = smooth | (main & ~grow(smooth, 2))
    strands = grow(main, 1) & (field > EDGE) & grow(main & ~smooth, 3)
    main |= strands
    shape = grow(main, INK_WIDTH)
    # Dark areas inside: clothes and shadows stay, see-through gaps go.
    h, w = shape.shape
    inner = main.copy()
    for ys, xs in regions(~shape):
        if ys.min() == 0 or xs.min() == 0 or ys.max() == h - 1 or xs.max() == w - 1: continue
        if len(ys) < 60 or np.median(level[ys, xs]) > 9:
            shape[ys, xs] = True
            inner[ys, xs] = True
    alpha = Image.fromarray(shape.astype("uint8") * 255).filter(ImageFilter.GaussianBlur(1.8)).point(lambda v: max(0, min(255, int((v - 128) * 1.9 + 128))))
    rgb = np.array(Image.fromarray(drawn.astype("uint8")).resize(size, Image.LANCZOS).filter(ImageFilter.UnsharpMask(1.6, 45, 2))).astype(float)
    inside = np.array(Image.fromarray(grow(inner, 1).astype("uint8") * 255).filter(ImageFilter.GaussianBlur(1.0)))[:, :, None] / 255
    rgb = rgb * inside + INK * (1 - inside)
    out = Image.fromarray(np.clip(rgb, 0, 255).astype("uint8")).convert("RGBA")
    out.putalpha(alpha)
    box = alpha.point(lambda v: 255 if v > 40 else 0).getbbox()
    solid = np.array(alpha)
    feet = np.where(solid[box[3] - 60:box[3]].max(0) > 128)[0]
    centre = (feet.min() + feet.max()) // 2
    canvas = Image.new("RGBA", (CANVAS[0] * UP, CANVAS[1] * UP), (*[int(v) for v in INK], 0))
    canvas.paste(out, (canvas.width // 2 - int(centre), canvas.height - box[3]))
    print(view, box, "clipped" if box[0] == 0 or box[2] == size[0] else "")
    return canvas


if __name__ == "__main__":
    review = Image.new("RGB", (3 * 340, 5 * 704), (249, 223, 228))
    for i, name in enumerate(NAMES):
        for j, view in enumerate(VIEWS):
            print(name, end=" ")
            im = cut(ROWS[i], view)
            im.save(ROOT / f"assets/mascots/{name}_{view}.png")
            small = im.resize((340, 704), Image.LANCZOS)
            review.paste(small, (j * 340, i * 704), small)
    review.save(ROOT / ".agents/cutouts.png")
    a = review.crop((0, 0, 1020, 1408)); b = review.crop((0, 1408, 1020, 2816)); c = review.crop((0, 2816, 1020, 3520))
    for n, im in zip("abc", (a, b, c)): im.save(ROOT / f".agents/cutouts_{n}.png")
