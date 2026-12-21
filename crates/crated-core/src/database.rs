use std::{fs, path::Path};

use rusqlite::Connection;

use crate::error::{CoreError, Result};

mod locations;
mod migrations;
mod rooms;

pub struct Database {
    pub(crate) conn: Connection,
}

impl Database {
    /// Opens the database, creating it and applying migrations as needed.
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(CoreError::io(parent))?;
        }
        tracing::info!(path = %path.display(), "opening database");
        Self::prepare(Connection::open(path)?)
    }

    /// A throwaway database for tests.
    pub fn open_in_memory() -> Result<Self> {
        Self::prepare(Connection::open_in_memory()?)
    }

    fn prepare(mut conn: Connection) -> Result<Self> {
        conn.pragma_update(None, "foreign_keys", true)?;
        migrations::MIGRATIONS.to_latest(&mut conn)?;
        Ok(Self { conn })
    }
}

/// Turns "no rows were changed" into `CoreError::NotFound`.
fn expect_one(changed: usize, kind: &'static str, id: i64) -> Result<()> {
    if changed == 0 {
        return Err(CoreError::NotFound { kind, id });
    }
    Ok(())
}
