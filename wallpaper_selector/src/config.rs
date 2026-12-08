
use serde::Deserialize;
use std::{error::Error, fs, path::Path};

#[derive(Deserialize)]
pub struct Config {
    pub wallpaper_dir: String,
    pub active_folder_file: String,
}

impl Config {

    // Permite informar explicitamente o caminho do arquivo
    pub fn load_from(path: impl AsRef<Path>) -> Result<Self, Box<dyn Error>> {
        let content = fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }
}
