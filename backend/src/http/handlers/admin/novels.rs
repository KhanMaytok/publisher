use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;

use crate::http::handlers::admin::{cover_path, store_cover};
use crate::models::Novel;

pub mod chapters;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreNovel {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required, max_length(255), alpha_dash, unique(Novel::slug))]
    pub slug: String,
    #[validate(required)]
    pub summary: String,
    #[validate(required, image, max_kilobytes(5120))]
    pub cover: UploadedFile,
    #[serde(default)]
    #[validate(min_value(0))]
    pub position: i64,
    #[serde(default)]
    pub published: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateNovel {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required, max_length(255), alpha_dash, unique(Novel::slug, ignore = route("novel")))]
    pub slug: String,
    #[validate(required)]
    pub summary: String,
    #[validate(image, max_kilobytes(5120))]
    pub cover: Option<UploadedFile>,
    #[serde(default)]
    #[validate(min_value(0))]
    pub position: i64,
    #[serde(default)]
    pub published: bool,
}

pub async fn index() -> laravel::Result<Page> {
    let novels = Novel::query()
        .order_by(Novel::position.asc())
        .order_by(Novel::id.asc())
        .get()
        .await?;

    Ok(inertia::render("admin/novels/Index", props! { novels }))
}

pub async fn create() -> laravel::Result<Page> {
    let next_position = Novel::query().count().await? + 1;

    Ok(inertia::render(
        "admin/novels/Form",
        props! { next_position => next_position as i64 },
    ))
}

pub async fn store(Valid(form): Valid<StoreNovel>) -> laravel::Result<Redirect> {
    let cover = store_cover(form.cover).await?;

    create!(Novel {
        slug: &form.slug,
        title: &form.title,
        summary: &form.summary,
        cover: &cover,
        position: form.position,
        published: form.published,
    })
    .await?;

    inertia::flash("toast", "Novela creada.")?;

    Ok(Redirect::to("/admin/novels"))
}

pub async fn edit(novel: Novel) -> Page {
    inertia::render("admin/novels/Form", props! { novel })
}

pub async fn update(mut novel: Novel, Valid(form): Valid<UpdateNovel>) -> laravel::Result<Redirect> {
    let old_cover = novel.cover.clone();
    let cover = match form.cover {
        Some(file) => store_cover(file).await?,
        None => old_cover.clone(),
    };

    update!(novel {
        title: &form.title,
        slug: &form.slug,
        summary: &form.summary,
        cover: &cover,
        position: form.position,
        published: form.published,
    })
    .await?;

    if cover != old_cover
        && let Some(path) = cover_path(&old_cover)
    {
        storage::disk("public")?.delete(path).await?;
    }

    inertia::flash("toast", "Novela actualizada.")?;

    Ok(Redirect::to("/admin/novels"))
}

pub async fn destroy(novel: Novel) -> laravel::Result<Redirect> {
    let cover = novel.cover.clone();

    novel.delete().await?;

    if let Some(path) = cover_path(&cover) {
        storage::disk("public")?.delete(path).await?;
    }

    inertia::flash("toast", "Novela eliminada.")?;

    Ok(Redirect::to("/admin/novels"))
}
