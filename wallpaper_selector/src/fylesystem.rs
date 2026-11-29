
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub fn list_directories(root: &Path) -> io::Result<Vec<PathBuf>>{

    let entries = fs::read_dir(&root)?;
    let mut wallpapers = Vec::new();

    for entry in entries{
        let entry = entry?;
        let path = entry.path();

        if path.is_dir(){
            wallpapers.push(path);
        } 
    }

    wallpapers.sort();
    
    Ok(wallpapers)
}
