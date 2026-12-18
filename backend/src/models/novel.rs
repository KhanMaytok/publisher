use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use crate::models::Chapter;

#[model(route_key = "slug")]
pub struct Novel {
    pub id: i64,
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub cover: String,
    #[default]
    pub position: i64,
    #[default]
    pub published: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub chapters: HasMany<Chapter>,
}
