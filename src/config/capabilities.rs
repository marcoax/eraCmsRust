use laravel::config::Section;

/// The functions of the site an installation can switch off, as eraCms PHP `config/eraCms/capabilities.php`.
#[derive(Clone, Section)]
pub(crate) struct Capabilities {
    #[env("ERACMS_STORE_ENABLED", default = false)]
    pub store: bool,
}

#[cfg(test)]
mod tests {
    use laravel::config::Env;

    use super::*;

    #[test]
    fn the_store_is_off_until_the_variable_turns_it_on() {
        let store = |env: Env| Capabilities::from_env(&env).store;

        assert!(!store(Env::default()));
        assert!(store(Env::from_iter([("ERACMS_STORE_ENABLED", "true")])));
    }
}
