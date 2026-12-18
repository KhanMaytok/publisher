use app::models::Novel;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn novel(slug: &str, published: bool) -> laravel::Result<Novel> {
    create!(Novel {
        slug,
        title: format!("Novela {slug}"),
        summary: "Resumen",
        cover: format!("/portadas/{slug}.webp"),
        published,
    })
    .await
}

#[laravel::test]
async fn the_sitemap_lists_only_published_content(app: Application) -> laravel::Result<()> {
    let visible = novel("visible", true).await?;
    let hidden = novel("oculta", false).await?;
    create!(visible.chapters() { slug: "uno", title: "Uno", position: 1, body: "x", published: true }).await?;
    create!(visible.chapters() { slug: "borrador", title: "Borrador", position: 2, body: "x", published: false })
        .await?;
    create!(hidden.chapters() { slug: "oculto", title: "Oculto", position: 1, body: "x", published: true }).await?;

    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "application/xml")
        .assert_see("/novelas/visible")
        .assert_see("/novelas/visible/uno")
        .assert_dont_see("/novelas/oculta")
        .assert_dont_see("borrador");

    Ok(())
}

#[laravel::test]
async fn the_feed_lists_published_chapters(app: Application) -> laravel::Result<()> {
    let visible = novel("visible", true).await?;
    let hidden = novel("oculta", false).await?;
    create!(visible.chapters() { slug: "uno", title: "Uno", position: 1, body: "x", published: true }).await?;
    create!(visible.chapters() { slug: "borrador", title: "Borrador", position: 2, body: "x", published: false })
        .await?;
    create!(hidden.chapters() { slug: "oculto", title: "Oculto", position: 1, body: "x", published: true }).await?;

    app.get("/feed.xml")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "application/rss+xml")
        .assert_see("<title>Uno · Novela visible</title>")
        .assert_see("Capítulo 1 de 1 de «Novela visible».")
        .assert_dont_see("Borrador")
        .assert_dont_see("Oculto");

    Ok(())
}
