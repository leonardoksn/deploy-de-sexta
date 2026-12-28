//! Every proper name the game shows. They come from `names.cfg`; nothing else spells them out.

use std::sync::OnceLock;

/// What the game uses when there is no file beside the program, or for what the file lacks.
const DEFAULTS: &str = include_str!("names.cfg");

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Names {
    pub company: String,
    pub company_long: String,
    pub manager: String,
    pub player: String,
    pub deploy_system: String,
    pub meetings: String,
    pub access: String,
}

static NAMES: OnceLock<Names> = OnceLock::new();

pub fn names() -> &'static Names {
    NAMES.get_or_init(|| Names::parse(""))
}

/// Before anything else reads them; later it changes nothing.
pub fn use_names(text: &str) {
    let _ = NAMES.set(Names::parse(text));
}

/// The text of a file from any editor: UTF-8, with or without the mark Windows puts first, or else
/// the "ANSI" of Windows in Portuguese, which also reads Latin-1.
pub fn decode_names(file: &[u8]) -> String {
    /// What Windows has where Latin-1 has no letters, from 0x80 to 0x9F.
    const WINDOWS: &str = "€\u{81}‚ƒ„…†‡ˆ‰Š‹Œ\u{8d}Ž\u{8f}\u{90}‘’“”•–—˜™š›œ\u{9d}žŸ";
    let file = file.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(file);
    match std::str::from_utf8(file) {
        Ok(text) => text.to_string(),
        Err(_) => file
            .iter()
            .map(|&byte| match byte {
                0x80..=0x9F => WINDOWS.chars().nth(usize::from(byte) - 0x80).unwrap_or(' '),
                _ => char::from(byte),
            })
            .collect(),
    }
}

impl Names {
    /// The defaults, with whatever this file changes.
    pub fn parse(text: &str) -> Names {
        let mut n = Names::default();
        for line in DEFAULTS.lines().chain(text.lines()) {
            let line = line.trim();
            let Some((key, value)) = line.split_once('=') else { continue };
            let value = value.trim();
            if line.starts_with('#') || value.is_empty() {
                continue;
            }
            if let Some(slot) = n.slot(key.trim()) {
                *slot = value.to_string();
            }
        }
        n
    }

    fn slot(&mut self, key: &str) -> Option<&mut String> {
        Some(match key {
            "empresa" => &mut self.company,
            "empresa_completa" => &mut self.company_long,
            // "gerente" é o nome antigo da chave: um nomes.cfg de antes continua valendo.
            "vilao" | "gerente" => &mut self.manager,
            "jogador" => &mut self.player,
            "sistema_deploy" => &mut self.deploy_system,
            "sistema_reunioes" => &mut self.meetings,
            "sistema_acesso" => &mut self.access,
            _ => return None,
        })
    }
}
