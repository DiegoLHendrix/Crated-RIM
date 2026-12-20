use std::{fs, path::Path};

use crated_core::{
    CoreConfig, Database, Result, Settings,
    model::{SearchKey, location::Location},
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
fn db_connection() -> Result<()> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("db_connection");
    let _ = fs::remove_dir_all(&dir);
    let config = CoreConfig::new(dir);

    let _db = Database::open(&config.database_path())?;
    let _ram_db = Database::open_in_memory()?;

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
        .find_location(SearchKey::Name("Home"))?
        .expect("Home should exist");
    assert_eq!(home.name, "Home");

    let mut work = db
        .find_location(SearchKey::Name("Work"))?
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
        if db.find_location(SearchKey::Name(name))?.is_none() {
            db.add_location(&Location::new(name))?;
        }
    }

    for name in names {
        assert!(
            db.find_location(SearchKey::Name(name))?.is_some(),
            "{name} should exist"
        );
    }

    let total = names.len();

    // Search database
    let mut home = db
        .find_location(SearchKey::Name("537 Paper Street"))?
        .expect("537 Paper Street should exist");
    assert_eq!(home.name, "537 Paper Street");

    let mut work = db
        .find_location(SearchKey::Name("Aperture Laboratories"))?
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
