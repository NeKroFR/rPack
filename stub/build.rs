use std::env;
use std::path::PathBuf;
use std::process::Command;

fn split_cc(cc: &str) -> (String, Vec<String>) {
    if std::path::Path::new(cc).exists() {
        return (cc.to_string(), Vec::new());
    }
    // Support a compiler path containing spaces followed by arguments.
    for (index, _) in cc.match_indices(char::is_whitespace).rev() {
        let prefix = &cc[..index];
        if std::path::Path::new(prefix).exists() {
            return (
                prefix.to_string(),
                cc[prefix.len()..]
                    .split_whitespace()
                    .map(str::to_string)
                    .collect(),
            );
        }
    }
    let mut parts = cc.split_whitespace();
    let program = parts.next().unwrap_or("cc").to_string();
    (program, parts.map(str::to_string).collect())
}

fn build(extra: &[&str], out: &PathBuf, source: &PathBuf) -> bool {
    let cc = env::var("CC").unwrap_or_else(|_| "cc".to_string());
    let (program, arguments) = split_cc(&cc);
    let mut cmd = Command::new(program);
    cmd.args(&arguments);
    if !arguments.iter().any(|argument| argument.starts_with("-O")) {
        cmd.arg("-O2");
    }
    cmd.args(extra).arg("-o").arg(out).arg(source);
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
