use super::Contact;

impl Contact {
    /// Name and surname, as eraCms PHP `ContactPresenter::fullName`.
    pub fn full_name(&self) -> String {
        [&self.name, &self.surname]
            .into_iter()
            .flatten()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join(" ")
    }
}
