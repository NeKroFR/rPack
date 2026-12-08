const pptxgen = require("pptxgenjs");

const pres = new pptxgen();
pres.layout = "LAYOUT_WIDE";
pres.author = "NeKroFR";
pres.title = "rPack — An ELF Packer and the Cost of Hiding Code";
pres.subject = "Conference talk";

const BG = "0B0E11";
const PANEL = "12171C";
const PANEL2 = "171D23";
const TXT = "E8E6E3";
const MUTED = "8A9199";
const DIM = "5A626B";
const LIME = "C8F169";
const RUST = "E07A5F";
const BLUE = "7FB4E8";
const BORDER = "2A3138";
const HFONT = "Cambria";
const BFONT = "Calibri";
const CFONT = "Courier New";

function base(n, section) {
  const s = pres.addSlide();
  s.background = { color: BG };
  if (section) {
    s.addText(section.toUpperCase(), {
      x: 0.65, y: 0.28, w: 8, h: 0.25, fontFace: CFONT, fontSize: 9,
      color: LIME, charSpacing: 1.5, isTextBox: true, margin: 0,
    });
  }
  s.addText("rPack  ·  NeKroFR", {
    x: 0.65, y: 7.12, w: 6, h: 0.22, fontFace: CFONT, fontSize: 8.5,
    color: DIM, isTextBox: true, margin: 0,
  });
  s.addText(String(n).padStart(2, "0"), {
    x: 12.0, y: 7.06, w: 0.65, h: 0.28, fontFace: CFONT, fontSize: 9,
    color: MUTED, align: "right", isTextBox: true, margin: 0,
  });
  return s;
}

function title(s, value, sub) {
  s.addText(value, {
    x: 0.65, y: 0.65, w: 11.9, h: 0.8, fontFace: HFONT, fontSize: 35,
    bold: true, color: TXT, isTextBox: true, margin: 0,
  });
  if (sub) {
    s.addText(sub, {
      x: 0.67, y: 1.38, w: 11.7, h: 0.35, fontFace: BFONT, fontSize: 14,
      italic: true, color: MUTED, isTextBox: true, margin: 0,
    });
  }
}

function text(s, value, x, y, w, h, opts = {}) {
  s.addText(value, {
    x, y, w, h, fontFace: opts.font || BFONT, fontSize: opts.size || 14,
    color: opts.color || TXT, bold: !!opts.bold, italic: !!opts.italic,
    align: opts.align || "left", valign: opts.valign || "top",
    isTextBox: true, margin: 0,
  });
}

function panel(s, x, y, w, h, fill = PANEL) {
  s.addShape(pres.ShapeType.rect, {
    x, y, w, h, fill: { color: fill }, line: { color: BORDER, width: 1 },
  });
}

function code(s, value, x, y, w, h, size = 11.5) {
  s.addShape(pres.ShapeType.rect, { x, y, w, h, fill: { color: "07090B" }, line: { color: BORDER, width: 1 } });
  s.addText(value, {
    x: x + 0.2, y: y + 0.15, w: w - 0.4, h: h - 0.3,
    fontFace: CFONT, fontSize: size, color: TXT, isTextBox: true, margin: 0, valign: "top",
  });
}

function bullets(s, items, x, y, w, h, size = 14) {
  s.addText(items.map((item) => ({ text: item, options: { bullet: true, breakLine: true } })), {
    x, y, w, h, fontFace: BFONT, fontSize: size, color: TXT,
    isTextBox: true, margin: 0, paraSpaceAfter: 7, valign: "top",
  });
}

function label(s, value, x, y, w, color = MUTED) {
  s.addText(value.toUpperCase(), {
    x, y, w, h: 0.22, fontFace: CFONT, fontSize: 8.5, color,
    charSpacing: 1.2, isTextBox: true, margin: 0,
  });
}

