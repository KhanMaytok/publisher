use std::collections::HashMap;

use laravel::db::{self, col};
use laravel::head::{self, Head, OgImage, OgType};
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

    // Every published chapter in one query, grouped in memory: the catalog needs each
    // novel's chapter links to offer "continue reading" from the browser's progress.
    let rows: Vec<(i64, String, String)> = db::table("chapters")
        .select(["novel_id", "slug", "title"])
        .filter(col("published").eq(true))
        .order_by(col("position"))
        .order_by(col("id"))
        .get()
        .await?;
    let mut chapters_by_novel: HashMap<i64, Vec<(String, String)>> = HashMap::new();
    for (novel_id, slug, title) in rows {
        chapters_by_novel.entry(novel_id).or_default().push((slug, title));
    }

    let catalog = novels
        .iter()
        .map(|novel| {
            let chapters = chapters_by_novel.get(&novel.id).map(Vec::as_slice).unwrap_or(&[]);
            json!({
                "slug": novel.slug,
                "title": novel.title,
                "summary": novel.summary,
                "cover": novel.cover,
                "chapters": chapters
                    .iter()
                    .map(|(slug, title)| json!({ "slug": slug, "title": title }))
                    .collect::<Vec<_>>(),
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

    head::merge(
        Head::new()
            .title(&novel.title)
            .description(&novel.summary)
            .og_type(OgType::Book)
            .og_image(OgImage::new(&novel.cover).alt(&novel.title)),
    );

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
