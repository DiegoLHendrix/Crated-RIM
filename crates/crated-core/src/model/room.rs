#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Room {
    pub id: i64,
    pub name: String,
    pub location_id: i64,
}

impl Room {
    pub fn new(name: impl Into<String>, location_id: i64) -> Self {
        Self {
            id: 0,
            name: name.into(),
            location_id,
        }
    }
}
