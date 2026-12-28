#!/usr/bin/env python3
"""Generate Windows icon assets in win/assets/ from art/icon.svg and art/menu-icon.svg.

Outputs (in win/assets/ by default):
  - AppIcon.ico: multi-size PNG-in-ICO (16, 24, 32, 48, 64, 128, 256 px) from art/icon.svg
  - TrayIcon-dark.ico: white-on-transparent monochrome ICO (16, 24, 32, 48 px) from art/menu-icon.svg
  - TrayIcon-light.ico: dark (#1a1a1a)-on-transparent monochrome ICO (16, 24, 32, 48 px) from art/menu-icon.svg
  - tray-32.png, tray-64.png: white-on-transparent monochrome template PNGs from art/menu-icon.svg

Rasterization order (unless --exe is specified):
  1. win/target/release/openwaifu.exe --render-svg <in.svg> <out.png> <px>
  2. rsvg-convert -w <px> -h <px> <in.svg> -o <out.png>
  3. win/target/debug/openwaifu.exe --render-svg <in.svg> <out.png> <px>
"""
from __future__ import annotations

import argparse
import io
import shutil
import struct
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import Callable

try:
    from PIL import Image
except ImportError as exc:
    sys.stderr.write(
        "Pillow is required to run make_win_icons.py (pip install Pillow).\n"
    )
    raise SystemExit(1) from exc

PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"
APP_ICON_SIZES = [16, 24, 32, 48, 64, 128, 256]
TRAY_ICO_SIZES = [16, 24, 32, 48]
TRAY_PNG_SIZES = [32, 64]
WHITE_RGB = (255, 255, 255)
DARK_RGB = (26, 26, 26)  # #1a1a1a

Rasterizer = Callable[[Path, Path, int], None]


def _run_openwaifu_svg(exe: Path, svg: Path, out_png: Path, size: int) -> None:
    res = subprocess.run(
        [str(exe), "--render-svg", str(svg), str(out_png), str(size)],
        capture_output=True,
        text=True,
        check=False,
    )
    if res.returncode != 0:
        detail = (res.stderr or res.stdout or "").strip()
        raise RuntimeError(
            f"{exe} --render-svg failed (exit {res.returncode})"
            + (f": {detail}" if detail else "")
        )
    if not out_png.is_file() or out_png.stat().st_size == 0:
        raise RuntimeError(f"{exe} did not produce {out_png}")


def _run_rsvg_convert(rsvg: str, svg: Path, out_png: Path, size: int) -> None:
    res = subprocess.run(
        [rsvg, "-w", str(size), "-h", str(size), str(svg), "-o", str(out_png)],
        capture_output=True,
        text=True,
        check=False,
    )
    if res.returncode != 0:
        detail = (res.stderr or res.stdout or "").strip()
        raise RuntimeError(
            f"rsvg-convert failed (exit {res.returncode})"
            + (f": {detail}" if detail else "")
        )
    if not out_png.is_file() or out_png.stat().st_size == 0:
        raise RuntimeError(f"rsvg-convert did not produce {out_png}")


def pick_rasterizer(
    repo_root: Path, exe_override: Path | None, probe_svg: Path, work_dir: Path
) -> tuple[str, Rasterizer]:
    candidates: list[tuple[str, Rasterizer]] = []

    if exe_override is not None:
        exe = exe_override.resolve()
        if not exe.is_file():
            raise RuntimeError(f"Specified --exe not found: {exe}")
        candidates.append(
            (str(exe), lambda svg, out, px, e=exe: _run_openwaifu_svg(e, svg, out, px))
        )
    else:
        release_exe = repo_root / "win" / "target" / "release" / "openwaifu.exe"
        if release_exe.is_file():
            candidates.append(
                (
                    str(release_exe),
                    lambda svg, out, px, e=release_exe: _run_openwaifu_svg(
                        e, svg, out, px
                    ),
                )
            )

        rsvg = shutil.which("rsvg-convert")
        if rsvg:
            candidates.append(
                (
                    rsvg,
                    lambda svg, out, px, r=rsvg: _run_rsvg_convert(r, svg, out, px),
                )
            )

        debug_exe = repo_root / "win" / "target" / "debug" / "openwaifu.exe"
        if debug_exe.is_file():
            candidates.append(
                (
                    str(debug_exe),
                    lambda svg, out, px, e=debug_exe: _run_openwaifu_svg(
                        e, svg, out, px
                    ),
                )
            )

    if not candidates:
        raise RuntimeError(
            "No SVG rasterizer found. Build win/target/release/openwaifu.exe "
            "(cd win && cargo build --release), pass --exe <path>, or install rsvg-convert."
        )

    errors: list[str] = []
    probe_out = work_dir / "_probe.png"
    for label, fn in candidates:
        if probe_out.exists():
            probe_out.unlink()
        try:
            fn(probe_svg, probe_out, 32)
            data = probe_out.read_bytes()
            if not data.startswith(PNG_SIGNATURE):
                raise RuntimeError("output is not a valid PNG")
            return label, fn
        except Exception as exc:
            errors.append(f"  - {label}: {exc}")

    raise RuntimeError(
        "Failed to rasterize SVG with all available backends:\n" + "\n".join(errors)
    )


