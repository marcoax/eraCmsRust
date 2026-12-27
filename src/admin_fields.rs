use laravel::numeric::Decimal;
use laravel::validation::{Field as ValidationField, InvalidInput, Rule, RuleError, Rules, Sometimes, ValidationRule};
use serde::{Serialize, Serializer};
use serde_json::{Map, Value};

pub trait Field {
    type Output;

    fn parse(
        &self,
        field: &str,
        value: Value,
        current_id: u64,
    ) -> impl Future<Output = laravel::Result<Self::Output>> + Send;
}

async fn validate_field(field: &str, value: Value, required: bool, rules: Vec<Rule>) -> laravel::Result<()> {
    let mut rules = Rules::new().field(field, rules);
    if !required {
        rules = rules.nullable(field);
    }

    let input = Map::from_iter([(field.to_owned(), value)]);
    rules.validate(&input).await?;
    Ok(())
}

pub struct BooleanField;

impl Field for BooleanField {
    type Output = bool;

    async fn parse(&self, field: &str, value: Value, _: u64) -> laravel::Result<bool> {
        match value {
            Value::Bool(value) => Ok(value),
            Value::String(value) if value == "true" || value == "1" => Ok(true),
            Value::String(value) if value == "false" || value == "0" => Ok(false),
            _ => Err(InvalidInput::new().with(field, "list.booleanInvalid").into()),
        }
    }
}

pub struct TextField {
    pub max_length: Option<usize>,
}

/// A one-line text as long as its column allows.
pub const TEXT: TextField = TextField { max_length: Some(255) };

/// A long text with no limit of its own.
pub const RICH_TEXT: TextField = TextField { max_length: None };

pub struct RequiredTextField {
    pub max_length: Option<usize>,
    pub required_message: &'static str,
    pub unique: Option<fn(Option<u64>) -> Rule>,
}

pub trait TextRules: Field {
    const REQUIRED: bool;
    fn max_length(&self) -> Option<usize>;

    fn required_message(&self) -> Option<&'static str> {
        None
    }

    fn rules(&self) -> Vec<Rule> {
        let mut rules = Vec::new();
        if let Some(message) = self.required_message() {
            rules.push(Rule::required().message(message));
        }
        if let Some(max) = self.max_length() {
            rules.push(Rule::max_length(max));
        }
        rules
    }
}

impl TextRules for TextField {
    const REQUIRED: bool = false;

    fn max_length(&self) -> Option<usize> {
        self.max_length
    }
}

impl TextRules for RequiredTextField {
    const REQUIRED: bool = true;

    fn max_length(&self) -> Option<usize> {
        self.max_length
    }

    fn required_message(&self) -> Option<&'static str> {
        Some(self.required_message)
    }
}

impl RequiredTextField {
    // Decode blanks as None so the field rule can report its message, but keep form values as strings.
    pub fn serialize<S: Serializer>(value: &Option<String>, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(value.as_deref().unwrap_or_default())
    }

    pub fn require(&self, field: &str, value: Option<String>) -> laravel::Result<String> {
        value.ok_or_else(|| InvalidInput::new().with(field, self.required_message).into())
    }

    pub fn rules_for(&self, current_id: Option<u64>) -> Vec<Rule> {
        let mut rules = self.rules();

        if let Some(unique) = self.unique {
            rules.push(unique(current_id));
        }

        rules
    }
}

pub(crate) fn text_value(field: &str, value: Value) -> laravel::Result<Option<String>> {
    match value {
        Value::Null => Ok(None),
        Value::String(text) => Ok((!text.is_empty()).then_some(text)),
        _ => Err(InvalidInput::new().with(field, "list.textInvalid").into()),
    }
}

impl Field for TextField {
    type Output = Option<String>;

    async fn parse(&self, field: &str, value: Value, _: u64) -> laravel::Result<Self::Output> {
        let value = text_value(field, value)?;
        validate_field(field, value.as_deref().into(), Self::REQUIRED, self.rules()).await?;
        Ok(value)
    }
}

impl Field for RequiredTextField {
    type Output = String;

