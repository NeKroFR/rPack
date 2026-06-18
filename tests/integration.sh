#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
rpack="$root/target/release/rpack"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

if [[ ! -x "$rpack" ]]; then
    echo "build the packer first: cargo build --release --locked" >&2
    exit 1
fi

cc "$root/tests/probe.c" -o "$tmp/probe"

"$rpack" --quiet "$tmp/probe" "$tmp/probe.packed"

set +e
output="$(RPACK_TEST_ENV=hello "$tmp/probe.packed" one two)"
status=$?
set -e

[[ $status -eq 7 ]] || { echo "expected exit 7, got $status" >&2; exit 1; }
grep -q '^argc=3$' <<<"$output" || { echo "arguments were not preserved" >&2; exit 1; }
grep -q '^argv\[1\]=one$' <<<"$output" || { echo "argv[1] was not preserved" >&2; exit 1; }
grep -q '^argv\[2\]=two$' <<<"$output" || { echo "argv[2] was not preserved" >&2; exit 1; }
grep -q '^env=hello$' <<<"$output" || { echo "environment was not preserved" >&2; exit 1; }

printf '\x7fELF\x02\x01' > "$tmp/fake.elf"
if "$rpack" --quiet "$tmp/fake.elf" "$tmp/fake.packed" >/dev/null 2>&1; then
    echo "non-ELF input was accepted" >&2
    exit 1
fi

if "$rpack" --quiet "$tmp/probe.packed" "$tmp/double.packed" >/dev/null 2>&1; then
    echo "already-packed input was accepted" >&2
    exit 1
fi

for i in $(seq 1 20); do
    "$rpack" --quiet "$tmp/probe" "$tmp/repeat.$i"
    set +e
    "$tmp/repeat.$i" one >/dev/null
    status=$?
    set -e
    [[ $status -eq 7 ]] || { echo "repeat pack $i failed (exit $status)" >&2; exit 1; }
done

echo "integration tests passed"
