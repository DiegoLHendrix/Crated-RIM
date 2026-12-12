use std::io;
use std::path::{Path, PathBuf};

pub mod database;

pub struct CoreConfig {
    pub config_dir_path: String,
    pub database_file_path: String,
}

const CONFIG_DIR_PATH: &str = concat!(env!("WORKSPACE_DIR"), "./.crated_data/");
const DATABASE_FILE_PATH: &str =
    concat!(env!("WORKSPACE_DIR"), "./.crated_data/crated_database.db");

impl Default for CoreConfig {
    fn default() -> Self {
        Self {
            config_dir_path: String::from(CONFIG_DIR_PATH),
            database_file_path: String::from(DATABASE_FILE_PATH),
        }
    }
}

impl CoreConfig {
    pub fn new(config_dir_path: &str, database_file_path: &str) -> Self {
        Self {
            config_dir_path: String::from(config_dir_path),
            database_file_path: String::from(database_file_path),
        }
    }

    /// Checks if this is the first time that the app has ben started
    pub fn load(database_config: &CoreConfig) -> bool {
        let config_dir_path = &database_config.config_dir_path;
        let database_file_path = &database_config.database_file_path;

        if !Path::new(config_dir_path).is_dir() {
            println!("Could not find {config_dir_path}");
            return false;
        }

        if !Path::new(database_file_path).is_file() {
            println!("Could not find {database_file_path}");
            return false;
        }

        return true;
    }
}
