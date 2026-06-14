use crate::db::models::{Content, UserState};
use crate::db::queries;
use crate::db::Db;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use tauri::State;

/// Content enriched with per-user state.
#[derive(Debug, Clone, Serialize)]
pub struct ContentWithState {
    #[serde(flatten)]
    pub content: Content,
    pub is_read: bool,
    pub is_favorited: bool,
    pub tags: Option<String>,
}

/// Paginated content list response.
#[derive(Debug, Clone, Serialize)]
pub struct ContentList {
    pub items: Vec<ContentWithState>,
    pub total: u32,
    pub page: u32,
    pub page_size: u32,
}

/// Query parameters for content listing.
#[derive(Debug, Clone, Deserialize)]
pub struct ContentQuery {
    /// 1-based page number (default: 1).
    #[serde(default = "default_page")]
    pub page: u32,
    /// Items per page (default: 20).
    #[serde(default = "default_page_size")]
    pub page_size: u32,
    /// Only return favorited items.
    #[serde(default)]
    pub favorites_only: bool,
    /// Only return items with this AI status.
    #[serde(default)]
    pub ai_status: Option<String>,
    /// Only return items from this site.
    #[serde(default)]
    pub site_id: Option<i64>,
}

fn default_page() -> u32 {
    1
}
fn default_page_size() -> u32 {
    20
}

fn enrich_content(conn: &rusqlite::Connection, content: &Content) -> ContentWithState {
    let state = queries::get_user_state(conn, content.id).unwrap_or(UserState {
        content_id: content.id,
        is_read: false,
        is_favorited: false,
        read_at: None,
        tags: None,
    });
    ContentWithState {
        content: content.clone(),
        is_read: state.is_read,
        is_favorited: state.is_favorited,
        tags: state.tags,
    }
}

// ─── IPC Commands ──────────────────────────────────────────────

#[tauri::command]
pub fn get_contents(state: State<Db>, query: ContentQuery) -> Result<ContentList, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;

    // Use specialized queries when filtering by favorites or status.
    let (items, total): (Vec<Content>, u32) = if query.favorites_only {
        let favs = queries::get_favorites(&conn).map_err(|e| e.to_string())?;
        let total = favs.len() as u32;
        // Manual pagination for favorites
        let offset = query.page.saturating_sub(1) * query.page_size;
        let page_items: Vec<Content> = favs
            .into_iter()
            .skip(offset as usize)
            .take(query.page_size as usize)
            .collect();
        (page_items, total)
    } else {
        let total = queries::get_contents_count(&conn).map_err(|e| e.to_string())?;
        let items = queries::get_contents(&conn, query.page, query.page_size)
            .map_err(|e| e.to_string())?;
        (items, total)
    };

    let enriched: Vec<ContentWithState> = items.iter().map(|c| enrich_content(&conn, c)).collect();

    Ok(ContentList {
        items: enriched,
        total,
        page: query.page,
        page_size: query.page_size,
    })
}

#[tauri::command]
pub fn get_content_detail(state: State<Db>, id: i64) -> Result<ContentWithState, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let content = queries::get_content_by_id(&conn, id).map_err(|e| e.to_string())?;
    Ok(enrich_content(&conn, &content))
}

#[tauri::command]
pub fn mark_read(state: State<Db>, content_id: i64, is_read: bool) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let read_at = if is_read { Some(Utc::now()) } else { None };
    // Preserve existing is_favorited and tags.
    let existing = queries::get_user_state(&conn, content_id).unwrap_or(UserState {
        content_id,
        is_read: false,
        is_favorited: false,
        read_at: None,
        tags: None,
    });
    queries::upsert_user_state(
        &conn,
        &UserState {
            content_id,
            is_read,
            is_favorited: existing.is_favorited,
            read_at,
            tags: existing.tags,
        },
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn mark_favorite(state: State<Db>, content_id: i64, is_favorited: bool) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let existing = queries::get_user_state(&conn, content_id).unwrap_or(UserState {
        content_id,
        is_read: false,
        is_favorited: false,
        read_at: None,
        tags: None,
    });
    queries::upsert_user_state(
        &conn,
        &UserState {
            content_id,
            is_read: existing.is_read,
            is_favorited,
            read_at: existing.read_at,
            tags: existing.tags,
        },
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn delete_old_contents(
    state: State<Db>,
    retention_days: i64,
) -> Result<usize, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let deleted = queries::delete_expired_contents(&conn, retention_days).map_err(|e| e.to_string())?;
    Ok(deleted)
}
