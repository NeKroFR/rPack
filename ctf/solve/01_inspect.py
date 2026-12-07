#!/usr/bin/env python3
"""Print the rPack trailer without touching the crypto layers."""
import struct
import sys

MAGIC = b"RPACK001"
HASH = 32
HASHES = 4 * HASH
SIZES = 5 * 8
FOOTER = 16


def main(path: str) -> None:
    data = open(path, "rb").read()
    footer_start = len(data) - HASH - FOOTER
    magic = data[footer_start:footer_start + 8]
    version, flags, _ = struct.unpack("<HHI", data[footer_start + 8:footer_start + 16])
    print(f"file size       : {len(data)}")
    print(f"magic           : {magic!r} (ok={magic == MAGIC})")
    print(f"format version  : {version}")
    print(f"flags           : 0x{flags:04x}")

    sizes_start = len(data) - HASH - FOOTER - HASHES - SIZES
    enc, a1, a2, white, decompressed = struct.unpack("<5Q", data[sizes_start:sizes_start + SIZES])
    print(f"encrypted size  : {enc}")
    print(f"a1 size         : {a1}")
    print(f"a2 size         : {a2}")
    print(f"white size      : {white}")
    print(f"decompressed    : {decompressed}")

    hashes_start = sizes_start + SIZES
    names = ["original MAC", "compressed MAC", "key hash", "sizes MAC"]
    for i, name in enumerate(names):
        digest = data[hashes_start + i * HASH:hashes_start + (i + 1) * HASH]
        print(f"{name:<15}: {digest.hex()}")

    final = data[-HASH:]
    print(f"final self-hash : {final.hex()}")
    print(f"payload starts  : {len(data) - (HASH + FOOTER + HASHES + SIZES + enc + a1 + a2 + white)}")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(f"usage: {sys.argv[0]} <packed>")
    main(sys.argv[1])
