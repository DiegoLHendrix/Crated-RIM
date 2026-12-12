use std::{
    fs, io,
    path::{Path, PathBuf},
};

use rusqlite::Connection;

pub mod locations;

/* Database custom errors */
#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("io error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
}

const SCHEMA_SQL: &str = "
CREATE TABLE IF NOT EXISTS locations (
    location_id INTEGER PRIMARY KEY AUTOINCREMENT,
    location_name TEXT NOT NULL UNIQUE,
    location_category TEXT
);
 
CREATE TABLE IF NOT EXISTS rooms (
    room_id INTEGER PRIMARY KEY AUTOINCREMENT,
    room_name TEXT NOT NULL,
    location_id INTEGER NOT NULL,
    UNIQUE (location_id, room_name),
    FOREIGN KEY (location_id) REFERENCES locations(location_id) ON DELETE CASCADE
);
 
CREATE TABLE IF NOT EXISTS subrooms (
    subroom_id INTEGER PRIMARY KEY AUTOINCREMENT,
    subroom_name TEXT NOT NULL,
    room_id INTEGER NOT NULL,
    UNIQUE (room_id, subroom_name),
    FOREIGN KEY (room_id) REFERENCES rooms(room_id) ON DELETE CASCADE
);
 
CREATE TABLE IF NOT EXISTS items (
    item_id INTEGER PRIMARY KEY AUTOINCREMENT,
    item_name TEXT NOT NULL,
    subroom_id INTEGER,
    room_id INTEGER NOT NULL,
    location_id INTEGER NOT NULL,
    category TEXT,
    quantity INTEGER NOT NULL,
    FOREIGN KEY (subroom_id) REFERENCES subrooms(subroom_id) ON DELETE CASCADE,
    FOREIGN KEY (room_id) REFERENCES rooms(room_id) ON DELETE CASCADE,
    FOREIGN KEY (location_id) REFERENCES locations(location_id) ON DELETE CASCADE
);
";

pub fn connect_database(path: impl AsRef<Path>) -> Result<Connection, DbError> {
    let path = path.as_ref();

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| DbError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }

    let conn = Connection::open(path)?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    conn.execute_batch(SCHEMA_SQL)?;

    tracing::info!(path = %path.display(), "database ready");
    Ok(conn)
}
