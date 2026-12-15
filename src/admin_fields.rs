use laravel::validation::{InvalidInput, Rule, Rules};
use serde_json::{Map, Value};

async fn validate_field(field: &str, value: Value, required: bool, rules: Vec<Rule>) -> laravel::Result<()> {
    let mut rules = Rules::new().field(field, rules);
    if !required {
        rules = rules.nullable(field);
    }

    let input = Map::from_iter([(field.to_owned(), value)]);
    rules.validate(&input).await?;
    Ok(())
}

pub struct TextField {
    pub max_length: Option<usize>,
    pub required: bool,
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
