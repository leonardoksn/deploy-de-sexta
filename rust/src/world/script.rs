//! What everybody says. The words are the ones approved in `docs/roteiro.json`, read as they are: here is
//! only where each group of lines is, and the order of the conversations.

use crate::prelude::*;
use std::sync::OnceLock;

const FILE: &str = include_str!("../../docs/roteiro.json");

/// Lines for one moment of one character: the place of the character in the file, and how the name of the
/// moment begins.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pool(pub usize, pub &'static str);

pub const PLAYER_START: Pool = Pool(0, "Começo");
pub const PLAYER_EXPLORES: Pool = Pool(0, "Explorando");
/// Ao pegar a planta: para onde ir primeiro.
pub const PLAYER_READS_THE_PLAN: Pool = Pool(0, "Planta na mão");
/// Uma por sala revistada.
pub const PLAYER_FINDS_NOTHING: Pool = Pool(0, "Sala revistada");
/// Uma por objeto lido, na ordem de `CLUES`.
pub const PLAYER_READS: Pool = Pool(0, "Lendo");
/// Uma por porta que não cede, na ordem de `locked_line`, e a que o vilão trancou.
pub const PLAYER_FINDS_IT_LOCKED: Pool = Pool(0, "Porta trancada");
pub const PLAYER_IN_THE_DARK: Pool = Pool(0, "Sem luz");
pub const PLAYER_AFRAID: Pool = Pool(0, "Vendo");
pub const PLAYER_HIDDEN: Pool = Pool(0, "Escondido");
pub const PLAYER_ESCAPED: Pool = Pool(0, "Depois de escapar");
pub const PLAYER_FIGHT: Pool = Pool(0, "Arma");

pub const HE_ARRIVES: Pool = Pool(1, "Chegando");
pub const HE_ROAMS: Pool = Pool(1, "Rondando");
pub const HE_SPOTS: Pool = Pool(1, "Te viu");
pub const HE_CHASES: Pool = Pool(1, "Perseguindo");
pub const HE_SEARCHES: Pool = Pool(1, "Procurando");
pub const HE_KNOCKS: Pool = Pool(1, "Batendo");
pub const HE_CATCHES: Pool = Pool(1, "Ao te pegar");
pub const HE_FIGHTS: Pool = Pool(1, "No confronto");
pub const HE_FALLS: Pool = Pool(1, "Caindo");
/// What he says when each of the first two stages begins.
pub const HE_TAKES_NOTES: Pool = Pool(1, "Depois da primeira");
pub const HE_HATES_REWORK: Pool = Pool(1, "Depois da segunda");

pub const FROM_THE_BOARD: Pool = Pool(2, "Diretoria");
pub const FROM_THE_SYSTEM: Pool = Pool(2, "Alertas");
/// And what he sends.
pub const INVITE: Pool = Pool(2, "Agenda");
pub const TICKET: Pool = Pool(2, "Chamados");

pub const OBJECTIVES: Pool = Pool(3, "Objetivos");
pub const ENDINGS: Pool = Pool(3, "Finais");

/// One moment of the file.
struct Moment {
    character: usize,
    name: String,
    lines: Vec<String>,
}

/// The file only has texts inside of lists, inside of moments, inside of characters.
fn read(file: &str) -> Vec<Moment> {
    let mut all: Vec<Moment> = Vec::new();
    let (mut characters, mut depth, mut in_list) = (0, 0, false);
    let mut letters = file.chars();
    while let Some(c) = letters.next() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            '[' => in_list = true,
            ']' => in_list = false,
            '"' => {
                let mut text = String::new();
                while let Some(c) = letters.next() {
                    match c {
                        '"' => break,
                        '\\' => text.extend(letters.next()),
                        _ => text.push(c),
                    }
                }
                if in_list {
                    if let Some(moment) = all.last_mut() {
                        moment.lines.push(text)
                    }
                } else if depth == 1 {
                    characters += 1
                } else {
                    all.push(Moment { character: characters - 1, name: text, lines: Vec::new() })
                }
            }
            _ => {}
        }
    }
    all
}

