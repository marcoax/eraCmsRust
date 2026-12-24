use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::validation::{Field, Rule, RuleError, Rules, ValidRequest, ValidatesRequest, ValidationRule};
use serde::Serialize;

use crate::admin_list::Sections;
use crate::models::{AdminUser, Media, UploadField, image_dimensions};

/// A file the upload field of an admin form sends as soon as it is chosen, before the form is saved.
#[laravel::input]
pub struct MediaUpload {
    file: UploadedFile,
}

#[derive(Serialize)]
pub struct StoredMedia {
    id: u64,
}

/// Stores the file as the section's field asks and answers with the id the form then saves, on the create page too.
pub async fn store(upload: ValidRequest<MediaUpload>) -> laravel::Result<Json<StoredMedia>> {
    let (upload, request) = upload.into_parts();
    let field = upload_field(&request).await?;
    let media = Media::upload(&upload.file, field).await?;

    Ok(Json(StoredMedia { id: media.id }))
}

async fn upload_field(request: &Request) -> laravel::Result<UploadField> {
    let registry = laravel::resolve::<Sections>().await?;

    let section = request
        .route("section")
        .and_then(|key| registry.find(key))
        .or_abort(404)?;

    if section.routes.form.is_none() {
        laravel::abort!(404);
    }

    let spec = (section.routes.field_spec)();
    let field = request.route("field").or_abort(404)?;

    spec.get(field).or_abort(404)
}

/// Uploads can start on either the create or the edit page, before a record is saved.
impl ValidatesRequest for MediaUpload {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let Some(admin_user) = request.user::<AdminUser>().await? else {
            return Ok(false);
        };
        let registry = laravel::resolve::<Sections>().await?;
        let section = request
            .route("section")
            .and_then(|key| registry.find(key))
            .or_abort(404)?;

        let actions = &section.actions;

        Ok(section.is_editable_by(&admin_user)
            && (actions.create.allows(&admin_user) || actions.edit.allows(&admin_user)))
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let field = upload_field(request).await?;

        Ok(rules.field("file", file_rules(&self.file, field).await?))
    }
}

/// What a file must be to fill `field`.
pub(super) async fn file_rules(file: &UploadedFile, field: UploadField) -> laravel::Result<Vec<Rule>> {
    let limits = field.limits;
    let over_limit = file.size() > limits.max_kilobytes as u64 * 1024;
    let ole_document = field.is_ole_document(file);
    let mut rules = vec![Rule::bail()];
    // A Word document over the limit is still a Word document: the size rule names the error.
    if !(ole_document && over_limit) && !field.is_word_document_in_ole(file).await? {
        rules.push(Rule::mimes(limits.extensions.iter().copied()).message("media.wrongType"));
    }
    rules.push(Rule::max_kilobytes(limits.max_kilobytes).message("media.tooLarge"));
    if let Some(max_dimension) = limits.max_dimension {
        rules.insert(1, Rule::image().message("media.wrongType"));
        rules.push(Rule::custom(MaxDimension(max_dimension)));
    }

    Ok(rules)
}

/// An image whose width and height are both within the limit, as Laravel PHP
/// `dimensions:max_width=…,max_height=…`, which laravel-rust lacks.
struct MaxDimension(u32);

impl ValidationRule for MaxDimension {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(file) = field.value.and_then(|value| value.as_file()) else {
            return Ok(());
        };
        match image_dimensions(file).await? {
            Some((width, height)) if width.max(height) <= self.0 => Ok(()),
            _ => Err(field.reject("media.tooWide")),
        }
    }
}
