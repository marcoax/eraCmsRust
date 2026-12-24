use laravel::config::Section;

/// The functions of the site an installation can switch off, as eraCms PHP `config/eraCms/capabilities.php`.
#[derive(Clone, Section)]
pub(crate) struct Capabilities {
    #[env("ERACMS_STORE_ENABLED", default = false)]
    pub store: bool,
    #[env("ERACMS_CONTACT_FORM", default = true)]
    pub contact_form: bool,
    #[env("ERACMS_NEWSLETTER", default = true)]
    pub newsletter: bool,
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

    #[test]
    fn the_contact_form_is_on_until_the_variable_turns_it_off() {
        let contact_form = |env: Env| Capabilities::from_env(&env).contact_form;

        assert!(contact_form(Env::default()));
        assert!(!contact_form(Env::from_iter([("ERACMS_CONTACT_FORM", "false")])));
    }

    #[test]
    fn the_newsletter_is_on_until_the_variable_turns_it_off() {
        let newsletter = |env: Env| Capabilities::from_env(&env).newsletter;

        assert!(newsletter(Env::default()));
        assert!(!newsletter(Env::from_iter([("ERACMS_NEWSLETTER", "false")])));
    }
}
