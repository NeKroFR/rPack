#!/usr/bin/env python3
"""Dump the inner ELF from a running rPack challenge without using ptrace."""
import os
import select
import shutil
import subprocess
import sys
import time

def main() -> None:
    challenge = sys.argv[1] if len(sys.argv) > 1 else "challenge/rpack-challenge"
    output = sys.argv[2] if len(sys.argv) > 2 else "inner.elf"

    proc = subprocess.Popen(
        [challenge],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )
    try:
        # Wait for the checker prompt. Anti-analysis runs before this point.
        deadline = time.time() + 5
        while time.time() < deadline:
            ready, _, _ = select.select([proc.stdout], [], [], 0.2)
            if ready:
                chunk = os.read(proc.stdout.fileno(), 6)
                if b"flag>" in chunk:
                    break
        else:
            proc.kill()
            proc.wait()
            err = proc.stderr.read().decode(errors="replace")
            raise SystemExit(f"challenge did not reach the prompt: {err.strip()}")

        exe = os.readlink(f"/proc/{proc.pid}/exe")
        print(f"pid={proc.pid}")
        print(f"/proc/{proc.pid}/exe -> {exe}")
        fds = sorted(os.listdir(f"/proc/{proc.pid}/fd"), key=int)
        print(f"fds -> {fds}")
        with open(f"/proc/{proc.pid}/maps", encoding="utf-8", errors="replace") as maps:
            for line in maps:
                if "memfd:" in line:
                    print(f"map -> {line.strip()}")
                    break
        shutil.copyfile(f"/proc/{proc.pid}/exe", output)
        os.chmod(output, 0o755)
        print(f"dumped {output}")
    finally:
        proc.kill()
        proc.wait()

if __name__ == "__main__":
    main()
