use super::AdminUser;

impl AdminUser {
    /// Whether the Admin User holds any of `names`.
    ///
    /// Reads the loaded roles without querying, so it can be asked where no query is possible. An Admin User read
    /// without its roles holds none: read it with `AdminUserBuilder::with_roles`.
    pub fn has_role(&self, names: &[&str]) -> bool {
        self.roles
            .try_loaded()
            .is_some_and(|roles| roles.iter().any(|role| names.contains(&role.name.as_str())))
    }
}
