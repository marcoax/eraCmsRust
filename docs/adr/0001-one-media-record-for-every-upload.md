# One media record for every upload

Every uploaded file, whatever field it comes from, becomes a row in a single `media` table and goes through one upload, validation, storage and thumbnail path; a content refers to it by id (e.g. `image_media_id`, `doc_media_id` on Article) instead of storing a file name. This departs from eraCms PHP, where `articles.image` and `articles.doc` hold a bare file name, and follows its newer Cover Image pattern (`image_media_id`), so that a gallery, the Media Library and front-end image variants can later reuse the same records without migrating data.
