use app::models::Domain;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_domain_value_has_its_title_in_the_primary_locale(_app: Application) -> laravel::Result<()> {
    let created = Domain::factory().create().await?;

    let domain = Domain::query()
        .with(Domain::translation)
        .find_or_fail(created.id)
        .await?;

    assert_eq!(domain.translation.locale, "en");
    assert_eq!(domain.translation.title, created.translation.title);
    assert!(domain.is_active);
    assert_eq!(domain.sort, 0);

    Ok(())
}
