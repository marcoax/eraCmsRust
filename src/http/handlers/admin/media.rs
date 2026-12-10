use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidRequest, ValidatesRequest};
use serde::Serialize;

use crate::models::{Article, Media, UploadField};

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
        "articles" => Article::upload_field(field),
        _ => None,
    }
}

/// Any Admin User may upload: the admin routes already require the admin login.
impl ValidatesRequest for MediaUpload {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let limits = upload_field(request).or_abort(404)?.limits;

        Ok(rules.field(
            "file",
            [
                Rule::mimes(limits.extensions.iter().copied()).message("media.wrongType"),
                Rule::max_kilobytes(limits.max_kilobytes).message("media.tooLarge"),
            ],
        ))
    }
}
