"""Parse the rPack trailer and optionally extract the raw sections.

This stage is deliberately static: it maps the container and dumps the
ciphertext/whitebox blobs, but it does not attempt to recover the AES key.
"""
import argparse
import os
import struct

MAGIC = b"RPACK001"
HASH = 32
HASHES = 4 * HASH
SIZES = 5 * 8
FOOTER = 16


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("packed")
    parser.add_argument("--extract", metavar="DIR")
    args = parser.parse_args()

    data = open(args.packed, "rb").read()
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

    white_start = sizes_start - white
    a2_start = white_start - a2
    a1_start = a2_start - a1
    enc_start = a1_start - enc
    print(f"payload starts  : {enc_start}")
    print()
    print("SECTION OFFSETS (file offsets)")
    sections = [
        ("stub/prefix", 0, enc_start),
        ("encrypted", enc_start, a1_start),
        ("a1", a1_start, a2_start),
        ("a2", a2_start, white_start),
        ("whitebox", white_start, sizes_start),
        ("sizes", sizes_start, sizes_start + SIZES),
        ("hashes", sizes_start + SIZES, footer_start),
        ("footer", footer_start, len(data) - HASH),
        ("self-hash", len(data) - HASH, len(data)),
    ]
    for name, start, end in sections:
        print(f"{name:<12} {start:>10} .. {end:<10} ({end - start} bytes)")

    if args.extract:
        os.makedirs(args.extract, exist_ok=True)
        blobs = [
            ("encrypted.bin", enc_start, a1_start),
            ("a1.bin", a1_start, a2_start),
            ("a2.bin", a2_start, white_start),
            ("whitebox.bin", white_start, sizes_start),
        ]
        for name, start, end in blobs:
            path = os.path.join(args.extract, name)
            with open(path, "wb") as handle:
                handle.write(data[start:end])
            print(f"wrote {path}")


if __name__ == "__main__":
    main()
