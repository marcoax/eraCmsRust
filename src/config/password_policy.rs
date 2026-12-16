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
    pub fn required_length(&self) -> usize {
        self.min_length.max(MIN_LENGTH_FLOOR)
    }

    pub fn rule(&self) -> PasswordRule {
        PasswordRule::min(self.required_length())
            .letters()
            .mixed_case()
            .numbers()
            .symbols()
    }
}
