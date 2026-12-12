use crate::CoreConfig;
use rusqlite::{Connection, OptionalExtension, Result};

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

/// Returns a vector of all location data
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

/// Retrieves the location ID based on the location name.
pub fn get_location_id(database_config: &CoreConfig, location_name: &str) -> Result<i64> {
    let conn = Connection::open(&database_config.database_file_path)?;

    let maybe_id: Option<i64> = conn
        .query_row(
            "SELECT location_id FROM locations WHERE location_name = ?1",
            rusqlite::params![location_name],
            |row| row.get(0),
        )
        .optional()?; // Turns QueryReturnedNoRows into Ok(None)

    // Unwrap the Option, defaulting to 0 if it was None
    Ok(maybe_id.unwrap_or(0))
}

/// Updates an existing location in the database.
pub fn update_location(
    database_config: &CoreConfig,
    location_id: i64,
    location_data: &LocationData,
) -> Result<String> {
    let conn = Connection::open(&database_config.database_file_path)?;

    let _rows_updated = conn.execute(
        "UPDATE locations SET location_name = ?1, location_category = ?2 WHERE location_id = ?3",
        rusqlite::params![location_data.name, location_data.category, location_id],
    )?;

    let name: String = location_data.name.clone();

    Ok(name)
}

/// Deletes a location from the database based on its ID.
pub fn delete_location(database_config: &CoreConfig, location_id: i64) -> Result<usize> {
    let conn = Connection::open(&database_config.database_file_path)?;

    let rows_deleted = conn.execute(
        "DELETE FROM locations WHERE location_id = ?1",
        rusqlite::params![location_id],
    )?;

    Ok(rows_deleted)
}
