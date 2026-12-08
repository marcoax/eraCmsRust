use laravel::hash::Password;
use laravel::testing::prelude::*;
use laravel::validation::Validate;

#[derive(Validate)]
struct NewPassword {
    #[validate(required, password)]
    password: Password,
}

async fn is_accepted(password: &str) -> bool {
    let input = NewPassword {
        password: Password::from(password),
    };

    input.validate().await.is_ok()
}

#[laravel::test]
async fn without_a_configured_minimum_a_password_needs_ten_characters(_app: Application) {
    assert!(!is_accepted("Abcdef1!x").await);
    assert!(is_accepted("Abcdef1!xy").await);
}

#[laravel::test]
async fn a_password_missing_one_requirement_is_rejected(_app: Application) {
    assert!(is_accepted("Abcdefgh1!").await);

    assert!(!is_accepted("abcdefgh1!").await, "without uppercase");
    assert!(!is_accepted("ABCDEFGH1!").await, "without lowercase");
    assert!(!is_accepted("Abcdefghi!").await, "without numbers");
    assert!(!is_accepted("Abcdefgh12").await, "without symbols");
}

fn minimum_of_fourteen() -> Application {
    app::testing::configure()
        .with_env("ERACMS_PASSWORD_MIN_LENGTH", "14")
        .create()
}

#[laravel::test(app = minimum_of_fourteen)]
async fn a_configured_minimum_above_ten_is_applied(_app: Application) {
    assert!(!is_accepted("Abcdefghi1!x").await);
    assert!(is_accepted("Abcdefghi1!xyz").await);
}

fn minimum_of_three() -> Application {
    app::testing::configure()
        .with_env("ERACMS_PASSWORD_MIN_LENGTH", "3")
        .create()
}

#[laravel::test(app = minimum_of_three)]
async fn a_configured_minimum_below_ten_still_requires_ten_characters(_app: Application) {
    assert!(!is_accepted("Abcdef1!x").await);
    assert!(is_accepted("Abcdef1!xy").await);
}
