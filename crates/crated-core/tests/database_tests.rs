use std::{fs, path::Path};

use crated_core::{CoreConfig, Database, Result, Settings};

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
    let _tmp = Database::open_in_memory()?;

    Ok(())
}

#[test]
fn core_example() -> Result<()> {
    let _ = tracing_subscriber::fmt().with_test_writer().try_init();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("core_example");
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

    let _db = Database::open(&config.database_path())?;

    Ok(())
}

// /* Location Tests */
// #[test]
// fn test_locations() {
//     let config = test_config("locations");

//     add_location(
//         &config,
//         vec![
//             LocationData::new("Location-1".to_string(), "Category-1".to_string()),
//             LocationData::new("Location-2".to_string(), "Category-2".to_string()),
//         ],
//     )
//     .expect("add_location failed");

//     let mut locations = get_all_locations(&config).expect("Failed to get locations");

//     print!("Locations: ");
//     for location in &locations {
//         print!("{}, ", location.name)
//     }
//     println!("");

//     let location_id = vec![
//         get_location_id(&config, "Location-1").unwrap(),
//         get_location_id(&config, "Location-2").unwrap(),
//     ];

//     let location = LocationData::get_location(&config, SearchKey::Name(&locations[0].name))
//         .expect("failed to get location")
//         .expect("location not found");
//     println!("Location named {} has id {}", location.name, location_id[0]);

//     locations[1].name = String::from("Location-3");
//     locations[1].category = String::from("Category-3");

//     let new_location_data =
//         update_location(&config, location_id[1], &locations[1]).expect("failed to update location");
//     println!(
//         "Location name and category are now set to {}, {}",
//         new_location_data.name, new_location_data.category
//     );
// }

// /* Room Test */
// #[test]
// fn test_room() {
//     let config = test_config("rooms");
//     add_location(
//         &config,
//         vec![
//             LocationData::new("Location-1".to_string(), "Category-1".to_string()),
//             LocationData::new("Location-2".to_string(), "Category-2".to_string()),
//         ],
//     )
//     .expect("add_location failed");
//     let locations = get_all_locations(&config).expect("Failed to get locations");
//     let location_name = &locations[0].name;
//     let location_id = get_location_id(&config, location_name).unwrap();

//     println!("Adding new room to location id: {}", location_id);

//     add_room(
//         &config,
//         vec![
//             RoomData::new("Bedroom".to_string(), location_id),
//             RoomData::new("Kitchen".to_string(), location_id),
//             RoomData::new("Temp Room-1".to_string(), location_id),
//             RoomData::new("Temp Room-2".to_string(), location_id),
//         ],
//     )
//     .expect("add_room failed");

//     let mut rooms = get_all_rooms(&config).expect("Failed to get rooms");

//     print!("Rooms: ");
//     for room in &rooms {
//         print!("{}, ", room.name)
//     }
//     println!("");

//     let room = get_room(&config, &rooms[2].name).unwrap();

//     let mut room_id = get_room_id(&config, &room.name).expect("get_room_id failed");
//     println!("Room named {} has room_id: {}", room.name, room_id);

//     rooms[2].name = String::from("Updated Room");

//     let new_room_data = update_room(&config, room_id, &rooms[2]).expect("failed to update room");
//     println!(
//         "Room name is now set to {}, with location_id {}",
//         new_room_data.name, new_room_data.location_id
//     );

//     let room_name = &rooms[3].name;
//     room_id = get_room_id(&config, room_name).expect("get_room_id failed");
//     println!("Deleting {} with id {}", room_name, room_id);
//     let _ = delete_room(&config, room_id);
// }

// #[test]
// fn test_hierarchy() {
//     let config = test_config(".crated_data");

//     add_location(
//         &config,
//         vec![
//             LocationData::new("537 Paper Street".to_string(), "Work".to_string()),
//             LocationData::new("308 Negra Arroyo Lane".to_string(), "Home".to_string()),
//             LocationData::new("1007 Mountain Drive".to_string(), "Other".to_string()),
//         ],
//     )
//     .expect("add location failed");

//     let _locations = get_all_locations(&config).expect("Failed to get locations");

//     let location_id = vec![
//         get_location_id(&config, "537 Paper Street").unwrap(),
//         get_location_id(&config, "308 Negra Arroyo Lane").unwrap(),
//         get_location_id(&config, "1007 Mountain Drive").unwrap(),
//     ];
//     assert!(
//         location_id[0] > 0,
//         "location id should be greater than 0, got {}",
//         location_id[0]
//     );

//     add_room(
//         &config,
//         vec![
//             RoomData::new("Bedroom".to_string(), location_id[0]),
//             RoomData::new("Kitchen".to_string(), location_id[0]),
//             RoomData::new("Office".to_string(), location_id[1]),
//             RoomData::new("Closet".to_string(), location_id[1]),
//             RoomData::new("Garage".to_string(), location_id[2]),
//         ],
//     )
//     .expect("add_room failed");
// }
