use chrono::{DateTime, Utc};
use feed_rs::parser;

use crate::adapter::{RawContent, SiteAdapter};

/// A generic RSS/Atom feed adapter that can parse feed XML from any source.
///
/// Configured with `name`, `display_name`, `base_url`, and `rss_url`
/// to adapt any site that provides a standard RSS 2.0 or Atom feed.
pub struct GenericAdapter {
    pub name: String,
    pub display_name: String,
    pub base_url: String,
    pub rss_url: String,
}

impl GenericAdapter {
    pub fn new(name: &str, display_name: &str, base_url: &str, rss_url: &str) -> Self {
        Self {
            name: name.to_string(),
            display_name: display_name.to_string(),
            base_url: base_url.to_string(),
            rss_url: rss_url.to_string(),
        }
    }
}

impl SiteAdapter for GenericAdapter {
    fn name(&self) -> &str {
        &self.name
    }

    fn display_name(&self) -> &str {
        &self.display_name
    }

    fn base_url(&self) -> &str {
        &self.base_url
    }

    fn rss_url(&self) -> Option<&str> {
        Some(&self.rss_url)
    }

    fn parse_rss(&self, feed_xml: &str) -> Result<Vec<RawContent>, String> {
        let feed =
            parser::parse(feed_xml.as_bytes()).map_err(|e| format!("Failed to parse feed: {e}"))?;

        let items: Vec<RawContent> = feed
            .entries
            .into_iter()
            .map(|entry| {
                let title = entry
                    .title
                    .as_ref()
                    .map(|t| t.content.clone())
                    .unwrap_or_default();

                let url = entry
                    .links
                    .first()
                    .map(|l| l.href.clone())
                    .unwrap_or_default();

                // Prefer summary text; fall back to content body
                let original_text = entry
                    .summary
                    .as_ref()
                    .map(|s| s.content.clone())
                    .or_else(|| entry.content.as_ref().and_then(|c| c.body.clone()))
                    .unwrap_or_default();

                let author = entry.authors.first().map(|a| a.name.clone());

                let published_at: Option<DateTime<Utc>> = entry
                    .published
                    .or(entry.updated)
                    .map(|dt| dt.with_timezone(&Utc));

                RawContent {
                    title,
                    url,
                    original_text,
                    author,
                    published_at,
                    raw_html: None,
                }
            })
            .collect();

        Ok(items)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RSS_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0">
  <channel>
    <title>Test Feed</title>
    <link>http://example.com</link>
    <description>A test feed</description>
    <item>
      <title>Article One</title>
      <link>http://example.com/1</link>
      <description>Summary of article one</description>
      <author>author@example.com (Jane Doe)</author>
      <pubDate>Mon, 01 Jan 2024 00:00:00 GMT</pubDate>
    </item>
    <item>
      <title>Article Two</title>
      <link>http://example.com/2</link>
      <description>Summary of article two</description>
      <pubDate>Tue, 02 Jan 2024 00:00:00 GMT</pubDate>
    </item>
    <item>
      <title>Article Three</title>
      <link>http://example.com/3</link>
      <description>Summary of article three</description>
    </item>
  </channel>
</rss>"#;

    #[test]
    fn test_parse_rss_basic() {
        let adapter = GenericAdapter::new("test", "Test Feed", "http://example.com", "http://example.com/feed.xml");
        let items = adapter.parse_rss(RSS_XML).unwrap();

        assert_eq!(items.len(), 3);

        // First article
        assert_eq!(items[0].title, "Article One");
        assert_eq!(items[0].url, "http://example.com/1");
        assert_eq!(items[0].original_text, "Summary of article one");
        // feed-rs parses RSS <author> as Person with name from the content
        assert!(items[0].author.is_some());
        assert!(items[0].published_at.is_some());
        assert_eq!(items[0].raw_html, None);

        // Second article (no author)
        assert_eq!(items[1].title, "Article Two");
        assert_eq!(items[1].author, None);
        assert!(items[1].published_at.is_some());

        // Third article (no pubDate)
        assert_eq!(items[2].title, "Article Three");
        assert_eq!(items[2].published_at, None);
    }

    #[test]
    fn test_parse_rss_empty_feed() {
        let adapter =
            GenericAdapter::new("empty", "Empty Feed", "http://example.com", "http://example.com/feed.xml");
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0">
  <channel>
    <title>Empty Feed</title>
    <link>http://example.com</link>
    <description>No items</description>
  </channel>
</rss>"#;
        let items = adapter.parse_rss(xml).unwrap();
        assert!(items.is_empty());
    }

    #[test]
    fn test_parse_rss_invalid_xml() {
        let adapter =
            GenericAdapter::new("bad", "Bad Feed", "http://example.com", "http://example.com/feed.xml");
        let result = adapter.parse_rss("not valid xml at all");
        assert!(result.is_err());
    }
}
