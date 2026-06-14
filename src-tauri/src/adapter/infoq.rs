use super::generic::GenericAdapter;
use super::RawContent;
use super::SiteAdapter;

/// Adapter for InfoQ, using the RSS feed at `https://feed.infoq.com/`.
pub struct InfoqAdapter {
    generic: GenericAdapter,
}

impl InfoqAdapter {
    pub fn new() -> Self {
        Self {
            generic: GenericAdapter::new(
                "infoq",
                "InfoQ",
                "https://www.infoq.com/",
                "https://feed.infoq.com/",
            ),
        }
    }
}

impl Default for InfoqAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl SiteAdapter for InfoqAdapter {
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
