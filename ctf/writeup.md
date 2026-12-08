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
$ file challenge/rpack-challenge
challenge/rpack-challenge: ELF 64-bit LSB pie executable, x86-64,
version 1 (SYSV), static-pie linked, ... stripped

$ readelf -h challenge/rpack-challenge
  Type:                              DYN (Position-Independent Executable)
  Machine:                           Advanced Micro Devices X86-64
  Entry point address:               0x104280
  Start of program headers:          64
  Start of section headers:          2153792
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

The last 256 bytes show the size table, the four hashes, the `RPACK001` footer,
and the final self-hash:

```console
$ xxd -s -256 challenge/rpack-challenge
...
00a58ab1: a21e 6e18 e509 cea3 700c 0000 0000 0000  ..n.....p.......
00a58ac1: 4210 0000 0000 0000 4210 0000 0000 0000  B.......B.......
00a58ad1: 4578 8400 0000 0000 8838 0000 0000 0000  Ex.......8.......
...
00a58b61: 5250 4143 4b30 3031 0200 0100 0000 0000  RPACK001........
00a58b71: 2f50 a033 f88d bce7 439d 0483 3bc6 2d36  /P.3....C...;.-6
00a58b81: 34ec 03e0 6ed3 8b46 5e13 c621 ff1c 5d35  4...n..F..!...]5
```

### 1.2 Trailer

`solve/01_inspect.py` parses the trailer without touching the crypto. It reads the
last 32 bytes as the self-hash, the 16 bytes before that as the footer, then a 40-byte
size table and four hashes:

```python
sizes_start = len(data) - 32 - 16 - 4*32 - 5*8
enc, a1, a2, white, decompressed = struct.unpack(
    "<5Q", data[sizes_start:sizes_start + 40]
)
white_start = sizes_start - white
a2_start = white_start - a2
a1_start = a2_start - a1
enc_start = a1_start - enc
```

That subtraction chain is the whole parser. Stage 01 also extracts the raw blobs with
`--extract analysis/raw`:

```console
$ ./solve/01_inspect.py challenge/rpack-challenge --extract analysis/raw
flags           : 0x0001
white size      : 8681541
decompressed    : 14472
payload starts  : 2155904

SECTION OFFSETS (file offsets)
stub/prefix           0 .. 2155904    (2155904 bytes)
encrypted       2155904 .. 2159088    (3184 bytes)
a1              2159088 .. 2163250    (4162 bytes)
a2              2163250 .. 2167412    (4162 bytes)
whitebox        2167412 .. 10848953   (8681541 bytes)
sizes          10848953 .. 10848993    (40 bytes)
hashes         10848993 .. 10849121   (128 bytes)
footer         10849121 .. 10849137    (16 bytes)
self-hash      10849137 .. 10849169    (32 bytes)
wrote analysis/raw/encrypted.bin
wrote analysis/raw/a1.bin
wrote analysis/raw/a2.bin
wrote analysis/raw/whitebox.bin
```

The extracted blobs are not ELF files; they are raw structs. The encrypted section is
high-entropy, and `a1` starts with a little-endian length/field header:

```console
$ file analysis/raw/*.bin
analysis/raw/a1.bin:        data
analysis/raw/a2.bin:        data
analysis/raw/encrypted.bin: data
analysis/raw/whitebox.bin:  data

$ xxd -l 32 analysis/raw/encrypted.bin
00000000: 2371 d05e f285 64aa d16f a9b0 3088 8645  #q.^..d..o..0..E
00000010: ad33 af03 8cce 30c2 a70f 5774 a4d4 9714  .3....0...Wt....
```

Every capture is checked in under `analysis/`:

| File | Contents |
|---|---|
| `analysis/00_elf.txt` | `file`/`readelf` on the stub |
| `analysis/01_trailer_hex.txt` | last 256 bytes |
| `analysis/01_inspect.txt` | trailer + offsets + extracted blobs |
| `analysis/02_extract.txt` | `file`, `xxd`, `sha256sum` of the blobs |
| `analysis/03_strings.txt` | no plaintext flag in packed/encrypted data |
| `analysis/04_antidebug.txt` | real `strace` bait output |
| `analysis/05_dump.txt` | real `/proc/<pid>/exe` dump |
| `analysis/06_disasm.txt` | full `.text` disassembly |
| `analysis/07_inner_elf.txt` | `file`/`readelf` on the dump |
| `analysis/08_flag.txt` | solver output + challenge verification |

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
stub checks `TracerPid` in `/proc/self/status` before decrypting. Stage 02 wraps the demo:

