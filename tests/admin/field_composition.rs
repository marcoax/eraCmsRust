use app::admin_fields::TextField;
use app::admin_form::{FieldKind, FormTab};
use app::admin_list::SORT;
use app::field_spec::{Coordinates, DateRange, Field, FieldSpec, Fields};
use app::models::AdminUser;
use app::{coordinates, date_range};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::validation::{Rules, ValidationError};
use serde_json::json;

#[test]
fn a_mixed_row_and_a_group_keep_their_order_labels_and_defaults() {
    let spec = FieldSpec::new("places")
        .row([
            Field::text("city", TextField { max_length: Some(50) })
                .label("field.town")
                .extra_msg("field.townHint")
                .span(7),
            Field::checkbox("capital", true).span(5),
        ])
        .group(Fields::seo)
        .row([Field::date_range(DateRange::new())]);
    let fields = spec.form_fields();
    assert_eq!(
        fields.iter().map(|f| f.key).collect::<Vec<_>>(),
        [
            "city",
            "capital",
            "seo_title",
            "seo_description",
            "seo_no_index",
            "date_start"
        ]
    );
    assert_eq!(fields[0].label, "field.town");
    assert_eq!(fields[0].extra_msg, Some("field.townHint"));
    assert_eq!(spec.text("city").unwrap().max_length, Some(50));
    assert!(spec.checkbox_default("capital"));
    assert_eq!(
        (fields[0].span, fields[1].span, fields[5].span),
        (Some(7), Some(5), Some(12))
    );
    assert_eq!(fields[0].row, fields[1].row);
    assert_ne!(fields[0].row, fields[5].row);
    assert!(
        fields[2..5]
            .iter()
            .all(|f| f.tab == FormTab::Seo && !f.per_locale && f.row.is_none())
    );
}

#[test]
fn the_address_layout_keeps_three_cells_and_two_cells_in_separate_rows() {
    const TEXT: TextField = TextField { max_length: Some(255) };
    let fields = FieldSpec::new("places")
        .row([
            Field::text("address", TEXT).span(7),
            Field::text("street_number", TEXT).span(2),
            Field::text("zip_code", TEXT).span(3),
        ])
        .row([Field::text("city", TEXT).span(7), Field::text("province", TEXT).span(5)])
        .form_fields();
    assert_eq!(
        fields.iter().map(|f| f.span).collect::<Vec<_>>(),
        [Some(7), Some(2), Some(3), Some(7), Some(5)]
    );
    assert!(fields[..3].iter().all(|f| f.row == fields[0].row));
    assert!(fields[3..].iter().all(|f| f.row == fields[3].row));
    assert_ne!(fields[0].row, fields[3].row);
}

#[test]
#[should_panic(expected = "duplicate field key seo_description")]
fn a_row_cannot_shadow_a_group_field() {
    FieldSpec::new("pages")
        .group(Fields::seo)
        .row([Field::checkbox("seo_description", false)]);
}

#[test]
#[should_panic(expected = "duplicate field key expires")]
fn the_second_date_is_reserved() {
    FieldSpec::new("pages")
        .add(Field::date_range(DateRange::new().end_key("expires")))
        .add(Field::checkbox("expires", false));
}

#[test]
#[should_panic(expected = "duplicate field key departure_lng")]
fn longitude_cannot_take_an_existing_key() {
    FieldSpec::new("places")
        .add(Field::checkbox("departure_lng", false))
        .add(Field::coordinates(coordinates!("departure")));
}

#[test]
#[should_panic(expected = "duplicate field key lat")]
fn a_pair_cannot_repeat_its_own_key() {
    FieldSpec::new("places").add(Field::coordinates(Coordinates::new().lng_key("lat")));
}

#[laravel::test]
async fn each_override_preserves_the_other_key_and_only_one_control(_app: Application) {
    let fields = FieldSpec::new("places")
        .add(Field::date_range(DateRange::new().end_key("expires")))
        .add(Field::date_range(DateRange::new().start_key("begins")))
        .add(Field::coordinates(Coordinates::new().lat_key("north")))
        .add(Field::coordinates(Coordinates::new().lng_key("east")))
        .form_fields();
    assert_eq!(
        fields.iter().map(|f| f.key).collect::<Vec<_>>(),
        ["date_start", "begins", "north", "lat"]
    );
    assert!(matches!(fields[0].kind, FieldKind::DateRange { end: "expires", .. }));
    assert!(matches!(fields[1].kind, FieldKind::DateRange { end: "date_end", .. }));
    assert!(matches!(fields[2].kind, FieldKind::Coordinates { lng: "lng", .. }));
    assert!(matches!(fields[3].kind, FieldKind::Coordinates { lng: "east", .. }));
}

