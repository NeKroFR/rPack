const pptxgen = require("pptxgenjs");

const pres = new pptxgen();
pres.layout = "LAYOUT_WIDE";
pres.author = "NeKroFR";
pres.title = "Reversing rPack";
pres.subject = "Static wall, dynamic door";

const BG = "F4F4F1";
const INK = "171717";
const MUTED = "6B6B6B";
const RULE = "C9C7C0";
const PANEL = "E9E8E2";
const ACCENT = "8C1D18";
const GREEN = "35524A";
const CODEBG = "1C1C1C";
const CODEFG = "E8E6DF";
const HFONT = "Cambria";
const BFONT = "Calibri";
const CFONT = "Courier New";

function base(n, section) {
  const s = pres.addSlide();
  s.background = { color: BG };
  s.addText(section.toUpperCase(), {
    x: 0.65, y: 0.3, w: 8, h: 0.25, fontFace: CFONT, fontSize: 9,
    color: ACCENT, charSpacing: 1.5, isTextBox: true, margin: 0,
  });
  s.addText(String(n).padStart(2, "0"), {
    x: 12.05, y: 7.05, w: 0.65, h: 0.25, fontFace: CFONT, fontSize: 9,
    color: MUTED, align: "right", isTextBox: true, margin: 0,
  });
  return s;
}

function title(s, value, sub) {
  s.addText(value, {
    x: 0.65, y: 0.62, w: 11.7, h: 0.8, fontFace: HFONT, fontSize: 34,
    bold: true, color: INK, isTextBox: true, margin: 0,
  });
  if (sub) {
    s.addText(sub, {
      x: 0.67, y: 1.35, w: 11.5, h: 0.35, fontFace: BFONT, fontSize: 14,
      italic: true, color: MUTED, isTextBox: true, margin: 0,
    });
  }
}

function text(s, value, x, y, w, h, opts = {}) {
  s.addText(value, {
    x, y, w, h,
    fontFace: opts.font || BFONT,
    fontSize: opts.size || 14,
    color: opts.color || INK,
    bold: !!opts.bold, italic: !!opts.italic,
    align: opts.align || "left", valign: opts.valign || "top",
    isTextBox: true, margin: 0,
  });
}

function code(s, value, x, y, w, h, size = 11.5) {
  s.addShape(pres.ShapeType.rect, { x, y, w, h, fill: { color: CODEBG }, line: { color: CODEBG } });
  s.addText(value, {
    x: x + 0.18, y: y + 0.14, w: w - 0.36, h: h - 0.28,
    fontFace: CFONT, fontSize: size, color: CODEFG, isTextBox: true, margin: 0,
    valign: "top",
  });
}

function block(s, x, y, w, h, fill = PANEL, line = RULE) {
  s.addShape(pres.ShapeType.rect, { x, y, w, h, fill: { color: fill }, line: { color: line, width: 0.75 } });
}

function rule(s, x, y, w) {
  s.addShape(pres.ShapeType.line, { x, y, w, h: 0, line: { color: RULE, width: 0.75 } });
}

function bullets(s, items, x, y, w, h, size = 14) {
  s.addText(items.map((item) => ({ text: item, options: { bullet: true, breakLine: true } })), {
    x, y, w, h, fontFace: BFONT, fontSize: size, color: INK,
    isTextBox: true, margin: 0, paraSpaceAfter: 7,
  });
}

// 1 — title
{
  const s = base(1, "rPack CTF");
  text(s, "Reversing", 0.7, 1.55, 8, 0.6, { font: HFONT, size: 28, color: MUTED, italic: true });
  text(s, "rPack", 0.65, 2.05, 9, 1.2, { font: HFONT, size: 72, bold: true });
  text(s, "A static wall, then a dynamic door", 0.7, 3.35, 10, 0.5, {
    font: BFONT, size: 20, color: GREEN,
  });
  code(s, "$ ./challenge/rpack-challenge\nflag> flag{...}\ncorrect", 0.7, 4.35, 7.4, 1.35, 12);
  text(s, "rPack CTF  ·  NeKroFR", 0.7, 6.55, 6, 0.3, { font: CFONT, size: 10, color: MUTED });
  text(s, "static  →  wall  →  dynamic  →  checker", 8.55, 6.52, 4.15, 0.3, {
    font: CFONT, size: 9, color: MUTED, align: "right",
  });
}

