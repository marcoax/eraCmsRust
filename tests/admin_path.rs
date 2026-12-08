use app::config::admin_path::AdminPath;
use laravel::config::Env;

fn read(env: Env) -> Result<String, String> {
    let admin_path = AdminPath::from_env(&env);

    match env.validate() {
        Ok(()) => Ok(admin_path.prefix.to_string()),
        Err(error) => Err(error.to_string()),
    }
}

fn read_value(value: &str) -> Result<String, String> {
    read(Env::from_iter([("ERACMS_ADMIN_PATH", value)]))
}

fn assert_rejected(value: &str, rule: &str) {
    let error = read_value(value).expect_err(value);

    assert!(error.contains("`ERACMS_ADMIN_PATH`"), "{error}");
    assert!(error.contains(rule), "{error}");
}

#[test]
fn the_admin_path_is_admin_era_without_the_variable() {
    assert_eq!(read(Env::default()).as_deref(), Ok("admin-era"));
    assert_eq!(read_value("admin-era").as_deref(), Ok("admin-era"));
}

#[test]
fn a_valid_admin_path_replaces_the_default() {
    assert_eq!(read_value("pannello-2026").as_deref(), Ok("pannello-2026"));
    assert_eq!(read_value("gestione").as_deref(), Ok("gestione"));
}

#[test]
fn an_admin_path_breaking_a_rule_is_rejected_naming_the_rule() {
    assert_rejected("admin-7", "at least 8 characters");
    assert_rejected("Admin-Era", "lowercase letters, numbers and hyphens");
    assert_rejected("admin/era", "must not contain `/`");
    assert_rejected("admin--era", "hyphens must be single");
    assert_rejected("-admin-era", "must not start or end with a hyphen");
    assert_rejected("admin-era-", "must not start or end with a hyphen");
    assert_rejected("admin era", "lowercase letters, numbers and hyphens");
    assert_rejected("admin_era", "lowercase letters, numbers and hyphens");
    assert_rejected("admin.era", "lowercase letters, numbers and hyphens");
}

#[test]
fn an_admin_path_equal_to_a_reserved_prefix_is_rejected() {
    assert_rejected("broadcasting", "reserved prefix");
    assert_rejected("storage", "reserved prefix");
    assert_rejected("api", "reserved prefix");
}
