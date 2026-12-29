//! "Continuar", going back to the save and the file itself. Always in a folder of its own inside the
//! temporary one: never where the player keeps theirs.

use crate::prelude::*;
use super::session_tests::*;
use std::path::PathBuf;

fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("deploy-de-sexta-teste-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    folder
}

fn saving_session() -> Session {
    let mut s = playing_session();
    s.office.player.at = v3(11.5, 0.0, -28.3);
    s.office.life.hurt(1);
    s.office.use_save_spot();
    s.take_cues();
    s
}

fn labels(s: &Session) -> Vec<String> {
    s.rows().into_iter().map(|row| row.label).collect()
}

#[test]
fn save_the_title_offers_to_continue_only_with_a_saved_game() {
    let mut s = fresh_session();
    assert_eq!(labels(&s), ["Entrar", "Opções", "Sair"]);
    s.saved = saving_session().saved;
    assert_eq!(labels(&s), ["Continuar", "Entrar", "Opções", "Sair"]);
    assert!(chosen(&s) == Action::Continue);
    // Back from the options, on the row that opened them.
    s.choose(Action::Options);
    s.advance(TICK, Input { escape: true, ..Default::default() });
    assert!(chosen(&s) == Action::Options);
    s.cursor = 0;
    s.advance(TICK, Input { confirm: true, ..Default::default() });
    assert!(s.screen == Screen::Playing && s.office.life.quarters == 3 && s.office.player.at.x == 11.5);
}

#[test]
fn save_using_the_printer_keeps_the_night_and_says_so() {
    let s = saving_session();
    assert!(s.saved.is_some() && s.must_save_game && s.hud.notice == "Partida salva.");
}

#[test]
fn save_out_of_life_goes_back_to_the_last_save() {
    let mut s = saving_session();
    let seed = s.seed;
    s.office.life.hurt(3);
    s.office.player.at = START_AT;
    s.try_again();
    assert!(s.screen == Screen::Playing && s.seed == seed && s.office.life.quarters == 3 && s.office.player.at.x == 11.5);
}

#[test]
fn save_a_new_night_does_not_go_back_to_the_save_of_another() {
    let mut s = saving_session();
    s.show_title();
    s.choose(Action::Start);
    s.try_again();
    assert!(s.office.player.at.x == START_AT.x && s.office.life.is_full());
    // The file of the other night is still there for "Continuar".
    assert!(s.saved.is_some());
}

#[test]
fn save_the_file_is_written_whole_beside_the_options_and_read_back() {
    let folder = folder("arquivo");
    let path = save_path(&folder.join("settings.cfg"));
    assert_eq!(path, folder.join("save.cfg"));
    assert!(load_game(&path).is_none());
    let mut s = saving_session();
    s.write_pending_game(Some(&path));
    assert!(!s.must_save_game && load_game(&path) == s.saved);
    assert!(!path.with_extension("new").exists());
    std::fs::write(&path, "lixo").unwrap();
    assert!(load_game(&path).is_none());
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn save_a_disk_that_refuses_is_told_on_the_screen() {
    let folder = folder("recusa");
    std::fs::create_dir_all(&folder).unwrap();
    // A folder where the file should be.
    std::fs::create_dir(folder.join("save.cfg")).unwrap();
    let mut s = saving_session();
    s.write_pending_game(Some(&folder.join("save.cfg")));
    assert!(s.hud.notice.starts_with("Não consegui gravar"));
    std::fs::remove_dir_all(folder).unwrap();
}

/// O arquivo do andar antigo não é oferecido, e o título diz por quê; ele só sai com o próximo salvamento.
#[test]
fn save_of_the_old_floor_is_not_offered_and_the_title_says_why() {
    let folder = folder("andar-antigo");
    let path = save_path(&folder.join("settings.cfg"));
    std::fs::create_dir_all(&folder).unwrap();
    let old = saving_session().saved.unwrap().format().replacen("version=5", "version=4", 1);
    std::fs::write(&path, &old).unwrap();
    let mut s = fresh_session();
    s.find_saved_game(Some(&path));
    assert!(s.has_old_save && s.saved.is_none() && !labels(&s).contains(&"Continuar".to_string()));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), old);
    let mut night = saving_session();
    night.has_old_save = true;
    night.office.use_save_spot();
    night.take_cues();
    night.write_pending_game(Some(&path));
    assert!(!night.has_old_save);
    s.find_saved_game(Some(&path));
    assert!(!s.has_old_save && s.saved.is_some());
    let _ = std::fs::remove_dir_all(&folder);
}

/// O salvamento nunca guardou a câmera. Se um arquivo trouxer a primeira pessoa e o olhar no chão, abre do mesmo jeito.
#[test]
fn save_of_who_played_in_first_person_opens() {
    let mut night = saving_session();
    night.office.player.pitch = -1.2;
    let text = night.office.snapshot().format();
    let text = text.replacen("\nend", "\nassisted=false\ncamera=primeira\nend", 1);
    assert!(text.contains("camera=primeira"));
    let read = Snapshot::parse(&text).expect("o arquivo abre");
    assert_eq!(read.player[3], -1.2);
    // E o olhar volta ao nível em frente: `terceira::steer`.
    assert!(Office::restore(&empty_plan(), &read, true).running);
}
