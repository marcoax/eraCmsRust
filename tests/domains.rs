use app::models::{Domain, DomainBuilder};
use laravel::model::create;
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

#[laravel::test]
async fn by_domain_reads_only_the_active_values_of_that_domain(_app: Application) -> laravel::Result<()> {
    let active = create!(Domain::factory() { domain: "context", is_active: true }).await?;
    create!(Domain::factory() { domain: "context", is_active: false }).await?;
    create!(Domain::factory() { domain: "imagetype", is_active: true }).await?;

    let ids: Vec<u64> = Domain::query()
        .by_domain("context")
        .get()
        .await?
        .iter()
        .map(|domain| domain.id)
        .collect();

    assert_eq!(ids, [active.id]);

    Ok(())
}

#[laravel::test]
async fn by_domain_preserves_an_existing_filter(_app: Application) -> laravel::Result<()> {
    let selected = create!(Domain::factory() { domain: "context", is_active: true }).await?;
    create!(Domain::factory() { domain: "context", is_active: true }).await?;

    let result = Domain::query()
        .filter(Domain::id.eq(selected.id))
        .by_domain("context")
        .sole()
        .await?;

    assert_eq!(result.id, selected.id);

    Ok(())
}
