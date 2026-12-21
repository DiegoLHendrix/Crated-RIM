use rusqlite::{OptionalExtension, Row, params};

use crate::{
    Database, Result,
    database::expect_one,
    model::{SearchKey, location::Location},
};

fn from_row(row: &Row) -> rusqlite::Result<Location> {
    Ok(Location {
        id: row.get("id")?,
        name: row.get("name")?,
        category: row.get("category")?,
    })
}

impl Database {
    /// Saves a new location and returns its id.
    pub fn add_location(&self, location: &Location) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO locations (name, category) VALUES (?1, ?2)",
            params![location.name, location.category],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Search for a location using the `SearchKey` enum.
    pub fn search_location(&self, key: SearchKey) -> Result<Option<Location>> {
        let (sql, param): (&str, rusqlite::types::Value) = match key {
            SearchKey::Name(name) => (
                "SELECT * FROM locations WHERE name = ?1",
                name.to_owned().into(),
            ),
            SearchKey::Id(id) => ("SELECT * FROM locations WHERE id = ?1", id.into()),
        };

        Ok(self.conn.query_row(sql, [param], from_row).optional()?)
    }

    /// Find a location based on its id.
    /// Return `Option<Location>`
    pub fn get_location(&self, id: i64) -> Result<Option<Location>> {
        let sql = "SELECT * FROM locations WHERE id = ?1";
        Ok(self.conn.query_row(sql, [id], from_row).optional()?)
    }

    /// Returns a vector with the data from all the locations.
    pub fn get_all_locations(&self) -> Result<Vec<Location>> {
        let mut stmt = self.conn.prepare("SELECT * FROM locations ORDER BY name")?;
        let rows = stmt.query_map([], from_row)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Update a locations data
    pub fn update_location(&self, location: &Location) -> Result<()> {
        let changed = self.conn.execute(
            "UPDATE locations SET name = ?1, category = ?2 WHERE id = ?3",
            params![location.name, location.category, location.id],
        )?;
        expect_one(changed, "location", location.id)
    }

    /// Delete a location based on id.
    /// Also deletes the location's rooms, subrooms and items.
    pub fn delete_location(&self, id: i64) -> Result<()> {
        let changed = self
            .conn
            .execute("DELETE FROM locations WHERE id = ?1", [id])?;
        expect_one(changed, "location", id)
    }
}
