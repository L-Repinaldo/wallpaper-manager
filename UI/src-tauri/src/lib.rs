
use std::path::PathBuf;

#[path = "../../../wallpaper_selector/src/config.rs"]
mod config;

#[path = "../../../wallpaper_selector/src/fylesystem.rs"]
mod fylesystem;

#[tauri::command]
fn list_wallpaper_directories() -> Result<Vec<String>, String> {
    // Diretório do projeto Tauri (UI/src-tauri)
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    // Caminho explícito para o arquivo de configuração
    let config_path = manifest_dir
        .join("../../wallpaper_selector/config.local.toml");

    let config = config::Config::load_from(&config_path)
        .map_err(|e| format!("Erro ao carregar configuração: {e}"))?;

    let home = std::env::var("HOME")
        .map_err(|e| format!("Erro ao obter HOME: {e}"))?;

    let root = PathBuf::from(&home)
        .join(&config.wallpaper_dir);

    let wallpapers = fylesystem::list_directories(&root)
        .map_err(|e| format!("Erro ao listar diretórios: {e}"))?;

    Ok(wallpapers
        .into_iter()
        .map(|path| path.to_string_lossy().to_string())
        .collect())
}


#[tauri::command]
fn select_wallpaper_directory(path: String) -> Result<(), String> {
    use std::process::Command;

    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    let config_path = manifest_dir
        .join("../../wallpaper_selector/config.local.toml");

    let config = config::Config::load_from(&config_path)
        .map_err(|e| format!("Erro ao carregar configuração: {e}"))?;

    let home = std::env::var("HOME")
        .map_err(|e| format!("Erro ao obter HOME: {e}"))?;

    let root = PathBuf::from(&home)
        .join(&config.wallpaper_dir)
        .canonicalize()
        .map_err(|e| format!("Erro ao localizar raiz dos wallpapers: {e}"))?;

    let selected = PathBuf::from(&path)
        .canonicalize()
        .map_err(|e| format!("Diretório inválido: {e}"))?;

    // Garante que a seleção pertence à pasta de wallpapers.
    if !selected.starts_with(&root) || !selected.is_dir() {
        return Err("Diretório de wallpaper inválido.".into());
    }

    let active_folder = PathBuf::from(&home)
        .join(&config.active_folder_file);

    if let Some(parent) = active_folder.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Erro ao criar diretório de configuração: {e}"))?;
    }

    std::fs::write(&active_folder, selected.to_string_lossy().as_bytes())
        .map_err(|e| format!("Erro ao salvar seleção: {e}"))?;

    let notification = Command::new("notify-send")
        .arg("Wallpaper Manager")
        .arg(format!("Diretório selecionado: {}", selected.display()))
        .status();

    if let Err(e) = notification {
        eprintln!("Falha na notificação: {e}");
    }

    Ok(())
}


#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            list_wallpaper_directories,
            select_wallpaper_directory
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

