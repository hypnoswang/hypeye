use rusqlite::Connection;

/// Run all migrations to bring the database schema up to date.
pub fn run(conn: &Connection) -> Result<(), rusqlite::Error> {
    conn.execute_batch(CREATE_SITES)?;
    conn.execute_batch(CREATE_CONTENTS)?;
    conn.execute_batch(CREATE_USER_STATE)?;
    conn.execute_batch(CREATE_CONFIGS)?;
    conn.execute_batch(CREATE_INDEXES)?;
    Ok(())
}

const CREATE_SITES: &str = r#"
CREATE TABLE IF NOT EXISTS sites (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    name         TEXT NOT NULL UNIQUE,
    display_name TEXT NOT NULL,
    base_url     TEXT NOT NULL,
    adapter_type TEXT NOT NULL DEFAULT 'generic',
    proxy_rule   TEXT,
    enabled      INTEGER NOT NULL DEFAULT 1,
    created_at   TEXT NOT NULL DEFAULT (datetime('now'))
);
"#;

const CREATE_CONTENTS: &str = r#"
CREATE TABLE IF NOT EXISTS contents (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    site_id       INTEGER NOT NULL,
    title         TEXT NOT NULL,
    url           TEXT NOT NULL UNIQUE,
    original_text TEXT NOT NULL DEFAULT '',
    summary       TEXT,
    category      TEXT,
    translation   TEXT,
    author        TEXT,
    published_at  TEXT,
    crawled_at    TEXT NOT NULL DEFAULT (datetime('now')),
    ai_status     TEXT NOT NULL DEFAULT 'pending_analysis',
    raw_html      TEXT,
    FOREIGN KEY (site_id) REFERENCES sites(id) ON DELETE CASCADE
);
"#;

const CREATE_USER_STATE: &str = r#"
CREATE TABLE IF NOT EXISTS user_state (
    content_id   INTEGER PRIMARY KEY,
    is_read      INTEGER NOT NULL DEFAULT 0,
    is_favorited INTEGER NOT NULL DEFAULT 0,
    read_at      TEXT,
    tags         TEXT,
    FOREIGN KEY (content_id) REFERENCES contents(id) ON DELETE CASCADE
);
"#;

const CREATE_CONFIGS: &str = r#"
CREATE TABLE IF NOT EXISTS configs (
    key        TEXT PRIMARY KEY,
    value      TEXT NOT NULL DEFAULT '',
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
"#;

const CREATE_INDEXES: &str = r#"
CREATE INDEX IF NOT EXISTS idx_contents_site_id ON contents(site_id);
CREATE INDEX IF NOT EXISTS idx_contents_published_at ON contents(published_at);
CREATE INDEX IF NOT EXISTS idx_contents_ai_status ON contents(ai_status);
CREATE INDEX IF NOT EXISTS idx_contents_url ON contents(url);
"#;
