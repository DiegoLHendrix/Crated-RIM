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
