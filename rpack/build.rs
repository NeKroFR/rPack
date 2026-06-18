use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn rerun(path: PathBuf) {
    println!("cargo:rerun-if-changed={}", path.display());
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let target = env::var("TARGET").unwrap();

    for path in ["src/main.rs", "src/BIGMONKE.c", "build.rs", "Cargo.toml"] {
        rerun(manifest_dir.join("..").join("stub").join(path));
    }
    for path in [
        "Cargo.toml",
        "aes/Cargo.toml",
        "aes/src",
        "whitebox/Cargo.toml",
        "whitebox/src",
        "checksum/Cargo.toml",
        "checksum/src",
    ] {
        rerun(manifest_dir.join("..").join(path));
    }
    rerun(manifest_dir.join("..").join("Cargo.lock"));
    println!("cargo:rerun-if-env-changed=RUSTFLAGS");
    println!("cargo:rerun-if-env-changed=CC");

    // Build the stub in an isolated target directory. Sharing the outer cargo
    // target directory deadlocks: the outer cargo holds its build lock while
    // this build script runs, and the nested cargo waits for the same lock.
    let stub_manifest = manifest_dir.join("../stub/Cargo.toml");
    let stub_target_dir = out_dir.join("stub-target");
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());

    let mut cmd = Command::new(&cargo);
    cmd.args([
        "build",
        "--release",
        "--manifest-path",
        stub_manifest.to_str().unwrap(),
        "--target-dir",
        stub_target_dir.to_str().unwrap(),
        // Always pass an explicit target. Without it, RUSTFLAGS such as
        // +crt-static are applied to host proc-macros and break the build.
        "--target",
        &target,
    ]);

    // Cargo passes CARGO_ENCODED_RUSTFLAGS to build scripts and it takes
    // precedence over RUSTFLAGS. Merge it back into RUSTFLAGS so the flags we
    // add below actually apply.
    let mut rustflags = env::var("RUSTFLAGS").unwrap_or_default();
    if let Ok(encoded) = env::var("CARGO_ENCODED_RUSTFLAGS") {
        for flag in encoded.split('\u{1f}') {
            if flag.is_empty() {
                continue;
            }
            if !rustflags.is_empty() {
                rustflags.push(' ');
            }
            rustflags.push_str(flag);
        }
    }
    if !rustflags.is_empty() {
        rustflags.push(' ');
    }
    rustflags.push_str("-C target-feature=+crt-static");
    cmd.env_remove("CARGO_ENCODED_RUSTFLAGS");
    cmd.env("RUSTFLAGS", rustflags);

    // Profile settings must go through Cargo, not RUSTFLAGS: a `-C lto` in
    // RUSTFLAGS conflicts with Cargo's `-C embed-bitcode=no`.
    cmd.env("CARGO_PROFILE_RELEASE_LTO", "true");
    cmd.env("CARGO_PROFILE_RELEASE_CODEGEN_UNITS", "1");
    cmd.env("CARGO_PROFILE_RELEASE_DEBUG", "0");

    let status = cmd.status().expect("failed to run cargo for the stub");
    if !status.success() {
        panic!("failed to build the stub");
    }

    let stub_path = stub_target_dir.join(&target).join("release/stub");
    let output = out_dir.join("stub.bin");
    fs::copy(&stub_path, &output)
        .unwrap_or_else(|e| panic!("failed to copy {}: {e}", stub_path.display()));

    // Strip when available, but do not make the build depend on binutils.
    let stripped = Command::new("strip")
        .arg(&output)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
        || Command::new("llvm-strip")
            .arg(&output)
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
    if !stripped {
        println!("cargo:warning=strip not found; embedding an unstripped stub");
    }
}