def render_svg_rgba_png(
    rasterizer: Rasterizer, svg: Path, size: int, tmp_dir: Path, tag: str
) -> bytes:
    out_png = tmp_dir / f"{tag}-{size}.png"
    rasterizer(svg, out_png, size)
    raw = out_png.read_bytes()
    if not raw.startswith(PNG_SIGNATURE):
        raise RuntimeError(f"Rendered file {out_png} does not have a valid PNG header")

    with Image.open(io.BytesIO(raw)) as img:
        rgba = img.convert("RGBA")
        if rgba.size != (size, size):
            rgba = rgba.resize((size, size), Image.Resampling.LANCZOS)
        buf = io.BytesIO()
        rgba.save(buf, format="PNG")
        return buf.getvalue()


def tint_alpha_mask(png_bytes: bytes, rgb: tuple[int, int, int]) -> bytes:
    """Replace RGB of every non-transparent pixel with rgb while preserving alpha."""
    r, g, b = rgb
    with Image.open(io.BytesIO(png_bytes)) as src:
        rgba = src.convert("RGBA")
        w, h = rgba.size
        alpha = list(rgba.getchannel("A").getdata())
        pixels = [(r, g, b, a) if a else (0, 0, 0, 0) for a in alpha]
        out = Image.new("RGBA", (w, h), (0, 0, 0, 0))
        out.putdata(pixels)
        buf = io.BytesIO()
        out.save(buf, format="PNG")
        return buf.getvalue()


def pack_png_ico(entries: list[tuple[int, bytes]]) -> bytes:
    """Pack (size, png_bytes) pairs into a Vista+ multi-size PNG-in-ICO binary."""
    if not entries:
        raise ValueError("ICO must contain at least one image")

    count = len(entries)
    header = struct.pack("<HHH", 0, 1, count)
    offset = 6 + 16 * count
    dir_entries: list[bytes] = []
    payloads: list[bytes] = []

    for size, png_data in entries:
        if not (1 <= size <= 256):
            raise ValueError(f"Unsupported ICO image dimension: {size}")
        if not png_data.startswith(PNG_SIGNATURE):
            raise ValueError(f"Entry {size}px is not a PNG")
        dim_byte = 0 if size == 256 else size
        dir_entries.append(
            struct.pack(
                "<BBBBHHII",
                dim_byte,  # bWidth (0 means 256)
                dim_byte,  # bHeight (0 means 256)
                0,  # bColorCount
                0,  # bReserved
                1,  # wPlanes
                32,  # wBitCount
                len(png_data),  # dwBytesInRes
                offset,  # dwImageOffset
            )
        )
        payloads.append(png_data)
        offset += len(png_data)

    ico_bytes = header + b"".join(dir_entries) + b"".join(payloads)
    verify_ico(ico_bytes, [size for size, _ in entries])
    return ico_bytes


