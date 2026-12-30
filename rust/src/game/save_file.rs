//! The file of the saved game: one, beside the options and written the same way.

use crate::prelude::*;
use std::path::{Path, PathBuf};

const FILE: &str = "save.cfg";
/// On the title, in place of "Continuar".
pub const OLD_SAVE: &str = "A partida salva é de uma versão anterior do jogo e não serve mais. Comece uma nova.";

/// Beside the options of the same build of the game.
pub fn save_path(settings: &Path) -> PathBuf {
    settings.with_file_name(FILE)
}

/// None without a file, or with one that cannot be read.
pub fn load_game(path: &Path) -> Option<Snapshot> {
    Snapshot::parse(&std::fs::read_to_string(path).ok()?)
}

/// Written apart and then renamed, so that a crash never leaves half a file.
pub fn write_game(path: &Path, snapshot: &Snapshot) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let draft = path.with_extension("new");
    std::fs::write(&draft, snapshot.format())?;
    std::fs::rename(&draft, path)
}

impl Session {
    /// The saved night of the last time, if it is of this floor. One of an older floor stays where it is until
    /// the next save, and the title says why it cannot go on.
    pub fn find_saved_game(&mut self, path: Option<&Path>) {
        let Some(path) = path else { return };
        self.saved = load_game(path);
        self.has_old_save = std::fs::read_to_string(path).is_ok_and(|text| is_of_another_floor(&text))
    }

    /// Writes what the printer asked for. Without a path, or with a disk that refuses, the night is still
    /// kept while the game is open, and the player is told.
    pub fn write_pending_game(&mut self, path: Option<&Path>) {
        if !std::mem::take(&mut self.must_save_game) {
            return;
        }
        let (Some(path), Some(saved)) = (path, &self.saved) else { return };
        if let Err(why) = write_game(path, saved) {
            eprintln!("deploy: não consegui gravar {}: {why}", path.display());
            self.hud.notice = "Não consegui gravar a partida no disco.".to_string();
            self.hud.notice_left = 6.0
        }
    }
}
