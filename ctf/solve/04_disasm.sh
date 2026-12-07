#!/usr/bin/env bash
set -euo pipefail
inner="${1:-inner.elf}"
if [[ ! -x "$inner" ]]; then
    echo "missing $inner; run make dump first" >&2
    exit 1
fi
echo "=== strings (no plaintext flag) ==="
strings "$inner" | grep -i 'flag{' || echo "no plaintext flag"
echo
echo "=== .text (first 180 instructions) ==="
objdump -d -j .text -M intel "$inner" | head -180
