//! O caderno: o que quem joga viu, com a hora. Escreve-se sozinho, fica na bolsa com os papéis e só tem fatos, nunca a
//! conclusão. O que cada linha diz está no roteiro; aqui, quando ela entra e em que assunto.

use crate::prelude::*;

/// Os assuntos, na ordem das páginas. Nenhum título diz uma resposta.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Subject {
    Exit,
    Network,
    Power,
    Badge,
    Machine,
    OnDuty,
    Walker,
}

pub const SUBJECTS: [(Subject, &str); 7] = [
    (Subject::Exit, "A saída"),
    (Subject::Network, "A rede"),
    (Subject::Power, "A luz"),
    (Subject::Badge, "O crachá"),
    (Subject::Machine, "A máquina"),
    (Subject::OnDuty, "O plantão"),
    (Subject::Walker, "O que anda aqui"),
];

/// O que se anota sem ser de um ponto do cenário. A ordem é a do roteiro e a do arquivo salvo: uma nova entra no fim.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Event {
    Began,
    TaskAnswered,
    StepsAbove,
    FirstGlitch,
    ThroughTheDoor,
    HeldExit,
    BehindTheGlass,
    /// O crachá esquecido, a chave da gaveta do jurídico e a foto da máquina: são de papel, e entram ao se lerem.
    ForgottenBadge,
    StorageKey,
    Photo,
}

pub const EVENTS: [Event; 10] = [
    Event::Began,
    Event::TaskAnswered,
    Event::StepsAbove,
    Event::FirstGlitch,
    Event::ThroughTheDoor,
    Event::HeldExit,
    Event::BehindTheGlass,
    Event::ForgottenBadge,
    Event::StorageKey,
    Event::Photo,
];

/// Uma linha.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Jot {
    Seen(Evidence),
    Of(Event),
}

/// No arquivo salvo os acontecimentos vêm depois deste número: sobra lugar para outros pontos.
const EVENTS_FROM: u32 = 64;

impl Jot {
    pub fn code(self) -> u32 {
        match self {
            Jot::Seen(evidence) => evidence as u32,
            Jot::Of(event) => EVENTS_FROM + event as u32,
        }
    }

    pub fn of_code(code: u32) -> Option<Jot> {
        match code.checked_sub(EVENTS_FROM) {
            Some(event) => EVENTS.get(event as usize).copied().map(Jot::Of),
            None => EVIDENCES.get(code as usize).copied().map(Jot::Seen),
        }
    }

    pub fn subject(self) -> Subject {
        use Evidence::*;
        match self {
            Jot::Of(Event::Began | Event::HeldExit | Event::StorageKey) | Jot::Seen(HandMarks) => Subject::Exit,
            Jot::Seen(Intercom) => Subject::Network,
            Jot::Seen(WallClock | MainBoard | KeyRack | DoorSheet) => Subject::Power,
            Jot::Of(Event::TaskAnswered | Event::Photo) | Jot::Seen(HeldNote | Crate | LidSheet) => Subject::Machine,
            Jot::Of(Event::ForgottenBadge)
            | Jot::Seen(
                Coat | Dinner | ScratchedLocker | Glasses | EmptyAidBox | BloodDrops | PipedDoor | BlockedDoor | OnDuty,
            ) => Subject::OnDuty,
            Jot::Of(Event::StepsAbove | Event::FirstGlitch | Event::ThroughTheDoor | Event::BehindTheGlass)
            | Jot::Seen(
                DragMark | DeskTop | VideoCable | FallenChair | DeskFeet | WatchLog | SmearInside | ShelfGap | StockFeet,
            ) => Subject::Walker,
        }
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

    /// As linhas de um assunto, na ordem em que entraram.
    pub fn about(&self, subject: Subject) -> impl Iterator<Item = (Jot, f32)> + '_ {
        self.lines.iter().copied().filter(move |(jot, _)| jot.subject() == subject)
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

/// Uma linha de uma página.
#[derive(Clone, PartialEq, Debug)]
pub enum Written {
    Title(&'static str),
    /// A hora e o fato.
    Fact(String, String),
}

/// Quantas linhas escritas cabem numa página, e quantas letras numa linha. Folgado: a letra à mão varia de largura, e
/// um teste em `gfx/scrap_tests.rs` confere que a página cheia cabe.
pub const PAGE_ROWS: usize = 9;
pub const ROW_LETTERS: usize = 40;

impl Written {
    fn rows(&self) -> usize {
        match self {
            Written::Title(_) => 1,
            Written::Fact(hour, text) => (hour.chars().count() + 1 + text.chars().count()).div_ceil(ROW_LETTERS),
        }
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
            Jot::Of(event) => self.with_the_draw(line_of(NOTES_OF_EVENTS, event as usize)),
        }
    }

    /// As páginas, por assunto. Um assunto sem linha não aparece, e um título nunca fica só no pé de uma página.
    pub fn notebook_pages(&self) -> Vec<Vec<Written>> {
        let mut pages: Vec<Vec<Written>> = vec![Vec::new()];
        let mut used = 0;
        let mut turn = |all: Vec<Written>| {
            let rows: usize = all.iter().map(Written::rows).sum();
            if used + rows > PAGE_ROWS && used > 0 {
                pages.push(Vec::new());
                used = 0
            }
            used += rows;
            pages.last_mut().expect("há sempre uma página").extend(all)
        };
        for (subject, title) in SUBJECTS {
            let mut title = Some(Written::Title(title));
            for (jot, at) in self.notebook.about(subject) {
                let fact = Written::Fact(phone_clock(at), self.jot_text(jot));
                turn(title.take().into_iter().chain([fact]).collect())
            }
        }
        pages
    }

    /// A página em que está a linha mais nova: é nela que o caderno abre.
    pub fn newest_page(&self) -> usize {
        let Some((jot, at)) = self.notebook.lines.last() else { return 0 };
        let newest = Written::Fact(phone_clock(*at), self.jot_text(*jot));
        self.notebook_pages().iter().position(|page| page.contains(&newest)).unwrap_or(0)
    }
}
