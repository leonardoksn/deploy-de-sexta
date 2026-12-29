//! Os dois personagens são papéis: o nome de quem os ocupa fica em `names.cfg` e em mais lugar nenhum.

use std::path::Path;
use std::process::Command;

/// Registro histórico, e o próprio arquivo dos nomes.
const KEPT: [&str; 4] = ["docs/superpowers/", "artifacts/", "rust/docs/design-interacoes.md", "rust/src/names.cfg"];

/// As palavras de um texto: separa também `_` e a passagem de minúscula para maiúscula.
fn words(text: &str) -> Vec<String> {
    let mut all = vec![String::new()];
    let mut lower = false;
    for c in text.chars() {
        if !c.is_alphabetic() || (lower && c.is_uppercase()) {
            all.push(String::new());
        }
        lower = c.is_lowercase();
        if c.is_alphabetic() {
            all.last_mut().unwrap().extend(c.to_lowercase());
        }
    }
    all
}

/// Os arquivos do repositório que ainda valem, com o que há de texto em cada um. Vazio fora de um clone (o pacote
/// do código, sem git): não há o que conferir.
fn living_files(kept: &[&str]) -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let Ok(listed) = Command::new("git").arg("-C").arg(&root).args(["ls-files", "-z"]).output() else { return Vec::new() };
    let mut all = Vec::new();
    for file in String::from_utf8_lossy(&listed.stdout).split('\0') {
        if file.is_empty() || kept.iter().any(|kept| file.starts_with(kept)) {
            continue;
        }
        let bytes = std::fs::read(root.join(file)).unwrap_or_default();
        let inside = match bytes.get(..4) {
            // De um modelo, só o JSON: o resto são números.
            Some(b"glTF") => {
                let size = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
                String::from_utf8_lossy(&bytes[20..20 + size]).into_owned()
            }
            _ => String::from_utf8(bytes).unwrap_or_default(),
        };
        all.push((file.to_string(), inside))
    }
    all
}

/// Onde cada arquivo tem uma palavra dessas, no nome ou dentro.
fn found_in(files: &[(String, String)], is_forbidden: impl Fn(&str) -> bool) -> Vec<String> {
    let place = |(file, inside): &(String, String)| {
        let mut lines = std::iter::once(file.as_str()).chain(inside.lines());
        lines.position(|text| words(text).iter().any(|word| is_forbidden(word))).map(|line| format!("{file}:{line}"))
    };
    files.iter().filter_map(place).collect()
}

#[test]
fn roles_no_file_is_named_after_who_plays_them() {
    // Escritos em pedaços, para este arquivo não se acusar.
    let forbidden = [["dan", "iel"].concat(), ["l", "eo"].concat()];
    let found = found_in(&living_files(&KEPT), |word| word.starts_with(&forbidden[0]) || word == forbidden[1]);
    assert!(found.is_empty(), "{found:?}");
}

/// A empresa do jogo é inventada: o nome de uma de verdade, e os dos sistemas dela, não aparecem em nada que se
/// veja nem em documento que ainda vale. Só o registro histórico fica como foi escrito.
#[test]
fn roles_no_real_company_nor_its_systems_are_named_anywhere() {
    let forbidden = [["ko", "ch"], ["s", "gl"], ["kon", "trata"], ["convo", "cações"], ["convo", "cacao"]].map(|w| w.concat());
    let found = found_in(&living_files(&["docs/superpowers/", "artifacts/"]), |word| forbidden.iter().any(|w| w == word));
    assert!(found.is_empty(), "{found:?}");
}
