use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::models::{Chapter, Novel};

#[laravel::input]
#[validate(authenticated)]
pub struct ChapterForm {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required, max_length(255), alpha_dash)]
    pub slug: String,
    #[serde(default)]
    #[validate(min_value(0))]
    pub position: i64,
    #[validate(required)]
    pub body: String,
    #[serde(default)]
    pub published: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReorderChapters {
    #[validate(required, min_items(1))]
    pub slugs: Vec<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct PublishChapters {
    pub published: bool,
    #[validate(required, min_items(1))]
    pub slugs: Vec<String>,
}

pub async fn reorder(novel: Novel, Valid(form): Valid<ReorderChapters>) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        for (index, slug) in form.slugs.iter().enumerate() {
            if let Some(mut chapter) = novel.chapters().filter(Chapter::slug.eq(slug)).first().await? {
                update!(chapter {
                    position: (index + 1) as i64
                })
                .await?;
            }
        }

        Ok(())
    })
    .await?;

    inertia::flash("toast", "Orden actualizado.")?;

    Ok(Redirect::to(format!("/admin/novels/{}/chapters", novel.slug)))
}

pub async fn publish(novel: Novel, Valid(form): Valid<PublishChapters>) -> laravel::Result<Redirect> {
    update!(novel.chapters().filter(Chapter::slug.is_in(&form.slugs)) {
        published: form.published,
    })
    .await?;

    inertia::flash(
        "toast",
        if form.published {
            "Capítulos publicados."
        } else {
            "Capítulos despublicados."
        },
    )?;

    Ok(Redirect::to(format!("/admin/novels/{}/chapters", novel.slug)))
}

pub async fn index(novel: Novel) -> laravel::Result<Page> {
    let chapters = novel
        .chapters()
        .order_by(Chapter::position.asc())
        .order_by(Chapter::id.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "admin/chapters/Index",
        props! {
            novel => json!({ "id": novel.id, "slug": novel.slug, "title": novel.title }),
            chapters => chapters
                .iter()
                .map(|chapter| json!({
                    "id": chapter.id,
                    "slug": chapter.slug,
                    "title": chapter.title,
                    "position": chapter.position,
                    "published": chapter.published,
                }))
                .collect::<Vec<_>>(),
        },
    ))
}

pub async fn create(novel: Novel) -> laravel::Result<Page> {
    let next_position = novel.chapters().count().await? + 1;

    Ok(inertia::render(
        "admin/chapters/Form",
        props! {
            novel => json!({ "slug": novel.slug, "title": novel.title }),
            next_position => next_position as i64,
        },
    ))
}

pub async fn store(novel: Novel, Valid(form): Valid<ChapterForm>) -> laravel::Result<Redirect> {
    if novel.chapters().filter(Chapter::slug.eq(&form.slug)).exists().await? {
        invalid!(slug => "Ya existe un capítulo con este slug en esta novela.");
    }

    create!(novel.chapters() {
        slug: &form.slug,
        title: &form.title,
        position: form.position,
        body: &form.body,
        published: form.published,
    })
    .await?;

    inertia::flash("toast", "Capítulo creado.")?;

    Ok(Redirect::to(format!("/admin/novels/{}/chapters", novel.slug)))
}

pub async fn edit(novel: Novel, chapter: Chapter) -> Page {
    inertia::render(
        "admin/chapters/Form",
        props! {
            novel => json!({ "slug": novel.slug, "title": novel.title }),
            chapter => json!({
                "slug": chapter.slug,
                "title": chapter.title,
                "position": chapter.position,
                "body": chapter.body,
                "published": chapter.published,
            }),
        },
    )
}

pub async fn update(novel: Novel, mut chapter: Chapter, Valid(form): Valid<ChapterForm>) -> laravel::Result<Redirect> {
    let taken = novel
        .chapters()
        .filter(Chapter::slug.eq(&form.slug))
        .filter(Chapter::id.ne(chapter.id))
        .exists()
        .await?;

    if taken {
        invalid!(slug => "Ya existe un capítulo con este slug en esta novela.");
    }

    update!(chapter {
        title: &form.title,
        slug: &form.slug,
        position: form.position,
        body: &form.body,
        published: form.published,
    })
    .await?;

    inertia::flash("toast", "Capítulo actualizado.")?;

    Ok(Redirect::to(format!("/admin/novels/{}/chapters", novel.slug)))
}

pub async fn destroy(novel: Novel, chapter: Chapter) -> laravel::Result<Redirect> {
    chapter.delete().await?;

    inertia::flash("toast", "Capítulo eliminado.")?;

    Ok(Redirect::to(format!("/admin/novels/{}/chapters", novel.slug)))
}