function divider(n, kicker, headingValue, blurb) {
  const s = base(n, "");
  s.addText(kicker, {
    x: 0.65, y: 1.25, w: 7, h: 0.3, fontFace: CFONT, fontSize: 12,
    color: LIME, charSpacing: 2, isTextBox: true, margin: 0,
  });
  s.addText(headingValue, {
    x: 0.6, y: 1.75, w: 11.8, h: 1.1, fontFace: HFONT, fontSize: 56,
    bold: true, color: TXT, isTextBox: true, margin: 0,
  });
  s.addText(blurb, {
    x: 0.65, y: 3.15, w: 8.6, h: 0.8, fontFace: BFONT, fontSize: 20,
    color: MUTED, isTextBox: true, margin: 0,
  });
  s.addText("01", {
    x: 10.55, y: 4.4, w: 2.2, h: 1.8, fontFace: CFONT, fontSize: 100,
    color: "1A2128", bold: true, align: "right", isTextBox: true, margin: 0,
  });
  return s;
}

function arrow(s, x, y, w, color = LIME) {
  s.addShape(pres.ShapeType.line, {
    x, y, w, h: 0, line: { color, width: 2, endArrowType: "triangle" },
  });
}

// 1 — title
{
  const s = base(1, "");
  s.addText("\\x7fELF", {
    x: 8.7, y: 1.0, w: 4.0, h: 0.8, fontFace: CFONT, fontSize: 40,
    color: "1A2128", align: "right", isTextBox: true, margin: 0,
  });
  s.addText("rPack", { x: 0.65, y: 1.75, w: 8, h: 1.3, fontFace: HFONT, fontSize: 74, bold: true, color: TXT, isTextBox: true, margin: 0 });
  s.addText("An ELF packer, and the cost of hiding code", { x: 0.7, y: 3.1, w: 10.5, h: 0.6, fontFace: BFONT, fontSize: 24, color: LIME, isTextBox: true, margin: 0 });
  s.addText("Linux x86-64  ·  Rust  ·  whitebox key transport  ·  LZ4  ·  AES-128-CBC", { x: 0.7, y: 4.0, w: 11.5, h: 0.3, fontFace: CFONT, fontSize: 11, color: MUTED, isTextBox: true, margin: 0 });
  s.addText("NeKroFR  ·  2026", { x: 0.7, y: 5.7, w: 6, h: 0.3, fontFace: CFONT, fontSize: 11, color: MUTED, isTextBox: true, margin: 0 });
  s.addText("packer / CTF / reversing", { x: 8.8, y: 5.7, w: 3.9, h: 0.3, fontFace: CFONT, fontSize: 10, color: DIM, align: "right", isTextBox: true, margin: 0 });
}

// 2 — agenda
{
  const s = base(2, "agenda");
  title(s, "What this talk is", "A packer, the file it produces, and what happens when you attack it");
  const items = [
    ["01", "The packer", "what rPack builds, and the design choices behind it", "03–08"],
    ["02", "The file", "stub, trailer, whitebox, payload crypto", "09–11"],
    ["03", "The runtime", "staging, anti-analysis, and the process image", "12–14"],
    ["04", "The case study", "a CTF that walks the layers, static then dynamic", "15–21"],
  ];
  items.forEach(([n, h, body, pages], i) => {
    const y = 1.95 + i * 1.05;
    text(s, n, 0.68, y, 0.7, 0.35, { font: CFONT, size: 12, color: LIME });
    text(s, h, 1.5, y - 0.05, 3.6, 0.4, { font: HFONT, size: 22, bold: true });
    text(s, body, 5.2, y, 5.8, 0.4, { size: 14, color: MUTED });
    text(s, pages, 11.6, y, 0.9, 0.3, { font: CFONT, size: 10, color: DIM, align: "right" });
    if (i < items.length - 1) {
      s.addShape(pres.ShapeType.line, { x: 0.65, y: y + 0.72, w: 11.95, h: 0, line: { color: BORDER, width: 0.75 } });
    }
  });
}

// 3 — divider packer
divider(3, "01 / the packer", "What rPack is", "A behavior-preserving ELF packer with layers you can reason about.");

