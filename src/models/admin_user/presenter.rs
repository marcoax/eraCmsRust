use super::AdminUser;
use crate::admin_locales::find_admin_locale;

impl AdminUser {
    pub fn full_name(&self) -> String {
        format!("{} {}", self.first_name, self.last_name)
    }

    pub fn initials(&self) -> String {
        [&self.first_name, &self.last_name]
            .iter()
            .filter_map(|name| name.chars().next())
            .flat_map(char::to_uppercase)
            .collect()
    }

    pub fn locale_name(locale: &str) -> Option<&'static str> {
        find_admin_locale(locale).map(|locale| locale.name.as_str())
    }

    /// The language to show the admin interface in: English when the stored one has no Label catalog.
    pub fn admin_locale(&self) -> &'static str {
        find_admin_locale(&self.locale).map_or("en", |locale| &locale.code)
    }
}
