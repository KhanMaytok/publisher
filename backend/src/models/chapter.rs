use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Novel;

#[model(route_key = "slug")]
pub struct Chapter {
    pub id: i64,
    pub novel_id: i64,
    pub slug: String,
    pub title: String,
    #[default]
    pub position: i64,
    pub body: String,
    #[default]
    pub published: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub novel: BelongsTo<Novel>,
}