// 4 — pipeline
{
  const s = base(4, "01 / the packer");
  title(s, "What it does", "Pack, append, reconstruct, execute");
  const boxes = [
    ["input ELF", 0.65, 2.0, 2.35, LIME],
    ["rpack", 3.35, 2.0, 2.1, RUST],
    ["stub + payload", 5.85, 2.0, 2.8, LIME],
    ["packed file", 9.0, 2.0, 3.0, BLUE],
  ];
  boxes.forEach(([label2, x, y, w, color]) => {
    panel(s, x, y, w, 1.0);
    text(s, label2, x + 0.18, y + 0.33, w - 0.36, 0.35, { font: CFONT, size: 12, color });
  });
  arrow(s, 3.0, 2.5, 0.3);
  arrow(s, 5.5, 2.5, 0.3);
  arrow(s, 8.68, 2.5, 0.28);
  label(s, "build time", 0.65, 3.2, 6, MUTED);
  text(s, "The loader sees a static-pie stub. The payload is appended data, described by a trailer at the end of the file.", 0.65, 3.55, 11.9, 0.7, { size: 15 });
  code(s, "$ cargo build --release --locked\n$ ./target/release/rpack input.bin output.packed\n$ ./output.packed --help", 0.65, 4.45, 6.0, 1.35, 11);
  panel(s, 7.15, 4.45, 5.45, 1.35, PANEL2);
  text(s, "The packer never rewrites program headers. It appends a self-describing payload and lets the stub reconstruct the original program.", 7.4, 4.68, 4.95, 0.95, { size: 13, color: MUTED });
}

// 5 — architecture
{
  const s = base(5, "01 / the packer");
  title(s, "Five crates, one job", "Keep the crypto, the runtime, and the format independent");
  panel(s, 0.65, 1.95, 2.35, 1.0);
  text(s, "rpack", 0.85, 2.12, 1.9, 0.3, { font: CFONT, size: 13, color: RUST });
  text(s, "packer + writer", 0.85, 2.5, 1.9, 0.3, { size: 11.5, color: MUTED });
  panel(s, 3.35, 1.95, 2.35, 1.0);
  text(s, "stub", 3.55, 2.12, 1.9, 0.3, { font: CFONT, size: 13, color: LIME });
  text(s, "self-reading runtime", 3.55, 2.5, 1.9, 0.3, { size: 11.5, color: MUTED });
  panel(s, 0.65, 3.55, 5.05, 0.95);
  text(s, "SHARED CRATES", 0.85, 3.72, 2.5, 0.22, { font: CFONT, size: 8.5, color: MUTED });
  text(s, "aes  ·  whitebox  ·  checksum", 0.85, 4.02, 4.6, 0.3, { font: CFONT, size: 13, color: BLUE });
  s.addShape(pres.ShapeType.line, { x: 1.82, y: 2.95, w: 0, h: 0.55, line: { color: LIME, width: 1.5, endArrowType: "triangle" } });
  s.addShape(pres.ShapeType.line, { x: 4.52, y: 2.95, w: 0, h: 0.55, line: { color: LIME, width: 1.5, endArrowType: "triangle" } });
  panel(s, 6.2, 1.95, 5.6, 2.55, PANEL2);
  text(s, "Why split them", 6.45, 2.18, 3.4, 0.3, { font: CFONT, size: 10, color: LIME });
  text(s, "The packer and stub share the format and crypto crates, so the wire layout cannot drift. Each layer is testable in isolation.", 6.45, 2.55, 5.1, 1.55, { size: 13.5 });
  text(s, "The stub is a separate release build: static-pie, stripped, with its own C bait binary.", 0.65, 5.0, 11.9, 0.5, { size: 14, color: MUTED });
}

