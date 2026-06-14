use reqwest::{Client, Proxy};
use std::time::Duration;
use crate::config::ProxyConfig;

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);
const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
                           (KHTML, like Gecko) Chrome/125.0.0.0 Safari/537.36";

/// Build a `reqwest::Client` with optional proxy.
pub fn build_client(proxy: Option<&ProxyConfig>) -> Result<Client, String> {
    let mut builder = Client::builder()
        .user_agent(USER_AGENT)
        .timeout(DEFAULT_TIMEOUT)
        .danger_accept_invalid_certs(false);

    if let Some(cfg) = proxy {
        let mut proxy_url = format!("http://{}:{}", cfg.host.trim(), cfg.port);
        if let (Some(u), Some(pw)) = (cfg.username.as_deref(), cfg.password.as_deref()) {
            if !u.is_empty() {
                proxy_url = format!("http://{}:{}@{}:{}", u, pw, cfg.host.trim(), cfg.port);
            }
        }
        let p = Proxy::all(&proxy_url).map_err(|e| format!("Invalid proxy URL: {}", e))?;
        builder = builder.proxy(p);
    }

    builder.build().map_err(|e| format!("Failed to build HTTP client: {}", e))
}

/// Fetch text content from a URL.
pub async fn fetch_text(client: &Client, url: &str) -> Result<String, String> {
    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Request failed for {}: {}", url, e))?;

    if !resp.status().is_success() {
        return Err(format!("HTTP {} for {}", resp.status(), url));
    }

    resp.text()
        .await
        .map_err(|e| format!("Failed to read response body: {}", e))
}
