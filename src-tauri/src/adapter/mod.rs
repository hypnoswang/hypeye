pub mod generic;
pub mod github_trending;
pub mod google_dev;
pub mod hn;
pub mod infoq;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Raw content item before database insertion.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawContent {
    pub title: String,
    pub url: String,
    pub original_text: String,
    pub author: Option<String>,
    pub published_at: Option<DateTime<Utc>>,
    pub raw_html: Option<String>,
}

/// Result of a crawl operation for a single site.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrawlResult {
    pub site_name: String,
    pub items_found: usize,
    pub items_new: usize,
    pub error: Option<String>,
}

/// Each site adapter must implement this trait.
pub trait SiteAdapter: Send + Sync {
    /// Unique identifier (e.g. "hacker_news").
    fn name(&self) -> &str;

    /// Human-readable name (e.g. "Hacker News").
    fn display_name(&self) -> &str;

    /// Base URL of the site.
    fn base_url(&self) -> &str;

    /// RSS/Atom feed URL, if supported. Return `None` for HTML-only sites.
    fn rss_url(&self) -> Option<&str>;

    /// Parse a raw RSS/Atom feed string into content items.
    fn parse_rss(&self, feed_xml: &str) -> Result<Vec<RawContent>, String>;

    /// Parse an HTML page into content items (fallback when RSS is unavailable
    /// or for sites that don't provide feeds).
    fn parse_html(&self, _html: &str) -> Result<Vec<RawContent>, String> {
        Err("HTML parsing not implemented for this adapter".into())
    }
}
