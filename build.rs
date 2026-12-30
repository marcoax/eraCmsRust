use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

fn main() {
    // Switching worktrees can leave older catalog timestamps in a shared Cargo build directory.
    println!("cargo::rerun-if-env-changed=PWD");
    println!("cargo::rerun-if-changed=database/migrations");
    println!("cargo::rerun-if-changed=database/schema");
    println!("cargo::rerun-if-changed=resources/js/i18n");
    println!("cargo::rustc-env=RUSTC_VERSION={}", rustc_version());
    println!("cargo::rerun-if-changed=lang");
    write_admin_catalogs();
}

/// Embeds every `resources/js/i18n/<code>/admin.json`, so that adding one needs no change to the code.
fn write_admin_catalogs() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR"));
    let mut catalogs: Vec<(String, PathBuf)> = fs::read_dir(root.join("resources/js/i18n"))
        .expect("the Label catalogs")
        .map(|entry| entry.expect("a readable entry").path())
        .filter_map(|directory| {
            let code = directory.file_name()?.to_str()?.to_owned();
            let catalog = directory.join("admin.json");
            catalog.is_file().then_some((code, catalog))
        })
        .collect();
    catalogs.sort();

    let entries: String = catalogs
        .iter()
        .map(|(code, path)| format!("({code:?}, include_str!({path:?})),\n"))
        .collect();
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    write_message_fallbacks(&root, &out, &catalogs);
    fs::write(out.join("admin_catalogs.rs"), format!("&[\n{entries}]\n")).expect("OUT_DIR is writable");
}

/// Laravel normally tries the parent language before English. Supply the English keys as
/// lower-priority regional messages so that only explicit regional translations override them.
fn write_message_fallbacks(root: &Path, out: &Path, catalogs: &[(String, PathBuf)]) {
    // Debug servers keep reading embedded files from disk while another checkout builds.
    let mut checkout = DefaultHasher::new();
    root.hash(&mut checkout);
    let directory = out.join(format!("admin_message_fallbacks_{:x}", checkout.finish()));
    if directory.exists() {
        fs::remove_dir_all(&directory).expect("clear the previous build's fallbacks");
    }
    fs::create_dir(&directory).expect("OUT_DIR is writable");
    for (code, _) in catalogs {
        let Some((parent, _)) = code.split_once('-') else {
            continue;
        };
        let path = root.join("lang").join(format!("{parent}.json"));
        if !path.is_file() {
            continue;
        }
        let mut messages: serde_json::Map<String, serde_json::Value> =
            serde_json::from_slice(&fs::read(path).expect("readable server messages")).expect("valid server messages");
        for (english, translation) in &mut messages {
            *translation = english.clone().into();
        }
        fs::write(
            directory.join(format!("{code}.json")),
            serde_json::to_vec(&messages).unwrap(),
        )
        .expect("write English fallbacks");
    }
    fs::write(
        out.join("admin_message_fallbacks.rs"),
        format!("laravel::embed!({directory:?})"),
    )
    .expect("OUT_DIR is writable");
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
