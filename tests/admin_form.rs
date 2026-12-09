use app::admin_form::{FieldKind, FormField};
use serde_json::{Value, json};

fn declared(field: FormField) -> Value {
    serde_json::to_value(field).unwrap()
}

#[test]
fn three_fields_share_a_row_through_a_start_a_column_and_a_stop_item() {
    let row = [
        FormField::new("first", "field.first", FieldKind::Input).start_row(),
        FormField::new("middle", "field.middle", FieldKind::Input).in_row(),
        FormField::new("last", "field.last", FieldKind::Input).stop_row(),
    ]
    .map(declared);

    assert_eq!(
        row.each_ref().map(|field| field["rowItem"].clone()),
        [json!("start"), json!("column"), json!("stop")]
    );
    assert_eq!(row[1]["width"], "col-span-12 md:col-span-4");
    assert_eq!(row[1]["modalWidth"], Value::Null);
}

#[test]
fn a_column_item_keeps_its_own_width() {
    let field = declared(
        FormField::new("middle", "field.middle", FieldKind::Input)
            .width("col-span-12 md:col-span-2")
            .in_row(),
    );

    assert_eq!(field["width"], "col-span-12 md:col-span-2");
}
