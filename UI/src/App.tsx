
import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import "./App.css";

function App() {
  const [directories, setDirectories] = useState<string[]>([]);
  const [selectedIndex, setSelectedIndex] = useState(0);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [selecting, setSelecting] = useState(false);

  useEffect(() => {
    invoke<string[]>("list_wallpaper_directories")
      .then(setDirectories)
      .catch((err) => setError(String(err)))
      .finally(() => setLoading(false));
  }, []);

  async function confirmSelection() {
    if (!directories.length || selecting) return;

    setSelecting(true);
    setError(null);

    try {
      await invoke("select_wallpaper_directory", {
        path: directories[selectedIndex],
      });

      await getCurrentWindow().close();
    } catch (err) {
      setError(String(err));
      setSelecting(false);
    }
  }

  useEffect(() => {
    function handleKeyDown(event: KeyboardEvent) {
      if (event.key === "ArrowDown") {
        event.preventDefault();
        setSelectedIndex((current) =>
          Math.min(current + 1, directories.length - 1)
        );
      }

      if (event.key === "ArrowUp") {
        event.preventDefault();
        setSelectedIndex((current) => Math.max(current - 1, 0));
      }

      if (event.key === "Enter") {
        event.preventDefault();
        confirmSelection();
      }

      if (event.key === "Escape") {
        getCurrentWindow().close();
      }
    }

    window.addEventListener("keydown", handleKeyDown);

    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [directories, selectedIndex, selecting]);

  function getDirectoryName(path: string) {
    return path.split(/[\\/]/).pop() || path;
  }

  return (
    <main className="app">
      <header className="header">
        <div className="title-group">
          <span className="eyebrow">HYPRLAND / PERSONALIZATION</span>
          <h1>Wallpapers</h1>
          <p>Selecione um diretório</p>
        </div>

        <span className="folder-count">
          {directories.length.toString().padStart(2, "0")}
        </span>
      </header>

      <section className="directory-list">
        {loading && <p className="status">Carregando diretórios...</p>}

        {!loading && directories.length === 0 && !error && (
          <p className="status">Nenhum diretório encontrado.</p>
        )}

        {directories.map((directory, index) => (
          <button
            key={directory}
            className={`directory-item ${
              selectedIndex === index ? "selected" : ""
            }`}
            onClick={() => setSelectedIndex(index)}
            onDoubleClick={confirmSelection}
          >
            <span className="folder-icon">▰</span>

            <span className="directory-name">
              {getDirectoryName(directory)}
            </span>

            <span className="item-index">
              {String(index + 1).padStart(2, "0")}
            </span>
          </button>
        ))}
      </section>

      {error && <p className="error">{error}</p>}

      <footer className="footer">
        <div className="key-hints">
          <span><kbd>↑</kbd><kbd>↓</kbd> navegar</span>
          <span><kbd>↵</kbd> selecionar</span>
          <span><kbd>esc</kbd> sair</span>
        </div>

        <button
          className="confirm-button"
          onClick={confirmSelection}
          disabled={loading || directories.length === 0 || selecting}
        >
          {selecting ? "Aplicando..." : "Selecionar"}
          <span>↗</span>
        </button>
      </footer>
    </main>
  );
}

export default App;