// 6 — file format
{
  const s = base(6, "02 / the file");
  title(s, "The packed file", "Read it backwards: sizes, hashes, footer");
  const segments = [
    ["stub", 0.65, 2.0, 1.55, MUTED],
    ["encrypted", 2.2, 2.0, 1.15, BLUE],
    ["a1", 3.35, 2.0, 0.65, BLUE],
    ["a2", 4.0, 2.0, 0.65, BLUE],
    ["whitebox", 4.65, 2.0, 4.9, LIME],
    ["sizes", 9.55, 2.0, 0.75, RUST],
    ["hashes", 10.3, 2.0, 0.95, RUST],
    ["footer", 11.25, 2.0, 0.75, RUST],
    ["hash", 12.0, 2.0, 0.55, RUST],
  ];
  segments.forEach(([label2, x, y, w, color]) => {
    panel(s, x, y, w, 0.95);
    text(s, label2, x, y + 0.31, w, 0.28, { font: CFONT, size: 10.5, color, align: "center" });
  });
  text(s, "10,849,169 bytes  ·  the whitebox is 8,681,541 of them  ·  schematic, not to scale", 0.65, 3.12, 11.9, 0.3, { font: CFONT, size: 10, color: MUTED });
  const rows = [
    ["footer", "magic RPACK001 · version 2 · flags · reserved"],
    ["hashes", "original MAC · compressed MAC · key hash · sizes MAC"],
    ["sizes", "encrypted · a1 · a2 · whitebox · decompressed"],
    ["whitebox", "a1 + a2 + 512×32×32 lookup tables"],
    ["payload", "AES-128-CBC( LZ4( original ELF ) )"],
  ];
  rows.forEach(([k, v], i) => {
    const y = 3.65 + i * 0.55;
    text(s, k, 0.65, y, 1.55, 0.3, { font: CFONT, size: 10.5, color: LIME });
    text(s, v, 2.35, y, 10.2, 0.3, { size: 13.5, color: TXT });
    if (i < rows.length - 1) s.addShape(pres.ShapeType.line, { x: 0.65, y: y + 0.43, w: 11.9, h: 0, line: { color: BORDER, width: 0.5 } });
  });
}

// 7 — design decisions
{
  const s = base(7, "01 / the packer");
  title(s, "Four design decisions", "Each one buys something and gives something up");
  const rows = [
    ["Append, don’t rewrite", "No ELF surgery; the loader only sees the stub.", "The payload is visible as trailing data."],
    ["Static-pie stub", "No loader or libc dependency; cheap to ship.", "Larger output; /proc is required."],
    ["Whitebox key transport", "Raises the cost of key extraction.", "The decryptor ships with the file."],
    ["Opt-in anti-analysis", "No false positives by default.", "Cloud/VM checks are best-effort."],
  ];
  text(s, "DECISION", 0.65, 1.72, 3.0, 0.25, { font: CFONT, size: 9, color: MUTED });
  text(s, "WHAT IT BUYS", 4.0, 1.72, 4.1, 0.25, { font: CFONT, size: 9, color: MUTED });
  text(s, "WHAT IT COSTS", 8.45, 1.72, 4.1, 0.25, { font: CFONT, size: 9, color: MUTED });
  s.addShape(pres.ShapeType.line, { x: 0.65, y: 2.02, w: 11.9, h: 0, line: { color: BORDER, width: 0.75 } });
  rows.forEach(([a, b, c], i) => {
    const y = 2.18 + i * 1.05;
    text(s, a, 0.65, y, 3.1, 0.55, { font: HFONT, size: 17, bold: true, color: TXT });
    text(s, b, 4.0, y, 4.15, 0.6, { size: 13, color: TXT });
    text(s, c, 8.45, y, 4.1, 0.6, { size: 13, color: RUST });
    if (i < rows.length - 1) s.addShape(pres.ShapeType.line, { x: 0.65, y: y + 0.8, w: 11.9, h: 0, line: { color: BORDER, width: 0.5 } });
  });
}

// 8 — divider file
divider(8, "02 / the file", "Six layers", "Each layer has a different failure mode — and a different bypass.");

// 9 — stub + trailer
{
  const s = base(9, "02 / the file");
  title(s, "Layer 1 — the stub and the trailer", "The loader sees almost nothing");
  code(s, "$ file challenge/rpack-challenge\nELF 64-bit LSB pie, x86-64, static-pie, stripped\n\n$ ./solve/01_inspect.py challenge/rpack-challenge\nmagic           : b'RPACK001' (ok=True)\nformat version  : 2\nflags           : 0x0001\nencrypted size  : 3184\nwhite size      : 8681541\ndecompressed    : 14472", 0.65, 1.9, 6.5, 2.65, 10.5);
  bullets(s, [
    "The stub reads /proc/self/exe; the payload is appended data.",
    "Sizes and hashes are little-endian at the end of the file.",
    "flags=0x0001 means the challenge has anti-analysis enabled.",
    "Nothing in the ELF program headers points at the payload.",
  ], 7.5, 1.95, 5.1, 3.3, 14);
  text(s, "The format is public and fully reversible. That is intentional.", 0.65, 5.75, 11.9, 0.45, { size: 14, color: MUTED, italic: true });
}