// 2 — route
{
  const s = base(2, "01 / route");
  title(s, "Five stages, one wall", "Static map first, then abandon the whitebox");
  const steps = [
    ["01", "inspect", "trailer + hashes"],
    ["02", "anti-debug", "TracerPid -> bait"],
    ["03", "dump", "/proc/<pid>/exe"],
    ["04", "disasm", "stripped checker"],
    ["05", "flag", "XOR decode"],
  ];
  steps.forEach(([n, label, sub], i) => {
    const x = 0.65 + i * 2.52;
    block(s, x, 1.95, 2.3, 1.0, PANEL);
    text(s, n, x + 0.18, 2.08, 0.5, 0.25, { font: CFONT, size: 9, color: ACCENT });
    text(s, label, x + 0.55, 2.05, 1.55, 0.3, { font: BFONT, size: 14, bold: true });
    text(s, sub, x + 0.18, 2.42, 1.95, 0.3, { font: CFONT, size: 8.5, color: MUTED });
    if (i < steps.length - 1) {
      s.addShape(pres.ShapeType.line, {
        x: x + 2.34, y: 2.45, w: 0.14, h: 0, line: { color: ACCENT, width: 1, endArrowType: "triangle" },
      });
    }
  });
  text(s, "static map", 0.65, 3.45, 3.2, 0.3, { font: CFONT, size: 10, color: MUTED });
  text(s, "whitebox wall", 4.5, 3.45, 3.2, 0.3, { font: CFONT, size: 10, color: ACCENT });
  text(s, "dynamic route", 8.4, 3.45, 3.2, 0.3, { font: CFONT, size: 10, color: MUTED });
  code(s, `10,849,169 bytes  ·  flags 0x0001
8,681,541-byte whitebox
14,472-byte inner ELF
139 = bait after TracerPid`, 0.65, 4.05, 7.2, 1.7, 11);
  text(s, "The whitebox is the only stage that is not a parsing exercise. We do not attack it; we change lanes.", 8.15, 4.15, 4.55, 1.3, { size: 14, color: MUTED, italic: true });
}

// 2 — artifact
{
  const s = base(3, "02 / the artifact");
  title(s, "One stub, one appended payload", "No ELF surgery: the file is the stub plus data");
  text(s, "The packed file is a static-pie ELF. The loader only sees the stub; the payload begins after it and is described by a trailer at the end of the file.", 0.65, 1.85, 6.2, 1.0, { size: 15 });
  block(s, 7.1, 1.85, 5.55, 1.0, PANEL);
  text(s, "LOAD segments end here", 7.3, 2.05, 3.5, 0.25, { font: CFONT, size: 10, color: MUTED });
  text(s, "stub  ·  encrypted  ·  a1  ·  a2  ·  whitebox  ·  trailer", 7.3, 2.35, 5.1, 0.3, { font: CFONT, size: 10.5, color: INK });
  code(s, "$ file challenge/rpack-challenge\nELF 64-bit LSB pie executable, x86-64, static-pie linked\n\n$ ls -l challenge/rpack-challenge\n-rwxr-xr-x 1 user user 10849169 ...", 0.65, 3.2, 6.2, 1.65, 11.5);
  text(s, "The checker prompt appears before any payload bytes are visible in the file, so the stub must already reconstruct it at runtime.", 0.65, 5.55, 6.2, 0.8, { size: 14, color: MUTED, italic: true });
}

