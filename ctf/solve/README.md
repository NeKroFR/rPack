# Solving the rPack challenge

Run the stages in order from the `ctf/` directory.

```sh
python3 solve/01_inspect.py challenge/rpack-challenge
./solve/02_antidebug.sh          # expected to bait (139)
python3 solve/03_dump.py challenge/rpack-challenge inner.elf
./solve/04_disasm.sh inner.elf
python3 solve/05_solve.py
```

What each stage does:

1. **`01_inspect.py`** — parse the trailer: magic, version, flags, section sizes, hashes, and payload offset. This is the static map; it does not recover the key.
2. **`02_antidebug.sh`** — launch under `strace` and watch the `TracerPid` check trigger the bait binary. This proves anti-debug is real, and that tracing is the wrong tool.
3. **`03_dump.py`** — start the challenge normally, find `/proc/<pid>/exe`, and copy the running executable image. No `ptrace` is used, so the anti-debug check does not fire.
4. **`04_disasm.sh`** — inspect the dumped inner checker: no plaintext flag, then disassemble `main` to find the compare loop.
5. **`05_solve.py`** — invert the checker's position-dependent XOR and print the flag.

The anti-analysis build is intentionally sensitive to VM/tracer signals. If stage 2 or 3 crashes on a cloud/CI host, run it on a normal bare-metal machine.

Example outputs:

```text
$ python3 solve/01_inspect.py challenge/rpack-challenge
magic           : b'RPACK001' (ok=True)
format version  : 2
flags           : 0x0001
white size      : 8681541
decompressed    : 14472

$ ./solve/02_antidebug.sh
exit=139 (expected 139: bait after TracerPid detection)

$ python3 solve/03_dump.py challenge/rpack-challenge inner.elf
pid=40826
/proc/40826/exe -> /memfd:rpack-challenge (deleted)
dumped inner.elf

$ ./solve/04_disasm.sh inner.elf
no plaintext flag
...

$ python3 solve/05_solve.py
flag{rP4ck_l4y3rs_4r3_fun}
```

Stage 01 can also extract the raw sections:

```sh
python3 solve/01_inspect.py challenge/rpack-challenge --extract analysis/raw
```

The full captured outputs (trailer, extraction, strace, dump, disassembly,
flag) and the reconstructed checker are in `ctf/analysis/`.
