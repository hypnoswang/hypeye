use rusqlite::Connection;
use std::sync::Mutex;

pub mod migrations;
pub mod models;
pub mod queries;

/// Application database handle (thread-safe, single connection for MVP).
/// Wrapped in Mutex to allow sharing via Tauri State.
pub struct Db {
    pub conn: Mutex<Connection>,
}

impl Db {
    /// Open or create the SQLite database at the given path.
    pub fn open(path: &str) -> Result<Self, rusqlite::Error> {
        let conn = Connection::open(path)?;
        // Enable WAL mode for better concurrent read performance
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }
}
