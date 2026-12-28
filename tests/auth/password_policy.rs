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
async fn a_password_needs_ten_characters(_app: Application) {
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

fn with_minimum_length(length: &str) -> Application {
    app::testing::configure()
        .with_env("ERACMS_PASSWORD_MIN_LENGTH", length)
        .create()
}

// An empty variable counts as unset...
fn without_minimum_length() -> Application {
    with_minimum_length("")
}

#[laravel::test(app = without_minimum_length)]
async fn a_password_needs_ten_characters_without_the_variable(_app: Application) {
    assert!(!is_accepted("Abcdef1!x").await);
    assert!(is_accepted("Abcdef1!xy").await);
}

fn minimum_of_fourteen() -> Application {
    with_minimum_length("14")
}

#[laravel::test(app = minimum_of_fourteen)]
async fn a_configured_minimum_above_ten_is_applied(_app: Application) {
    assert!(!is_accepted("Abcdefghi1!x").await);
    assert!(is_accepted("Abcdefghi1!xyz").await);
}

fn minimum_of_three() -> Application {
    with_minimum_length("3")
}

#[laravel::test(app = minimum_of_three)]
async fn a_configured_minimum_below_ten_still_requires_ten_characters(_app: Application) {
    assert!(!is_accepted("Abcdef1!x").await);
    assert!(is_accepted("Abcdef1!xy").await);
}
