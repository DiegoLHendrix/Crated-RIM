use rusqlite_migration::{M, Migrations};

// Add new M::up entries at the end. Never edit one that has already shipped.
const STEPS: &[M<'static>] = &[M::up(
    "CREATE TABLE locations (
        id       INTEGER PRIMARY KEY AUTOINCREMENT,
        name     TEXT NOT NULL UNIQUE,
        category TEXT
    );

    CREATE TABLE rooms (
        id          INTEGER PRIMARY KEY AUTOINCREMENT,
        location_id INTEGER NOT NULL REFERENCES locations(id) ON DELETE CASCADE,
        name        TEXT NOT NULL,
        UNIQUE (location_id, name)
    );

    CREATE TABLE subrooms (
        id      INTEGER PRIMARY KEY AUTOINCREMENT,
        room_id INTEGER NOT NULL REFERENCES rooms(id) ON DELETE CASCADE,
        name    TEXT NOT NULL,
        UNIQUE (room_id, name),
        UNIQUE (id, room_id)
    );

    -- An item's location comes from its room, so it isn't stored twice.
    CREATE TABLE items (
        id         INTEGER PRIMARY KEY AUTOINCREMENT,
        room_id    INTEGER NOT NULL REFERENCES rooms(id) ON DELETE CASCADE,
        subroom_id INTEGER,
        name       TEXT NOT NULL,
        category   TEXT,
        quantity   INTEGER NOT NULL DEFAULT 1 CHECK (quantity >= 0),
        -- the subroom must be inside the item's room
        FOREIGN KEY (subroom_id, room_id) REFERENCES subrooms(id, room_id)
    );

    CREATE INDEX items_by_room ON items(room_id);
    CREATE INDEX items_by_subroom ON items(subroom_id, room_id);",
)];

pub(super) const MIGRATIONS: Migrations<'static> = Migrations::from_slice(STEPS);