// 3 — static intro
{
  const s = base(4, "03 / static");
  title(s, "First pass: strings and symbols", "Everything before the whitebox is visible");
  bullets(s, [
    "The binary is stripped; checker strings sit inside the encrypted payload.",
    "\"strings\" finds the prompt only after the stub has unpacked, not in the file.",
    "The ELF headers end before the payload; the appended region is data.",
    "The last bytes describe sizes, hashes, and a format version.",
  ], 0.65, 1.85, 6.3, 3.5, 15);
  code(s, "$ strings challenge/rpack-challenge | grep -i 'flag{'\nno plaintext flag\n\n$ readelf -l challenge/rpack-challenge | head\nType  Offset ...\nLOAD  0x000000 ...", 7.2, 1.85, 5.45, 2.6, 11);
  text(s, "Static analysis can map the container. It cannot see the inner program yet.", 0.65, 5.95, 11.9, 0.4, { size: 14, color: MUTED });
}

// 4 — trailer
{
  const s = base(5, "04 / static");
  title(s, "The trailer, read backwards", "The format is deliberately simple");
  const fields = [
    ["magic", "8", "RPACK001"],
    ["version", "2", "u16 = 2"],
    ["flags", "2", "0x0001 = anti-analysis"],
    ["encrypted", "3,184", "AES-128-CBC"],
    ["a1 / a2", "4,162 each", "NTRU ciphertexts"],
    ["whitebox", "8,681,541", "lookup tables"],
    ["inner ELF", "14,472", "after LZ4"],
  ];
  fields.forEach(([name, size, note], i) => {
    const y = 1.75 + i * 0.62;
    text(s, name, 0.65, y, 1.55, 0.3, { font: CFONT, size: 11, color: MUTED });
    text(s, size, 2.25, y, 1.25, 0.3, { font: CFONT, size: 11, color: ACCENT });
    text(s, note, 3.55, y, 4.1, 0.3, { size: 12.5, color: INK });
    if (i < fields.length - 1) rule(s, 0.65, y + 0.48, 7.4);
  });
  code(s, "$ ./solve/01_inspect.py challenge/rpack-challenge\nflags           : 0x0001\nwhite size      : 8681541\ndecompressed    : 14472\nfinal self-hash : 2f50a033...\npayload starts  : 2155904", 8.2, 1.75, 4.45, 2.35, 9.5);
  text(s, "Layout, sizes, and hashes are public. The AES key is not.", 8.2, 4.9, 4.4, 0.5, { size: 14, color: GREEN, italic: true });
}

// 5 — wall
{
  const s = base(6, "05 / static");
  title(s, "The whitebox wall", "8.68 MB of tables, one missing key");
  text(s, "The trailer gives us the AES-key hash, the MACs, and the ciphertexts. It does not give us the key.", 0.65, 1.85, 6.1, 0.9, { size: 15 });
  text(s, "Recovering that key from the whitebox tables is the intended hard problem. We treat the whitebox as a black box and do not assume it leaks its secret. Static analysis stops here.", 0.65, 2.95, 6.1, 1.6, { size: 15 });
  block(s, 7.05, 1.85, 5.6, 2.7, PANEL);
  text(s, "a1 + a2 + whitebox", 7.35, 2.1, 4.5, 0.3, { font: CFONT, size: 12, color: INK });
  s.addShape(pres.ShapeType.line, { x: 7.4, y: 2.7, w: 4.7, h: 0, line: { color: ACCENT, width: 1.5, dashType: "dash", endArrowType: "triangle" } });
  text(s, "?", 9.45, 2.35, 0.6, 0.5, { font: HFONT, size: 30, color: ACCENT, align: "center" });
  text(s, "AES key", 10.0, 2.48, 2.0, 0.3, { font: CFONT, size: 11, color: ACCENT });
  text(s, "The key hash is a check, not a key.", 7.35, 3.05, 4.9, 0.3, { size: 12.5, color: MUTED });
  text(s, "Static analysis has a map, not the plaintext.", 7.35, 3.65, 4.9, 0.6, { size: 13, color: MUTED, italic: true });
  text(s, "The program still has to run somewhere.", 0.65, 5.55, 11.8, 0.5, { font: HFONT, size: 24, color: GREEN, italic: true });
}