    async fn parse(&self, field: &str, value: Value, current_id: u64) -> laravel::Result<String> {
        let value = self.require(field, text_value(field, value)?)?;
        validate_field(
            field,
            value.as_str().into(),
            Self::REQUIRED,
            self.rules_for(Some(current_id)),
        )
        .await?;
        Ok(value)
    }
}

/// An optional text no other record may have. Any number of records may leave it empty: it is stored as NULL.
pub struct UniqueText {
    pub text: TextField,
    pub unique: fn(Option<u64>) -> Rule,
}

impl TextField {
    pub const fn unique(self, unique: fn(Option<u64>) -> Rule) -> UniqueText {
        UniqueText { text: self, unique }
    }
}

impl UniqueText {
    pub fn rules_for(&self, current_id: Option<u64>) -> Vec<Rule> {
        let mut rules = self.text.rules();
        rules.push((self.unique)(current_id));
        rules
    }
}

impl Field for UniqueText {
    type Output = Option<String>;

    async fn parse(&self, field: &str, value: Value, current_id: u64) -> laravel::Result<Self::Output> {
        let value = text_value(field, value)?;
        validate_field(field, value.as_deref().into(), false, self.rules_for(Some(current_id))).await?;
        Ok(value)
    }
}

pub struct TransformedText {
    pub field: RequiredTextField,
    pub transform: fn(&str) -> String,
}

impl RequiredTextField {
    pub const fn uppercase(self) -> TransformedText {
        TransformedText {
            field: self,
            transform: str::to_uppercase,
        }
    }
}

impl Field for TransformedText {
    type Output = String;

    async fn parse(&self, field: &str, value: Value, current_id: u64) -> laravel::Result<String> {
        let value = match value {
            Value::String(text) => Value::String((self.transform)(&text)),
            other => other,
        };
        self.field.parse(field, value, current_id).await
    }
}

pub struct DecimalField {
    pub required: bool,
    pub precision: usize,
    pub scale: usize,
    pub min: Option<i32>,
    pub invalid_message: &'static str,
}

impl DecimalField {
    /// A form input keeps the value as typed, so that text that is not a number reaches `rules` and gets their message.
    pub fn require(&self, field: &str, value: Option<Value>) -> laravel::Result<Decimal> {
        self.text(field, value.unwrap_or_default())?
            .parse()
            .map_err(|_| self.invalid(field))
    }

    fn text(&self, field: &str, value: Value) -> laravel::Result<String> {
        match value {
            Value::String(text) => Ok(text),
            Value::Number(number) => Ok(number.to_string()),
            _ => Err(self.invalid(field)),
        }
    }

    fn invalid(&self, field: &str) -> laravel::Error {
        InvalidInput::new().with(field, self.invalid_message).into()
    }

    /// The smallest difference between two values, as the `step` of a number input: `0.1` for one decimal place.
    pub fn step(&self) -> String {
        match self.scale {
            0 => "1".to_owned(),
            scale => format!("0.{:0>scale$}", 1),
        }
    }

    pub fn rules(&self) -> Vec<Rule> {
        let mut rules = vec![Rule::bail()];
        if self.required {
            rules.push(Rule::required().message(self.invalid_message));
        }
        rules.push(Rule::decimal_between(0, self.scale).message(self.invalid_message));
        if let Some(min) = self.min {
            rules.push(Rule::min_value(min).message(self.invalid_message));
        }
        rules.push(Rule::custom(WholeDigits {
            limit: self.precision - self.scale,
            message: self.invalid_message,
        }));
        rules
    }
}

struct WholeDigits {
    limit: usize,
    message: &'static str,
}

impl ValidationRule for WholeDigits {
    async fn validate(&self, field: &ValidationField<'_>) -> Result<(), RuleError> {
        let text = field.value.and_then(|value| {
            value
                .as_str()
                .or_else(|| value.as_number().map(|number| number.as_str()))
        });
        let Some(text) = text else {
            return Err(field.reject(self.message));
        };
        let whole = text
            .trim_start_matches(['+', '-'])
            .split('.')
            .next()
            .unwrap_or_default();
        if whole.trim_start_matches('0').len() > self.limit {
            return Err(field.reject(self.message));
        }
        Ok(())
    }
}

