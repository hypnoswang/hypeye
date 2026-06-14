use rusqlite::{params, Connection};

use super::models::{Config, Content, Site, UserState};

// ─── Sites ──────────────────────────────────────────────────────

pub fn insert_site(conn: &Connection, site: &Site) -> Result<i64, rusqlite::Error> {
    conn.execute(
        "INSERT INTO sites (name, display_name, base_url, adapter_type, proxy_rule, enabled)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            site.name,
            site.display_name,
            site.base_url,
            site.adapter_type,
            site.proxy_rule,
            site.enabled,
        ],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn list_sites(conn: &Connection) -> Result<Vec<Site>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, name, display_name, base_url, adapter_type, proxy_rule, enabled, created_at
         FROM sites ORDER BY created_at DESC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(Site {
            id: row.get(0)?,
            name: row.get(1)?,
            display_name: row.get(2)?,
            base_url: row.get(3)?,
            adapter_type: row.get(4)?,
            proxy_rule: row.get(5)?,
            enabled: row.get(6)?,
            created_at: row.get(7)?,
        })
    })?;
    rows.collect()
}

pub fn update_site(conn: &Connection, site: &Site) -> Result<(), rusqlite::Error> {
    conn.execute(
        "UPDATE sites SET name=?1, display_name=?2, base_url=?3, adapter_type=?4,
         proxy_rule=?5, enabled=?6 WHERE id=?7",
        params![
            site.name,
            site.display_name,
            site.base_url,
            site.adapter_type,
            site.proxy_rule,
            site.enabled,
            site.id,
        ],
    )?;
    Ok(())
}

pub fn delete_site(conn: &Connection, id: i64) -> Result<(), rusqlite::Error> {
    conn.execute("DELETE FROM sites WHERE id=?1", params![id])?;
    Ok(())
}

// ─── Contents ───────────────────────────────────────────────────

pub fn insert_content(conn: &Connection, c: &Content) -> Result<i64, rusqlite::Error> {
    conn.execute(
        "INSERT INTO contents (site_id, title, url, original_text, author, published_at, ai_status, raw_html)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT(url) DO NOTHING",
        params![
            c.site_id,
            c.title,
            c.url,
            c.original_text,
            c.author,
            c.published_at,
            c.ai_status,
            c.raw_html,
        ],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn get_contents(
    conn: &Connection,
    page: u32,
    page_size: u32,
) -> Result<Vec<Content>, rusqlite::Error> {
    let offset = page.saturating_sub(1) * page_size;
    let mut stmt = conn.prepare(
        "SELECT id, site_id, title, url, original_text, summary, category, translation,
                author, published_at, crawled_at, ai_status, raw_html
         FROM contents
         ORDER BY COALESCE(published_at, crawled_at) DESC
         LIMIT ?1 OFFSET ?2",
    )?;
    let rows = stmt.query_map(params![page_size, offset], row_to_content)?;
    rows.collect()
}

pub fn get_contents_count(conn: &Connection) -> Result<u32, rusqlite::Error> {
    conn.query_row("SELECT COUNT(*) FROM contents", [], |row| row.get(0))
}

pub fn get_content_by_id(conn: &Connection, id: i64) -> Result<Content, rusqlite::Error> {
    conn.query_row(
        "SELECT id, site_id, title, url, original_text, summary, category, translation,
                author, published_at, crawled_at, ai_status, raw_html
         FROM contents WHERE id=?1",
        params![id],
        row_to_content,
    )
}

pub fn get_pending_analysis(
    conn: &Connection,
    limit: u32,
) -> Result<Vec<Content>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, site_id, title, url, original_text, summary, category, translation,
                author, published_at, crawled_at, ai_status, raw_html
         FROM contents
         WHERE ai_status = 'pending_analysis'
         ORDER BY crawled_at ASC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit], row_to_content)?;
    rows.collect()
}

pub fn update_content_ai(
    conn: &Connection,
    id: i64,
    summary: &Option<String>,
    category: &Option<String>,
    translation: &Option<String>,
    ai_status: &str,
) -> Result<(), rusqlite::Error> {
    conn.execute(
        "UPDATE contents SET summary=?1, category=?2, translation=?3, ai_status=?4 WHERE id=?5",
        params![summary, category, translation, ai_status, id],
    )?;
    Ok(())
}

