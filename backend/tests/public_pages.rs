use app::models::Novel;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn novel(slug: &str, title: &str, published: bool) -> laravel::Result<Novel> {
    create!(Novel {
        slug,
        title,
        summary: "Resumen de prueba",
        cover: format!("/portadas/{slug}.webp"),
        position: 1,
        published,
    })
    .await
}

#[laravel::test]
async fn the_catalog_lists_published_novels(app: Application) -> laravel::Result<()> {
    let visible = novel("visible", "Visible", true).await?;
    novel("oculta", "Oculta", false).await?;
    create!(visible.chapters() { slug: "uno", title: "Uno", position: 1, body: "Uno", published: true }).await?;
    create!(visible.chapters() { slug: "dos", title: "Dos", position: 2, body: "Dos", published: false }).await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Catalog")
        .has_count("novels", 1)
        .equals("novels.0.slug", "visible")
        .has_count("novels.0.chapters", 1);

    Ok(())
}

#[laravel::test]
async fn the_novel_page_lists_only_published_chapters(app: Application) -> laravel::Result<()> {
    let book = novel("cartas", "Cartas", true).await?;
    create!(book.chapters() { slug: "uno", title: "Uno", position: 2, body: "Uno", published: true }).await?;
    create!(book.chapters() { slug: "dos", title: "Dos", position: 1, body: "Dos", published: true }).await?;
    create!(book.chapters() { slug: "tres", title: "Tres", position: 3, body: "Tres", published: false }).await?;

    app.get("/novelas/cartas/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Novel")
        .equals("novel.title", "Cartas")
        .has_count("chapters", 2)
        .equals("chapters.0.slug", "dos")
        .equals("chapters.1.slug", "uno");

    Ok(())
}

#[laravel::test]
async fn the_chapter_page_renders_markdown_and_navigation(app: Application) -> laravel::Result<()> {
    let book = novel("lago", "Lago", true).await?;
    create!(book.chapters() { slug: "uno", title: "Primero", position: 1, body: "Hola *mundo*", published: true })
        .await?;
    create!(book.chapters() { slug: "dos", title: "Segundo", position: 2, body: "Adiós", published: true }).await?;

    app.get("/novelas/lago/uno")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Chapter")
        .equals("novel.slug", "lago")
        .equals("chapter.slug", "uno")
        .equals("index", 0)
        .equals("total", 2)
        .equals("next.slug", "dos")
        .equals("previous", serde_json::Value::Null)
        .satisfies("chapter.body_html", |html: String| {
            html.contains("<p>Hola <em>mundo</em></p>")
        });

    app.get("/novelas/lago/dos")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("index", 1)
        .equals("next", serde_json::Value::Null)
        .equals("previous.slug", "uno");

    Ok(())
}

#[laravel::test]
async fn unpublished_content_is_not_found(app: Application) -> laravel::Result<()> {
    let hidden = novel("oculta", "Oculta", false).await?;
    create!(hidden.chapters() { slug: "cap", title: "Cap", position: 1, body: "Cap", published: true }).await?;

    let visible = novel("visible", "Visible", true).await?;
    create!(visible.chapters() { slug: "borrador", title: "Borrador", position: 1, body: "Borrador", published: false }).await?;

    app.get("/novelas/oculta").await.assert_not_found();
    app.get("/novelas/oculta/cap").await.assert_not_found();
    app.get("/novelas/visible/borrador").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn missing_novels_and_chapters_are_not_found(app: Application) {
    app.get("/novelas/no-existe").await.assert_not_found();
    app.get("/novelas/no-existe/tampoco").await.assert_not_found();
}

#[laravel::test]
async fn pages_have_social_metadata(app: Application) -> laravel::Result<()> {
    let book = novel("cartas", "Cartas", true).await?;
    create!(book.chapters() { slug: "uno", title: "Uno", position: 1, body: "Uno", published: true }).await?;

    app.get("/")
        .await
        .assert_head()
        .title("Publisher")
        .meta("description", "Novelas por capítulos de Publisher.")
        .has("canonical")
        .has("og:title")
        .has("twitter:card");

    app.get("/novelas/cartas")
        .await
        .assert_head()
        .title("Cartas · Publisher")
        .meta("description", "Resumen de prueba")
        .meta("og:title", "Cartas · Publisher")
        .has("og:image")
        .has("canonical");

    app.get("/novelas/cartas/uno")
        .await
        .assert_head()
        .title("Uno · Publisher")
        .meta("description", "Capítulo 1 de 1 de «Cartas»: Uno")
        .has("og:image");

    Ok(())
}
