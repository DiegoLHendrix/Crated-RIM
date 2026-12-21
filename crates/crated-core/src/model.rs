pub mod location;
pub mod room;

/// Enum for searching through the database based on name or id.
///
/// # Example
///
/// ```
/// use crated_core::model::SearchKey;
/// use crated_core::model::location::Location;
/// use crated_core::Database;
///
/// let db = Database::open_in_memory()?;
/// db.add_location(&Location::new("Home"))?;
///
/// let home = db
///     .find_location(SearchKey::Name("Home"))?
///     .expect("Home should exist");
///
/// assert_eq!(home.name, "Home");
/// # Ok::<(), crated_core::CoreError>(())
/// ```
pub enum SearchKey<'a> {
    Name(&'a str),
    Id(i64),
}