pub fn delete_expired_contents(
    conn: &Connection,
    retention_days: i64,
) -> Result<usize, rusqlite::Error> {
    conn.execute(
        "DELETE FROM contents
         WHERE crawled_at < datetime('now', ?1)
         AND id NOT IN (SELECT content_id FROM user_state WHERE is_favorited = 1)",
        params![format!("-{} days", retention_days)],
    )
}

// ─── User State ─────────────────────────────────────────────────

pub fn get_user_state(conn: &Connection, content_id: i64) -> Result<UserState, rusqlite::Error> {
    conn.query_row(
        "SELECT content_id, is_read, is_favorited, read_at, tags FROM user_state WHERE content_id=?1",
        params![content_id],
        |row| {
            Ok(UserState {
                content_id: row.get(0)?,
                is_read: row.get(1)?,
                is_favorited: row.get(2)?,
                read_at: row.get(3)?,
                tags: row.get(4)?,
            })
        },
    )
}

pub fn upsert_user_state(conn: &Connection, s: &UserState) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT INTO user_state (content_id, is_read, is_favorited, read_at, tags)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(content_id) DO UPDATE SET
             is_read=excluded.is_read,
             is_favorited=excluded.is_favorited,
             read_at=excluded.read_at,
             tags=excluded.tags",
        params![s.content_id, s.is_read, s.is_favorited, s.read_at, s.tags],
    )?;
    Ok(())
}

pub fn get_favorites(conn: &Connection) -> Result<Vec<Content>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT c.id, c.site_id, c.title, c.url, c.original_text, c.summary, c.category,
                c.translation, c.author, c.published_at, c.crawled_at, c.ai_status, c.raw_html
         FROM contents c
         JOIN user_state s ON c.id = s.content_id
         WHERE s.is_favorited = 1
         ORDER BY s.read_at DESC",
    )?;
    let rows = stmt.query_map([], row_to_content)?;
    rows.collect()
}

// ─── Configs ────────────────────────────────────────────────────

pub fn get_config(conn: &Connection, key: &str) -> Result<Option<Config>, rusqlite::Error> {
    let mut stmt = conn.prepare("SELECT key, value, updated_at FROM configs WHERE key=?1")?;
    let mut rows = stmt.query_map(params![key], |row| {
        Ok(Config {
            key: row.get(0)?,
            value: row.get(1)?,
            updated_at: row.get(2)?,
        })
    })?;
    match rows.next() {
        Some(result) => Ok(Some(result?)),
        None => Ok(None),
    }
}

pub fn set_config(conn: &Connection, config: &Config) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT INTO configs (key, value, updated_at)
         VALUES (?1, ?2, datetime('now'))
         ON CONFLICT(key) DO UPDATE SET value=excluded.value, updated_at=excluded.updated_at",
        params![config.key, config.value],
    )?;
    Ok(())
}

pub fn delete_config(conn: &Connection, key: &str) -> Result<(), rusqlite::Error> {
    conn.execute("DELETE FROM configs WHERE key=?1", params![key])?;
    Ok(())
}

// ─── Helpers ────────────────────────────────────────────────────

fn row_to_content(row: &rusqlite::Row<'_>) -> Result<Content, rusqlite::Error> {
    Ok(Content {
        id: row.get(0)?,
        site_id: row.get(1)?,
        title: row.get(2)?,
        url: row.get(3)?,
        original_text: row.get(4)?,
        summary: row.get(5)?,
        category: row.get(6)?,
        translation: row.get(7)?,
        author: row.get(8)?,
        published_at: row.get(9)?,
        crawled_at: row.get(10)?,
        ai_status: row.get(11)?,
        raw_html: row.get(12)?,
    })
}

