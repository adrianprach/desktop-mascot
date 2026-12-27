"""Compare the 3D character with the reference picture using OpenCV.

Usage: compare_photo.py PHOTO RENDER OUT_SHEET.png
The render must be transparent PNG in the photo's pose (see mac/compare.sh).
Both are scaled so the crown of the head to the soles is 1000 px, then compared area by area.
"""
import sys
import cv2
import numpy as np

W, H, FLOOR, CROWN = 1000, 1120, 1080, 80


def fit(bgr, mask, zoom=1):
    """Scale to 1000 px from crown to sole, centred on the legs. The crown is where the head becomes wide, so hair tufts do not count."""
    rows = np.where(mask.sum(1) > 0)[0]
    height = rows[-1] - rows[0]
    wide = [y for y in rows if (mask[y] > 0).sum() > 0.065 * height]
    crown, sole = wide[0], rows[-1]
    legs = np.where(mask[int(sole - 0.25 * height):int(sole - 0.12 * height)].any(0))[0]
    k = (FLOOR - CROWN) / (sole - crown) * zoom
    m = np.float32([[k, 0, W * zoom / 2 - k * (legs[0] + legs[-1]) / 2], [0, k, FLOOR * zoom - k * sole]])
    how = cv2.INTER_AREA if k < 1 else cv2.INTER_CUBIC
    return (cv2.warpAffine(bgr, m, (W * zoom, H * zoom), flags=how, borderValue=(255, 255, 255)),
            (cv2.warpAffine(mask, m, (W * zoom, H * zoom), flags=cv2.INTER_LINEAR) > 127).astype(np.uint8) * 255)


def biggest(mask):
    n, lab, st, _ = cv2.connectedComponentsWithStats(mask)
    return np.where(lab == 1 + st[1:, cv2.CC_STAT_AREA].argmax(), 255, 0).astype(np.uint8)


def load_photo(path, zoom=1):
    img = cv2.imread(path)
    # The figure is whatever the white page and its soft grey floor shadow cannot reach from the border.
    lab = cv2.cvtColor(img, cv2.COLOR_BGR2LAB).astype(int)
    page = ((lab[..., 0] > 165) & (abs(lab[..., 1] - 128) < 6) & (abs(lab[..., 2] - 128) < 7)).astype(np.uint8)
    n, comp = cv2.connectedComponents(page, connectivity=4)
    edge = np.unique(np.concatenate([comp[0], comp[-1], comp[:, 0], comp[:, -1]]))
    outside = np.isin(comp, edge[edge > 0])
    # The gap between the legs is closed off by the floor shadow in places, so add large page areas too.
    for i in range(1, n):
        if (comp == i).sum() > 2500 and np.where(comp == i)[0].mean() > img.shape[0] * 0.68:
            outside |= comp == i
    return fit(img, biggest(np.where(outside, 0, 255).astype(np.uint8)), zoom)


def load_render(path, zoom=1):
    img = cv2.imread(path, cv2.IMREAD_UNCHANGED).astype(np.float32)
    a = img[..., 3:] / 255
    return fit((img[..., :3] * a + 255 * (1 - a)).astype(np.uint8), biggest((a[..., 0] > 0.5).astype(np.uint8) * 255), zoom)


def ssim(a, b):
    a, b = a.astype(np.float32), b.astype(np.float32)
    g = lambda x: cv2.GaussianBlur(x, (0, 0), 3)
    ma, mb = g(a), g(b)
    va, vb, cov = g(a * a) - ma * ma, g(b * b) - mb * mb, g(a * b) - ma * mb
    return (2 * ma * mb + 6.5) * (2 * cov + 58.5) / ((ma * ma + mb * mb + 6.5) * (va + vb + 58.5))