// 6 — pivot
{
  const s = base(7, "06 / pivot");
  text(s, "Change the question", 0.7, 1.8, 10, 0.7, { font: HFONT, size: 40, bold: true });
  text(s, "Instead of inverting the whitebox, observe the program after it has already done the work.", 0.7, 2.7, 9.0, 1.2, { size: 20, color: MUTED });
  text(s, "The payload must be executable on this machine. The runtime is the next layer.", 0.7, 4.15, 9.5, 0.8, { size: 18, color: GREEN });
  text(s, "→ run it, do not trace it", 0.7, 5.35, 7, 0.4, { font: CFONT, size: 13, color: ACCENT });
}

// 7 — anti-debug
{
  const s = base(8, "07 / dynamic");
  title(s, "Anti-debug is the first obstacle", "ptrace is visible, normal execution is not");
  code(s, "$ echo 'flag{x}' | strace ./challenge/rpack-challenge\n...\n--- SIGSEGV {si_addr=NULL} ---\n+++ killed by SIGSEGV +++\n$ echo $?\n139", 0.65, 1.85, 6.3, 2.0, 11.5);
  text(s, "The stub reads TracerPid from /proc/self/status. A tracer adds weight 3.0, and the threshold is 3.0. It runs the bait binary before decrypting.", 7.2, 1.85, 5.45, 2.1, { size: 14.5 });
  text(s, "This catches strace, gdb, and most ptrace-based tooling. It does not catch a normal launch followed by a /proc read.", 7.2, 4.15, 5.45, 1.3, { size: 14.5, color: GREEN });
  text(s, "Anti-debug is a gate, not a wall.", 0.65, 5.55, 7, 0.4, { font: HFONT, size: 22, italic: true, color: MUTED });
}

// 8 — anti-vm
{
  const s = base(9, "08 / dynamic");
  title(s, "Anti-VM is environment-dependent", "Why the challenge belongs on bare metal");
  text(s, "The anti-analysis build checks several host signals. A VM or CI runner can cross the threshold even without a debugger.", 0.65, 1.85, 6.0, 0.9, { size: 15 });
  const checks = [
    ["hypervisor flag", "1.5"],
    ["CPUID hypervisor", "1.5"],
    ["virtio / vm files", "1.0"],
    ["physical NIC MAC", "1.0"],
    ["disk / partitions", "1.0"],
    ["TracerPid", "3.0"],
  ];
  checks.forEach(([name, weight], i) => {
    const y = 2.95 + i * 0.52;
    text(s, name, 0.65, y, 4.2, 0.3, { font: CFONT, size: 11, color: INK });
    text(s, weight, 4.9, y, 0.8, 0.3, { font: CFONT, size: 11, color: ACCENT, align: "right" });
    rule(s, 0.65, y + 0.4, 5.0);
  });
  code(s, "threshold: 3.0\n\nbare metal: 0.0  → runs\ncloud VM:   3.0  → bait", 7.1, 1.85, 5.5, 2.6, 12);
  text(s, "The same binary can behave differently on the analyst's own laptop and on a hosted runner. That is a deliberate tradeoff, not a bug.", 7.1, 4.75, 5.5, 1.3, { size: 14.5, color: MUTED });
}