def verify_ico(ico_bytes: bytes, expected_sizes: list[int]) -> None:
    """Validate ICONDIR header, entry dimensions, offsets, sizes, and PNG payloads."""
    if len(ico_bytes) < 6:
        raise ValueError("ICO data too short for ICONDIR header")
    reserved, ico_type, count = struct.unpack_from("<HHH", ico_bytes, 0)
    if reserved != 0 or ico_type != 1:
        raise ValueError(f"Invalid ICONDIR header: reserved={reserved}, type={ico_type}")
    if count != len(expected_sizes):
        raise ValueError(f"ICONDIR count {count} != expected {len(expected_sizes)}")

    expected_offset = 6 + 16 * count
    for idx, expected_size in enumerate(expected_sizes):
        entry_off = 6 + 16 * idx
        w_byte, h_byte, color_cnt, res_byte, planes, bpp, byte_len, img_off = (
            struct.unpack_from("<BBBBHHII", ico_bytes, entry_off)
        )
        w = 256 if w_byte == 0 else w_byte
        h = 256 if h_byte == 0 else h_byte
        if (w, h) != (expected_size, expected_size):
            raise ValueError(
                f"Entry {idx} dimensions ({w}x{h}) != expected {expected_size}x{expected_size}"
            )
        if color_cnt != 0 or res_byte != 0 or planes != 1 or bpp != 32:
            raise ValueError(f"Unexpected ICONDIRENTRY metadata at index {idx}")
        if img_off != expected_offset:
            raise ValueError(
                f"Entry {idx} offset {img_off} != expected {expected_offset}"
            )
        chunk = ico_bytes[img_off : img_off + byte_len]
        if len(chunk) != byte_len or not chunk.startswith(PNG_SIGNATURE):
            raise ValueError(f"Entry {idx} PNG payload is invalid or truncated")
        expected_offset += byte_len

    if expected_offset != len(ico_bytes):
        raise ValueError(
            f"ICO total length {len(ico_bytes)} != expected {expected_offset}"
        )


def parse_args(argv: list[str]) -> argparse.Namespace:
    repo_root = Path(__file__).resolve().parent.parent
    parser = argparse.ArgumentParser(
        description="Generate Windows .ico and tray .png icon assets from art/*.svg."
    )
    parser.add_argument(
        "--exe",
        type=Path,
        default=None,
        help="Path to openwaifu.exe supporting --render-svg (overrides default search).",
    )
    parser.add_argument(
        "--out",
        type=Path,
        default=repo_root / "win" / "assets",
        help="Output directory (default: win/assets).",
    )
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    args = parse_args(sys.argv[1:] if argv is None else argv)
    repo_root = Path(__file__).resolve().parent.parent
    icon_svg = repo_root / "art" / "icon.svg"
    menu_svg = repo_root / "art" / "menu-icon.svg"

    for path in (icon_svg, menu_svg):
        if not path.is_file():
            sys.stderr.write(f"Missing source SVG: {path}\n")
            return 1

    out_dir = args.out.resolve()
    out_dir.mkdir(parents=True, exist_ok=True)

    with tempfile.TemporaryDirectory(prefix="openwaifu-icons-") as tmp:
        tmp_dir = Path(tmp)
        backend_name, rasterizer = pick_rasterizer(
            repo_root, args.exe, menu_svg, tmp_dir
        )
        print(f"Using SVG rasterizer: {backend_name}")

        app_entries = [
            (px, render_svg_rgba_png(rasterizer, icon_svg, px, tmp_dir, "app"))
            for px in APP_ICON_SIZES
        ]
        app_ico = pack_png_ico(app_entries)
        (out_dir / "AppIcon.ico").write_bytes(app_ico)

        menu_sizes = sorted(set(TRAY_ICO_SIZES) | set(TRAY_PNG_SIZES))
        menu_raw = {
            px: render_svg_rgba_png(rasterizer, menu_svg, px, tmp_dir, "menu")
            for px in menu_sizes
        }

        white_by_size = {
            px: tint_alpha_mask(png, WHITE_RGB) for px, png in menu_raw.items()
        }
        dark_by_size = {
            px: tint_alpha_mask(menu_raw[px], DARK_RGB) for px in TRAY_ICO_SIZES
        }

        tray_dark_ico = pack_png_ico([(px, white_by_size[px]) for px in TRAY_ICO_SIZES])
        tray_light_ico = pack_png_ico([(px, dark_by_size[px]) for px in TRAY_ICO_SIZES])

        (out_dir / "TrayIcon-dark.ico").write_bytes(tray_dark_ico)
        (out_dir / "TrayIcon-light.ico").write_bytes(tray_light_ico)
        for px in TRAY_PNG_SIZES:
            (out_dir / f"tray-{px}.png").write_bytes(white_by_size[px])

    print(f"Wrote Windows icon assets to {out_dir}")
    for name in (
        "AppIcon.ico",
        "TrayIcon-dark.ico",
        "TrayIcon-light.ico",
        "tray-32.png",
        "tray-64.png",
    ):
        size = (out_dir / name).stat().st_size
        print(f"  {name} ({size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
