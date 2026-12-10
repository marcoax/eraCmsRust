use laravel::config::filesystems::{Filesystems, LocalDisk};
use laravel::config::{self, Env};

/// The disk every Attached Media is written to, served publicly under `/media` as in eraCms PHP.
pub const MEDIA_DISK: &str = "media";

#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);

    filesystems.add_disk(MEDIA_DISK, LocalDisk::new("storage/app/media").mount("/media").public());

    filesystems
}
