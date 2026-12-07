# Reversing rPack: static wall, dynamic door

**Flag:** `flag{rP4ck_l4y3rs_4r3_fun}`

The challenge is `challenge/rpack-challenge`, packed with anti-analysis enabled. We
will first look at everything static analysis can reach, then hit the whitebox wall,
then pivot to dynamic extraction. Finally we reverse the inner checker.

The solve is split into five stages:

| Stage | Script | Purpose |
|---|---|---|
| 01 | `solve/01_inspect.py` | trailer, sizes, hashes, flags |
| 02 | `solve/02_antidebug.sh` | trigger the TracerPid bait |
| 03 | `solve/03_dump.py` | dump `/proc/<pid>/exe` without `ptrace` |
| 04 | `solve/04_disasm.sh` | inspect the stripped checker |
| 05 | `solve/05_solve.py` | decode the final flag |

> rPack is an obfuscator. The goal is to make each layer cost time, not to provide
> cryptographic secrecy against the machine that runs the payload.

---

## 0. First look

```console
$ file challenge/rpack-challenge
challenge/rpack-challenge: ELF 64-bit LSB pie executable, x86-64, version 1 (SYSV),
static-pie linked, ... stripped

$ ls -l challenge/rpack-challenge
-rwxr-xr-x 1 user user 10849169 ... challenge/rpack-challenge

$ ./challenge/rpack-challenge
flag> test
nope
```

It is a static-pie stub, much larger than the little checker it contains, and it asks
for a flag. `strings` does not find a `flag{...}`:

```console
$ strings challenge/rpack-challenge | grep -i 'flag{' || echo 'no plaintext flag'
no plaintext flag
```

The checker prompt and `nope` string come from inside the packed payload, so the
payload has already been reconstructed by the time we see them.

---

## 1. The static picture

### 1.1 Stub + appended data

```console
$ readelf -l challenge/rpack-challenge | sed -n '1,12p'
...
Type           Offset             VirtAddr           FileSiz ...
LOAD           0x0000000000000000 0x0000000000000000 0x1d...
...
```

The stub is a normal static-pie ELF. rPack does not add program headers for the
payload; it appends data after the last ELF byte and the stub reads its own file from
`/proc/self/exe`.

The last bytes are a self-hash, then a 16-byte footer:

```text
magic     8   "RPACK001"
version   2   u16 = 2
flags     2   u16 (bit 0 = anti-analysis)
reserved  4
```

### 1.2 Trailer

`solve/01_inspect.py` parses the trailer without touching the crypto:

```console
$ ./solve/01_inspect.py challenge/rpack-challenge
file size       : 10849169
magic           : b'RPACK001' (ok=True)
format version  : 2
flags           : 0x0001
encrypted size  : 3184
a1 size         : 4162
a2 size         : 4162
white size      : 8681541
decompressed    : 14472
original MAC    : 79b79607fb42c5e804fc0cffd850c745e7a2a58cfc29fdadb6ba2bd00d481cc4
compressed MAC  : c44198181b7f17d1d63343d64c69922cdd1559cd20def777122d6644450a012d
key hash        : 57c5136213d60c7edd1349c47ae042b44368fec9ca32e183b06289f809989933
sizes MAC       : 3adab2e260e4845e0ce8eac1c24ab33a914e9e29b702abb8baede5430a98b9c2
final self-hash : 2f50a033f88dbce7439d04833bc62d3634ec03e06ed38b465e13c621ff1c5d35
payload starts  : 2155904
```

`flags = 0x0001` confirms anti-analysis. Reading backwards:

```text
[ stub ][ encrypted payload ][ a1 ][ a2 ][ whitebox ][ sizes ][ 4 hashes ][ footer ][ hash ]
```

- The encrypted payload is 3184 bytes (AES-128-CBC: 16-byte IV + padded ciphertext).
- `a1` and `a2` are 4162-byte NTRU ciphertexts.
- The whitebox is **8,681,541 bytes** — the majority of the file.
- The inner ELF is 14,472 bytes after decompression.

### 1.3 The whitebox wall

The four hashes are the original payload MAC, compressed payload MAC, AES-key hash, and
sizes MAC. The sizes are authenticated with a keyed BLAKE3 MAC, and the AES key itself
is wrapped by the whitebox.

At this point static analysis has:

- the exact file layout;
- the ciphertexts and whitebox tables;
- the AES-key hash;
- the MAC scheme.

What it does **not** have is the AES key. Recovering that key from the whitebox tables
is the intended hard problem. We are not going to assume the whitebox leaks its key;
that would defeat the challenge. Static analysis ends here.

The useful observation is: the payload must eventually be decrypted and executed on
this machine. So instead of attacking the whitebox, run the program and observe the
runtime.

---

## 2. The dynamic pivot

### 2.1 Anti-debug is watching

The first dynamic tools we reach for are `strace` and `gdb`. Both use `ptrace`, and the
stub checks `TracerPid` in `/proc/self/status` before decrypting. Stage 02 wraps the
demo:

```console
$ ./solve/02_antidebug.sh
exit=139 (expected 139: bait after TracerPid detection)
mprotect(...) = 0
prctl(PR_SET_DUMPABLE, SUID_DUMP_DISABLE) = 0
fstat(1, ...) = 0
--- SIGSEGV {si_signo=SIGSEGV, si_code=SEGV_MAPERR, si_addr=NULL} ---
+++ killed by SIGSEGV +++
```

