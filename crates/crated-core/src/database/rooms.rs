use rusqlite::{OptionalExtension, Row, params};

use crate::{
    Database, Result,
    database::expect_one,
    model::{SearchKey, room::Room},
};

fn from_row(row: &Row) -> rusqlite::Result<Room> {
    Ok(Room {
        id: row.get("id")?,
        name: row.get("name")?,
        location_id: row.get("location_id")?,
    })
}

impl Database {
    /// Saves a new room and returns its id.
    pub fn add_room(&self, room: &Room) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO rooms (name, location_id) VALUES (?1, ?2)",
            params![room.name, room.location_id],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Search for a room using the `SearchKey` enum and associated location id.
    pub fn search_room(&self, location_id: i64, key: SearchKey) -> Result<Option<Room>> {
        let (sql, param): (&str, rusqlite::types::Value) = match key {
            SearchKey::Name(name) => (
                "SELECT * FROM rooms WHERE location_id = ?1 AND name = ?2",
                name.to_owned().into(),
            ),
            SearchKey::Id(id) => (
                "SELECT * FROM rooms WHERE location_id = ?1 AND id = ?2",
                id.into(),
            ),
        };

        Ok(self
            .conn
            .query_row(sql, params![location_id, param], from_row)
            .optional()?)
    }

    /// Get a room based on its id alone.
    pub fn get_room(&self, id: i64) -> Result<Option<Room>> {
        let sql = "SELECT * FROM rooms WHERE id = ?1";
        Ok(self.conn.query_row(sql, [id], from_row).optional()?)
    }

    /// Returns a vector with the data from all the rooms.
    pub fn get_all_rooms(&self) -> Result<Vec<Room>> {
        let mut stmt = self.conn.prepare("SELECT * FROM rooms ORDER BY name")?;
        let rows = stmt.query_map([], from_row)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Update a rooms data
    pub fn update_room(&self, room: &Room) -> Result<()> {
        let changed = self.conn.execute(
            "UPDATE rooms SET name = ?1, location_id = ?2 WHERE id = ?3",
            params![room.name, room.location_id, room.id],
        )?;
        expect_one(changed, "room", room.id)
    }

    /// Delete a room based on id.
    /// Also deletes the room's rooms, subrooms and items.
    pub fn delete_room(&self, id: i64) -> Result<()> {
        let changed = self.conn.execute("DELETE FROM rooms WHERE id = ?1", [id])?;
        expect_one(changed, "room", id)
    }
}
