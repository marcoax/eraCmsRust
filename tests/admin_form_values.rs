//! What a save stores for a submitted, omitted, emptied or protected value, as the section's `FieldSpec` declares it.
//! Badge is a section declared here alone, with a checkbox only superusers may change.

mod common;

use app::admin_fields::{RequiredTextField, TransformedText};
use app::admin_form::{AdminForm, AdminFormProcessor, AdminSection, FormField};
use app::admin_list::{
    AdminList, Column, ColumnBinding, ListColumns, ListSection, NoFilters, SectionMenu, SectionRoutes,
};
use app::config::admin_list::{ADMIN_CMS_GROUP, COUNTRIES, STATES};
use app::field_spec::{Field, FieldSpec};
use app::models::{AdminUser, Country, State};
use common::{authenticated, login};
use laravel::db::{self, Builder};
use laravel::http::Request;
use laravel::model::{Fill, create, model, update};
use laravel::testing::prelude::*;
use laravel::validation::{Rules, Sometimes, ValidatesRequest};
use serde::Serialize;
use serde_json::{Value, json};

#[model]
pub struct Badge {
    pub id: u64,
    pub code: String,
    pub is_public: bool,
}

const CODE: TransformedText = RequiredTextField {
    max_length: Some(10),
    required_message: "list.titleRequired",
    unique: None,
}
.uppercase();

impl AdminSection for Badge {
    const SECTION: &'static str = "badges";
    const PAGE_TITLE: &'static str = "Badges";

    fn field_spec() -> FieldSpec {
        FieldSpec::new(Self::SECTION)
            .add(Field::transformed_text("code", CODE))
            .add(Field::checkbox("is_public", true).writable_by(AdminUser::is_su))
    }

    fn id(&self) -> u64 {
        self.id
    }

    fn title(&self) -> &str {
        &self.code
    }
}

impl ListColumns for Badge {
    const BINDINGS: &'static [ColumnBinding<Self>] = &[];
    const COLUMNS: &'static [Column] = &[];
}

impl AdminList for Badge {
    type Filters = NoFilters;
    type Page = ();

    fn list_query(_: &AdminUser) -> Builder<Self> {
        Self::query()
    }

    fn cell(&self, _: &str, _: &()) -> laravel::Result<Value> {
        unreachable!("the list has no columns")
    }
}

#[laravel::input]
#[derive(Default, Serialize)]
pub struct BadgeInput {
    code: Option<String>,
    #[serde(skip_serializing)]
    is_public: Sometimes<bool>,
}

impl From<&Badge> for BadgeInput {
    fn from(badge: &Badge) -> Self {
        Self {
            code: Some(badge.code.clone()),
            is_public: Sometimes::Present(badge.is_public),
        }
    }
}

impl ValidatesRequest for BadgeInput {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(Badge::field_spec().rules(rules, None))
    }
}

impl AdminForm for Badge {
    type Input = BadgeInput;

    async fn fields(_: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(Self::field_spec().form_fields())
    }

    async fn create_record(input: BadgeInput, actor: &AdminUser) -> laravel::Result<Self> {
        Self::process_create(input, actor).await
    }

    async fn update_record(self, input: BadgeInput, actor: &AdminUser) -> laravel::Result<()> {
        self.process_update(input, actor).await
    }
}

#[derive(Fill)]
#[fills(Badge)]
pub struct BadgeValues {
    code: String,
    is_public: bool,
}

impl AdminFormProcessor for Badge {
    type Prepared = BadgeValues;

    async fn prepare(record: Option<&Self>, input: BadgeInput, actor: &AdminUser) -> laravel::Result<BadgeValues> {
        let spec = Self::field_spec();
        Ok(BadgeValues {
            code: spec.submitted_text("code", input.code)?,
            is_public: spec.submitted_checkbox(
                "is_public",
                actor,
                input.is_public,
                record.map(|badge| badge.is_public),
            ),
        })
    }

