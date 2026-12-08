# Captured analysis

These are real outputs from the committed `challenge/rpack-challenge`
(SHA-256 `1961162fdda07af5a0d8598fcedd6dc6ebacc216beea231134a5192a587700f9`),
captured on 2026-12-08.

| File | Stage |
|---|---|
| `01_inspect.txt` | trailer, hashes, section offsets |
| `02_extract.txt` | extracted blob types, first bytes, hashes |
| `03_strings.txt` | no plaintext flag in packed/encrypted data |
| `04_antidebug.txt` | TracerPid/bait under `strace` |
| `05_dump.txt` | `/proc/<pid>/exe` dump |
| `06_disasm.txt` | dumped checker `.text` |
| `07_flag.txt` | solver output + challenge verification |
| `checker_reconstructed.c` | the check loop rewritten from disassembly |

Raw extracted blobs live in `raw/` and are intentionally gitignored (the
whitebox alone is 8.68 MB).