// 9 — dynamic extraction
{
  const s = base(10, "09 / dynamic");
  title(s, "Run it, then read /proc", "No tracer, no anti-debug trip");
  code(s, "$ mkfifo /tmp/in\n$ ( sleep 30 > /tmp/in ) &\n$ ./challenge/rpack-challenge < /tmp/in &\n$ pid=$!\n$ readlink /proc/$pid/exe\n/memfd:rpack-challenge (deleted)\n$ cp /proc/$pid/exe inner.elf", 0.65, 1.85, 6.4, 2.95, 11.5);
  text(s, "The memfd is sealed and close-on-exec, so it is not in /proc/<pid>/fd. The running image is still reachable through /proc/<pid>/exe.", 7.3, 1.85, 5.3, 1.5, { size: 14.5 });
  text(s, "This bypasses anti-debug without patching a single check: no ptrace is used.", 7.3, 3.55, 5.3, 0.8, { size: 14.5, color: GREEN });
  text(s, "dump.py automates the same sequence.", 7.3, 4.6, 5.3, 0.4, { size: 13, color: MUTED, italic: true });
  text(s, "The runtime is the easiest layer to defeat because the plaintext must exist.", 0.65, 5.95, 11.9, 0.5, { size: 15, color: MUTED });
}

// 10 — inner checker
{
  const s = base(11, "10 / inner");
  title(s, "The inner checker", "A short compare loop and a position-dependent XOR");
  code(s, "enc = [0x3c,0x78,0x58,0xee, ...]\nkey = [0x5a,0x13,0x37,0x9c]\n\nflag = bytes(\n    b ^ key[i % 4] ^ ((i * 7) & 0xff)\n    for i, b in enumerate(enc)\n)", 0.65, 1.85, 6.4, 2.45, 12);
  bullets(s, [
    "objdump shows a byte-by-byte comparison.",
    "The stored array is XOR-encoded; no plaintext flag in the dumped ELF.",
    "The 4-byte key and position term are visible in the check loop.",
  ], 0.65, 5.0, 6.4, 1.5, 14);
  block(s, 7.4, 1.85, 5.25, 2.85, PANEL);
  text(s, "FLAG", 7.7, 2.1, 2, 0.25, { font: CFONT, size: 10, color: ACCENT });
  text(s, "flag{rP4ck_l4y3rs_4r3_fun}", 7.7, 2.55, 4.6, 0.8, { font: CFONT, size: 16, color: GREEN });
  text(s, "feed it back:", 7.7, 3.65, 3, 0.3, { size: 12, color: MUTED });
  text(s, "$ echo 'flag{...}' | ./challenge/rpack-challenge\nflag> correct", 7.7, 3.98, 4.6, 0.8, { font: CFONT, size: 10.5, color: INK });
}

// 11 — protections
{
  const s = base(12, "11 / protections");
  title(s, "What the runtime actually protects", "Each check costs something; none hides a running image");
  const rows = [
    ["anti-debug", "TracerPid + bait", "normal launch + /proc"],
    ["anti-VM", "hypervisor, CPUID, NIC, disk", "bare metal or spoofed host"],
    ["memfd", "sealed, CLOEXEC", "/proc/<pid>/exe"],
    ["integrity", "self-hash, keyed MACs", "dump after decryption"],
  ];
  text(s, "CHECK", 0.65, 1.75, 2.4, 0.25, { font: CFONT, size: 9, color: MUTED });
  text(s, "WHAT IT STOPS", 3.25, 1.75, 4.3, 0.25, { font: CFONT, size: 9, color: MUTED });
  text(s, "WHAT IT DOES NOT STOP", 8.35, 1.75, 4.3, 0.25, { font: CFONT, size: 9, color: MUTED });
  rule(s, 0.65, 2.05, 11.9);
  rows.forEach(([a, b, c], i) => {
    const y = 2.2 + i * 0.78;
    text(s, a, 0.65, y, 2.4, 0.3, { font: CFONT, size: 11, color: INK });
    text(s, b, 3.25, y, 4.8, 0.3, { size: 12.5, color: INK });
    text(s, c, 8.35, y, 4.3, 0.3, { size: 12.5, color: ACCENT });
    rule(s, 0.65, y + 0.58, 11.9);
  });
  text(s, "The conclusion is structural: a local payload must be executable, so the running image is reachable.", 0.65, 5.85, 11.9, 0.5, { size: 14, color: MUTED, italic: true });
}