// 10 — whitebox wall
{
  const s = base(10, "02 / the file");
  title(s, "Layer 2 — the whitebox wall", "8.68 MB of tables, one missing key");
  text(s, "The trailer gives us the AES-key hash, the MACs, and the ciphertexts. It does not give us the key.", 0.65, 1.9, 6.1, 0.8, { size: 15 });
  text(s, "Recovering the key from the tables is the intended hard problem. We treat the whitebox as a black box and do not assume it leaks its secret. Static analysis stops here.", 0.65, 2.9, 6.1, 1.4, { size: 15 });
  panel(s, 7.1, 1.9, 5.55, 2.65, PANEL);
  text(s, "a1 + a2 + whitebox", 7.4, 2.15, 4.6, 0.3, { font: CFONT, size: 12 });
  s.addShape(pres.ShapeType.line, { x: 7.45, y: 2.75, w: 4.6, h: 0, line: { color: RUST, width: 1.5, dashType: "dash", endArrowType: "triangle" } });
  text(s, "?", 9.45, 2.4, 0.6, 0.5, { font: HFONT, size: 30, color: RUST, align: "center" });
  text(s, "AES key", 10.0, 2.52, 2, 0.3, { font: CFONT, size: 11, color: RUST });
  text(s, "key hash = a check, not a key", 7.4, 3.2, 4.8, 0.3, { size: 12.5, color: MUTED });
  text(s, "The program still has to run somewhere.", 0.65, 5.5, 11.9, 0.5, { font: HFONT, size: 24, italic: true, color: LIME });
}

// 11 — payload crypto
{
  const s = base(11, "02 / the file");
  title(s, "Layer 3 — payload crypto", "After the key: CBC, MACs, LZ4");
  const stages = [
    ["AES-128-CBC", "IV + ciphertext → compressed bytes", 0.65],
    ["BLAKE3 MACs", "sizes → compressed → original", 4.55],
    ["LZ4", "compressed → inner ELF", 8.45],
  ];
  stages.forEach(([h, body, x], i) => {
    panel(s, x, 1.95, 3.7, 1.55);
    text(s, h, x + 0.2, 2.17, 3.3, 0.3, { font: CFONT, size: 12.5, color: LIME });
    text(s, body, x + 0.2, 2.58, 3.3, 0.7, { size: 13.5 });
    if (i < 2) arrow(s, x + 3.75, 2.72, 0.3);
  });
  code(s, "sizes MAC ok\ncompressed MAC ok (3163 bytes)\noriginal MAC ok\nwrote inner.elf (14472 bytes)", 0.65, 4.0, 6.4, 1.55, 11.5);
  text(s, "The MAC key is derived from the recovered payload key. This detects tampering and size forgery; it is not an independent secrecy boundary.", 7.35, 4.05, 5.2, 1.4, { size: 14, color: MUTED });
}

// 12 — divider runtime
divider(12, "03 / the runtime", "The process image", "Staging, checks, and the bare fact that the plaintext must exist.");

