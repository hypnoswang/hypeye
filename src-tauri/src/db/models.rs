use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// A content source site (RSS / HTML scraper).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Site {
    pub id: i64,
    pub name: String,
    pub display_name: String,
    pub base_url: String,
    pub adapter_type: String,
    pub proxy_rule: Option<String>,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
}

/// A fetched content item.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Content {
    pub id: i64,
    pub site_id: i64,
    pub title: String,
    pub url: String,
    pub original_text: String,
    pub summary: Option<String>,
    pub category: Option<String>,
    pub translation: Option<String>,
    pub author: Option<String>,
    pub published_at: Option<DateTime<Utc>>,
    pub crawled_at: DateTime<Utc>,
    pub ai_status: String,
    pub raw_html: Option<String>,
}

/// Per-user state for a content item (read/favorite/tags).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserState {
    pub content_id: i64,
    pub is_read: bool,
    pub is_favorited: bool,
    pub read_at: Option<DateTime<Utc>>,
    pub tags: Option<String>,
}

/// Key-value configuration entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub key: String,
    pub value: String,
    pub updated_at: DateTime<Utc>,
}
