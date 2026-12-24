use laravel::lang;
use laravel::mail::{Mailable, Message};
use laravel::view::{data, view};

use crate::models::Contact;

/// The request a visitor sent from the Contacts page, to the company, as eraCms PHP `ContactRequestNotification`.
pub struct ContactRequestEmail {
    pub contact: Contact,
}

impl Mailable for ContactRequestEmail {
    fn build(&self) -> laravel::Result<Message> {
        let contact = &self.contact;
        let subject = format!(
            "{}: {} {}",
            lang::get!("New request info from"),
            contact.name.as_deref().unwrap_or_default(),
            contact.company.as_deref().unwrap_or_default(),
        );
        // A header holds one line.
        let subject = subject.replace(char::is_control, " ").trim_end().to_owned();
        let mut message = Message::new().subject(subject).view(view(
            "mail.contact-request",
            data! {
                full_name => contact.full_name(),
                company => contact.company,
                email => contact.email,
                phone => contact.phone,
                subject => contact.subject,
                lines => contact.message.lines().collect::<Vec<_>>(),
            },
        ));
        if let Some(email) = &contact.email {
            message = message.reply_to(email.as_str());
        }

        Ok(message)
    }
}
