pub mod novels;

use laravel::http::UploadedFile;
use laravel::prelude::*;

#[laravel::auth::page(home)]
pub async fn dashboard() -> Redirect {
    Redirect::to("/admin/novels")
}

pub async fn store_cover(file: UploadedFile) -> laravel::Result<String> {
    let path = file.store("covers").disk("public").await?;

    // shortcut: the public disk is served at /storage; update this if the mount moves.
    Ok(format!("/storage/{path}"))
}

pub fn cover_path(cover: &str) -> Option<&str> {
    cover.strip_prefix("/storage/")
}