    async fn insert(values: &BadgeValues) -> laravel::Result<Self> {
        create!(Badge { ..values }).await
    }

    async fn change(&mut self, values: &BadgeValues) -> laravel::Result<()> {
        update!(self { ..values }).await
    }
}

const BADGES: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Badge>(),
    menu: SectionMenu::new("section.badges", "fas fa-certificate", ADMIN_CMS_GROUP),
    columns: Badge::COLUMNS,
    search: &[],
    roles: &["su", "admin"],
    ..COUNTRIES
};

const SECTIONS: &[&ListSection] = &[&BADGES, &COUNTRIES, &STATES];

fn with_badges() -> Application {
    app::testing::with_sections(SECTIONS).create()
}

const CREATE: &str = "/admin-era/create/badges";

#[laravel::test(app = with_badges)]
async fn a_protected_checkbox_starts_from_its_default_and_keeps_its_stored_value(
    app: Application,
) -> laravel::Result<()> {
    db::query!("CREATE TABLE badges (id BIGSERIAL PRIMARY KEY, code TEXT NOT NULL, is_public BOOLEAN NOT NULL)")
        .statement()
        .await?;
    let admin = login(&app, "admin").await?;
    let su = login(&app, "su").await?;

    authenticated(app.post(CREATE), &admin)
        .json(json!({"code": "gold", "is_public": false}))
        .await
        .assert_redirect();
    let badge = Badge::query().first_or_fail().await?;
    assert_eq!((badge.code.as_str(), badge.is_public), ("GOLD", true));
    let edit = format!("/admin-era/edit/badges/{}", badge.id);

    authenticated(app.put(&edit), &su)
        .json(json!({"code": "gold", "is_public": false}))
        .await
        .assert_redirect();
    assert!(!Badge::find_or_fail(badge.id).await?.is_public);

    for body in [json!({"code": "silver"}), json!({"code": "silver", "is_public": true})] {
        authenticated(app.put(&edit), &admin).json(body).await.assert_redirect();
        let saved = Badge::find_or_fail(badge.id).await?;
        assert_eq!((saved.code.as_str(), saved.is_public), ("SILVER", false));
    }
    Ok(())
}

#[laravel::test(app = with_badges)]
async fn a_save_outside_the_form_request_applies_the_declared_transform(_app: Application) -> laravel::Result<()> {
    db::query!("CREATE TABLE badges (id BIGSERIAL PRIMARY KEY, code TEXT NOT NULL, is_public BOOLEAN NOT NULL)")
        .statement()
        .await?;
    let actor = AdminUser::factory().su().create().await?;
    let input = BadgeInput {
        code: Some("gold".into()),
        is_public: Sometimes::Missing,
    };

    let badge = Badge::create_record(input, &actor).await?;

    assert_eq!(badge.code, "GOLD");
    Ok(())
}

#[laravel::test]
async fn a_required_date_is_drawn_validated_and_read_from_one_declaration(_app: Application) -> laravel::Result<()> {
    let spec = FieldSpec::new("badges").add(Field::required_date("issued_on", "list.titleRequired"));
    assert!(spec.form_field("issued_on").required);

    for (value, accepted) in [
        (json!("26-12-2026"), true),
        (Value::Null, false),
        (json!(""), false),
        (json!("2026-12-26"), false),
        (json!("30-02-2026"), false),
    ] {
        let input = json!({ "issued_on": value }).as_object().unwrap().clone();
        let result = spec.rules(Rules::new(), None).validate(&input).await;
        assert_eq!(result.is_ok(), accepted, "{value}");
    }

    let date = spec.submitted_date("issued_on", Some("26-12-2026"))?;
    assert_eq!(date.to_string(), "2026-12-26");
    let missing = spec.submitted_date("issued_on", None).unwrap_err();
    assert!(format!("{missing:?}").contains("list.titleRequired"), "{missing:?}");
    Ok(())
}

