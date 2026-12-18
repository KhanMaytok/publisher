use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::models::{Chapter, Novel};

pub async fn index() -> laravel::Result<Page> {
    let novels = Novel::query()
        .filter(Novel::published.eq(true))
        .with_count_where(Novel::chapters, Chapter::published.eq(true))
        .order_by(Novel::position.asc())
        .order_by(Novel::id.asc())
        .get()
        .await?;

    let catalog = novels
        .iter()
        .map(|novel| {
            json!({
                "slug": novel.slug,
                "title": novel.title,
                "summary": novel.summary,
                "cover": novel.cover,
                "chapter_count": novel.chapters.count(),
            })
        })
        .collect::<Vec<_>>();

    Ok(inertia::render("Catalog", props! { novels => catalog }))
}

pub async fn show(novel: Novel) -> laravel::Result<Page> {
    laravel::abort_unless(novel.published, 404)?;

    let chapters = novel
        .chapters()
        .filter(Chapter::published.eq(true))
        .order_by(Chapter::position.asc())
        .order_by(Chapter::id.asc())
        .get()
        .await?;

    head::merge(Head::new().title(&novel.title));

    Ok(inertia::render(
        "Novel",
        props! {
            novel => json!({
                "slug": novel.slug,
                "title": novel.title,
                "summary": novel.summary,
                "cover": novel.cover,
            }),
            chapters => chapters
                .iter()
                .map(|chapter| json!({ "slug": chapter.slug, "title": chapter.title }))
                .collect::<Vec<_>>(),
        },
    ))
}
