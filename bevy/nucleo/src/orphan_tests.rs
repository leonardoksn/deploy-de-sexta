//! Arquivo de `rust/src/{gfx,game,high}` sem `#[path]` neste pacote não compila nem roda os testes dele, sem avisar.

use std::fs;
use std::path::Path;

/// As linhas `#[path = ...]` de todos os `.rs` debaixo da pasta.
fn linked(folder: &Path, lines: &mut Vec<String>) {
    for entry in fs::read_dir(folder).expect("há a pasta") {
        let path = entry.expect("a pasta se lê").path();
        if path.is_dir() {
            linked(&path, lines)
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            let text = fs::read_to_string(&path).expect("o fonte se lê");
            lines.extend(text.lines().map(str::trim).filter(|line| line.starts_with("#[path")).map(str::to_string))
        }
    }
}

#[test]
fn every_screen_and_game_file_is_linked_here() {
    // O `build.rs` troca esta variável pela pasta `rust/`, para o código de lá achar os próprios arquivos.
    let rust = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut lines = Vec::new();
    linked(&rust.join("../bevy/nucleo/src"), &mut lines);
    let mut orphans = Vec::new();
    for folder in ["gfx", "game", "high"] {
        for entry in fs::read_dir(rust.join("src").join(folder)).expect("há a pasta") {
            let name = entry.expect("a pasta se lê").file_name().to_string_lossy().into_owned();
            let end = format!("/rust/src/{folder}/{name}\"]");
            if name.ends_with(".rs") && !lines.iter().any(|line| line.ends_with(&end)) {
                orphans.push(format!("rust/src/{folder}/{name}"))
            }
        }
    }
    assert!(orphans.is_empty(), "sem ligação em bevy/nucleo/src: {orphans:?}");
}
