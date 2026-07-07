use std::env;
use std::path::PathBuf;
use std::process::Command;

fn build(extra: &[&str], out: &PathBuf, source: &PathBuf) -> bool {
    let cc = env::var("CC").unwrap_or_else(|_| "cc".to_string());
    let (program, arguments): (String, Vec<String>) = if std::path::Path::new(&cc).exists() {
        (cc, Vec::new())
    } else {
        let mut parts = cc.split_whitespace();
        let program = parts.next().unwrap_or("cc").to_string();
        (program, parts.map(str::to_string).collect())
    };
    let mut cmd = Command::new(program);
    // Put our default before user flags so CC="-O0" can override it.
    cmd.args(["-O2"])
        .args(arguments)
        .args(extra)
        .arg("-o")
        .arg(out)
        .arg(source);
    match cmd.status() {
        Ok(status) => status.success(),
        Err(_) => false,
    }
}

fn main() {
    println!("cargo:rerun-if-changed=src/BIGMONKE.c");
    println!("cargo:rerun-if-env-changed=CC");

    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("BIGMONKE");
    let source = manifest.join("src/BIGMONKE.c");

    // Prefer a static bait binary so it works without the host loader.
    if !build(&["-static"], &out, &source) && !build(&[], &out, &source) {
        panic!("failed to compile src/BIGMONKE.c");
    }
}