// ─── Tests ──────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::migrations;
    use chrono::Utc;

    fn setup() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
        migrations::run(&conn).unwrap();
        conn
    }

    fn sample_site(name: &str) -> Site {
        Site {
            id: 0,
            name: name.into(),
            display_name: format!("{} Display", name),
            base_url: format!("https://{}.example.com", name),
            adapter_type: "generic".into(),
            proxy_rule: None,
            enabled: true,
            created_at: Utc::now(),
        }
    }

    fn sample_content(site_id: i64, title: &str, url: &str) -> Content {
        Content {
            id: 0,
            site_id,
            title: title.into(),
            url: url.into(),
            original_text: "Sample original text".into(),
            summary: None,
            category: None,
            translation: None,
            author: Some("Tester".into()),
            published_at: Some(Utc::now()),
            crawled_at: Utc::now(),
            ai_status: "pending_analysis".into(),
            raw_html: Some("<p>hello</p>".into()),
        }
    }

    // ─── Sites ────────────────────────────────────────────────

    #[test]
    fn test_insert_and_list_sites() {
        let conn = setup();
        let id1 = insert_site(&conn, &sample_site("hn")).unwrap();
        let id2 = insert_site(&conn, &sample_site("gh")).unwrap();
        assert!(id1 > 0);
        assert!(id2 > 0);

        let sites = list_sites(&conn).unwrap();
        assert_eq!(sites.len(), 2);
    }

    #[test]
    fn test_update_site() {
        let conn = setup();
        let id = insert_site(&conn, &sample_site("infoq")).unwrap();
        let mut site = list_sites(&conn).unwrap().into_iter().find(|s| s.id == id).unwrap();
        site.display_name = "InfoQ Updated".into();
        update_site(&conn, &site).unwrap();

        let sites = list_sites(&conn).unwrap();
        let updated = sites.iter().find(|s| s.id == id).unwrap();
        assert_eq!(updated.display_name, "InfoQ Updated");
    }

    #[test]
    fn test_delete_site() {
        let conn = setup();
        let id = insert_site(&conn, &sample_site("tmp")).unwrap();
        delete_site(&conn, id).unwrap();
        assert_eq!(list_sites(&conn).unwrap().len(), 0);
    }

    // ─── Contents ─────────────────────────────────────────────

    #[test]
    fn test_insert_content_and_dedup() {
        let conn = setup();
        let site_id = insert_site(&conn, &sample_site("hn")).unwrap();
        let c = sample_content(site_id, "Test Title", "https://hn.example.com/1");
        let id1 = insert_content(&conn, &c).unwrap();
        assert!(id1 > 0);

        // Same URL should be ignored (ON CONFLICT DO NOTHING)
        let id2 = insert_content(&conn, &c).unwrap();
        assert_eq!(id2, id1); // last_insert_rowid doesn't change on no-op
    }

    #[test]
    fn test_pagination() {
        let conn = setup();
        let site_id = insert_site(&conn, &sample_site("hn")).unwrap();
        for i in 0..5 {
            let c = sample_content(site_id, &format!("Title {}", i), &format!("https://x.com/{}", i));
            insert_content(&conn, &c).unwrap();
        }
        let page1 = get_contents(&conn, 1, 3).unwrap();
        assert_eq!(page1.len(), 3);
        let page2 = get_contents(&conn, 2, 3).unwrap();
        assert_eq!(page2.len(), 2);
        assert_eq!(get_contents_count(&conn).unwrap(), 5);
    }

    #[test]
    fn test_content_by_id() {
        let conn = setup();
        let site_id = insert_site(&conn, &sample_site("hn")).unwrap();
        let c = sample_content(site_id, "Find Me", "https://find.me/1");
        let id = insert_content(&conn, &c).unwrap();
        let found = get_content_by_id(&conn, id).unwrap();
        assert_eq!(found.title, "Find Me");
        assert_eq!(found.url, "https://find.me/1");
    }

    #[test]
    fn test_pending_analysis() {
        let conn = setup();
        let site_id = insert_site(&conn, &sample_site("hn")).unwrap();
        let c1 = sample_content(site_id, "A", "https://a.com");
        let c2 = sample_content(site_id, "B", "https://b.com");
        insert_content(&conn, &c1).unwrap();
        insert_content(&conn, &c2).unwrap();

        let pending = get_pending_analysis(&conn, 10).unwrap();
        assert_eq!(pending.len(), 2);
        assert!(pending.iter().all(|c| c.ai_status == "pending_analysis"));
    }

    #[test]
    fn test_update_content_ai() {
        let conn = setup();
        let site_id = insert_site(&conn, &sample_site("hn")).unwrap();
        let c = sample_content(site_id, "AI", "https://ai.com");
        let id = insert_content(&conn, &c).unwrap();

        let summary = Some("中文摘要".to_string());
        let category = Some("AI".to_string());
        update_content_ai(&conn, id, &summary, &category, &None, "ready").unwrap();

        let updated = get_content_by_id(&conn, id).unwrap();
        assert_eq!(updated.summary.as_deref(), Some("中文摘要"));
        assert_eq!(updated.category.as_deref(), Some("AI"));
        assert_eq!(updated.ai_status, "ready");
    }

    // ─── User State ───────────────────────────────────────────

    #[test]
    fn test_upsert_and_get_user_state() {
        let conn = setup();
        let site_id = insert_site(&conn, &sample_site("hn")).unwrap();
        let c = sample_content(site_id, "ReadMe", "https://read.me");
        let content_id = insert_content(&conn, &c).unwrap();

        let state = UserState {
            content_id,
            is_read: true,
            is_favorited: false,
            read_at: Some(Utc::now()),
            tags: Some("rust,ai".into()),
        };
        upsert_user_state(&conn, &state).unwrap();

        let fetched = get_user_state(&conn, content_id).unwrap();
        assert!(fetched.is_read);
        assert!(!fetched.is_favorited);
        assert_eq!(fetched.tags.as_deref(), Some("rust,ai"));

        // Toggle favorite
        let state2 = UserState {
            is_favorited: true,
            ..state
        };
        upsert_user_state(&conn, &state2).unwrap();
        assert!(get_user_state(&conn, content_id).unwrap().is_favorited);
    }

    #[test]
    fn test_get_favorites() {
        let conn = setup();
        let site_id = insert_site(&conn, &sample_site("hn")).unwrap();
        let c1 = sample_content(site_id, "Fav1", "https://fav1.com");
        let c2 = sample_content(site_id, "Fav2", "https://fav2.com");
        let id1 = insert_content(&conn, &c1).unwrap();
        let id2 = insert_content(&conn, &c2).unwrap();

        upsert_user_state(&conn, &UserState {
            content_id: id1, is_read: true, is_favorited: true,
            read_at: Some(Utc::now()), tags: None,
        }).unwrap();
        upsert_user_state(&conn, &UserState {
            content_id: id2, is_read: false, is_favorited: true,
            read_at: None, tags: None,
        }).unwrap();

        let favs = get_favorites(&conn).unwrap();
        assert_eq!(favs.len(), 2);
    }

    // ─── Configs ──────────────────────────────────────────────

    #[test]
    fn test_config_crud() {
        let conn = setup();
        let cfg = Config {
            key: "llm_model".into(),
            value: "gpt-4o".into(),
            updated_at: Utc::now(),
        };
        set_config(&conn, &cfg).unwrap();

        let fetched = get_config(&conn, "llm_model").unwrap().unwrap();
        assert_eq!(fetched.value, "gpt-4o");

        let missing = get_config(&conn, "nonexistent").unwrap();
        assert!(missing.is_none());

        delete_config(&conn, "llm_model").unwrap();
        assert!(get_config(&conn, "llm_model").unwrap().is_none());
    }

    // ─── Cleanup ──────────────────────────────────────────────

    #[test]
    fn test_delete_expired_contents() {
        let conn = setup();
        let site_id = insert_site(&conn, &sample_site("hn")).unwrap();

        let c = sample_content(site_id, "Old", "https://old.com");
        let id = insert_content(&conn, &c).unwrap();

        // Manually set crawled_at to 10 days ago
        conn.execute(
            "UPDATE contents SET crawled_at = datetime('now', '-10 days') WHERE id = ?1",
            params![id],
        ).unwrap();

        // Favorited content should survive deletion
        upsert_user_state(&conn, &UserState {
            content_id: id, is_read: true, is_favorited: true,
            read_at: Some(Utc::now()), tags: None,
        }).unwrap();

        let deleted = delete_expired_contents(&conn, 5).unwrap();
        assert_eq!(deleted, 0); // favorited content survives 5-day retention

        // Remove favorite, then expire with 5-day retention
        upsert_user_state(&conn, &UserState {
            content_id: id, is_read: true, is_favorited: false,
            read_at: Some(Utc::now()), tags: None,
        }).unwrap();
        let deleted = delete_expired_contents(&conn, 5).unwrap();
        assert_eq!(deleted, 1);
        assert_eq!(get_contents_count(&conn).unwrap(), 0);
    }
}