impl Field for DecimalField {
    type Output = Decimal;

    async fn parse(&self, field: &str, value: Value, _: u64) -> laravel::Result<Decimal> {
        let text = self.text(field, value)?;
        validate_field(field, text.as_str().into(), true, self.rules()).await?;
        text.parse().map_err(|_| self.invalid(field))
    }
}

pub struct IntegerField {
    pub required: bool,
    pub min: Option<i32>,
    pub max: Option<i32>,
    pub invalid_message: &'static str,
}

impl Field for IntegerField {
    type Output = Option<i32>;

    async fn parse(&self, field: &str, value: Value, _: u64) -> laravel::Result<Self::Output> {
        let invalid = || InvalidInput::new().with(field, self.invalid_message);

        let value = match value {
            Value::Null => None,
            Value::String(text) if text.is_empty() => None,
            Value::String(text) => Some(text.parse::<i32>().map_err(|_| invalid())?),
            Value::Number(number) => {
                let n = number.as_i64().ok_or_else(invalid)?;
                Some(i32::try_from(n).map_err(|_| invalid())?)
            }
            _ => return Err(invalid().into()),
        };

        let rules = self
            .rules()
            .into_iter()
            .map(|rule| rule.message(self.invalid_message))
            .collect();
        validate_field(field, value.into(), self.required, rules).await?;

        Ok(value)
    }
}

pub const SORT: IntegerField = IntegerField {
    required: false,
    min: Some(0),
    max: None,
    invalid_message: "list.sortInvalid",
};

/// Forms can omit sort, but an inline edit must supply a new position.
pub struct SortField;

impl Field for SortField {
    type Output = i32;

    async fn parse(&self, field: &str, value: Value, id: u64) -> laravel::Result<i32> {
        SORT.parse(field, value, id)
            .await?
            .ok_or_else(|| InvalidInput::new().with(field, SORT.invalid_message).into())
    }
}

impl IntegerField {
    pub async fn validate(&self, field: &str, value: Option<i32>) -> laravel::Result<()> {
        validate_field(field, value.into(), self.required, self.rules()).await
    }

    pub fn rules(&self) -> Vec<Rule> {
        let mut rules = Vec::new();

        if self.required {
            rules.push(Rule::required());
        }

        if let Some(min) = self.min {
            rules.push(Rule::min_value(min));
        }

        if let Some(max) = self.max {
            rules.push(Rule::max_value(max));
        }

        rules
    }
}

/// Shows an optional form field: one the input leaves out is empty, as `null`.
pub fn serialize_optional<T: Serialize, S: Serializer>(
    field: &Sometimes<Option<T>>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    field.present().serialize(serializer)
}

/// The value to store for an optional field: the stored one when the request left it out.
pub fn resolve_optional<T>(field: Sometimes<Option<T>>, stored: Option<T>) -> Option<T> {
    match field {
        Sometimes::Missing => stored,
        Sometimes::Present(value) => value,
    }
}

#[cfg(test)]
mod tests {
    use super::{DecimalField, Field};
    use serde_json::json;

    #[test]
    fn decimal_steps_follow_the_scale() {
        for (scale, step) in [(0, "1"), (1, "0.1"), (3, "0.001")] {
            let field = DecimalField {
                required: true,
                precision: 6,
                scale,
                min: None,
                invalid_message: "invalidAmount",
            };
            assert_eq!(field.step(), step);
        }
    }

    #[tokio::test]
    async fn decimal_edits_respect_both_sides_of_the_decimal_point() {
        let amount = DecimalField {
            required: true,
            precision: 4,
            scale: 2,
            min: None,
            invalid_message: "invalidAmount",
        };
        for (input, expected) in [(json!("-99.99"), "-99.99"), (json!("0007.5"), "7.5"), (json!(0), "0")] {
            let value = amount.parse("amount", input, 1).await.unwrap();
            assert_eq!(value.to_string(), expected);
        }
        for input in [
            json!("100"),
            json!("0.001"),
            json!("1e1"),
            json!(""),
            json!(null),
            json!(false),
        ] {
            assert!(amount.parse("amount", input.clone(), 1).await.is_err(), "{input}");
        }
    }
}
