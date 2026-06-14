mod adapter;
mod config;
mod contents;
mod db;
mod engine;
mod extractor;
mod fetcher;
mod llm;
mod sites;

use config::{LlmConfig, ProxyConfig, TestResult};
use db::queries;
use db::Db;
use engine::CrawlStatus;
use std::sync::{Arc, Mutex};
use tauri::Manager;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! From Rust backend.", name)
}

// ─── Config IPC Commands ──────────────────────────────────────

#[tauri::command]
fn get_proxy_config(state: tauri::State<Db>) -> Result<Option<ProxyConfig>, String> {
    config::get_proxy_config(&state)
}

#[tauri::command]
fn save_proxy_config(state: tauri::State<Db>, config: ProxyConfig) -> Result<(), String> {
    config::set_proxy_config(&state, &config)
}

#[tauri::command]
fn get_llm_config(state: tauri::State<Db>) -> Result<Option<LlmConfig>, String> {
    config::get_llm_config(&state)
}

#[tauri::command]
fn save_llm_config(state: tauri::State<Db>, config: LlmConfig) -> Result<(), String> {
    config::set_llm_config(&state, &config)
}

#[tauri::command]
async fn test_proxy(proxy: ProxyConfig, test_url: String) -> TestResult {
    config::test_proxy(&proxy, &test_url).await
}

#[tauri::command]
async fn test_llm_connection(config: LlmConfig) -> TestResult {
    config::test_llm_connection(&config).await
}

// ─── Retention Config ──────────────────────────────────────────

const RETENTION_DAYS_KEY: &str = "retention_days";
const DEFAULT_RETENTION_DAYS: i64 = 90;

#[tauri::command]
fn get_retention_days(state: tauri::State<Db>) -> Result<i64, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    match queries::get_config(&conn, RETENTION_DAYS_KEY).map_err(|e| e.to_string())? {
        Some(cfg) => cfg.value.parse().map_err(|e| format!("配置解析失败: {}", e)),
        None => Ok(DEFAULT_RETENTION_DAYS),
    }
}

#[tauri::command]
fn set_retention_days(state: tauri::State<Db>, days: i64) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    queries::set_config(
        &conn,
        &db::models::Config {
            key: RETENTION_DAYS_KEY.into(),
            value: days.to_string(),
            updated_at: chrono::Utc::now(),
        },
    )
    .map_err(|e| e.to_string())
}

// ─── App Entry ────────────────────────────────────────────────

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            let db_path = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::path::PathBuf::from("."))
                .join("hypeye.db");
            if let Some(parent) = db_path.parent() {
                std::fs::create_dir_all(parent).ok();
            }
            let database = Db::open(db_path.to_str().unwrap())
                .expect("Failed to open database");
            db::migrations::run(&database.conn.lock().unwrap())
                .expect("Failed to run database migrations");
            app.manage(database);
            app.manage(Arc::new(Mutex::new(CrawlStatus::default())));

            // Auto-cleanup expired contents on startup
            let db = app.state::<Db>();
            if let Ok(conn) = db.conn.lock() {
                let retention_days = queries::get_config(&conn, RETENTION_DAYS_KEY)
                    .ok()
                    .flatten()
                    .and_then(|cfg| cfg.value.parse::<i64>().ok())
                    .unwrap_or(DEFAULT_RETENTION_DAYS);
                let _ = queries::delete_expired_contents(&conn, retention_days);
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            get_proxy_config,
            save_proxy_config,
            get_llm_config,
            save_llm_config,
            test_proxy,
            test_llm_connection,
            engine::trigger_crawl,
            engine::get_crawl_status,
            llm::pipeline::trigger_analysis,
            llm::pipeline::retry_analysis,
            sites::list_sites,
            sites::add_site,
            sites::update_site,
            sites::delete_site,
            contents::get_contents,
            contents::get_content_detail,
            contents::mark_read,
            contents::mark_favorite,
            contents::delete_old_contents,
            get_retention_days,
            set_retention_days,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
