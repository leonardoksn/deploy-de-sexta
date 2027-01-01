//! Quem empaca: depois de um tempo sem achar nada nem avançar um enigma, quem joga relê baixo uma linha do caderno do
//! assunto de agora. Sem linha do assunto, diz uma coisa que não dá o lugar.

use crate::prelude::*;

/// Desde quando nada anda. Não se salva: quem volta começa a contar de novo.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Stuck {
    quiet: f32,
    /// O que já se tinha na última vez em que alguma coisa andou.
    had: u32,
    /// Quantas vezes já releu: cada uma pega outra linha.
    turn: usize,
}

impl Goal {
    /// O assunto do caderno e a linha de quem não anotou nada dele. A saída não tem a sua: quem chega a ela já anotou.
    fn on_the_mind(self) -> Option<(Subject, Option<usize>)> {
        match self {
            Goal::Network => Some((Subject::Network, Some(0))),
            Goal::Power => Some((Subject::Power, Some(1))),
            Goal::Badge => Some((Subject::Badge, Some(2))),
            Goal::Exit => Some((Subject::Exit, None)),
            Goal::Machine => Some((Subject::Machine, Some(3))),
            Goal::Done => None,
        }
    }
}

impl Office {
    /// Tudo o que cresce quando se avança: linhas, papéis, achados, consertos e o que já se fez nos painéis.
    fn found_so_far(&self) -> u32 {
        let count = |all: &[bool]| all.iter().filter(|had| **had).count();
        let p = &self.puzzles;
        let all = self.notebook.lines.len()
            + count(&p.read)
            + count(&self.pockets.finds)
            + JOBS.into_iter().filter(|job| self.sabotage.is_done(*job)).count()
            + p.cables.iter().flatten().count()
            + p.flipped
            + usize::from(self.machine.is_fed())
            + usize::from(self.machine.pieces);
        all as u32
    }

    pub(crate) fn tick_stuck(&mut self, delta: f32) {
        if self.map != Map::Office || self.is_escape() {
            return;
        }
        let has = self.found_so_far();
        if self.stuck.had != has {
            (self.stuck.had, self.stuck.quiet) = (has, 0.0);
            return;
        }
        // Com um painel aberto se está pensando; com ele no andar, há outra coisa em que pensar.
        if self.panel.is_some() || self.pack.exam.is_some() || self.villain.active {
            return;
        }
        self.stuck.quiet += delta;
        if self.stuck.quiet >= self.tuning.stuck_seconds && self.speech.is_quiet() {
            self.stuck.quiet = 0.0;
            self.read_over()
        }
    }

    fn read_over(&mut self) {
        let Some((subject, spare)) = self.goal().on_the_mind() else { return };
        let mut lines: Vec<String> = self.notebook.about(subject).map(|(jot, _)| self.jot_text(jot)).collect();
        // Com uma linha só, a outra vez é a de quem não anotou.
        if let Some(spare) = spare.filter(|_| lines.len() <= 1) {
            lines.push(line_of(PLAYER_STUCK, spare).to_string())
        }
        if lines.is_empty() {
            return;
        }
        let text = lines.swap_remove(self.stuck.turn % lines.len());
        self.stuck.turn += 1;
        self.utter(Speaker::Player, text)
    }
}
