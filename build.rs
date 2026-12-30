use std::path::PathBuf;
use std::process::Command;
use std::{env, fs};

fn main() {
    // Switching worktrees can leave older catalog timestamps in a shared Cargo build directory.
    println!("cargo::rerun-if-env-changed=PWD");
    println!("cargo::rerun-if-changed=database/migrations");
    println!("cargo::rerun-if-changed=database/schema");
    println!("cargo::rerun-if-changed=resources/js/i18n");
    println!("cargo::rustc-env=RUSTC_VERSION={}", rustc_version());
    write_catalogs("admin.json", "admin_catalogs.rs");
    write_catalogs("routes.json", "route_catalogs.rs");
    write_catalogs("website.json", "website_catalogs.rs");
}

/// Embeds every `resources/js/i18n/<code>/<file>`, so that adding one needs no change to the code.
fn write_catalogs(file: &str, output: &str) {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR"));
    let mut catalogs: Vec<(String, PathBuf)> = fs::read_dir(root.join("resources/js/i18n"))
        .expect("the Label catalogs")
        .map(|entry| entry.expect("a readable entry").path())
        .filter_map(|directory| {
            let code = directory.file_name()?.to_str()?.to_owned();
            let catalog = directory.join(file);
            catalog.is_file().then_some((code, catalog))
        })
        .collect();
    catalogs.sort();

    let entries: String = catalogs
        .iter()
        .map(|(code, path)| format!("({code:?}, include_str!({path:?})),\n"))
        .collect();
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    fs::write(out.join(output), format!("&[\n{entries}]\n")).expect("OUT_DIR is writable");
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
