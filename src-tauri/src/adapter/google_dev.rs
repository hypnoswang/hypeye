use super::generic::GenericAdapter;
use super::RawContent;
use super::SiteAdapter;

/// Adapter for Google Developers Blog, using the official Atom feed at
/// `https://developers.googleblog.com/feeds/posts/default`.
pub struct GoogleDevAdapter {
    generic: GenericAdapter,
}

impl GoogleDevAdapter {
    pub fn new() -> Self {
        Self {
            generic: GenericAdapter::new(
                "google_dev",
                "Google Developers Blog",
                "https://developers.googleblog.com/",
                "https://developers.googleblog.com/feeds/posts/default",
            ),
        }
    }
}

impl Default for GoogleDevAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl SiteAdapter for GoogleDevAdapter {
    fn name(&self) -> &str {
        self.generic.name()
    }

    fn display_name(&self) -> &str {
        self.generic.display_name()
    }

    fn base_url(&self) -> &str {
        self.generic.base_url()
    }

    fn rss_url(&self) -> Option<&str> {
        self.generic.rss_url()
    }

    fn parse_rss(&self, feed_xml: &str) -> Result<Vec<RawContent>, String> {
        self.generic.parse_rss(feed_xml)
    }
}
