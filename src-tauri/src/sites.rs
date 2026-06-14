use crate::db::Db;
use crate::db::models::Site;
use crate::db::queries;

/// List all sites, ordered by creation time (newest first).
#[tauri::command]
pub fn list_sites(state: tauri::State<'_, Db>) -> Result<Vec<Site>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    queries::list_sites(&conn).map_err(|e| e.to_string())
}

/// Add a new site. RSS URL is added as site's `base_url` when not explicitly provided
/// for built-in adapters. For custom/generic sites, attempts to detect RSS from the page.
#[tauri::command]
pub async fn add_site(
    state: tauri::State<'_, Db>,
    site: SiteInput,
    detect_rss: Option<bool>,
) -> Result<Site, String> {
    let detect = detect_rss.unwrap_or(true);
    let rss_url = if detect {
        maybe_detect_rss(&site.adapter_type, &site.base_url).await
    } else {
        None
    };

    let record = Site {
        id: 0,
        name: site.name,
        display_name: site.display_name,
        base_url: rss_url.unwrap_or(site.base_url),
        adapter_type: site.adapter_type,
        proxy_rule: site.proxy_rule,
        enabled: site.enabled,
        created_at: chrono::Utc::now(),
    };

    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let id = queries::insert_site(&conn, &record).map_err(|e| e.to_string())?;

    Ok(Site { id, ..record })
}

/// Update an existing site configuration.
#[tauri::command]
pub fn update_site(state: tauri::State<'_, Db>, site: Site) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    queries::update_site(&conn, &site).map_err(|e| e.to_string())
}

/// Delete a site and all its associated contents and user state.
#[tauri::command]
pub fn delete_site(state: tauri::State<'_, Db>, id: i64) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    // Cascade: delete user_state for this site's contents, then contents, then site
    conn.execute(
        "DELETE FROM user_state WHERE content_id IN (SELECT id FROM contents WHERE site_id = ?1)",
        rusqlite::params![id],
    )
    .map_err(|e| format!("Failed to delete user_state: {}", e))?;
    conn.execute("DELETE FROM contents WHERE site_id = ?1", rusqlite::params![id])
        .map_err(|e| format!("Failed to delete contents: {}", e))?;
    queries::delete_site(&conn, id).map_err(|e| format!("Failed to delete site: {}", e))?;
    Ok(())
}

// ─── Site Input ─────────────────────────────────────────────────

/// Lightweight input struct for creating sites via IPC.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SiteInput {
    pub name: String,
    pub display_name: String,
    pub base_url: String,
    pub adapter_type: String,
    pub proxy_rule: Option<String>,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
}

fn default_enabled() -> bool {
    true
}

// ─── RSS Detection ──────────────────────────────────────────────

/// Known RSS/Atom feed URLs for built-in adapters.
fn builtin_rss_url(adapter_type: &str) -> Option<String> {
    match adapter_type {
        "hn" => Some("https://hnrss.org/frontpage".to_string()),
        "infoq" => Some("https://feed.infoq.com".to_string()),
        "google_dev" => Some(
            "https://developers.googleblog.com/feeds/posts/default".to_string(),
        ),
        "github_trending" => None, // HTML scraper, no RSS
        _ => None,
    }
}

/// Try to determine the RSS feed URL for a site.
/// Returns the built-in RSS URL for known adapters, or attempts to discover it from
/// the page's `<link>` tags for custom/generic sites.
async fn maybe_detect_rss(adapter_type: &str, base_url: &str) -> Option<String> {
    // Known adapters have hardcoded RSS URLs
    if let Some(url) = builtin_rss_url(adapter_type) {
        return Some(url);
    }

    // For custom sites, try to discover RSS from the page
    discover_rss_from_page(base_url).await
}

/// Fetch the page and look for `<link rel="alternate" type="application/rss+xml">` tags.
async fn discover_rss_from_page(url: &str) -> Option<String> {
    use scraper::{Html, Selector};

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .ok()?;

    let body = client.get(url).send().await.ok()?.text().await.ok()?;

    let document = Html::parse_document(&body);
    let link_selector = Selector::parse("link[type='application/rss+xml'], link[type='application/atom+xml']")
        .ok()?;

    for element in document.select(&link_selector) {
        if let Some(href) = element.value().attr("href") {
            // Resolve relative URLs
            return Some(resolve_url(url, href));
        }
    }

    None
}

/// Resolve a potentially-relative URL against a base URL.
fn resolve_url(base: &str, href: &str) -> String {
    if href.starts_with("http://") || href.starts_with("https://") {
        return href.to_string();
    }
    let base = base.trim_end_matches('/');
    if href.starts_with('/') {
        format!("{}{}", base, href)
    } else {
        format!("{}/{}", base, href)
    }
}
