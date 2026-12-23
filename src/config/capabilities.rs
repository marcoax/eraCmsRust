use laravel::config::Section;

/// The functions of the site an installation can switch off, as eraCms PHP `config/eraCms/capabilities.php`.
#[derive(Clone, Section)]
pub(crate) struct Capabilities {
    #[env("ERACMS_STORE_ENABLED", default = true)]
    pub store: bool,
}
