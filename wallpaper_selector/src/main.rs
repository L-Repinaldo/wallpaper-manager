
use std::{path::PathBuf, process::Command};

mod config;
mod fylesystem;
mod selector;

fn main() -> Result<(), Box<dyn std::error::Error>> {

    let config = config::Config::load()?;


    let home = std::env::var("HOME").expect("HOME não definido");

    let root = PathBuf::from(&home).join(&config.wallpaper_dir);

    let active_folder = PathBuf::from(&home).join(&config.active_folder_file);

    let wallpapers = fylesystem::list_directories(&root)?;

    let selected = selector::select_directory(&wallpapers)?;

    match selected {
        Some(path) =>  {
            std::fs::write(&active_folder, path.to_string_lossy().as_bytes())?;
            Command::new("notify-send")
                .arg("Wallpaper Manager")
                .arg(format!("Diretório selecionado: {}", path.display()))
                .status()?;
            println!("Wallpaper atualizado: {}", path.display());
        }
        None => println!("Seleção cancelada."),
    }
    Ok(())

}