// 13 — staging
{
  const s = base(13, "03 / the runtime");
  title(s, "Layer 4 — staging and exec", "Prefer a memfd; fall back to unlinked files");
  panel(s, 0.65, 1.95, 2.2, 1.15);
  text(s, "decrypt", 0.85, 2.15, 1.9, 0.3, { font: CFONT, size: 12, color: BLUE });
  text(s, "payload in memory", 0.85, 2.52, 1.8, 0.4, { size: 11.5, color: MUTED });
  panel(s, 3.35, 1.95, 4.35, 1.15);
  text(s, "stage", 3.55, 2.15, 3.9, 0.3, { font: CFONT, size: 12, color: LIME });
  text(s, "memfd (preferred)  ·  O_TMPFILE  ·  named+unlink", 3.55, 2.52, 3.95, 0.4, { size: 11.5, color: MUTED });
  panel(s, 8.25, 1.95, 3.0, 1.15);
  text(s, "exec", 8.45, 2.15, 2.6, 0.3, { font: CFONT, size: 12, color: LIME });
  text(s, "fexecve / execveat", 8.45, 2.52, 2.6, 0.4, { size: 11.5, color: MUTED });
  arrow(s, 2.9, 2.52, 0.35);
  arrow(s, 7.78, 2.52, 0.4);
  text(s, "The memfd path keeps plaintext off disk. If executable memfds are denied, the stub stages an unlinked O_TMPFILE or named-first-then-unlinked file in an exec-capable directory.", 0.65, 3.5, 11.9, 0.8, { size: 14 });
  code(s, "memfd_create(MFD_EXEC | MFD_CLOEXEC)\n  → write → F_ADD_SEALS\n  → fexecve(fd, argv, envp)\n\nfallback: O_TMPFILE / named+unlink → /proc/self/fd", 0.65, 4.55, 6.5, 1.55, 11);
  text(s, "The stub never rewrites argv or the environment; the payload sees the original arguments and envp.", 7.4, 4.65, 5.1, 0.9, { size: 14, color: MUTED });
}

// 14 — anti-analysis
{
  const s = base(14, "03 / the runtime");
  title(s, "Layer 5 — anti-analysis", "Opt-in, weighted, and deliberately imperfect");
  const rows = [
    ["TracerPid", "3.0", "strace / gdb / ptrace"],
    ["hypervisor flag", "1.5", "/proc/cpuinfo"],
    ["CPUID hypervisor", "1.5", "leaf 1, ECX bit 31"],
    ["virtio / VM files", "1.0", "/sys, /dev"],
    ["physical NIC MAC", "1.0", "52:54:00 and friends"],
    ["disk / partitions", "1.0", "vda / xvda"],
  ];
  text(s, "SIGNAL", 0.65, 1.75, 3.5, 0.25, { font: CFONT, size: 9, color: MUTED });
  text(s, "WEIGHT", 4.55, 1.75, 1.2, 0.25, { font: CFONT, size: 9, color: MUTED });
  text(s, "SOURCE", 6.0, 1.75, 3.5, 0.25, { font: CFONT, size: 9, color: MUTED });
  s.addShape(pres.ShapeType.line, { x: 0.65, y: 2.05, w: 8.2, h: 0, line: { color: BORDER, width: 0.75 } });
  rows.forEach(([a, b, c], i) => {
    const y = 2.2 + i * 0.62;
    text(s, a, 0.65, y, 3.5, 0.3, { font: CFONT, size: 11, color: TXT });
    text(s, b, 4.55, y, 1.0, 0.3, { font: CFONT, size: 11, color: RUST });
    text(s, c, 6.0, y, 3.0, 0.3, { size: 12.5, color: MUTED });
    if (i < rows.length - 1) s.addShape(pres.ShapeType.line, { x: 0.65, y: y + 0.48, w: 8.2, h: 0, line: { color: BORDER, width: 0.4 } });
  });
  panel(s, 9.3, 1.9, 3.35, 2.25, PANEL2);
  text(s, "threshold 3.0", 9.55, 2.12, 2.9, 0.3, { font: CFONT, size: 12, color: LIME });
  text(s, "bare metal: 0.0 → runs\ncloud VM: 3.0 → bait", 9.55, 2.55, 2.9, 0.9, { font: CFONT, size: 11 });
  text(s, "Best-effort, not a cryptographic control. The challenge is anti-VM on purpose.", 9.3, 4.45, 3.4, 1.2, { size: 12.5, color: MUTED });
}

// 15 — divider case study
divider(15, "04 / the case study", "A CTF in six layers", "Static map, whitebox wall, dynamic door, inner checker.");

