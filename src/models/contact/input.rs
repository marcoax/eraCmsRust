/// The information request the website's form sends, as eraCms PHP `form_validation.contacts`.
#[laravel::input]
#[validate(anyone)]
pub struct ContactRequest {
    #[validate(required, max_length(255), label = "name")]
    pub name: Option<String>,
    #[validate(required, max_length(255), label = "surname")]
    pub surname: Option<String>,
    #[validate(required, email, min_length(3), max_length(64), label = "email")]
    pub email: Option<String>,
    #[validate(required, max_length(255), label = "phone")]
    pub phone: Option<String>,
    #[validate(max_length(255), label = "company")]
    pub company: Option<String>,
    #[validate(required, max_length(255), label = "subject")]
    pub subject: Option<String>,
    #[validate(required, max_length(5000), label = "message")]
    pub message: Option<String>,
    #[validate(accepted, label = "privacy")]
    #[serde(default)]
    pub privacy: bool,
    pub captcha_token: Option<String>,
}
