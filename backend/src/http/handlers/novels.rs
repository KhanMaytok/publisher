use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::models::{Chapter, Novel};

pub async fn index() -> laravel::Result<Page> {
    let novels = Novel::query()
        .filter(Novel::published.eq(true))
        .order_by(Novel::position.asc())
        .order_by(Novel::id.asc())
        .get()
        .await?;

    let mut catalog = Vec::with_capacity(novels.len());
    for novel in novels {
        let chapter_count = novel.chapters().filter(Chapter::published.eq(true)).count().await?;
        catalog.push(json!({
            "slug": novel.slug,
            "title": novel.title,
            "summary": novel.summary,
            "cover": novel.cover,
            "chapter_count": chapter_count,
        }));
    }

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
