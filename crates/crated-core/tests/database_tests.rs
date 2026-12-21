use std::{fs, path::Path};

use crated_core::{
    CoreConfig, CoreError, Database, Result, Settings,
    model::{SearchKey, location::Location, room::Room},
};

#[test]
fn config_persist() -> Result<()> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("config_persist");
    let _ = fs::remove_dir_all(&dir);
    let config = CoreConfig::new(dir);

    assert_eq!(
        Settings::load(&config.settings_path())?,
        Settings::default()
    );
    let settings = Settings {
        sidebar_collapsed: true,
        ..Settings::default()
    };
    settings.save(&config.settings_path())?;
    assert_eq!(Settings::load(&config.settings_path())?, settings);

    Ok(())
}

#[test]
fn test_ram_db() -> Result<()> {
    let db = Database::open_in_memory()?;

    // Add to database
    let names = ["Home", "Work"];
    for name in names {
        if db.search_location(SearchKey::Name(name))?.is_none() {
            db.add_location(&Location::new(name))?;
        }
    }

    for name in names {
        assert!(
            db.search_location(SearchKey::Name(name))?.is_some(),
            "{name} should exist"
        );
    }

    Ok(())
}

#[test]
fn test_locations() -> Result<()> {
    let db = Database::open_in_memory()?;

    // Add to database
    db.add_location(&Location::new("Home"))?;
    db.add_location(&Location::new("Work"))?;

    let total = 2;
    assert_eq!(db.get_all_locations()?.len(), total);

    // Search database
    let mut home = db
        .search_location(SearchKey::Name("Home"))?
        .expect("Home should exist");
    assert_eq!(home.name, "Home");

    let mut work = db
        .search_location(SearchKey::Name("Work"))?
        .expect("Work should exist");
    assert_eq!(work.name, "Work");

    let locations = db.get_all_locations()?;
    assert_eq!(locations.len(), total);

    // Update database
    home.category = Some("Residence".to_string());
    db.update_location(&home)?;
    work.category = Some("Company".to_string());
    db.update_location(&work)?;

    // Delete database entry
    db.delete_location(work.id)?;

    Ok(())
}

#[test]
fn test_rooms() -> Result<()> {
    let db = Database::open_in_memory()?;
    let location_id = db.add_location(&Location::new("Home"))?;

    let bedroom_id = db.add_room(&Room::new("Bedroom", location_id))?;
    db.add_room(&Room::new("LivingRoom", location_id))?;
    assert_eq!(db.get_all_rooms()?.len(), 2);

    // Search
    let mut bedroom = db
        .search_room(location_id, SearchKey::Name("Bedroom"))?
        .expect("Bedroom should exist");
    assert_eq!(bedroom.id, bedroom_id);

    // Update, then read it back
    bedroom.name = "Master Bedroom".to_string();
    db.update_room(&bedroom)?;
    let updated = db
        .search_room(location_id, SearchKey::Id(bedroom_id))?
        .expect("room should still exist");
    assert_eq!(updated.name, "Master Bedroom");

    // Delete
    db.delete_room(bedroom_id)?;
    assert!(
        db.search_room(location_id, SearchKey::Id(bedroom_id))?
            .is_none()
    );
    assert_eq!(db.get_all_rooms()?.len(), 1);

    Ok(())
}

#[test]
fn deleting_a_location_deletes_its_rooms() -> Result<()> {
    let db = Database::open_in_memory()?;
    let location_id = db.add_location(&Location::new("Home"))?;
    let room_id = db.add_room(&Room::new("Kitchen", location_id))?;

    db.delete_location(location_id)?;
    assert!(db.get_room(room_id)?.is_none());
    Ok(())
}

#[test]
fn room_needs_an_existing_location() -> Result<()> {
    let db = Database::open_in_memory()?;
    assert!(db.add_room(&Room::new("Kitchen", 999)).is_err());
    Ok(())
}

#[test]
fn duplicate_names_are_rejected() -> Result<()> {
    let db = Database::open_in_memory()?;
    db.add_location(&Location::new("Home"))?;
    assert!(db.add_location(&Location::new("Home")).is_err());
    Ok(())
}

#[test]
fn missing_rows_report_not_found() -> Result<()> {
    let db = Database::open_in_memory()?;
    assert!(matches!(
        db.delete_room(999),
        Err(CoreError::NotFound { .. })
    ));
    Ok(())
}

#[test]
fn core_example() -> Result<()> {
    // Config
    let _ = tracing_subscriber::fmt().with_test_writer().try_init();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("core_example");
    let config = CoreConfig::new(dir);

    // Settings
    let settings = Settings {
        sidebar_collapsed: true,
        ..Settings::default()
    };
    settings.save(&config.settings_path())?;
    assert_eq!(Settings::load(&config.settings_path())?, settings);

    // Add to database
    let db = Database::open(&config.database_path())?;

    let names = ["537 Paper Street", "Aperture Laboratories"];
    for name in names {
        if db.search_location(SearchKey::Name(name))?.is_none() {
            db.add_location(&Location::new(name))?;
        }
    }

    for name in names {
        assert!(
            db.search_location(SearchKey::Name(name))?.is_some(),
            "{name} should exist"
        );
    }

    let total = names.len();

    // Search database
    let mut home = db
        .search_location(SearchKey::Name("537 Paper Street"))?
        .expect("537 Paper Street should exist");
    assert_eq!(home.name, "537 Paper Street");

    let mut work = db
        .search_location(SearchKey::Name("Aperture Laboratories"))?
        .expect("Aperture Laboratories should exist");
    assert_eq!(work.name, "Aperture Laboratories");

    let locations = db.get_all_locations()?;
    assert_eq!(locations.len(), total);

    // Update database
    home.category = Some("Residence".to_string());
    db.update_location(&home)?;
    work.category = Some("Work".to_string());
    db.update_location(&work)?;

    Ok(())
}
