use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::validation::{Field, Rule, RuleError, Rules, ValidRequest, ValidatesRequest, ValidationRule};
use serde::Serialize;

use crate::admin_form::AdminSection;
use crate::admin_list::Sections;
use crate::models::{AdminUser, Article, Example, Media, UploadField, image_dimensions};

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
    let field = upload_field(&request).or_abort(404)?;
    let media = Media::upload(&upload.file, field).await?;

    Ok(Json(StoredMedia { id: media.id }))
}

/// The upload field the route names: any other section or field is refused.
fn upload_field(request: &Request) -> Option<UploadField> {
    let field = request.route("field")?;
    match request.route("section")? {
        Article::SECTION => Article::upload_field(field),
        Example::SECTION => Example::upload_field(field),
        _ => None,
    }
}

/// Both forms upload through this route, so it asks for edit access to the section, as PHP `AdminCrudRole`, and for the
/// create or the edit action: an unknown section is a 404.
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
        let limits = upload_field(request).or_abort(404)?.limits;
        let mut file = vec![
            Rule::bail(),
            Rule::mimes(limits.extensions.iter().copied()).message("media.wrongType"),
            Rule::max_kilobytes(limits.max_kilobytes).message("media.tooLarge"),
        ];
        if let Some(max_dimension) = limits.max_dimension {
            file.insert(1, Rule::image().message("media.wrongType"));
            file.push(Rule::custom(MaxDimension(max_dimension)));
        }

        Ok(rules.field("file", file))
    }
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
