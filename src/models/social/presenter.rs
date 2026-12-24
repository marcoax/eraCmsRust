use super::Social;

impl Social {
    /// The address of the public link, `mailto:` for an email address. `None` without a link.
    pub(crate) fn link_href(&self) -> Option<String> {
        let link = self.link.as_deref().filter(|link| !link.is_empty())?;

        Some(if is_email(link) {
            format!("mailto:{link}")
        } else {
            link.to_owned()
        })
    }

    pub(crate) fn opens_in_new_tab(&self) -> bool {
        !self.link.as_deref().is_some_and(is_email)
    }
}

fn is_email(link: &str) -> bool {
    !link.contains([':', '/', ' '])
        && link
            .split_once('@')
            .is_some_and(|(name, domain)| !name.is_empty() && domain.contains('.'))
}
