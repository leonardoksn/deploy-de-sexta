//! Nenhum texto do jogo manda quem está no controle apertar uma tecla, e a fonte desenha todos os botões.

use super::{Font, pad_words};
use std::path::Path;

/// Os textos entre aspas de cada fonte das telas e das regras.
fn written() -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut all = Vec::new();
    for folder in ["gfx", "game", "world"] {
        for file in std::fs::read_dir(root.join(folder)).unwrap_or_else(|e| panic!("{:?}: {e}", root.join(folder))) {
            let path = file.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if !name.ends_with(".rs") || name.ends_with("_tests.rs") || name == "prompts.rs" {
                continue;
            }
            for line in std::fs::read_to_string(&path).unwrap().lines() {
                if !line.trim_start().starts_with("//") {
                    all.extend(line.split('"').skip(1).step_by(2).map(str::to_string))
                }
            }
        }
    }
    all
}

fn names_a_key(text: &str) -> bool {
    // `[A]`, `[B]` e `[X]` são também botões: só contam como tecla no texto de antes.
    ["[E]", "[R]", "[G]", "[M]", "[Q]", "[V]", "[Z]", "[D]", "[Esc]", "[Enter]", "[Shift]", "[Espaço]", "Mouse", "Espaço", "Esc "]
        .iter()
        .any(|key| text.contains(key))
}

#[test]
fn no_text_asks_for_a_key_with_the_controller_in_hand() {
    let all = written();
    let asking: Vec<&String> = all.iter().filter(|text| names_a_key(text)).collect();
    assert!(asking.len() > 20, "a varredura não achou os textos: {asking:?}");
    for text in asking {
        let told = pad_words(text);
        assert!(!names_a_key(&told), "{text:?} vira {told:?}");
    }
}

#[test]
fn the_font_draws_every_button() {
    let font = Font::parse(include_str!("../../../assets/fonts/deploy_pixel.fnt"));
    for text in written().iter().filter(|text| names_a_key(text)) {
        let told = pad_words(text);
        // O que está entre chaves é preenchido depois.
        for c in told.chars().filter(|c| !"{}\\".contains(*c)) {
            assert!(font.glyph(c as u32).is_some(), "a fonte não tem {c:?}, de {told:?}");
        }
    }
}

#[test]
fn a_keyboard_text_without_keys_is_left_alone() {
    assert_eq!(pad_words("Partida salva."), "Partida salva.");
    assert_eq!(pad_words("[E] Abrir porta"), "[A] Abrir porta");
    assert_eq!(pad_words("[Esc] sai"), "[B] sai");
}
