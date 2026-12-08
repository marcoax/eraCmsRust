use laravel::config::Section;
use laravel::validation::PasswordRule;

/// The lowest minimum length an installation may ask for.
const MIN_LENGTH_FLOOR: usize = 10;

#[derive(Clone, Section)]
pub(crate) struct PasswordPolicy {
    #[env("ERACMS_PASSWORD_MIN_LENGTH", default = MIN_LENGTH_FLOOR)]
    pub min_length: usize,
}

impl PasswordPolicy {
    /// The Password Policy as the framework's `password` rule: registered once, used without local options.
    pub fn rule(&self) -> PasswordRule {
        PasswordRule::min(self.min_length.max(MIN_LENGTH_FLOOR))
            .letters()
            .mixed_case()
            .numbers()
            .symbols()
    }
}
