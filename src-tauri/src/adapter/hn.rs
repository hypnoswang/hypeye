use super::generic::GenericAdapter;
use super::RawContent;
use super::SiteAdapter;

/// Adapter for Hacker News, using the unofficial RSS feed at `https://hnrss.org/frontpage`.
pub struct HackerNewsAdapter {
    generic: GenericAdapter,
}

impl HackerNewsAdapter {
    pub fn new() -> Self {
        Self {
            generic: GenericAdapter::new(
                "hacker_news",
                "Hacker News",
                "https://news.ycombinator.com/",
                "https://hnrss.org/frontpage",
            ),
        }
    }
}

impl Default for HackerNewsAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl SiteAdapter for HackerNewsAdapter {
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
