use laravel::lang;
use laravel::mail::{Mailable, Message};
use laravel::view::{data, view};

/// The link that resets an Admin User's password, as PHP `AdminResetPasswordNotification`.
pub struct AdminResetPasswordEmail {
    pub url: String,
}

impl Mailable for AdminResetPasswordEmail {
    fn build(&self) -> laravel::Result<Message> {
        let app_name = laravel::config().app.name.clone();

        Ok(Message::new()
            .subject(format!(
                "{} - {app_name}",
                lang::get!("User Reset Password Notification")
            ))
            .view(view("mail.admin-reset-password", data! { url => self.url })))
    }
}
