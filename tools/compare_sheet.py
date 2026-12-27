"""Compare the 3D characters with art/character-sheet.webp using OpenCV.

Usage: compare_sheet.py SHEET RENDER_FOLDER OUT_FOLDER
Writes sheet-<name>.png (sheet above, model below, with outlines overlaid on the right) and prints a table.
"""
import sys

import cv2
import numpy as np

ROWS = {"original": (198, 522), "blazer": (549, 877), "buns": (905, 1239), "bob": (1267, 1602), "ponytail": (1629, 1964)}
VIEWS = {"front": 456, "side": 755, "back": 1050}
H, W, TOP, SOLE = 1000, 760, 60, 960  # every figure is scaled so crown to sole spans TOP..SOLE


def from_sheet(sheet, row, x):
    crown, sole = row
    s = (SOLE - TOP) / (sole - crown)
    m = np.float32([[s, 0, W / 2 - x * s], [0, s, TOP - crown * s]])
    img = cv2.warpAffine(sheet, m, (W, H), flags=cv2.INTER_CUBIC)
    # The page is black with thin grey rulers: keep what is brighter than the page, then drop the rulers.
    v = cv2.GaussianBlur(img, (0, 0), 1.5).max(axis=2)
    mask = (v > 30).astype(np.uint8)
    mask = cv2.morphologyEx(mask, cv2.MORPH_OPEN, np.ones((13, 1), np.uint8))
    mask = cv2.morphologyEx(mask, cv2.MORPH_CLOSE, cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (13, 13)))
    n, labels, stats, _ = cv2.connectedComponentsWithStats(mask)
    if n > 1:
        mask = (labels == 1 + stats[1:, 4].argmax()).astype(np.uint8)
    contours, _ = cv2.findContours(mask, cv2.RETR_EXTERNAL, cv2.CHAIN_APPROX_NONE)
    solid = np.zeros_like(mask)
    cv2.drawContours(solid, contours, -1, 1, -1)
    return img, solid


def from_model(path):
    img = cv2.imread(path, cv2.IMREAD_UNCHANGED)
    h, w = img.shape[:2]
    # Stage: 1.12 units high from -0.06, one unit is her height.
    s = (SOLE - TOP) / (h / 1.12)
    m = np.float32([[s, 0, W / 2 - w / 2 * s], [0, s, SOLE - h * (1.06 / 1.12) * s]])
    img = cv2.warpAffine(img, m, (W, H), flags=cv2.INTER_AREA)
    mask = (img[..., 3] > 127).astype(np.uint8)
    a = img[..., 3:4] / 255.0
    return (img[..., :3] * 1.0 + 14 * (1 - a)).clip(0, 255).astype(np.uint8), mask


def align(a, b):
    """Shift b sideways so both feet are in the same place."""
    def middle(m):
        xs = np.where(m[int(TOP + 0.72 * (SOLE - TOP)):SOLE].any(axis=0))[0]
        return (xs[0] + xs[-1]) / 2
    return int(round(middle(a) - middle(b)))


def best(a, b):
    def score(d):
        m = cv2.warpAffine(b, np.float32([[1, 0, d], [0, 1, 0]]), (W, H))
        return (a & m).sum() / (a | m).sum()
    return max(range(-40, 41), key=score)


def main():
    sheet = cv2.imread(sys.argv[1])
    print(f"{'':10}" + "".join(f"{v:>8}" for v in VIEWS) + "   (outline overlap with the sheet, %)")
    for name, row in ROWS.items():
        tops, bottoms, overlays, scores = [], [], [], []
        for view, x in VIEWS.items():
            a, am = from_sheet(sheet, row, x)
            b, bm = from_model(f"{sys.argv[2]}/{name}-{view}.png")
            # From the side the sheet shows her legs apart, so line the figures up where they fit best instead of by the feet.
            d = best(am, bm) if view == "side" else align(am, bm)
            shift = np.float32([[1, 0, d], [0, 1, 0]])
            b, bm = cv2.warpAffine(b, shift, (W, H), borderValue=(14, 14, 14)), cv2.warpAffine(bm, shift, (W, H))
            scores.append(100 * (am & bm).sum() / (am | bm).sum())
            over = np.full((H, W, 3), 18, np.uint8)
            over[am > 0] = (60, 60, 200)
            over[bm > 0] = (200, 120, 40)
            over[(am & bm) > 0] = (120, 120, 120)
            tops.append(a), bottoms.append(b), overlays.append(over)
        cv2.imwrite(f"{sys.argv[3]}/sheet-{name}.png", np.vstack([np.hstack(tops), np.hstack(bottoms)]))
        cv2.imwrite(f"{sys.argv[3]}/overlap-{name}.png", cv2.resize(np.hstack(overlays), None, fx=0.6, fy=0.6, interpolation=cv2.INTER_AREA))
        print(f"{name:10}" + "".join(f"{s:8.1f}" for s in scores))


main()
