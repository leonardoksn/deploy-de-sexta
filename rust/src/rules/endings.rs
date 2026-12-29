//! O que as últimas telas dizem. Há dois jeitos de sair e nenhum é chamado de melhor; a tela não conta que existe
//! o outro.

use crate::prelude::*;

/// A cada derrota, outro título.
pub fn defeat_heading(attempt: usize) -> &'static str {
    line_of(ENDINGS, attempt % lines_of(ENDINGS).len())
}

/// Quanto tempo o registro corre antes de parar sozinho.
pub const LOG_STOPS: f32 = 3.4;
/// E quanto depois surge a outra.
pub const LOG_AGAIN: f32 = 7.0;
/// Linhas por segundo: não dá para ler.
const LOG_PACE: f32 = 31.0;
/// Quantas linhas cabem na tela do fim.
pub const LOG_ROWS: usize = 11;

/// O registro da tarefa no celular, em casa, na hora em que quem joga saiu e tantos segundos depois. As linhas que
/// se leem vêm com `true`.
pub fn log_at_home(left_at: f32, shown_for: f32) -> Vec<(String, bool)> {
    let ran = shown_for.min(LOG_STOPS);
    let last = (ran * LOG_PACE) as usize;
    // Até em casa são quarenta minutos.
    let began = NIGHT_BEGINS * 60 + left_at as usize + 40 * 60;
    let stamp = |i: usize| {
        // As linhas de um mesmo segundo vêm em ordem, a intervalos desiguais.
        let pace = LOG_PACE as usize;
        let (second, part) = (began + i / pace, i % pace * (1000 / pace) + i * 7 % 29);
        format!("{:02}:{:02}:{:02}.{part:03}  sem resposta", second / 3600 % 24, second / 60 % 60, second % 60)
    };
    let mut rows: Vec<(String, bool)> = (last..last + LOG_ROWS).map(|i| (stamp(i), false)).collect();
    if shown_for >= LOG_STOPS {
        let answers = 1 + usize::from(shown_for >= LOG_AGAIN);
        rows.drain(..answers);
        rows.extend((0..answers).map(|_| (line_of(AT_HOME, 0).to_string(), true)))
    }
    rows
}

/// A tela velha na sala vazia: uma linha por segundo, até encher, e depois rolando.
pub fn log_in_the_dark(left_at: f32, shown_for: f32) -> Vec<String> {
    let rows = (1 + shown_for as usize).min(LOG_ROWS);
    let now = NIGHT_BEGINS * 60 + left_at as usize + shown_for as usize;
    let stamp = |second: usize| format!("{:02}:{:02}:{:02}  ", second / 3600 % 24, second / 60 % 60, second % 60);
    (0..rows).map(|i| stamp(now + 1 + i - rows) + line_of(NO_ANSWER, 0)).collect()
}
