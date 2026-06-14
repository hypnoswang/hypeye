use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use chrono::Utc;
use tauri::AppHandle;
use tauri::Manager;

use crate::adapter::github_trending::GitHubTrendingAdapter;
use crate::adapter::google_dev::GoogleDevAdapter;
use crate::adapter::hn::HackerNewsAdapter;
use crate::adapter::infoq::InfoqAdapter;
use crate::adapter::{CrawlResult, RawContent, SiteAdapter};
use crate::config::ProxyConfig;
use crate::db::models::{Content, Site};
use crate::db::{queries, Db};
use crate::extractor;
use crate::fetcher;

/// Shared crawl status visible to the frontend.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CrawlStatus {
    pub running: bool,
    pub total_sites: usize,
    pub completed_sites: usize,
    pub total_items: usize,
    pub results: Vec<CrawlResult>,
}

impl Default for CrawlStatus {
    fn default() -> Self {
        Self {
            running: false,
            total_sites: 0,
            completed_sites: 0,
            total_items: 0,
            results: vec![],
        }
    }
}

/// Build the adapter registry mapping adapter type strings to trait objects.
fn build_registry() -> HashMap<String, Box<dyn SiteAdapter>> {
    let mut registry: HashMap<String, Box<dyn SiteAdapter>> = HashMap::new();

    let hn = HackerNewsAdapter::new();
    registry.insert(hn.name().to_string(), Box::new(hn));

    let infoq = InfoqAdapter::new();
    registry.insert(infoq.name().to_string(), Box::new(infoq));

    let google_dev = GoogleDevAdapter::new();
    registry.insert(google_dev.name().to_string(), Box::new(google_dev));

    let gh = GitHubTrendingAdapter::new();
    registry.insert(gh.name().to_string(), Box::new(gh));

    registry
}

/// Run a full crawl for all enabled sites.
///
/// This is the core crawling pipeline:
/// 1. Query the DB for enabled sites
/// 2. For each site, find the matching adapter
/// 3. Fetch RSS (or HTML fallback)
/// 4. Parse and insert into the DB
/// 5. Update the shared status as it runs
pub async fn run_crawl(
    db: &Db,
    proxy: Option<ProxyConfig>,
    status: &Arc<Mutex<CrawlStatus>>,
) -> Vec<CrawlResult> {
    let registry = build_registry();
    let client = match fetcher::build_client(proxy.as_ref()) {
        Ok(c) => c,
        Err(e) => {
            // Update status with error
            if let Ok(mut s) = status.lock() {
                s.running = false;
                s.results.push(CrawlResult {
                    site_name: "global".into(),
                    items_found: 0,
                    items_new: 0,
                    error: Some(e.clone()),
                });
            }
            return vec![CrawlResult {
                site_name: "global".into(),
                items_found: 0,
                items_new: 0,
                error: Some(e),
            }];
        }
    };

    let sites: Vec<Site> = {
        let conn = db.conn.lock().unwrap();
        crate::db::queries::list_sites(&conn)
            .unwrap_or_default()
            .into_iter()
            .filter(|s| s.enabled)
            .collect()
    };

    // Initialize status
    {
        let mut s = status.lock().unwrap();
        s.running = true;
        s.total_sites = sites.len();
        s.completed_sites = 0;
        s.total_items = 0;
        s.results.clear();
    }

    let mut results = Vec::with_capacity(sites.len());

    for site in &sites {
        let adapter = match registry.get(&site.adapter_type) {
            Some(a) => a,
            None => {
                let r = CrawlResult {
                    site_name: site.name.clone(),
                    items_found: 0,
                    items_new: 0,
                    error: Some(format!("Unknown adapter type: {}", site.adapter_type)),
                };
                if let Ok(mut s) = status.lock() {
                    s.completed_sites += 1;
                    s.results.push(r.clone());
                }
                results.push(r);
                continue;
            }
        };

        let raw_items = match crawl_site(&client, adapter).await {
            Ok(items) => items,
            Err(e) => {
                let r = CrawlResult {
                    site_name: site.name.clone(),
                    items_found: 0,
                    items_new: 0,
                    error: Some(e),
                };
                if let Ok(mut s) = status.lock() {
                    s.completed_sites += 1;
                    s.results.push(r.clone());
                }
                results.push(r);
                continue;
            }
        };

        let items_found = raw_items.len();
        let mut items_new = 0usize;

        {
            let conn = db.conn.lock().unwrap();
            for raw in &raw_items {
                let content = Content {
                    id: 0,
                    site_id: site.id,
                    title: raw.title.clone(),
                    url: raw.url.clone(),
                    original_text: raw.original_text.clone(),
                    summary: None,
                    category: None,
                    translation: None,
                    author: raw.author.clone(),
                    published_at: raw.published_at,
                    crawled_at: Utc::now(),
                    ai_status: "pending_analysis".to_string(),
                    raw_html: raw.raw_html.clone(),
                };
                // insert_content uses ON CONFLICT(url) DO NOTHING for dedup
                match crate::db::queries::insert_content(&conn, &content) {
                    Ok(id) if id > 0 => {
                        items_new += 1;
                    }
                    _ => {} // deduped or error
                }
            }
        }

        let r = CrawlResult {
            site_name: site.name.clone(),
            items_found,
            items_new,
            error: None,
        };

        if let Ok(mut s) = status.lock() {
            s.completed_sites += 1;
            s.total_items += items_new;
            s.results.push(r.clone());
        }
        results.push(r);
    }

    // Mark crawl as complete
    if let Ok(mut s) = status.lock() {
        s.running = false;
    }

    results
}