/// With the names that whoever has the game chose. The file marks where each one goes.
fn script() -> &'static [Moment] {
    static SCRIPT: OnceLock<Vec<Moment>> = OnceLock::new();
    SCRIPT.get_or_init(|| {
        let mut all = read(FILE);
        for moment in &mut all {
            moment.name = fill(&moment.name, names());
            for line in &mut moment.lines {
                *line = fill(line, names())
            }
        }
        all
    })
}

/// `{vilao}` and `{jogador}` are the names; `{vilao_gago}` is the villain's as a frightened voice says it.
/// The system that fell is written by its default name, which is replaced too.
fn fill(text: &str, chosen: &Names) -> String {
    let first: String = chosen.manager.chars().take(1).collect();
    let written = Names::parse("").deploy_system;
    // The system first: a person's new name may be the old one of the system.
    text.replace(&written, &chosen.deploy_system)
        .replace(&written.to_lowercase(), &chosen.deploy_system.to_lowercase())
        .replace("{vilao_gago}", &format!("{first}-{}", chosen.manager))
        .replace("{vilao}", &chosen.manager)
        .replace("{jogador}", &chosen.player)
}
/// The lines of a moment; none if the file does not have it, which the tests look for.
pub fn lines_of(pool: Pool) -> &'static [String] {
    let found = script().iter().find(|m| m.character == pool.0 && m.name.starts_with(pool.1));
    found.map_or(&[], |m| &m.lines)
}

/// The lines that are said outside of the first meetings, each one once in a match. The others of the file were
/// cut: people who talk all the time frighten nobody.
const SPOKEN: &[(Pool, &[usize])] = &[
    (PLAYER_START, &[0, 3]),
    (PLAYER_EXPLORES, &[1, 3]),
    (PLAYER_READS_THE_PLAN, &[0]),
    (PLAYER_FINDS_NOTHING, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14]),
    (PLAYER_READS, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14]),
    (PLAYER_FINDS_IT_LOCKED, &[0, 1, 2, 3, 4, 5, 6, 7]),
    (PLAYER_IN_THE_DARK, &[1, 2]),
    (PLAYER_AFRAID, &[0, 2]),
    (PLAYER_HIDDEN, &[0]),
    (PLAYER_ESCAPED, &[1]),
    (PLAYER_FIGHT, &[1, 2, 4, 5]),
    (HE_ARRIVES, &[0, 1, 2]),
    (HE_ROAMS, &[1, 3, 4, 5]),
    (HE_SPOTS, &[0, 1, 2]),
    (HE_CHASES, &[0, 1, 3]),
    (HE_SEARCHES, &[1, 2]),
    (HE_KNOCKS, &[0]),
    (HE_CATCHES, &[0, 1, 2]),
    (HE_FIGHTS, &[0, 1, 2]),
    (HE_FALLS, &[0, 1]),
    (HE_TAKES_NOTES, &[0]),
    (HE_HATES_REWORK, &[0]),
    (INVITE, &[0]),
    (TICKET, &[0]),
    (FROM_THE_BOARD, &[0]),
    (FROM_THE_SYSTEM, &[0]),
    (OBJECTIVES, &[0, 1, 2]),
    (ENDINGS, &[0, 1, 2, 3, 4]),
];

/// Which lines of a moment are in the game.
pub fn spoken(pool: Pool) -> &'static [usize] {
    SPOKEN.iter().find(|(of, _)| *of == pool).map_or(&[], |(_, lines)| lines)
}

pub fn line_of(pool: Pool, i: usize) -> &'static str {
    lines_of(pool).get(i).map_or("", String::as_str)
}

/// The whole name of a moment: who sends the messages of the phone.
pub fn name_of(pool: Pool) -> &'static str {
    let found = script().iter().find(|m| m.character == pool.0 && m.name.starts_with(pool.1));
    found.map_or("", |m| &m.name)
}

/// How long somebody takes to read it.
pub fn reading_seconds(text: &str) -> f32 {
    (1.1 + text.chars().count() as f32 * 0.047).clamp(1.8, 5.0)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Speaker {
    /// The player.
    Player,
    Villain,
}

impl Speaker {
    pub fn name(self) -> &'static str {
        match self {
            Speaker::Player => &names().player,
            Speaker::Villain => &names().manager,
        }
    }
}
