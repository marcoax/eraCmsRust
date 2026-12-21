//! The Date, Date Range and Time Field Kinds as a model's input receives them: text typed in the formats eraCms PHP
//! `DateObject` (`d-m-Y`) and `TimePickerObject` (`H:i`) give their pickers, validated here and parsed on save.

use laravel::time::civil::{Date, Time};
use laravel::validation::{Field, RuleError, Sometimes, ValidationRule};

/// `DD-MM-YYYY`.
const DATE_FORMAT: &str = "%d-%m-%Y";
/// `HH:mm` on the 24-hour clock.
const TIME_FORMAT: &str = "%H:%M";

/// A real calendar date written `DD-MM-YYYY`.
pub struct FormDate;

impl ValidationRule for FormDate {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(text) if date_from(text).is_none() => Err(field.reject("form.invalidDate")),
            _ => Ok(()),
        }
    }
}

/// A date on or after the date of the field `start`, the end of a Date Range; either date being unreadable is left to
/// `FormDate`.
pub struct OnOrAfterDate(pub &'static str);

impl ValidationRule for OnOrAfterDate {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let end = field.value.and_then(|value| value.as_str()).and_then(date_from);
        let start = field.get(self.0).and_then(|value| value.as_str()).and_then(date_from);
        match (start, end) {
            (Some(start), Some(end)) if end < start => Err(field.reject("form.dateRangeReversed")),
            _ => Ok(()),
        }
    }
}

/// Hours and minutes on the 24-hour clock, without seconds or a time zone.
pub struct ClockTime;

impl ValidationRule for ClockTime {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(text) if time_from(text).is_none() => Err(field.reject("form.invalidTime")),
            _ => Ok(()),
        }
    }
}

pub fn parse_optional<T>(
    input: &Sometimes<Option<String>>,
    parse: fn(Option<&str>) -> laravel::Result<Option<T>>,
) -> laravel::Result<Sometimes<Option<T>>> {
    match input {
        Sometimes::Missing => Ok(Sometimes::Missing),
        Sometimes::Present(value) => Ok(Sometimes::Present(parse(super::drop_blank(value.as_deref()))?)),
    }
}

/// The date `FormDate` accepted, `None` for an empty field.
pub fn parse_date(text: Option<&str>) -> laravel::Result<Option<Date>> {
    Ok(text.map(|text| Date::strptime(DATE_FORMAT, text)).transpose()?)
}

/// The time `ClockTime` accepted, `None` for an empty field.
pub fn parse_time(text: Option<&str>) -> laravel::Result<Option<Time>> {
    Ok(text.map(|text| Time::strptime(TIME_FORMAT, text)).transpose()?)
}

/// A date as its field shows it.
pub fn date_text(date: Option<Date>) -> Option<String> {
    date.map(|date| date.strftime(DATE_FORMAT).to_string())
}

/// A time as its field shows it, without the seconds the column holds.
pub fn time_text(time: Option<Time>) -> Option<String> {
    time.map(|time| time.strftime(TIME_FORMAT).to_string())
}

/// Only the exact form: parsing alone would also take `1-2-2026` or `9:5`.
fn date_from(text: &str) -> Option<Date> {
    Date::strptime(DATE_FORMAT, text)
        .ok()
        .filter(|date| date.strftime(DATE_FORMAT).to_string() == text)
}

fn time_from(text: &str) -> Option<Time> {
    Time::strptime(TIME_FORMAT, text)
        .ok()
        .filter(|time| time.strftime(TIME_FORMAT).to_string() == text)
}
