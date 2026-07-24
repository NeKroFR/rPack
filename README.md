# rPack

rPack is a Linux x86-64 ELF packer written in Rust.

## Features

- **Compression**: LZ4 compression of the input binary.
- **Encryption**: AES-128-CBC encryption of the compressed payload with a random IV.
- **Whitebox key transport**: the AES key is encrypted with a lattice-based whitebox
  (a Rust port of [BVWhiteBox](https://github.com/quarkslab/BVWhiteBox)).
- **Integrity**: keyed BLAKE3 MACs for the payload plus an unkeyed self-hash for
  accidental-corruption detection.
- **Runtime execution**: the packed stub decrypts the payload in memory, stages it in a
  sealed memfd when possible (or an unlinked O_TMPFILE/named temp file on hosts that forbid
  executable memfds), and executes it with the original arguments and environment.
- **Optional anti-analysis**: anti-VM and anti-debug checks are opt-in with `--anti-vm`.

## Building

Requirements: Linux x86-64, Rust/Cargo, a C compiler (`cc`), and `strip` (optional).
Build from the repository root:

```sh
cargo build --release --locked
```

The packer is at `target/release/rpack`.

If `strip` is unavailable the stub is embedded unstripped. The build does not require
Python: the whitebox crate uses `ndarray` directly.

## Usage

```sh
./target/release/rpack [--anti-vm] [--quiet] <input_binary> <output_packed_binary>
```

- `<input_binary>`: a 64-bit x86-64 ELF executable or PIE.
- `<output_packed_binary>`: where to write the packed executable.
- `--anti-vm`: enable anti-VM/anti-debug checks in the generated runtime (off by default).
- `--quiet`: suppress progress output.

Example:

```sh
./target/release/rpack /bin/ls ls.packed
./ls.packed -la
```

## Format

The output is the stub executable followed by:

1. AES-128-CBC ciphertext of the compressed payload (IV + padded ciphertext)
2. bincode-serialized whitebox ciphertext `a1`
3. bincode-serialized whitebox ciphertext `a2`
4. bincode-serialized whitebox decryption data
5. five little-endian `u64` sizes
6. four BLAKE3 values (original MAC, compressed MAC, AES-key hash, sizes MAC)
7. a 16-byte footer (`RPACK001`, version, flags, reserved)
8. a final BLAKE3 self-hash over everything above

All multi-byte fields are little-endian. The format version is currently `2`.

## Security model and limitations

- The whitebox is a *public decryption* construction: anyone who has a packed binary can
  run its decryptor. It raises the cost of extracting the payload, but it is not a
  cryptographic guarantee of confidentiality. Do not treat packed binaries as secret.
- The memfd staging path keeps the decrypted payload off disk. The fallback staging path
  (used when executable memfds are unavailable) briefly writes the plaintext as an unlinked
  file in an executable directory, so it is recoverable from the filesystem by an analyst
  with sufficient privileges. If the OS permanently denies unlinking the staging file
  (for example an LSM or filesystem policy), empty `.rpack-*` files may remain; the payload
  plaintext is never written in that case.
- The final self-hash detects accidental corruption. It is unkeyed and can be recomputed
  by anyone who modifies the file. The payload MACs are keyed with a key derived from the
  AES key; they prevent payload substitution without that key, but that key is recoverable
  from the packed file by design.
- Only Linux x86-64 (`ELFCLASS64`, `EM_X86_64`, `ET_EXEC`/`ET_DYN`) is supported.
- The stub needs read access to its own executable (`/proc/self/exe`) and Linux `/proc`.
  It prefers executable memfds; if `memfd_create` is unavailable or denied, it stages the
  payload as an unlinked file in an executable directory (the packed binary's directory,
  the current directory, `$TMPDIR`, or `/dev/shm`). Execute-only installs (`0111`) are not
  supported.
- The packed program runs with the same arguments, environment, working directory,
  standard streams, and exit status as the original. Its `argv[0]` is preserved.
- A small packed binary is roughly 10.8 MB larger than the original because the whitebox
  lookup tables are embedded; large or highly compressible inputs can produce a packed file
  smaller than the original. Packing is not streamed; inputs up to 2 GiB are accepted and use
  memory proportional to their size.

## Tests

```sh
cargo test --release --locked
./tests/integration.sh
```

The integration test packs a probe program, checks that arguments and environment are
preserved, verifies the exit status, rejects non-ELF and already-packed inputs, and
repeats packing to catch intermittent key-generation failures.
