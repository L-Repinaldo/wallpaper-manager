use serde::Deserialize;
use std::{fs, error::Error};

#[derive(Deserialize)]
pub struct Config {
    pub wallpaper_dir: String,
    pub active_folder_file: String,
}

impl Config {
    pub fn load() -> Result<Self, Box<dyn Error>> {
        let content = fs::read_to_string("config.local.toml")?;

        let config: Config = toml::from_str(&content)?;

        Ok(config)
    }
}