/// Fetch and parse content from a single site adapter.
/// Tries RSS first, falls back to HTML, then converts HTML to Markdown
/// for the original_text field.
async fn crawl_site(
    client: &reqwest::Client,
    adapter: &Box<dyn SiteAdapter>,
) -> Result<Vec<RawContent>, String> {
    // 1. Try RSS first
    if let Some(rss_url) = adapter.rss_url() {
        let feed_xml = fetcher::fetch_text(client, rss_url).await?;
        return adapter.parse_rss(&feed_xml);
    }

    // 2. Fall back to HTML scraping
    let base_url = adapter.base_url();
    let html = fetcher::fetch_text(client, base_url).await?;

    let mut items = adapter.parse_html(&html).unwrap_or_default();

    // Convert any raw HTML in items to Markdown for original_text
    for item in &mut items {
        if let Some(ref raw_html) = item.raw_html {
            if item.original_text.is_empty() {
                item.original_text = extractor::html_to_markdown(raw_html);
            }
        }
    }

    Ok(items)
}

/// Trigger a crawl from the frontend.
#[tauri::command]
pub async fn trigger_crawl(
    app: AppHandle,
    proxy: Option<ProxyConfig>,
) -> Result<Vec<CrawlResult>, String> {
    let db = app.state::<Db>();
    let status = app.state::<Arc<Mutex<CrawlStatus>>>();

    // Prevent concurrent crawls
    {
        let s = status.lock().unwrap();
        if s.running {
            return Err("A crawl is already in progress".into());
        }
    }

    let results = run_crawl(&db, proxy, &status).await;

    // Auto-cleanup expired contents after crawl
    {
        const DEFAULT_RETENTION: i64 = 90;
        let conn = db.conn.lock().unwrap();
        let retention_days = queries::get_config(&conn, "retention_days")
            .ok()
            .flatten()
            .and_then(|cfg| cfg.value.parse::<i64>().ok())
            .unwrap_or(DEFAULT_RETENTION);
        let _ = queries::delete_expired_contents(&conn, retention_days);
    }

    Ok(results)
}

/// Get the current crawl status.
#[tauri::command]
pub fn get_crawl_status(app: AppHandle) -> CrawlStatus {
    let status = app.state::<Arc<Mutex<CrawlStatus>>>();
    let guard = status.lock().unwrap();
    guard.clone()
}
