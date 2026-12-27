"""Put the sheet and the model side by side, two characters to a picture. Usage: sheet_pairs.py AGENTS_FOLDER"""
import sys

import cv2
import numpy as np

for a, b, out in (("blazer", "buns", "pairs-1"), ("bob", "ponytail", "pairs-2")):
    rows = []
    for name in (a, b):
        img = cv2.imread(f"{sys.argv[1]}/sheet-{name}.png")
        img = np.hstack([img[:, 760 * k + 190:760 * k + 570] for k in range(3)])
        rows.append(np.hstack([img[:1000], img[1000:]]))
    cv2.imwrite(f"{sys.argv[1]}/{out}.png", np.vstack(rows))
