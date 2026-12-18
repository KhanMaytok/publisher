use std::collections::HashMap;
use std::fmt::Write as _;

use laravel::db::{self, col};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::url;
use laravel::view::Html;

use crate::models::Novel;

pub async fn sitemap() -> laravel::Result<Response> {
    let novels = Novel::query()
        .filter(Novel::published.eq(true))
        .order_by(Novel::position.asc())
        .order_by(Novel::id.asc())
        .get()
        .await?;

    let rows: Vec<(i64, String)> = db::table("chapters")
        .select(["novel_id", "slug"])
        .filter(col("published").eq(true))
        .order_by(col("position"))
        .order_by(col("id"))
        .get()
        .await?;
    let mut chapters_by_novel: HashMap<i64, Vec<String>> = HashMap::new();
    for (novel_id, slug) in rows {
        chapters_by_novel.entry(novel_id).or_default().push(slug);
    }

    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str("<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");
    push_url(&mut xml, "/");
    for novel in &novels {
        push_url(&mut xml, &format!("/novelas/{}/", novel.slug));
        for slug in chapters_by_novel.get(&novel.id).into_iter().flatten() {
            push_url(&mut xml, &format!("/novelas/{}/{}/", novel.slug, slug));
        }
    }
    xml.push_str("</urlset>\n");

    Ok(Html::raw(xml).with_header("content-type", "application/xml; charset=utf-8"))
}

pub async fn feed() -> laravel::Result<Response> {
    let name = laravel::config().app.name.clone();
    let novels = Novel::query()
        .filter(Novel::published.eq(true))
        .order_by(Novel::position.asc())
        .order_by(Novel::id.asc())
        .get()
        .await?;

    let rows: Vec<(i64, String, String, Timestamp)> = db::table("chapters")
        .select(["novel_id", "slug", "title", "updated_at"])
        .filter(col("published").eq(true))
        .order_by(col("position"))
        .order_by(col("id"))
        .get()
        .await?;
    let mut chapters_by_novel: HashMap<i64, Vec<(String, String, Timestamp)>> = HashMap::new();
    for (novel_id, slug, title, updated_at) in rows {
        chapters_by_novel
            .entry(novel_id)
            .or_default()
            .push((slug, title, updated_at));
    }

    struct Item {
        updated_at: Timestamp,
        title: String,
        link: String,
        description: String,
    }

    let mut items = Vec::new();
    for novel in &novels {
        let Some(chapters) = chapters_by_novel.get(&novel.id) else {
            continue;
        };
        let total = chapters.len();
        for (index, (slug, title, updated_at)) in chapters.iter().enumerate() {
            items.push(Item {
                updated_at: *updated_at,
                title: format!("{title} · {}", novel.title),
                link: url::to(&format!("/novelas/{}/{}/", novel.slug, slug)),
                description: format!("Capítulo {} de {} de «{}».", index + 1, total, novel.title),
            });
        }
    }
    items.sort_by_key(|item| std::cmp::Reverse(item.updated_at));
    items.truncate(30);

    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str("<rss version=\"2.0\" xmlns:atom=\"http://www.w3.org/2005/Atom\">\n<channel>\n");
    let _ = writeln!(xml, "<title>{}</title>", escape(&name));
    let _ = writeln!(xml, "<link>{}</link>", escape(&url::to("/")));
    let _ = writeln!(
        xml,
        "<description>{}</description>",
        escape(&format!("Novelas por capítulos de {name}."))
    );
    xml.push_str("<language>es</language>\n");
    let _ = writeln!(
        xml,
        "<atom:link href=\"{}\" rel=\"self\" type=\"application/rss+xml\" />",
        escape(&url::to("/feed.xml"))
    );
    for item in &items {
        let _ = writeln!(xml, "<item>");
        let _ = writeln!(xml, "<title>{}</title>", escape(&item.title));
        let _ = writeln!(xml, "<link>{}</link>", escape(&item.link));
        let _ = writeln!(xml, "<guid isPermaLink=\"true\">{}</guid>", escape(&item.link));
        let _ = writeln!(
            xml,
            "<pubDate>{}</pubDate>",
            item.updated_at.format("%a, %d %b %Y %H:%M:%S +0000")
        );
        let _ = writeln!(xml, "<description>{}</description>", escape(&item.description));
        xml.push_str("</item>\n");
    }
    xml.push_str("</channel>\n</rss>\n");

    Ok(Html::raw(xml).with_header("content-type", "application/rss+xml; charset=utf-8"))
}

fn push_url(xml: &mut String, path: &str) {
    let _ = writeln!(xml, "  <url><loc>{}</loc></url>", escape(&url::to(path)));
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
