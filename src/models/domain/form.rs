use serde_json::{Map, Value};

use laravel::db;
use laravel::model::{create, update};

use super::{DOMAIN, Domain, DomainInput, VALUE};
use crate::admin_form::{AdminForm, AdminSection, FormField};
use crate::config::website_locales::WebsiteLocales;

impl AdminForm for Domain {
    type Input = DomainInput;

    async fn fields(_record: Option<&Self>, _: &crate::models::AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(Self::field_spec().form_fields())
    }

    async fn extra_values(domain: Option<&Domain>) -> laravel::Result<Map<String, Value>> {
        Domain::text_form_values(domain).await
    }

    async fn create_record(mut input: DomainInput, _: &crate::models::AdminUser) -> laravel::Result<Self> {
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;

        let domain = DOMAIN.require("domain", input.domain.take())?;
        let value = VALUE.require("value", input.value.take())?;
        db::transaction(async |_| {
            let domain = create!(Domain {
                domain: domain.clone(),
                value: value.clone(),
                sort: input.sort.unwrap_or_default(),
                is_active: input.is_active,
            })
            .await?;
            domain.save_texts(&texts).await?;

            Ok(domain)
        })
        .await
    }

    async fn update_record(mut self, mut input: DomainInput, _: &crate::models::AdminUser) -> laravel::Result<()> {
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;
        let sort = input.sort.unwrap_or(self.sort);

        let domain = DOMAIN.require("domain", input.domain.take())?;
        let value = VALUE.require("value", input.value.take())?;
        db::transaction(async |_| {
            update!(self {
                domain: domain.clone(),
                value: value.clone(),
                sort: sort,
                is_active: input.is_active,
            })
            .await?;
            self.save_texts(&texts).await
        })
        .await
    }
}
