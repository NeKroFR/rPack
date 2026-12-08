# rPack CTF showcase

A single packed challenge that walks through rPack's layers from the outside in:

1. the static ELF stub and appended payload
2. the `RPACK001` trailer
3. the whitebox as the static-analysis wall
4. the runtime anti-analysis checks
5. the memfd/`/proc/<pid>/exe` dynamic path
6. the inner challenge binary

## Files

| Path | Purpose |
|---|---|
| `challenge/rpack-challenge` | Packed challenge (anti-analysis enabled) |
| `src/checker.c` | Inner challenge source (flag checker) |
| `solve/01_inspect.py` | Trailer/format inspector (no crypto) |
| `solve/02_antidebug.sh` | Show the TracerPid check triggering the bait |
| `solve/03_dump.py` | Dynamic inner-ELF dumper via `/proc/<pid>/exe` |
| `solve/04_disasm.sh` | Inspect the dumped checker's `.text` |
| `solve/05_solve.py` | Final checker decode |
| `writeup.md` | Step-by-step static-then-dynamic walkthrough |
| `analysis/` | Real captured outputs + reconstructed checker |
| `slides/rpack-conference.pdf` | Conference deck |

The packed challenge asks for a flag: `flag{...}`.

## Build and run

```sh
make          # use the committed challenge (rebuild it only if missing)
make repack   # regenerate challenge/rpack-challenge with --anti-vm
make inspect  # trailer/format
make antidebug # expected bait (139)
make dump     # dynamically dump the inner ELF to inner.elf
make disasm   # disassemble the dumped checker
make flag     # recover the flag
make analysis # regenerate ctf/analysis/ captures
make demo     # run the whole chain
```

The packer is built from the repository root with
`cargo build --release --locked`.

## Notes

- **Anti-analysis is enabled.** The stub checks for VM/tracer signals and may execute
  its bait binary (SIGSEGV) on cloud/CI/VM hosts or under `strace`/`gdb`. Run the
  challenge on a normal bare-metal desktop if it crashes.
- This is a **showcase**, not a competitive challenge: the checker source, dumper, and
  writeup are included. For a real event, publish only the packed challenge and the
  writeup, and keep `src/` and `solve/` private.
- The writeup deliberately stops at the whitebox during static analysis and pivots to
  dynamic extraction; it does not rely on the whitebox being public.