```console
$ ./solve/02_antidebug.sh
./solve/02_antidebug.sh: line 8: 13873 Done                    echo 'flag{x}'
     13874 Segmentation fault      (core dumped) | strace -qq -o /tmp/rpack-antidebug.strace ./challenge/rpack-challenge
exit=139 (expected 139: bait after TracerPid detection)
mprotect(0x4a5000, 20480, PROT_READ)    = 0
prctl(PR_SET_DUMPABLE, SUID_DUMP_DISABLE) = 0
fstat(1, 0x7ffcdd393f50)                = 0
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
pid=20268
/proc/20268/exe -> /memfd:rpack-challenge (deleted)
fds -> ['0', '1', '2']
map -> 5e6cbd515000-5e6cbd516000 r--p ... /memfd:rpack-challenge (deleted)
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

Stage 04 prints the `.text` section. There is no `<main>` symbol, but the length check
at `0x1193` and the compare loop at `0x11c6` are visible. The full 180-instruction
capture is in `analysis/06_disasm.txt`:

```console
$ ./solve/04_disasm.sh inner.elf
...
1193: cmp    rax,0x1a              ; strlen(input) == 26
...
11c6: xor    ecx,ecx
11c8: xor    eax,eax
11e4: add    ecx,0x7               ; i * 7
11e7: cmp    rax,0x1a              ; loop bound
11f7: xor    edx,ecx               ; key[i % 4] ^ (i * 7)
11f9: xor    dl,BYTE PTR [r8+rsi*1] ; ^ encoded[i]
11fd: cmp    dl,BYTE PTR [rbx+rax*1] ; == input[i]
```

The loop is simple enough to rewrite from the disassembly. The reconstructed shape is
in `analysis/checker_reconstructed.c`:

```c
static const unsigned char enc[26] = {
    0x3c, 0x78, 0x58, 0xee, 0x3d, 0x42, 0x4d, 0x99, 0x01, 0x47, 0x2e, 0xbd,
    0x3a, 0x31, 0x66, 0x87, 0x59, 0x3b, 0x7d, 0x6b, 0xe5, 0xdf, 0xcb, 0x48,
    0x9c, 0xc1,
};
static const unsigned char key[4] = {0x5a, 0x13, 0x37, 0x9c};

int check(const char *candidate) {
    if (strlen(candidate) != sizeof(enc)) {
        return 0;
    }
    for (size_t i = 0; i < sizeof(enc); i++) {
        unsigned char decoded =
            enc[i] ^ key[i % 4] ^ (unsigned char)(i * 7);
        if ((unsigned char)candidate[i] != decoded) {
            return 0;
        }
    }
    return 1;
}
```

The solver is the inverse. `solve/05_solve.py` is the whole thing:

```python
enc = [
 0x3c,0x78,0x58,0xee,0x3d,0x42,0x4d,0x99,0x01,0x47,0x2e,0xbd,
 0x3a,0x31,0x66,0x87,0x59,0x3b,0x7d,0x6b,0xe5,0xdf,0xcb,0x48,0x9c,0xc1,
]
key = [0x5a,0x13,0x37,0x9c]
flag = bytes(
    b ^ key[i % 4] ^ ((i * 7) & 0xff)
    for i, b in enumerate(enc)
)
print(flag.decode())
```

```console
$ python3 solve/05_solve.py
flag{rP4ck_l4y3rs_4r3_fun}

$ echo 'flag{rP4ck_l4y3rs_4r3_fun}' | ./challenge/rpack-challenge
flag> correct
```

## 4. Reproducing it

```console
$ make inspect
$ make antidebug        # expected 139
$ make dump
$ make disasm
$ make flag
$ make analysis
$ make demo
```

`make demo` prints the trailer headline, runs the challenge successfully, dumps
`/tmp/rpack-inner.elf`, runs the inner checker, and prints the flag.

---

## 5. Takeaways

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
