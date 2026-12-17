#!/usr/bin/env python3
"""Writes a plain 512x512 RGB PNG icon (4rust colours, no third-party marks).

Usage: make-icon.py OUTPUT.png
Standard library only, so packaging needs no image tooling.
"""
import struct
import sys
import zlib

SIZE = 512
BG = (0x1E, 0x1B, 0x2E)   # deep indigo
FG = (0xE5, 0x6B, 0x2F)   # rust orange


def pixel(x: int, y: int) -> tuple:
    # A centred orange square inset by 96 px on an indigo field.
    inset = 96
    if inset <= x < SIZE - inset and inset <= y < SIZE - inset:
        return FG
    return BG


def chunk(kind: bytes, data: bytes) -> bytes:
    body = kind + data
    return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body) & 0xFFFFFFFF)


def main() -> None:
    rows = b"".join(
        b"\x00" + b"".join(bytes(pixel(x, y)) for x in range(SIZE)) for y in range(SIZE)
    )
    png = b"\x89PNG\r\n\x1a\n"
    png += chunk(b"IHDR", struct.pack(">IIBBBBB", SIZE, SIZE, 8, 2, 0, 0, 0))
    png += chunk(b"IDAT", zlib.compress(rows, 9))
    png += chunk(b"IEND", b"")
    with open(sys.argv[1], "wb") as f:
        f.write(png)


if __name__ == "__main__":
    main()
