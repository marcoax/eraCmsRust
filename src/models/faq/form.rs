use laravel::db;
use laravel::model::{create, update};
use serde_json::{Map, Value};

use super::{Faq, FaqInput};
use crate::admin_fields::resolve_optional;
use crate::admin_form::{self, AdminForm, AdminSection, FormField};
use crate::config::website_locales::WebsiteLocales;
use crate::models::AdminUser;
use crate::models::media::claim_media;

impl AdminForm for Faq {
    type Input = FaqInput;

    async fn fields(faq: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        let spec = Self::field_spec();
        let stored = faq.and_then(|faq| faq.image_media_id);
        let image = admin_form::media_upload(Self::SECTION, "image_media_id", &spec, stored).await?;

        Ok(spec.form_fields_with([("image_media_id", image)]))
    }

    async fn extra_values(faq: Option<&Faq>) -> laravel::Result<Map<String, Value>> {
        Faq::text_form_values(faq).await
    }

    async fn create_record(mut input: FaqInput, _: &AdminUser) -> laravel::Result<Self> {
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;
        let image = resolve_optional(input.image_media_id, None);
        let sort = resolve_optional(input.sort, None);

        db::transaction(async |_| {
            claim_media::<Self>(None, &[("image_media_id", image)]).await?;
            let faq = create!(Faq {
                image_media_id: image,
                sort: sort,
                is_active: input.is_active,
            })
            .await?;
            faq.save_texts(&texts).await?;

            Ok(faq)
        })
        .await
    }

    async fn update_record(mut self, mut input: FaqInput, _: &AdminUser) -> laravel::Result<()> {
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;
        let image = resolve_optional(input.image_media_id, self.image_media_id);
        let sort = resolve_optional(input.sort, self.sort);

        db::transaction(async |_| {
            claim_media::<Self>(Some(self.id), &[("image_media_id", image)]).await?;
            update!(self {
                image_media_id: image,
                sort: sort,
                is_active: input.is_active,
            })
            .await?;
            self.save_texts(&texts).await
        })
        .await
    }
}