// 11 — what each layer bought
{
  const s = base(13, "12 / accounting");
  title(s, "What each layer actually bought", "Cost, and the cheapest way around it");
  const rows = [
    ["stub + append", "hides the payload from the loader", "read /proc/<pid>/exe"],
    ["RPACK001 trailer", "public format, authenticated sizes", "parse it; no secret"],
    ["whitebox", "delays key recovery", "do not attack it statically"],
    ["CBC + MACs", "tamper/corruption detection", "dump the already-decrypted image"],
    ["anti-debug", "stops tracers", "launch normally, no ptrace"],
    ["anti-VM", "raises cost in cloud/VM", "run on bare metal"],
  ];
  text(s, "LAYER", 0.65, 1.75, 3.0, 0.25, { font: CFONT, size: 9, color: MUTED });
  text(s, "WHAT IT BUYS", 3.8, 1.75, 5.0, 0.25, { font: CFONT, size: 9, color: MUTED });
  text(s, "CHEAPEST BYPASS", 8.8, 1.75, 3.9, 0.25, { font: CFONT, size: 9, color: MUTED });
  rule(s, 0.65, 2.05, 12.1);
  rows.forEach(([a, b, c], i) => {
    const y = 2.2 + i * 0.7;
    text(s, a, 0.65, y, 3.0, 0.3, { font: CFONT, size: 10.5, color: INK });
    text(s, b, 3.8, y, 4.8, 0.3, { size: 12.5, color: INK });
    text(s, c, 8.8, y, 3.9, 0.3, { size: 12.5, color: ACCENT });
    rule(s, 0.65, y + 0.55, 12.1);
  });
}

// 13 — reproduce
{
  const s = base(14, "13 / reproduce");
  title(s, "Run it yourself", "Five stages, one make target");
  code(s, `$ make inspect
$ make antidebug   # expected 139
$ make dump
$ make disasm
$ make flag

$ make demo`, 0.65, 1.85, 6.4, 3.1, 12);
  text(s, "Stage 02 is expected to crash. That is the check working.", 7.35, 1.9, 5.2, 0.7, { size: 14 });
  text(s, "Stage 03 uses no ptrace, so it does not trip the check.", 7.35, 2.75, 5.2, 0.7, { size: 14 });
  text(s, "The final flag is printed by stage 05 and by the inner checker.", 7.35, 3.6, 5.2, 0.7, { size: 14 });
  text(s, "The challenge is anti-VM on purpose; use bare metal.", 7.35, 4.55, 5.2, 0.7, { size: 13, color: MUTED, italic: true });
}

// 14 — takeaways
{
  const s = base(15, "14 / takeaways");
  title(s, "The packer moves the problem", "It does not remove it");
  const items = [
    ["01", "The format is visible; only the whitebox is a hard static wall."],
    ["02", "Anti-debug stops tracers, not a normal launch."],
    ["03", "A decrypted payload must exist in the running process."],
    ["04", "Real secrecy/tamper-proofing needs a server or a TEE."],
  ];
  items.forEach(([n, body], i) => {
    const y = 1.95 + i * 1.0;
    text(s, n, 0.7, y, 0.6, 0.35, { font: CFONT, size: 12, color: ACCENT });
    text(s, body, 1.45, y - 0.05, 10.9, 0.7, { font: BFONT, size: 18 });
  });
  text(s, "flag{rP4ck_l4y3rs_4r3_fun}", 0.7, 6.45, 7.5, 0.4, { font: CFONT, size: 14, color: GREEN });
  text(s, "Thanks.", 10.8, 6.4, 1.8, 0.4, { font: HFONT, size: 18, italic: true, color: MUTED, align: "right" });
}

pres.writeFile({ fileName: "/tmp/opencode/rp-slides/rpack-reversing.pptx" }).then(() => console.log("wrote"));