// 16 — static route
{
  const s = base(16, "04 / the case study");
  title(s, "Static route", "The parser is a subtraction chain");
  code(s, `sizes_start = len(d) - 32 - 16 - 4*32 - 5*8
enc, a1, a2, white, dec = struct.unpack(
    "<5Q", d[sizes_start:sizes_start + 40]
)
white_start = sizes_start - white
a2_start = white_start - a2
a1_start = a2_start - a1
enc_start = a1_start - enc`, 0.65, 1.9, 5.9, 2.7, 10.5);
  code(s, `file size       10849169
stub/prefix       0 .. 2155904
encrypted   2155904 .. 2159088  (3184)
a1          2159088 .. 2163250  (4162)
a2          2163250 .. 2167412  (4162)
whitebox    2167412 .. 10848953 (8681541)
sizes      10848953 .. 10848993 (40)
hashes     10848993 .. 10849121 (128)
footer     10849121 .. 10849137 (16)
self-hash  10849137 .. 10849169 (32)`, 6.8, 1.9, 5.85, 2.7, 9.5);
  text(s, "The trailer is a map, not the key. The whitebox tables are the only hard static target.", 0.65, 4.95, 11.9, 0.5, { size: 14 });
  text(s, "Static analysis ends at the wall. The next move is not a better disassembler; it is a change of strategy.", 0.65, 5.6, 11.9, 0.6, { font: HFONT, size: 20, italic: true, color: LIME });
}

// 17 — dynamic route
{
  const s = base(17, "04 / the case study");
  title(s, "Dynamic route", "Anti-debug catches tracers; it does not catch /proc");
  code(s, "$ ./solve/02_antidebug.sh\n--- SIGSEGV {si_addr=NULL} ---\n+++ killed by SIGSEGV +++\nexit=139\n\n$ python3 solve/03_dump.py challenge/rpack-challenge inner.elf\npid=20268\n/proc/20268/exe -> /memfd:rpack-challenge (deleted)\nfds -> ['0', '1', '2']\nmap -> ... /memfd:rpack-challenge (deleted)\ndumped inner.elf", 0.65, 1.9, 7.4, 2.7, 10.0);
  text(s, "TracerPid has weight 3.0: any ptrace tool hits the threshold and runs the bait binary.", 8.4, 1.95, 4.3, 1.0, { size: 13.5 });
  text(s, "A normal launch plus /proc/<pid>/exe uses no ptrace. The running image is readable even though the memfd fd is sealed and CLOEXEC.", 8.4, 3.1, 4.3, 1.5, { size: 13.5, color: LIME });
  text(s, "The payload must be executable on this machine. That is the structural limit.", 0.65, 5.75, 11.9, 0.6, { font: HFONT, size: 20, italic: true, color: MUTED });
}

// 18 — inner checker
{
  const s = base(18, "04 / the case study");
  title(s, "Inner checker", "Disassembly to reconstructed code");
  code(s, `1193: cmp   rax,0x1a        ; strlen == 26
11e4: add   ecx,0x7         ; i * 7
11f7: xor   edx,ecx         ; key[i%4] ^ (i*7)
11f9: xor   dl,[r8+rsi]     ; ^ encoded[i]
11fd: cmp   dl,[rbx+rax]    ; == input[i]

/* reconstructed */
int check(char *s) {
  if (strlen(s) != 26) return 0;
  for (size_t i = 0; i < 26; i++) {
    unsigned char d = enc[i] ^ key[i % 4]
                    ^ (unsigned char)(i * 7);
    if ((unsigned char)s[i] != d) return 0;
  }
  return 1;
}`, 0.65, 1.9, 7.3, 3.5, 9.8);
  panel(s, 8.2, 1.9, 4.45, 3.5, PANEL2);
  text(s, "FLAG", 8.45, 2.12, 2, 0.25, { font: CFONT, size: 9, color: RUST });
  text(s, "flag{rP4ck_l4y3rs_4r3_fun}", 8.45, 2.5, 4.0, 0.7, { font: CFONT, size: 14, color: LIME });
  text(s, "$ ./challenge/rpack-challenge\nflag> flag{...}\ncorrect", 8.45, 3.7, 3.9, 0.8, { font: CFONT, size: 10, color: TXT });
  text(s, "No plaintext flag in the packed file or the dumped ELF.", 0.65, 5.7, 11.9, 0.4, { size: 14, color: MUTED });
}

