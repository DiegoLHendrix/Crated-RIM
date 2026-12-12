use crate::CoreConfig;
use rusqlite::{Connection, Result};

#[derive(Debug, Clone, PartialEq)]
pub struct LocationData {
    pub name: String,
    pub category: String,
}

impl Default for LocationData {
    fn default() -> Self {
        Self {
            name: String::from("537 Paper Street"),
            category: String::from("Home"),
        }
    }
}

impl LocationData {
    pub fn new(name: String, category: String) -> Self {
        Self { name, category }
    }
}

/// Adds a new location to the database. If the location already exists, it will be ignored.
pub fn add_location(database_config: &CoreConfig, location_data: Vec<LocationData>) -> Result<()> {
    let mut conn = Connection::open(&database_config.database_file_path)?;

    // Start a transaction for batch execution
    let tx = conn.transaction()?;
    for data in location_data.iter() {
        tx.execute(
            "INSERT OR IGNORE INTO locations (location_name, location_category) VALUES (?1, ?2)",
            rusqlite::params![data.name, data.category],
        )?;
    }
    tx.commit()?;

    Ok(())
}

pub fn get_all_locations(database_config: &CoreConfig) -> Result<Vec<LocationData>> {
    let conn = Connection::open(&database_config.database_file_path)?;

    let mut stmt = conn.prepare("SELECT location_name, location_category FROM locations")?;
    let location_iter = stmt.query_map([], |row| {
        Ok(LocationData {
            name: row.get(0)?,
            category: row.get(1)?,
        })
    })?;

    let mut locations = Vec::new();
    for location in location_iter {
        locations.push(location?);
    }

    return Ok(locations);
}
