#!/bin/bash
# Render her in the photo's pose and compare with the photo using OpenCV. Writes .agents/compare.png.
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p .build
[ -x ../.venv/bin/python ] || { python3 -m venv ../.venv; ../.venv/bin/pip install -q opencv-python-headless; }
swiftc -O Sources/{Mesh,Look,Style,Wardrobe,Salon,Face,Body,Hair,Swing,Motion,Outfit,Stage}.swift Compare/main.swift -o .build/pose
.build/pose .build/pose.png
../.venv/bin/python ../tools/compare_photo.py ../art/original-smooth.webp .build/pose.png ../.agents/compare.png
