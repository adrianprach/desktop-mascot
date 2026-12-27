#!/bin/bash
# Render every character from the front, side and back and compare with the character sheet using OpenCV.
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p .build/sheet
[ -x ../.venv/bin/python ] || { python3 -m venv ../.venv; ../.venv/bin/pip install -q opencv-python-headless; }
swiftc -O Sources/{Mesh,Look,Style,Wardrobe,Salon,Face,Body,Hair,Swing,Motion,Outfit,Stage}.swift Compare/main.swift -o .build/pose
.build/pose --sheet .build/sheet
../.venv/bin/python ../tools/compare_sheet.py ../art/character-sheet.webp .build/sheet ../.agents
