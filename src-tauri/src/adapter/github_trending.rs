use chrono::Utc;

use crate::adapter::{RawContent, SiteAdapter};

pub struct GitHubTrendingAdapter;

impl GitHubTrendingAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl SiteAdapter for GitHubTrendingAdapter {
    fn name(&self) -> &str {
        "github_trending"
    }

    fn display_name(&self) -> &str {
        "GitHub Trending"
    }

    fn base_url(&self) -> &str {
        "https://github.com/trending"
    }

    fn rss_url(&self) -> Option<&str> {
        None
    }

    /// Parse RSS is not supported for GitHub Trending.
    fn parse_rss(&self, _feed_xml: &str) -> Result<Vec<RawContent>, String> {
        Err("GitHub Trending does not provide an RSS feed".into())
    }

    /// Parse the GitHub Trending HTML page.
    ///
    /// Selects each repo card via `article.Box-row` and extracts:
    /// - title: from `h2 a` text (trimmed)
    /// - url: "https://github.com" + href from the `h2 a` element
    /// - description: from `p` text (trimmed)
    /// - original_text: description, falling back to title
    /// - author: the organisation/username portion of the GitHub repo path
    fn parse_html(&self, html: &str) -> Result<Vec<RawContent>, String> {
        let document = scraper::Html::parse_document(html);

        let repo_selector = scraper::Selector::parse("article.Box-row")
            .map_err(|e| format!("Failed to parse repo selector: {}", e))?;

        let repos: Vec<_> = document.select(&repo_selector).collect();

        // Graceful degradation: if no repos found, return empty vec
        if repos.is_empty() {
            return Ok(Vec::new());
        }

        let title_selector = scraper::Selector::parse("h2 a")
            .map_err(|e| format!("Failed to parse title selector: {}", e))?;
        let desc_selector = scraper::Selector::parse("p")
            .map_err(|e| format!("Failed to parse description selector: {}", e))?;

        let mut items = Vec::with_capacity(repos.len());

        for repo in repos {
            // Extract title and URL from the h2 a element
            let title_elem = match repo.select(&title_selector).next() {
                Some(elem) => elem,
                None => continue,
            };

            let title = title_elem
                .text()
                .collect::<String>()
                .trim()
                .to_string();

            let href = match title_elem.value().attr("href") {
                Some(h) => h,
                None => continue,
            };
            let url = format!("https://github.com{}", href);

            // Extract description from the p element
            let description: String = repo
                .select(&desc_selector)
                .next()
                .map(|e| e.text().collect::<String>().trim().to_string())
                .unwrap_or_default();

            // Extract author from the repo path (first path segment after removing leading '/')
            // href looks like "/owner/repo"
            let author = href
                .trim_start_matches('/')
                .split('/')
                .next()
                .map(|s| s.to_string());

            let original_text = if description.is_empty() {
                title.clone()
            } else {
                description
            };

            items.push(RawContent {
                title,
                url,
                original_text,
                author,
                published_at: Some(Utc::now()),
                raw_html: None,
            });
        }

        Ok(items)
    }
}
