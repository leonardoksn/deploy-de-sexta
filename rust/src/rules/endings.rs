//! O que as últimas telas dizem. Nenhuma julga quem jogou.

use crate::prelude::*;

/// A cada derrota, outro título.
pub fn defeat_heading(attempt: usize) -> &'static str {
    line_of(ENDINGS, attempt % lines_of(ENDINGS).len())
}

/// A tela preta depois da janelinha.
pub const ACT_ENDS: &str = "Fim do primeiro ato";

/// A hora em que a tarefa foi levada para as máquinas novas: a última linha que a tela velha tinha.
const LEFT_AT: usize = RHYTHM_CHANGED as usize * 60;

/// Um segundo do dia, sem resposta.
fn no_answer(second: usize) -> String {
    let (hours, minutes) = (second / 3600 % 24, second / 60 % 60);
    format!("{hours:02}:{minutes:02}:{:02}  {}", second % 60, line_of(NO_ANSWER, 0))
}

/// As últimas linhas de antes de a tarefa sair dali.
pub fn stopped_rows(count: usize) -> Vec<String> {
    (0..count).map(|i| no_answer(LEFT_AT + 1 + i - count)).collect()
}
