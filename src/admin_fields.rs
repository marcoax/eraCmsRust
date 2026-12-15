use laravel::validation::{InvalidInput, Rule, Rules};
use serde_json::Map;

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
        let mut rules = Rules::new().field(field, self.rules());
        if !self.required {
            rules = rules.nullable(field);
        }

        let input = Map::from_iter([(field.to_owned(), value.into())]);
        rules.validate(&input).await?;
        Ok(())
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