def main(photo, render, out):
    (pi, pm), (ri, rm) = load_photo(photo), load_render(render)
    y = lambda u: int(FLOOR - u * 1000)
    # Areas in body heights above the floor, and half-widths from the middle.
    areas = {"hair top": (1.0, 0.905, 0.13), "face": (0.90, 0.80, 0.058), "side hair": (0.86, 0.66, 0.13), "collar": (0.79, 0.70, 0.05),
             "blouse": (0.69, 0.58, 0.07), "sleeves": (0.80, 0.71, 0.33), "hands": (0.80, 0.71, 0.45), "skirt": (0.55, 0.35, 0.10), "legs": (0.32, 0.10, 0.09), "shoes": (0.075, 0.0, 0.09)}
    lab = [cv2.cvtColor(i.astype(np.float32) / 255, cv2.COLOR_BGR2LAB) for i in (pi, ri)]
    grey = [cv2.cvtColor(i, cv2.COLOR_BGR2GRAY) for i in (pi, ri)]
    edges = [cv2.Canny(cv2.GaussianBlur(cv2.createCLAHE(3, (8, 8)).apply(g), (0, 0), 1.4), 45, 110) for g in grey]
    dist = [cv2.distanceTransform(255 - e, cv2.DIST_L2, 5) for e in edges]
    same = ssim(*grey)
    both, either = (pm & rm) > 0, (pm | rm) > 0
    print(f"outline overlap: {both.sum() / either.sum() * 100:.1f}%")
    print(f"{'area':10} {'overlap':>8} {'likeness':>9} {'colour off':>11} {'line gap':>9} {'detail':>7}   median colour photo -> model (RGB)")
    for name, (t, b, hw) in areas.items():
        box = np.zeros((H, W), bool)
        box[y(t):y(b), int(W / 2 - hw * 1000):int(W / 2 + hw * 1000)] = True
        if name == "sleeves": box[:, 390:610] = False
        if name == "hands": box[:, 170:830] = False
        if name == "side hair": box[:, 435:565] = False
        p, r = box & (pm > 0), box & (rm > 0)
        c = [np.median(i[k], 0) if k.any() else np.zeros(3) for i, k in ((pi, p), (ri, r))]
        l = [np.median(i[k], 0) if k.any() else np.zeros(3) for i, k in ((lab[0], p), (lab[1], r))]
        e = [(d > 0) & box for d in edges]
        gap = (dist[1][e[0]].mean() + dist[0][e[1]].mean()) / 2 if e[0].any() and e[1].any() else 99
        rgb = lambda v: ",".join(str(int(x)) for x in v[::-1])
        print(f"{name:10} {(p & r).sum() / max(1, (p | r).sum()) * 100:7.0f}% {same[box & either].mean() * 100:8.0f}% {np.linalg.norm(l[0] - l[1]):11.1f} {gap:7.1f}px {e[1].sum() / max(1, e[0].sum()) * 100:6.0f}%   {rgb(c[0])} -> {rgb(c[1])}")
    print("\nwidth at height (photo / model, thousandths of her height):")
    for u in (0.95, 0.90, 0.85, 0.815, 0.68, 0.62, 0.57, 0.50, 0.45, 0.40, 0.36, 0.30, 0.25, 0.20, 0.15, 0.10, 0.06, 0.03):
        def span(m):
            row = m[y(u)] > 0
            xs = np.where(row)[0]
            return f"{xs[-1] - xs[0] + 1 if len(xs) else 0:4d}" + (f" (filled {row.sum():3d})" if u < 0.33 else "")
        print(f"  {u:.3f}  {span(pm)} / {span(rm)}")
    # Sheet: photo, model, lines over each other, colour difference.
    lines = np.full((H, W, 3), 255, np.uint8)
    fat = [cv2.dilate(e, np.ones((2, 2), np.uint8)) for e in edges]
    lines[fat[0] > 0] = (60, 60, 230); lines[fat[1] > 0] = (200, 150, 0); lines[(fat[0] > 0) & (fat[1] > 0)] = (30, 30, 30)
    d = np.linalg.norm(cv2.GaussianBlur(lab[0], (0, 0), 3) - cv2.GaussianBlur(lab[1], (0, 0), 3), axis=2)
    heat = cv2.applyColorMap(np.clip(d * 5, 0, 255).astype(np.uint8), cv2.COLORMAP_INFERNO)
    heat[~either] = 255
    cells = []
    for img, label in ((pi, "photo"), (ri, "model"), (lines, "lines: red photo, blue model, black both"), (heat, "colour difference: brighter is further off")):
        cell = img.copy()[:, 60:940]
        cv2.putText(cell, label, (14, 34), cv2.FONT_HERSHEY_SIMPLEX, 0.8, (40, 40, 40), 2, cv2.LINE_AA)
        cells.append(cell)
    cv2.imwrite(out, np.hstack(cells))


