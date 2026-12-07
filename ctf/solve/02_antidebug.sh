#!/usr/bin/env bash
# Demonstrate the anti-debug check. This is expected to bait (exit 139).
set +e
if ! command -v strace >/dev/null; then
    echo "strace not installed; skipping the live anti-debug demo." >&2
    exit 0
fi
echo 'flag{x}' | strace -qq -o /tmp/rpack-antidebug.strace ./challenge/rpack-challenge
status=$?
echo "exit=$status (expected 139: bait after TracerPid detection)"
tail -5 /tmp/rpack-antidebug.strace
exit 0
