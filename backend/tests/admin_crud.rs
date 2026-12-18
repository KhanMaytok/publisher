use app::models::{Chapter, Novel, User};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_can_create_a_novel(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let admin = User::factory().create().await?;

    app.post("/admin/novels")
        .acting_as(&admin)
        .attach("cover", Attachment::fake_image("cover.png", 640, 960))
        .form([
            ("title", "Nueva novela"),
            ("slug", "nueva-novela"),
            ("summary", "Una sinopsis"),
            ("position", "3"),
            ("published", "1"),
        ])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/novels/Index")
        .flash("toast", "Novela creada.");

    let novel = Novel::query()
        .filter(Novel::slug.eq("nueva-novela"))
        .first_or_fail()
        .await?;
    assert_eq!(novel.title, "Nueva novela");
    assert_eq!(novel.position, 3);
    assert!(novel.published);
    assert!(
        novel.cover.ends_with(".webp"),
        "cover should be converted to webp: {}",
        novel.cover
    );

    let path = novel
        .cover
        .strip_prefix("/storage/")
        .expect("cover lives on the public disk");
    disk.assert_exists(path).await;

    Ok(())
}

#[laravel::test]
async fn novels_are_validated(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    create!(Novel {
        slug: "repetida",
        title: "Repetida",
        summary: "x",
        cover: "/portadas/repetida.webp"
    })
    .await?;

    app.post("/admin/novels")
        .acting_as(&admin)
        .from("/admin/novels/create")
        .attach("cover", Attachment::fake_image("cover.png", 640, 960))
        .form([("title", ""), ("slug", "repetida"), ("summary", "x")])
        .await
        .assert_redirect_back_with_errors(&["title", "slug"]);

    Ok(())
}

#[laravel::test]
async fn cover_uploads_must_be_images(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.post("/admin/novels")
        .acting_as(&admin)
        .from("/admin/novels/create")
        .attach("cover", Attachment::fake("cover.png", 10))
        .form([("title", "X"), ("slug", "x"), ("summary", "x")])
        .await
        .assert_redirect_back_with_errors(&["cover"]);

    Ok(())
}

#[laravel::test]
async fn admins_can_update_a_novel(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let admin = User::factory().create().await?;

    app.post("/admin/novels")
        .acting_as(&admin)
        .attach("cover", Attachment::fake_image("cover.png", 640, 960))
        .form([
            ("title", "Original"),
            ("slug", "original"),
            ("summary", "Sinopsis"),
            ("position", "1"),
            ("published", "1"),
        ])
        .await
        .assert_redirect_to("/admin/novels");

    let novel = Novel::query()
        .filter(Novel::slug.eq("original"))
        .first_or_fail()
        .await?;
    let old_path = novel
        .cover
        .strip_prefix("/storage/")
        .expect("cover lives on the public disk")
        .to_owned();
    disk.assert_exists(old_path.as_str()).await;

    app.put(format!("/admin/novels/{}", novel.slug))
        .acting_as(&admin)
        .attach("cover", Attachment::fake_image("new.png", 640, 960))
        .form([
            ("title", "Actualizada"),
            ("slug", "original"),
            ("summary", "Otra sinopsis"),
            ("position", "0"),
            ("published", "1"),
        ])
        .await
        .assert_redirect_to("/admin/novels");

    let updated = Novel::find_or_fail(novel.id).await?;
    assert_eq!(updated.title, "Actualizada");
    assert_ne!(updated.cover, novel.cover);
    disk.assert_missing(&old_path).await;
    disk.assert_exists(updated.cover.strip_prefix("/storage/").unwrap())
        .await;

    Ok(())
}

