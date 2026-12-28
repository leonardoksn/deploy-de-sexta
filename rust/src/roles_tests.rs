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

#[test]
fn roles_no_file_is_named_after_who_plays_them() {
    // Escritos em pedaços, para este arquivo não se acusar.
    let forbidden = [["dan", "iel"].concat(), ["l", "eo"].concat()];
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let listed = Command::new("git").arg("-C").arg(&root).args(["ls-files", "-z"]).output();
    // Fora de um clone (o pacote do código, sem git) não há o que conferir.
    let Ok(listed) = listed else { return };
    let mut found = Vec::new();
    for file in String::from_utf8_lossy(&listed.stdout).split('\0') {
        if file.is_empty() || KEPT.iter().any(|kept| file.starts_with(kept)) {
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
        for (line, text) in std::iter::once(file).chain(inside.lines()).enumerate() {
            if words(text).iter().any(|word| word.starts_with(&forbidden[0]) || *word == forbidden[1]) {
                found.push(format!("{file}:{line}"));
                break;
            }
        }
    }
    assert!(found.is_empty(), "{found:?}");
}
