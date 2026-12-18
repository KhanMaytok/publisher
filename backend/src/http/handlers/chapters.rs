use laravel::head::{self, Head, OgImage, OgType};
use laravel::inertia::{self, Page, props};
use pulldown_cmark::{Parser, html};
use serde_json::json;

use crate::models::{Chapter, Novel};

pub async fn show(novel: Novel, chapter: Chapter) -> laravel::Result<Page> {
    laravel::abort_unless(novel.published && chapter.published, 404)?;

    let chapters = novel
        .chapters()
        .filter(Chapter::published.eq(true))
        .order_by(Chapter::position.asc())
        .order_by(Chapter::id.asc())
        .get()
        .await?;

    let index = chapters.iter().position(|entry| entry.id == chapter.id).unwrap_or(0);
    let previous = index.checked_sub(1).and_then(|position| chapters.get(position));
    let next = chapters.get(index + 1);

    let mut body_html = String::new();
    html::push_html(&mut body_html, Parser::new(&chapter.body));

    head::merge(
        Head::new()
            .title(&chapter.title)
            .description(format!(
                "Capítulo {} de {} de «{}»: {}",
                index + 1,
                chapters.len(),
                novel.title,
                chapter.title
            ))
            .og_type(OgType::Article)
            .og_image(OgImage::new(&novel.cover).alt(&novel.title)),
    );

    Ok(inertia::render(
        "Chapter",
        props! {
            novel => json!({ "slug": novel.slug, "title": novel.title }),
            chapter => json!({
                "slug": chapter.slug,
                "title": chapter.title,
                "body_html": body_html,
            }),
            index,
            total => chapters.len(),
            previous => previous.map(|entry| json!({ "slug": entry.slug, "title": entry.title })),
            next => next.map(|entry| json!({ "slug": entry.slug, "title": entry.title })),
        },
    ))
}
