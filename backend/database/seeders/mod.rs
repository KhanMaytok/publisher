use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Chapter, Novel, User};

mod sample_content;

use sample_content::NOVELS;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let email = std::env::var("ADMIN_EMAIL").unwrap_or_else(|_| "admin@example.com".to_owned());
    let password = std::env::var("ADMIN_PASSWORD").unwrap_or_else(|_| "password".to_owned());

    if User::query().filter(User::email.eq(&email)).first().await?.is_none() {
        create!(User {
            name: "Admin",
            email: &email,
            email_verified_at: laravel::now(),
            password: password.as_str(),
        })
        .await?;
    }

    for seed in NOVELS {
        if Novel::query()
            .filter(Novel::slug.eq(seed.slug))
            .first()
            .await?
            .is_some()
        {
            continue;
        }

        let novel = create!(Novel {
            slug: seed.slug,
            title: seed.title,
            summary: seed.summary,
            cover: seed.cover,
            position: seed.position,
            published: true,
        })
        .await?;

        for chapter in seed.chapters {
            create!(Chapter {
                novel: &novel,
                slug: chapter.slug,
                title: chapter.title,
                position: chapter.position,
                body: chapter.body,
                published: true,
            })
            .await?;
        }
    }

    Ok(())
}
