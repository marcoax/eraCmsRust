use laravel::lang;
use laravel::mail::{Mailable, Message};
use laravel::view::{data, view};

/// The welcome to a new subscriber, as eraCms PHP `NewsletterSubscribeUserNotification`, without the coupon (#214).
pub struct NewsletterWelcomeEmail;

impl Mailable for NewsletterWelcomeEmail {
    fn build(&self) -> laravel::Result<Message> {
        Ok(Message::new()
            .subject(subject())
            .view(view("mail.newsletter-welcome", data! {})))
    }
}

/// The notice of a new subscription to the company, as eraCms PHP `NewsletterSubscriberAdminNotification`.
pub struct NewsletterSubscriberEmail {
    pub email: String,
}

impl Mailable for NewsletterSubscriberEmail {
    fn build(&self) -> laravel::Result<Message> {
        Ok(Message::new()
            .subject(subject())
            .view(view("mail.newsletter-subscriber", data! { email => self.email })))
    }
}

fn subject() -> String {
    format!(
        "{} - {}",
        lang::get!("Newsletter subscription"),
        laravel::config().app.name
    )
}