/// The record `section` saves from `body` with `key` left out, `null`, empty or blank is refused and left as it was,
/// by the form and, when `inline`, by the list.
async fn refuses_a_missing_value(
    app: &Application,
    section: &str,
    id: u64,
    body: &Value,
    key: &str,
    inline: bool,
) -> laravel::Result<()> {
    let su = login(app, "su").await?;
    let edit = format!("/admin-era/edit/{section}/{id}");
    for value in [None, Some(Value::Null), Some(json!("")), Some(json!("  "))] {
        let mut submitted = body.clone();
        match &value {
            Some(value) => submitted[key] = value.clone(),
            None => {
                submitted.as_object_mut().unwrap().remove(key);
            }
        }
        authenticated(app.put(&edit).from(&edit), &su)
            .json(submitted)
            .await
            .assert_invalid(&[key]);
        if let Some(value) = value.filter(|_| inline) {
            let list = format!("/admin-era/list/{section}");
            authenticated(app.patch(format!("{list}/{id}")).from(&list), &su)
                .json(json!({"field": key, "value": value}))
                .await
                .assert_invalid(&[key]);
        }
    }
    Ok(())
}

#[laravel::test(app = with_badges)]
async fn country_and_state_keep_their_record_when_a_required_value_is_missing(app: Application) -> laravel::Result<()> {
    let italy = create!(Country::factory() {name: "Italy", iso_code: "IT"}).await?;
    let molise = create!(State::factory() {country_id: italy.id, title: "Molise"}).await?;

    let country = json!({"name": "Spain", "iso_code": "ES", "vat": "21", "eu": true, "is_active": false});
    for (key, inline) in [
        ("name", true),
        ("iso_code", true),
        ("vat", true),
        ("eu", true),
        ("is_active", true),
    ] {
        refuses_a_missing_value(&app, "countries", italy.id, &country, key, inline).await?;
    }
    let state = json!({"country_id": italy.id, "title": "Lazio", "is_active": false});
    for (key, inline) in [("country_id", false), ("title", true), ("is_active", true)] {
        refuses_a_missing_value(&app, "states", molise.id, &state, key, inline).await?;
    }

    let saved = Country::find_or_fail(italy.id).await?;
    assert_eq!(
        (saved.name, saved.iso_code, saved.vat),
        (italy.name, italy.iso_code, italy.vat)
    );
    let saved = State::find_or_fail(molise.id).await?;
    assert_eq!((saved.country_id, saved.title.as_str()), (italy.id, "Molise"));
    Ok(())
}

#[laravel::test(app = with_badges)]
async fn the_form_and_the_list_save_the_same_false_checkbox_of_country_and_state(
    app: Application,
) -> laravel::Result<()> {
    let su = login(&app, "su").await?;
    let italy = create!(Country::factory() {name: "Italy", eu: true}).await?;
    let molise = create!(State::factory() {country_id: italy.id, is_active: true}).await?;
    let country = json!({"name": "Italy", "iso_code": "IT", "vat": 0, "eu": false, "is_active": true});
    let state = json!({"country_id": italy.id, "title": "Molise", "is_active": false});

    for (section, id, key, body) in [
        ("countries", italy.id, "eu", country),
        ("states", molise.id, "is_active", state),
    ] {
        let list = format!("/admin-era/list/{section}");
        for request in [
            app.put(format!("/admin-era/edit/{section}/{id}")).json(body),
            app.patch(format!("{list}/{id}"))
                .from(&list)
                .json(json!({"field": key, "value": true})),
            app.patch(format!("{list}/{id}"))
                .from(&list)
                .json(json!({"field": key, "value": false})),
        ] {
            authenticated(request, &su).await.assert_redirect();
        }
    }

    assert!(!Country::find_or_fail(italy.id).await?.eu);
    assert!(!State::find_or_fail(molise.id).await?.is_active);
    Ok(())
}
