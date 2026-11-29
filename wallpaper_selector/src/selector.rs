
use std::io::{self, stdout, Write};
use std::path::PathBuf;

use crossterm::{
    cursor::MoveTo,
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, Clear, ClearType},
};

pub fn select_directory(wallpapers: &[PathBuf]) -> io::Result<Option<PathBuf>>  {
    if wallpapers.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Nenhum diretório encontrado.",
        ));
    }

    let mut selected: usize = 0;

    enable_raw_mode()?;

    let result = (|| -> io::Result<Option<PathBuf>> {
        loop {
            let mut output = stdout();

            execute!(output, Clear(ClearType::All), MoveTo(0, 0))?;

            println!("Selecione um wallpaper:\n");

            for (index, folder) in wallpapers.iter().enumerate() {
                if index == selected {
                    println!("> {}", folder.display());
                } else {
                    println!("  {}", folder.display());
                }
            }

            println!("\n↑/↓ Navegar | Enter Selecionar | Esc Cancelar");

            output.flush()?;

            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    match key.code {
                        KeyCode::Up => {
                            if selected == 0 {
                                selected = wallpapers.len() - 1;
                            } else {
                                selected -= 1;
                            }
                        }

                        KeyCode::Down => {
                            selected = (selected + 1) % wallpapers.len();
                        }

                        KeyCode::Enter => {
                            return Ok(Some(wallpapers[selected].clone()));
                        }

                        KeyCode::Esc => {
                            println!("Seleção cancelada pelo usuário.");
                            return Ok(None);
                        }

                        _ => {}
                    }
                }

                _ => {}
            }
        }
    })();

    let restore_terminal = disable_raw_mode();

    restore_terminal?;

    result
}