def close(photo, render, out):
    """Magnified face and hand, with a ruler in thousandths of her height (x from the middle, y from the floor)."""
    Z = 4
    (pi, pm), (ri, rm) = load_photo(photo, Z), load_render(render, Z)
    print("\nmagnified:   overlap  likeness  line gap  colour off")
    rows = []
    for name, x0, x1, y0, y1 in (("face", -110, 110, 780, 960), ("eyes", -62, 62, 848, 902), ("hand", -432, -292, 722, 800), ("hair", -130, 130, 780, 1010), ("collar", -110, 110, 630, 810)):
        cut = lambda m: m[(FLOOR - y1) * Z:(FLOOR - y0) * Z, (W // 2 + x0) * Z:(W // 2 + x1) * Z]
        a, b, ma, mb = cut(pi), cut(ri), cut(pm) > 0, cut(rm) > 0
        g = [cv2.cvtColor(i, cv2.COLOR_BGR2GRAY) for i in (a, b)]
        e = [cv2.Canny(cv2.GaussianBlur(i, (0, 0), 3), 25, 60) for i in g]
        d = [cv2.distanceTransform(255 - i, cv2.DIST_L2, 5) / Z for i in e]
        s = ssim(*[cv2.resize(i, None, fx=.5, fy=.5, interpolation=cv2.INTER_AREA) for i in g])
        L = [cv2.cvtColor(cv2.GaussianBlur(i, (0, 0), 4).astype(np.float32) / 255, cv2.COLOR_BGR2LAB) for i in (a, b)]
        print(f"  {name:8} {(ma & mb).sum() / (ma | mb).sum() * 100:8.0f}% {s.mean() * 100:8.0f}% {(d[1][e[0] > 0].mean() + d[0][e[1] > 0].mean()) / 2:8.2f} {np.linalg.norm(L[0] - L[1], axis=2)[ma | mb].mean():10.1f}")
        if name == "eyes": continue
        lines = np.full_like(a, 255)
        fat = [cv2.dilate(i, np.ones((3, 3), np.uint8)) > 0 for i in e]
        lines[fat[0]] = (60, 60, 230); lines[fat[1]] = (200, 150, 0); lines[fat[0] & fat[1]] = (30, 30, 30)
        cells = [a.copy(), b.copy(), lines]
        for c in cells:
            for x in range((x0 // 20 + 1) * 20, x1, 20):
                cv2.line(c, ((x - x0) * Z, 0), ((x - x0) * Z, c.shape[0]), (190, 190, 120), 1); cv2.putText(c, str(x), ((x - x0) * Z + 2, 14), 0, .42, (160, 60, 0), 1, cv2.LINE_AA)
            for v in range((y0 // 20 + 1) * 20, y1, 20):
                cv2.line(c, (0, (y1 - v) * Z), (c.shape[1], (y1 - v) * Z), (190, 190, 120), 1); cv2.putText(c, str(v), (2, (y1 - v) * Z - 3), 0, .42, (160, 60, 0), 1, cv2.LINE_AA)
        row = np.hstack(cells)
        rows.append(cv2.resize(row, (2640, int(row.shape[0] * 2640 / row.shape[1])), interpolation=cv2.INTER_CUBIC))
    cv2.imwrite(out.replace(".png", "-close.png"), np.vstack(rows[:2]))
    cv2.imwrite(out.replace(".png", "-hair.png"), np.vstack(rows[2:]))


if __name__ == "__main__":
    main(*sys.argv[1:4])
    close(*sys.argv[1:4])
