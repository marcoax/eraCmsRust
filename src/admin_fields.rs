use laravel::validation::{InvalidInput, Rule, Rules, Sometimes};
use serde::{Serialize, Serializer};
use serde_json::{Map, Value};

pub trait Field {
    type Output;

    fn parse(&self, field: &str, value: Value) -> impl Future<Output = laravel::Result<Self::Output>> + Send;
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

    async fn parse(&self, field: &str, value: Value) -> laravel::Result<Self::Output> {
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
    pub required: bool,
}

impl Field for TextField {
    type Output = Option<String>;

    async fn parse(&self, field: &str, value: Value) -> laravel::Result<Self::Output> {
        let value = match value {
            Value::Null => None,
            Value::String(text) if text.is_empty() => None,
            Value::String(text) => Some(text),
            _ => return Err(InvalidInput::new().with(field, "list.textInvalid").into()),
        };

        self.validate(field, value.as_deref()).await?;

        Ok(value)
    }
}

impl TextField {
    pub fn rules(&self) -> Vec<Rule> {
        let mut rules = Vec::new();

        if self.required {
            rules.push(Rule::required());
        }

        if let Some(max_length) = self.max_length {
            rules.push(Rule::max_length(max_length));
        }

        rules
    }

    pub async fn validate(&self, field: &str, value: Option<&str>) -> laravel::Result<()> {
        validate_field(field, value.into(), self.required, self.rules()).await
    }

    pub async fn validate_required(
        &self,
        field: &str,
        value: Option<String>,
        required_message: &str,
    ) -> laravel::Result<String> {
        let Some(value) = value else {
            return Err(InvalidInput::new().with(field, required_message).into());
        };

        self.validate(field, Some(value.as_str())).await?;
        Ok(value)
    }
}

pub struct IntegerField {
    pub required: bool,
    pub min: Option<i32>,
    pub max: Option<i32>,
}
impl Field for IntegerField {
    type Output = Option<i32>;

    async fn parse(&self, field: &str, value: Value) -> laravel::Result<Self::Output> {
        let invalid = || InvalidInput::new().with(field, "list.integerInvalid");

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

        self.validate(field, value).await?;

        Ok(value)
    }
}

pub const SORT: IntegerField = IntegerField {
    required: false,
    min: Some(0),
    max: None,
};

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
