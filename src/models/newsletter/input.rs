use super::Newsletter;

/// The subscription the website's footer sends, as eraCms PHP `form_validation.newsletter`. The form has its own
/// errors, apart from those of another form on the same page. An address is kept in lower case, so it is one address
/// whatever its case, as under eraCms PHP's collation.
#[laravel::input]
#[validate(anyone, form = "newsletter")]
pub struct NewsletterSubscription {
    #[transform(lowercase)]
    #[validate(
        required,
        email,
        min_length(3),
        max_length(64),
        unique(Newsletter::email).message("The email you entered is already in use"),
        label = "email"
    )]
    pub email: String,
    #[validate(accepted, label = "privacy")]
    #[serde(default)]
    pub privacy: bool,
    pub captcha_token: Option<String>,
}
