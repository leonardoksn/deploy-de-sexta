//! O caderno: o que quem joga viu, com a hora. Escreve-se sozinho e só tem fatos, nunca a conclusão.

use crate::prelude::*;

/// Uma linha. A ordem de `code` é a do arquivo salvo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Jot {
    Seen(Evidence),
}

impl Jot {
    pub fn code(self) -> u32 {
        match self {
            Jot::Seen(evidence) => evidence as u32,
        }
    }

    pub fn of_code(code: u32) -> Option<Jot> {
        EVIDENCES.get(code as usize).copied().map(Jot::Seen)
    }
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Notebook {
    /// O que se escreveu, e em que segundo da noite, na ordem.
    pub lines: Vec<(Jot, f32)>,
}

impl Notebook {
    pub fn has(&self, jot: Jot) -> bool {
        self.lines.iter().any(|(other, _)| *other == jot)
    }

    /// A hora de cada linha, pelo número dela.
    pub(crate) fn saved(&self) -> Vec<Option<f32>> {
        let mut all = Vec::new();
        for (jot, at) in &self.lines {
            let i = jot.code() as usize;
            all.resize(all.len().max(i + 1), None);
            all[i] = Some(*at)
        }
        all
    }

    pub(crate) fn restored(saved: &[Option<f32>]) -> Notebook {
        let all = saved.iter().enumerate().filter_map(|(i, at)| Some((Jot::of_code(i as u32)?, (*at)?)));
        let mut lines: Vec<_> = all.collect();
        lines.sort_by(|a, b| a.1.total_cmp(&b.1));
        Notebook { lines }
    }
}

impl Office {
    /// Escreve a linha, se ela ainda não está lá.
    pub fn jot(&mut self, jot: Jot) {
        if !self.notebook.has(jot) {
            self.notebook.lines.push((jot, self.elapsed))
        }
    }

    pub fn jot_text(&self, jot: Jot) -> String {
        match jot {
            Jot::Seen(evidence) => self.with_the_draw(line_of(NOTES_OF_EVIDENCE, evidence as usize)),
        }
    }
}
