use serde::{Deserialize, Serialize};
use std::error::Error;

use crate::db::{self, queries};

/// Proxy configuration stored in configs table.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxyConfig {
    pub proxy_type: String, // "socks5" or "http"
    pub host: String,
    pub port: u16,
    pub username: Option<String>,
    pub password: Option<String>,
}

impl Default for ProxyConfig {
    fn default() -> Self {
        Self {
            proxy_type: "http".into(),
            host: "127.0.0.1".into(),
            port: 1080,
            username: None,
            password: None,
        }
    }
}

/// LLM API configuration stored in configs table.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmConfig {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            base_url: "https://api.openai.com/v1".into(),
            api_key: String::new(),
            model: "gpt-4o-mini".into(),
        }
    }
}

// ─── Proxy Config CRUD ────────────────────────────────────────

const PROXY_CONFIG_KEY: &str = "proxy_config";

pub fn get_proxy_config(db: &db::Db) -> Result<Option<ProxyConfig>, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    match queries::get_config(&conn, PROXY_CONFIG_KEY).map_err(|e| e.to_string())? {
        Some(cfg) => {
            let pc: ProxyConfig = serde_json::from_str(&cfg.value).map_err(|e| e.to_string())?;
            Ok(Some(pc))
        }
        None => Ok(None),
    }
}

pub fn set_proxy_config(db: &db::Db, config: &ProxyConfig) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let value = serde_json::to_string(config).map_err(|e| e.to_string())?;
    queries::set_config(
        &conn,
        &db::models::Config {
            key: PROXY_CONFIG_KEY.into(),
            value,
            updated_at: chrono::Utc::now(),
        },
    )
    .map_err(|e| e.to_string())
}

// ─── LLM Config CRUD ──────────────────────────────────────────

const LLM_CONFIG_KEY: &str = "llm_config";

pub fn get_llm_config(db: &db::Db) -> Result<Option<LlmConfig>, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    match queries::get_config(&conn, LLM_CONFIG_KEY).map_err(|e| e.to_string())? {
        Some(cfg) => {
            let lc: LlmConfig = serde_json::from_str(&cfg.value).map_err(|e| e.to_string())?;
            Ok(Some(lc))
        }
        None => Ok(None),
    }
}

pub fn set_llm_config(db: &db::Db, config: &LlmConfig) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let value = serde_json::to_string(config).map_err(|e| e.to_string())?;
    queries::set_config(
        &conn,
        &db::models::Config {
            key: LLM_CONFIG_KEY.into(),
            value,
            updated_at: chrono::Utc::now(),
        },
    )
    .map_err(|e| e.to_string())
}

// ─── Connection Tests ─────────────────────────────────────────

/// Result of a connectivity test.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestResult {
    pub success: bool,
    pub message: String,
    pub latency_ms: Option<u64>,
}

/// Test proxy connectivity by reaching a known URL through the configured proxy.
pub async fn test_proxy(proxy: &ProxyConfig, test_url: &str) -> TestResult {
    let start = std::time::Instant::now();

    let proxy_url = format!("http://{}:{}", proxy.host, proxy.port);

    let mut client_builder = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10));

    let reqwest_proxy = match reqwest::Proxy::all(&proxy_url) {
        Ok(p) => p,
        Err(e) => {
            return TestResult {
                success: false,
                message: format!("代理配置无效: {}", e),
                latency_ms: None,
            };
        }
    };
    client_builder = client_builder.proxy(reqwest_proxy);

    match client_builder.build() {
        Ok(client) => match client.get(test_url).send().await {
            Ok(resp) => {
                let latency = start.elapsed().as_millis() as u64;
                TestResult {
                    success: resp.status().is_success(),
                    message: format!("HTTP {}", resp.status().as_u16()),
                    latency_ms: Some(latency),
                }
            }
            Err(e) => {
                // Include source error for deeper diagnostics
                let mut msg = format!("{}", e);
                let mut src = e.source();
                while let Some(s) = src {
                    msg.push_str(&format!(" | caused by: {}", s));
                    src = s.source();
                }
                TestResult {
                    success: false,
                    message: format!("请求失败: {}", msg),
                    latency_ms: None,
                }
            },
        },
        Err(e) => TestResult {
            success: false,
            message: format!("客户端创建失败: {}", e),
            latency_ms: None,
        },
    }
}

/// Test LLM API connectivity by sending a minimal chat completion request.
pub async fn test_llm_connection(config: &LlmConfig) -> TestResult {
    let start = std::time::Instant::now();

    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            return TestResult {
                success: false,
                message: format!("客户端创建失败: {}", e),
                latency_ms: None,
            };
        }
    };

    let url = format!("{}/chat/completions", config.base_url.trim_end_matches('/'));
    let body = serde_json::json!({
        "model": config.model,
        "messages": [
            {"role": "user", "content": "ping"}
        ],
        "max_tokens": 5
    });

    match client
        .post(&url)
        .header("Authorization", format!("Bearer {}", config.api_key))
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
    {
        Ok(resp) => {
            let latency = start.elapsed().as_millis() as u64;
            let status = resp.status();
            if status.is_success() {
                TestResult {
                    success: true,
                    message: "LLM API 连接成功".into(),
                    latency_ms: Some(latency),
                }
            } else {
                let body = resp.text().await.unwrap_or_default();
                TestResult {
                    success: false,
                    message: format!("HTTP {}: {}", status.as_u16(), body.chars().take(200).collect::<String>()),
                    latency_ms: Some(latency),
                }
            }
        }
        Err(e) => TestResult {
            success: false,
            message: format!("请求失败: {}", e),
            latency_ms: None,
        },
    }
}
