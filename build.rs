use std::env;
use std::process::Command;

fn main() {
    println!("cargo::rerun-if-changed=database/migrations");
    println!("cargo::rerun-if-changed=database/schema");
    println!("cargo::rustc-env=RUSTC_VERSION={}", rustc_version());
}

/// The number in `rustc 1.99.0 (hash date)`, for the compiler building the application.
fn rustc_version() -> String {
    let rustc = env::var_os("RUSTC").expect("cargo sets RUSTC for build scripts");
    let output = Command::new(rustc).arg("--version").output().expect("rustc runs");
    let version = String::from_utf8(output.stdout).expect("rustc prints UTF-8");

    version
        .split_whitespace()
        .nth(1)
        .expect("rustc prints its version")
        .to_owned()
}