#[laravel::test]
async fn each_pair_validates_its_own_values_and_reports_the_effective_key(_app: Application) {
    let spec = FieldSpec::new("trips")
        .add(Field::date_range(date_range!("booking")))
        .add(Field::date_range(date_range!("stay")))
        .add(Field::date_range(
            DateRange::new().start_key("valid_from").end_key("valid_until"),
        ))
        .add(Field::coordinates(coordinates!("departure")))
        .add(Field::coordinates(coordinates!("arrival")));
    let rules = spec.rules(Rules::new(), None);
    let valid = json!({
        "booking_date_start":"11-01-2027", "booking_date_end":"11-01-2027",
        "stay_date_start":"01-01-2027", "stay_date_end":"02-01-2027",
        "departure_lat":"-90", "departure_lng":"180", "arrival_lat":"90", "arrival_lng":"-180"
    });
    rules.validate(valid.as_object().unwrap()).await.unwrap();
    let invalid = json!({
        "booking_date_start":"11-01-2027", "booking_date_end":"10-01-2027",
        "stay_date_start":"01-01-2027",
        "valid_from":"04-01-2027", "valid_until":"03-01-2027",
        "departure_lat":"45", "arrival_lng":"120"
    });
    let Err(ValidationError::Invalid(errors)) = rules.validate(invalid.as_object().unwrap()).await else {
        panic!("expected pair errors")
    };
    assert_eq!(errors.errors().len(), 5);
    assert_eq!(errors.errors()["stay_date_end"], ["form.dateRangeIncomplete"]);
    for key in ["booking_date_end", "valid_until"] {
        assert_eq!(errors.errors()[key], ["form.dateRangeReversed"]);
    }
    for key in ["departure_lng", "arrival_lat"] {
        assert_eq!(errors.errors()[key], ["form.coordinatesIncomplete"]);
    }
}

#[laravel::test]
async fn hiding_both_boundary_cells_keeps_rows_separate_and_removes_both_values(
    _app: Application,
) -> laravel::Result<()> {
    let actor = create!(AdminUser::factory().su() {}).await?;
    let spec = FieldSpec::new("trips")
        .row([
            Field::checkbox("first", false),
            Field::date_range(date_range!("stay")).readable_by(|_| false),
        ])
        .row([
            Field::coordinates(coordinates!("departure"))
                .readable_by(|_| false)
                .writable_by(|_| false),
            Field::checkbox("last", false),
        ]);
    let mut fields = spec.form_fields();
    let mut values = json!({"first":true,"stay_date_start":"a","stay_date_end":"b","departure_lat":"45","departure_lng":"8","last":false});
    spec.omit_unreadable(&actor, &mut fields, &mut values);
    assert_eq!(values, json!({"first":true,"last":false}));
    assert_eq!(fields.len(), 2);
    assert_ne!(fields[0].row, fields[1].row);
    assert!(!spec.can_read("stay_date_end", &actor));
    assert!(!spec.can_write("departure_lng", &actor));
    assert!(spec.can_write("last", &actor));
    Ok(())
}

#[laravel::test]
async fn requiring_a_translated_field_defaults_to_the_primary_locale(_app: Application) {
    const TEXT: TextField = TextField { max_length: Some(50) };
    let spec = FieldSpec::translated("places", &["city", "district"])
        .add(Field::text("city", TEXT).required())
        .add(Field::text("district", TEXT).required_in_each_locale());
    let city = spec.form_field("city");
    let district = spec.form_field("district");
    assert!(city.per_locale && city.required && !city.required_in_secondary);
    assert!(district.per_locale && district.required && district.required_in_secondary);
    let rules = spec.rules(Rules::new(), None);
    let valid = json!({"city":"Berlin","district":"East","secondary":{ "it": {"district":"Est"} }});
    rules.validate(valid.as_object().unwrap()).await.unwrap();
    let invalid = json!({"district":"East","secondary":{ "it": {"city":"Berlino"} }});
    let Err(ValidationError::Invalid(errors)) = rules.validate(invalid.as_object().unwrap()).await else {
        panic!("missing primary city and secondary district")
    };
    assert!(errors.errors().contains_key("city"));
    assert!(errors.errors().contains_key("secondary.it.district"));
}

#[test]
fn the_sort_field_is_as_wide_as_the_one_in_the_lists_unless_the_section_says_otherwise() {
    let [sort] = FieldSpec::new("pages")
        .add(Field::sort())
        .form_fields()
        .try_into()
        .unwrap();
    assert_eq!((sort.key, sort.class), ("sort", SORT.control_class));
    assert!(sort.class.unwrap().contains("w-[80px]"));

    let [wider, city] = FieldSpec::new("pages")
        .add(Field::sort().class("w-32"))
        .add(Field::text("city", TextField { max_length: None }))
        .form_fields()
        .try_into()
        .unwrap();
    assert_eq!((wider.class, city.class), (Some("w-32"), None));
}