// 19 — solver
{
  const s = base(19, "04 / the case study");
  title(s, "Solver", "The inverse is five lines");
  code(s, `enc = [
 0x3c,0x78,0x58,0xee,0x3d,0x42,0x4d,0x99,
 0x01,0x47,0x2e,0xbd,0x3a,0x31,0x66,0x87,
 0x59,0x3b,0x7d,0x6b,0xe5,0xdf,0xcb,0x48,
 0x9c,0xc1,
]
key = [0x5a,0x13,0x37,0x9c]

flag = bytes(
    b ^ key[i % 4] ^ ((i * 7) & 0xff)
    for i, b in enumerate(enc)
)
print(flag.decode())`, 0.65, 1.9, 7.0, 3.4, 10.5);
  panel(s, 7.95, 1.9, 4.7, 3.4, PANEL2);
  text(s, "OUTPUT", 8.2, 2.12, 2, 0.25, { font: CFONT, size: 9, color: LIME });
  text(s, "flag{rP4ck_l4y3rs_4r3_fun}", 8.2, 2.55, 4.2, 0.7, { font: CFONT, size: 14, color: LIME });
  text(s, "verified by the packed challenge:", 8.2, 3.5, 4.2, 0.3, { size: 11.5, color: MUTED });
  text(s, "flag> correct", 8.2, 3.9, 4.2, 0.4, { font: CFONT, size: 12, color: TXT });
  text(s, "All captures: ctf/analysis/", 8.2, 4.55, 4.2, 0.3, { font: CFONT, size: 9, color: DIM });
}

// 20 — lessons// 19 — lessons / threat model
{
  const s = base(20, "05 / lessons");
  title(s, "What rPack actually protects", "Obfuscation is a cost function, not a confidentiality boundary");
  panel(s, 0.65, 1.95, 5.85, 3.9, PANEL2);
  text(s, "IT DOES", 0.95, 2.18, 3, 0.3, { font: CFONT, size: 10, color: LIME });
  bullets(s, [
    "Raise the cost of casual reverse engineering.",
    "Preserve argv/env/exit behavior for real binaries.",
    "Detect corruption and payload substitution.",
    "Make key extraction slower than reading a key file.",
  ], 0.95, 2.58, 5.2, 2.9, 14);
  panel(s, 6.85, 1.95, 5.8, 3.9, PANEL2);
  text(s, "IT DOES NOT", 7.15, 2.18, 3, 0.3, { font: CFONT, size: 10, color: RUST });
  bullets(s, [
    "Hide the payload from the machine executing it.",
    "Provide confidentiality against the recipient.",
    "Resist a patched stub or a memory dump.",
    "Guarantee security on a hostile host.",
  ], 7.15, 2.58, 5.1, 2.9, 14);
  text(s, "Real secrecy or tamper-proofing needs a server-side execution model or a TEE with attestation.", 0.65, 6.15, 11.9, 0.5, { size: 15, color: MUTED });
}

// 20 — demo / Q&A
{
  const s = base(21, "");
  s.addText("Demo", { x: 0.65, y: 1.15, w: 6, h: 0.3, fontFace: CFONT, fontSize: 12, color: LIME, charSpacing: 2, isTextBox: true, margin: 0 });
  s.addText("Questions", { x: 0.6, y: 1.65, w: 10, h: 0.9, fontFace: HFONT, fontSize: 56, bold: true, color: TXT, isTextBox: true, margin: 0 });
  code(s, "$ make inspect\n$ make antidebug     # expected 139\n$ make dump\n$ make disasm\n$ make flag\n$ make demo", 0.65, 3.0, 6.2, 1.9, 11);
  text(s, "github.com/NeKroFR/rPack", 7.3, 3.05, 5.2, 0.4, { font: CFONT, size: 13, color: LIME });
  text(s, "ctf/README.md  ·  writeup.md  ·  slides/rpack-conference.pdf", 7.3, 3.55, 5.2, 0.4, { font: CFONT, size: 9.5, color: MUTED });
  text(s, "Thanks.", 7.3, 4.8, 3, 0.5, { font: HFONT, size: 24, italic: true, color: MUTED });
  text(s, "flag{rP4ck_l4y3rs_4r3_fun}", 0.65, 6.2, 7, 0.35, { font: CFONT, size: 11, color: DIM });
}

pres.writeFile({ fileName: "rpack-conference.pptx" }).then(() => console.log("wrote"));
