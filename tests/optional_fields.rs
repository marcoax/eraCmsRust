//! Optional unique texts and optional decimals, whose rules a form and an inline edit share.

use app::admin_fields::{DecimalField, Field as _, TextField, UniqueText};
use app::admin_list::Direction;
use app::field_spec::{Field, FieldSpec};
use laravel::db;
use laravel::model::{create, model};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::validation::{DatabaseRules, Rule, Rules, Sometimes};
use serde_json::{Value, json};

#[model]
pub struct Part {
    pub id: u64,
    pub code: Option<String>,
    pub price: Option<Decimal>,
}

const CODE: UniqueText = TextField { max_length: Some(5) }.unique(|current_id| {
    Rule::unique(Part::code)
        .ignore(current_id)
        .message("list.codeTaken")
        .into()
});

const PRICE: DecimalField = DecimalField {
    required: false,
    precision: 6,
    scale: 2,
    min: Some(0),
    invalid_message: "invalidPrice",
};

fn spec() -> FieldSpec {
    FieldSpec::new("parts")
        .add(Field::unique_text("code", CODE))
        .add(Field::decimal("price", PRICE))
}

async fn part(code: Option<&str>, price: Option<&str>) -> laravel::Result<u64> {
    let part = create!(Part {
        code: code.map(str::to_owned),
        price: price.map(|price| price.parse::<Decimal>().unwrap()),
    })
    .await?;
    Ok(part.id)
}

async fn create_table() -> laravel::Result<()> {
    db::query!("CREATE TABLE parts (id BIGSERIAL PRIMARY KEY, code TEXT UNIQUE, price NUMERIC(6, 2))")
        .statement()
        .await?;
    Ok(())
}

#[laravel::test]
async fn an_optional_unique_text_has_the_same_rules_in_the_form_and_inline(_app: Application) -> laravel::Result<()> {
    create_table().await?;
    part(Some("A1"), None).await?;
    let id = part(Some("B2"), None).await?;
    part(None, None).await?;

    for (value, accepted) in [
        ("A1", false),
        ("B2", true),
        ("C3", true),
        ("", true),
        ("TOOLONG", false),
    ] {
        let inline = CODE.parse("code", json!(value), id).await;
        assert_eq!(inline.is_ok(), accepted, "inline {value}");
        if let Ok(parsed) = inline {
            assert_eq!(parsed.as_deref(), (!value.is_empty()).then_some(value));
        }
        // The form middleware turns a blank text into null.
        let submitted = if value.is_empty() { Value::Null } else { json!(value) };
        let input = json!({ "code": submitted }).as_object().unwrap().clone();
        let form = spec().rules(Rules::new().nullable("code").nullable("price"), Some(id));
        assert_eq!(form.validate(&input).await.is_ok(), accepted, "form {value}");
    }
    assert!(CODE.parse("code", json!(7), id).await.is_err());
    assert!(spec().form_fields().iter().all(|field| !field.required));
    Ok(())
}

#[laravel::test]
async fn an_optional_decimal_is_kept_cleared_or_read(_app: Application) -> laravel::Result<()> {
    let read = |value| spec().submitted_optional_decimal("price", value);
    assert!(matches!(read(Sometimes::Missing)?, Sometimes::Missing));
    assert!(matches!(read(Sometimes::Present(None))?, Sometimes::Present(None)));
    for value in [json!("12.50"), json!(12.5)] {
        let Sometimes::Present(Some(price)) = read(Sometimes::Present(Some(value)))? else {
            panic!("a price")
        };
        assert_eq!(price, "12.5".parse::<Decimal>()?);
    }

    for (value, accepted) in [
        (Value::Null, true),
        (json!("0"), true),
        (json!("9999.99"), true),
        (json!("10000"), false),
        (json!("1.005"), false),
        (json!("-1"), false),
        (json!("ten"), false),
    ] {
        let input = json!({ "price": value }).as_object().unwrap().clone();
        let rules = Rules::new().field("price", PRICE.rules()).nullable("price");
        assert_eq!(rules.validate(&input).await.is_ok(), accepted, "{value}");
    }
    Ok(())
}

#[laravel::test]
async fn a_missing_decimal_sorts_below_every_number(_app: Application) -> laravel::Result<()> {
    create_table().await?;
    let zero = part(None, Some("0")).await?;
    let missing = part(None, None).await?;
    let negative = part(None, Some("-9999.99")).await?;
    let ten = part(None, Some("10")).await?;
    let nine = part(None, Some("9.50")).await?;

    let mut expected = [missing, negative, zero, nine, ten];
    for direction in [Direction::Asc, Direction::Desc] {
        let ids = Part::query()
            .order_by(direction.nulls_lowest_decimal(Part::price))
            .pluck(Part::id)
            .await?;
        assert_eq!(ids, expected);
        expected.reverse();
    }
    Ok(())
}