#[laravel::test]
async fn admins_can_delete_a_novel_with_its_chapters(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let novel = create!(Novel {
        slug: "borrar",
        title: "Borrar",
        summary: "x",
        cover: "/portadas/borrar.webp"
    })
    .await?;
    let chapter =
        create!(novel.chapters() { slug: "cap", title: "Cap", position: 1, body: "x", published: true }).await?;

    app.delete(format!("/admin/novels/{}", novel.slug))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/novels");

    assert!(Novel::find(novel.id).await?.is_none());
    assert!(Chapter::find(chapter.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn admins_can_manage_chapters(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let novel = create!(Novel {
        slug: "libro",
        title: "Libro",
        summary: "x",
        cover: "/portadas/libro.webp"
    })
    .await?;
    let other = create!(Novel {
        slug: "otro",
        title: "Otro",
        summary: "x",
        cover: "/portadas/otro.webp"
    })
    .await?;

    app.post("/admin/novels/libro/chapters")
        .acting_as(&admin)
        .form([
            ("title", "Primero"),
            ("slug", "primero"),
            ("position", "1"),
            ("body", "# Hola"),
            ("published", "1"),
        ])
        .await
        .assert_redirect_to("/admin/novels/libro/chapters");

    let chapter = novel
        .chapters()
        .filter(Chapter::slug.eq("primero"))
        .first_or_fail()
        .await?;
    assert_eq!(chapter.title, "Primero");
    assert_eq!(chapter.body, "# Hola");
    assert!(chapter.published);

    app.post("/admin/novels/libro/chapters")
        .acting_as(&admin)
        .from("/admin/novels/libro/chapters/create")
        .form([
            ("title", "Duplicado"),
            ("slug", "primero"),
            ("position", "2"),
            ("body", "x"),
            ("published", "1"),
        ])
        .await
        .assert_redirect_back_with_errors(&["slug"]);

    // The chapter exists only under `libro`, so scoped bindings must not resolve it under `otro`.
    app.get("/admin/novels/otro/chapters/primero/edit")
        .acting_as(&admin)
        .await
        .assert_not_found();

    app.post("/admin/novels/otro/chapters")
        .acting_as(&admin)
        .form([
            ("title", "Mismo slug"),
            ("slug", "primero"),
            ("position", "1"),
            ("body", "x"),
            ("published", "1"),
        ])
        .await
        .assert_redirect_to("/admin/novels/otro/chapters");

    app.get("/admin/novels/libro/chapters")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/chapters/Index")
        .has_count("chapters", 1);

    app.put("/admin/novels/libro/chapters/primero")
        .acting_as(&admin)
        .form([
            ("title", "Renombrado"),
            ("slug", "primero"),
            ("position", "1"),
            ("body", "x"),
            ("published", "0"),
        ])
        .await
        .assert_redirect_to("/admin/novels/libro/chapters");

    let updated = Chapter::find_or_fail(chapter.id).await?;
    assert_eq!(updated.title, "Renombrado");
    assert!(!updated.published);

    app.delete("/admin/novels/libro/chapters/primero")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/novels/libro/chapters");

    assert!(Chapter::find(chapter.id).await?.is_none());
    assert!(other.chapters().count().await? == 1);

    Ok(())
}

#[laravel::test]
async fn admins_can_reorder_and_publish_chapters(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let novel = create!(Novel {
        slug: "libro",
        title: "Libro",
        summary: "x",
        cover: "/portadas/libro.webp"
    })
    .await?;
    let one = create!(novel.chapters() { slug: "uno", title: "Uno", position: 1, body: "x", published: true }).await?;
    let two = create!(novel.chapters() { slug: "dos", title: "Dos", position: 2, body: "x", published: true }).await?;

    app.put("/admin/novels/libro/chapters/order")
        .acting_as(&admin)
        .json(json!({ "slugs": ["dos", "uno"] }))
        .await
        .assert_redirect_to("/admin/novels/libro/chapters");

    assert_eq!(Chapter::find_or_fail(one.id).await?.position, 2);
    assert_eq!(Chapter::find_or_fail(two.id).await?.position, 1);

    app.put("/admin/novels/libro/chapters/publish")
        .acting_as(&admin)
        .json(json!({ "slugs": ["uno"], "published": false }))
        .await
        .assert_redirect_to("/admin/novels/libro/chapters");

    assert!(!Chapter::find_or_fail(one.id).await?.published);
    assert!(Chapter::find_or_fail(two.id).await?.published);

    Ok(())
}
