#!/usr/bin/env python3
"""Generate the HoloStore app icon (1024x1024 RGBA PNG) using only the stdlib.

Usage: python3 app/scripts/make_icon.py [output.png]
"""
import os
import struct
import sys
import zlib

SIZE = 1024
SS = 2  # supersampling per axis
BG = (10, 10, 10)
FG = (255, 255, 255)
RADIUS = int(0.22 * SIZE)

# "H" geometry, in fractions of the icon size
LEFT_BAR = (0.335, 0.390)
RIGHT_BAR = (0.610, 0.665)
TOP = 0.250
BOTTOM = 0.750
CROSS_TOP = 0.447
CROSS_BOTTOM = 0.553


def inside_rounded(x, y):
    if x < 0 or y < 0 or x >= SIZE or y >= SIZE:
        return False
    r = RADIUS
    if x < r and y < r:
        return (x - r) ** 2 + (y - r) ** 2 <= r * r
    if x >= SIZE - r and y < r:
        return (x - (SIZE - r)) ** 2 + (y - r) ** 2 <= r * r
    if x < r and y >= SIZE - r:
        return (x - r) ** 2 + (y - (SIZE - r)) ** 2 <= r * r
    if x >= SIZE - r and y >= SIZE - r:
        return (x - (SIZE - r)) ** 2 + (y - (SIZE - r)) ** 2 <= r * r
    return True


def inside_h(u, v):
    h_top = v >= TOP and v <= BOTTOM
    if not h_top:
        return False
    in_left = LEFT_BAR[0] <= u <= LEFT_BAR[1]
    in_right = RIGHT_BAR[0] <= u <= RIGHT_BAR[1]
    in_cross = CROSS_TOP <= v <= CROSS_BOTTOM and LEFT_BAR[0] <= u <= RIGHT_BAR[1]
    return in_left or in_right or in_cross


def build_pixels():
    rows = []
    inv = 1.0 / SIZE
    step = 1.0 / SS
    for py in range(SIZE):
        row = bytearray([0])  # PNG filter type 0
        for px in range(SIZE):
            cov_bg = 0
            cov_fg = 0
            for sy in range(SS):
                y = py + (sy + 0.5) * step
                for sx in range(SS):
                    x = px + (sx + 0.5) * step
                    if inside_rounded(x, y):
                        cov_bg += 1
                        if inside_h(x * inv, y * inv):
                            cov_fg += 1
            total = SS * SS
            alpha = (255 * cov_bg + total // 2) // total
            if cov_bg == 0:
                row += b"\x00\x00\x00\x00"
                continue
            # straight-alpha color: average of covered background and foreground
            c = (FG[0] * cov_fg + BG[0] * (cov_bg - cov_fg) + cov_bg // 2) // cov_bg
            row += bytes((c, c, c, alpha))
        rows.append(bytes(row))
    return b"".join(rows)


def chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)


def encode_png(rows):
    ihdr = struct.pack(">IIBBBBB", SIZE, SIZE, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", zlib.compress(rows, 9))
        + chunk(b"IEND", b"")
    )


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else os.path.join("app", "src-tauri", "icons", "icon.png")
    png = encode_png(build_pixels())
    os.makedirs(os.path.dirname(out), exist_ok=True)
    with open(out, "wb") as f:
        f.write(png)
    print(f"icon written: {out} ({len(png)} bytes)")


if __name__ == "__main__":
    main()
