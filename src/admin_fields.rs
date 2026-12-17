use laravel::validation::{InvalidInput, Rule, Rules, Sometimes};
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
