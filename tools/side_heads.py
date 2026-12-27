"""Magnify the side views: sheet, model and overlapped outlines for each character, under a ruler in thousandths of her height.

Usage: side_heads.py AGENTS_FOLDER [head|body]
"""
import sys

import cv2
import numpy as np

folder, part = sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else "head"
top, bottom, half = (40, 330, 170) if part == "head" else (290, 985, 170)
zoom = 3 if part == "head" else 1.5
rows = []
for name in ("blazer", "buns", "bob", "ponytail"):
    pair = cv2.imread(f"{folder}/sheet-{name}.png")
    over = cv2.resize(cv2.imread(f"{folder}/overlap-{name}.png"), (2280, 1000), interpolation=cv2.INTER_NEAREST)
    cells = []
    for img in (pair[:1000], pair[1000:], over):
        c = img[top:bottom, 760 + 380 - half:760 + 380 + half]
        c = cv2.resize(c, None, fx=zoom, fy=zoom, interpolation=cv2.INTER_CUBIC)
        c = np.clip(c.astype(int) * 1.15 + 14, 0, 255).astype(np.uint8)
        for v in range(0, 1001, 50):
            y = int((960 - v * 0.9 - top) * zoom)
            if 0 < y < c.shape[0]:
                cv2.line(c, (0, y), (c.shape[1], y), (110, 110, 60), 1)
                cv2.putText(c, str(v), (2, y - 3), 0, 0.45, (90, 220, 255), 1)
        for v in range(-150, 151, 50):
            x = int((half + v * 0.9) * zoom)
            cv2.line(c, (x, 0), (x, 8), (90, 220, 255), 1)
            cv2.putText(c, str(v), (x + 2, 12), 0, 0.4, (90, 220, 255), 1)
        cells.append(c)
    rows.append(np.hstack(cells))
cv2.imwrite(f"{folder}/side-{part}-1.png", np.vstack(rows[:2]))
cv2.imwrite(f"{folder}/side-{part}-2.png", np.vstack(rows[2:]))
