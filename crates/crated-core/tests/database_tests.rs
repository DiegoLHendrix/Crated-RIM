use std::{fs, path::Path};

use crated_core::CoreConfig;
use crated_core::database::locations::*;

fn test_config(test_name: &str) -> CoreConfig {
    // CARGO_TARGET_TMPDIR is set by cargo for integration tests.
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test_name);
    fs::remove_dir_all(&dir).ok();
    fs::create_dir_all(&dir).expect("failed to create test directory");

    let db_file = dir.join("crated_database.db");
    let config = CoreConfig::new(
        dir.to_str().expect("non-UTF-8 test path"),
        db_file.to_str().expect("non-UTF-8 test path"),
    );

    crated_core::database::connect_database(&config.database_file_path)
        .expect("failed to create the test database");
    return config;
}

#[test]
fn test_connect_database() {
    let config = test_config("open_database");

    assert!(
        Path::new(&config.database_file_path).is_file(),
        "database file was not created"
    );

    // Opening a database that already exists must also work.
    crated_core::database::connect_database(&config.database_file_path)
        .expect("reopening the database failed");
}

/* Location Tests */
#[test]
fn test_locations() {
    let config = test_config("locations");

    add_location(
        &config,
        vec![
            LocationData::new("Location-1".to_string(), "Category-1".to_string()),
            LocationData::new("Location-2".to_string(), "Category-2".to_string()),
        ],
    )
    .expect("add location failed");

    let locations = get_all_locations(&config).expect("Failed to get locations");

    for location in &locations {
        println!("{}", location.name)
    }
}

#[test]
fn test_hierarchy() {
    let config = test_config(".crated_data");

    add_location(
        &config,
        vec![
            LocationData::new("308 Negra Arroyo Lane".to_string(), "Work".to_string()),
            LocationData::new("537 Paper Street".to_string(), "Home".to_string()),
            LocationData::new("1007 Mountain Drive".to_string(), "Other".to_string()),
        ],
    )
    .expect("add location failed");

    let mut locations = get_all_locations(&config).expect("Failed to get locations");

    for location in &locations {
        println!("Location name: {}", location.name)
    }

    let mut location_id =
        get_location_id(&config, "308 Negra Arroyo Lane").expect("get location id failed");
    assert!(
        location_id > 0,
        "location id should be greater than 0, got {}",
        location_id
    );
    println!("location 1 id: {}", location_id);

    location_id = 3;
    locations[2].name = String::from("Wayne Manor");

    let new_location_name =
        update_location(&config, location_id, &locations[2]).expect("failed to update location");
    println!("Location name is now set to {}", new_location_name);
}
