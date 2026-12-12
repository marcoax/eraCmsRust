//! The Coordinates Field Kind as a model's input receives it: a latitude and a longitude typed as decimal text with at
//! most seven places, the precision of the `decimal(10, 7)` columns and of eraCms PHP `GeoMap`.
//!
//! A model pairs the two with `required_with` on each, so that both are given or neither.

use laravel::numeric::Decimal;
use laravel::validation::{Field, RuleError, ValidationRule};

/// The places the map picker writes and the columns hold.
const PLACES: i64 = 7;

/// A latitude, from −90 to 90 inclusive.
pub struct Latitude;

/// A longitude, from −180 to 180 inclusive.
pub struct Longitude;

impl ValidationRule for Latitude {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        check(field, 90, "form.invalidLatitude")
    }
}

impl ValidationRule for Longitude {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        check(field, 180, "form.invalidLongitude")
    }
}

fn check(field: &Field<'_>, bound: u8, message: &str) -> Result<(), RuleError> {
    match field.value {
        None => Ok(()),
        Some(value) => match value.as_str().and_then(coordinate_from) {
            Some(coordinate) if coordinate.abs() <= Decimal::from(bound) => Ok(()),
            _ => Err(field.reject(message)),
        },
    }
}

/// The coordinate `Latitude` or `Longitude` accepted, `None` for an empty field.
pub fn parse_coordinate(text: Option<&str>) -> laravel::Result<Option<Decimal>> {
    Ok(text.map(str::parse).transpose()?)
}

/// A coordinate as its field shows it, with the seven places the map picker writes.
pub fn coordinate_text(coordinate: Option<&Decimal>) -> Option<String> {
    coordinate.map(|coordinate| coordinate.with_scale(PLACES).to_string())
}

/// Only plain decimal text: parsing alone would also take `1e2` or `+5`.
fn coordinate_from(text: &str) -> Option<Decimal> {
    let unsigned = text.strip_prefix('-').unwrap_or(text);
    let (whole, places) = unsigned.split_once('.').unwrap_or((unsigned, "0"));
    let digits =
        |part: &str, most: usize| (1..=most).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_digit());
    if digits(whole, 3) && digits(places, PLACES as usize) {
        text.parse().ok()
    } else {
        None
    }
}