The same thing by hand:

```console
$ echo 'flag{x}' | strace ./challenge/rpack-challenge
...
--- SIGSEGV {si_signo=SIGSEGV, si_code=SEGV_MAPERR, si_addr=NULL} ---
+++ killed by SIGSEGV +++
$ echo $?
139
```

`strace` itself records the check:

```console
$ tail -6 strace.log
mprotect(...) = 0
prctl(PR_SET_DUMPABLE, SUID_DUMP_DISABLE) = 0
fstat(1, ...) = 0
--- SIGSEGV ... ---
```

So attaching a debugger/tracer is detected. The anti-analysis build also checks VM
signals (hypervisor CPUID/flags, physical NIC MAC prefixes, virtio, etc.), so it may
bait on cloud/CI/VM hosts even without a tracer. That is exactly why the challenge
should be run on a normal bare-metal desktop.

### 2.2 Do not use ptrace

The anti-debug check only sees a tracer. It does not stop us from starting the program
normally and reading the executable image of the running process.

```console
$ mkfifo /tmp/in
$ ( sleep 30 > /tmp/in ) &
$ ./challenge/rpack-challenge < /tmp/in &
$ pid=$!

$ readlink /proc/$pid/exe
/memfd:rpack-challenge (deleted)

$ cp /proc/$pid/exe /tmp/inner.elf
$ chmod +x /tmp/inner.elf
$ file /tmp/inner.elf
/tmp/inner.elf: ELF 64-bit LSB pie executable, x86-64, ... stripped
```

`solve/03_dump.py` automates this without using `ptrace`:

```console
$ python3 solve/03_dump.py challenge/rpack-challenge inner.elf
pid=40826
/proc/40826/exe -> /memfd:rpack-challenge (deleted)
dumped inner.elf
```

### 2.3 What the runtime protections do — and do not do

- **memfd sealing + `MFD_CLOEXEC`:** the payload fd is sealed and closed across
  `execve`, so it does not appear in `/proc/<pid>/fd`. That does not hide
  `/proc/<pid>/exe`, which is a handle to the running executable image.
- **Anti-debug (`TracerPid`):** catches `strace`/`gdb`, but not a normal launch plus
  `/proc` read.
- **Anti-VM:** raises the cost on cloud/VM analysis; run on bare metal and it does not
  trigger.
- **Self-hash + keyed MACs + sizes MAC:** catch file tampering and size forgery, but
  the runtime dump reads the already-decrypted image.
- **Static stub:** `LD_PRELOAD` hooks do not apply to the stub itself, but they are
  irrelevant to the `/proc/<pid>/exe` route.

The dynamic door is the same conclusion as before: the payload must be executable on
this machine, so the running image is reachable.

---

## 3. The inner checker

The dumped file is a stripped C checker. `strings` still finds no flag:

```console
$ strings inner.elf | grep -i 'flag{' || echo 'no plaintext flag'
no plaintext flag
```

Stage 04 prints the `.text` section. The checker is stripped, so there is no `<main>`
symbol; the compare loop is visible around `0x11e4`:

```console
$ ./solve/04_disasm.sh inner.elf
=== strings (no plaintext flag) ===
no plaintext flag

=== .text (first 180 instructions) ===
...
11e4: add    ecx,0x7
11e7: cmp    rax,0x1a
11f7: xor    edx,ecx
11f9: xor    dl,BYTE PTR [r8+rsi*1]
11fd: cmp    dl,BYTE PTR [rbx+rax*1]
...
```

The stored bytes are XOR-encoded with a 4-byte key and a position term `(i * 7) & 0xff`.

The decode is:

```python
enc = [
 0x3c,0x78,0x58,0xee,0x3d,0x42,0x4d,0x99,0x01,0x47,0x2e,0xbd,
 0x3a,0x31,0x66,0x87,0x59,0x3b,0x7d,0x6b,0xe5,0xdf,0xcb,0x48,0x9c,0xc1,
]
key = [0x5a,0x13,0x37,0x9c]
flag = bytes(b ^ key[i % 4] ^ ((i * 7) & 0xff) for i, b in enumerate(enc))
print(flag.decode())
```

```console
$ python3 solve/05_solve.py
flag{rP4ck_l4y3rs_4r3_fun}

$ echo 'flag{rP4ck_l4y3rs_4r3_fun}' | ./challenge/rpack-challenge
flag> correct
```

## 5. Reproducing it

```console
$ make inspect
$ make antidebug        # expected 139
$ make dump
$ make disasm
$ make flag
$ make demo
```

`make demo` prints the trailer headline, runs the challenge successfully, dumps
`/tmp/rpack-inner.elf`, runs the inner checker, and prints the flag.

---

## 4. Takeaways

- The static format is fully visible; only the whitebox key recovery is a hard wall.
- The whitebox is a delay/obfuscation layer. The writeup does not rely on it being
  public; it treats the key as unavailable and changes strategy.
- The anti-debug check is meaningful against tracers, but a normal launch plus
  `/proc/<pid>/exe` sidesteps it.
- Anti-VM is best-effort and environment-dependent; bare metal avoids it.
- The decrypted payload must exist in the running process. That is the fundamental
  limit of a local packer.
- Real confidentiality/tamper-proofing needs a different architecture (remote execution
  or a TEE with attestation), not another layer in the packer.
