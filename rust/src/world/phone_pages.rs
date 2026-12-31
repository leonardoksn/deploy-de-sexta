//! O texto das páginas do celular: mensagens e objetivos. O que os papéis disseram mora no inventário.

use crate::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Tone {
    #[default]
    Plain,
    /// O que ainda falta ler.
    Gold,
}

#[derive(Clone, PartialEq, Default)]
pub struct Entry {
    pub heading: String,
    pub text: String,
    pub tone: Tone,
    /// A hora em que uma mensagem chegou.
    pub hour: String,
    /// O painel de que o objeto fala.
    pub job: Option<Job>,
}

fn entry(heading: &str, text: &str, tone: Tone) -> Entry {
    Entry { heading: heading.to_string(), text: text.to_string(), tone, ..Entry::default() }
}

/// O relógio do celular: quem joga chega às 22:40, e dá a volta à meia-noite.
pub fn phone_clock(elapsed: f32) -> String {
    let minutes = NIGHT_BEGINS + (elapsed / 60.0) as usize;
    format!("{:02}:{:02}", minutes / 60 % 24, minutes % 60)
}

impl Office {
    /// As mensagens que ainda não foram vistas na página delas, as que esperam na fila inclusive.
    pub fn unread_messages(&self) -> usize {
        self.speech.unread()
    }

    /// As entradas de uma página.
    pub fn page_entries(&self, page: PhonePage) -> Vec<Entry> {
        match page {
            PhonePage::Messages => self.message_entries(),
            PhonePage::Objectives => self.objective_entries(),
            PhonePage::Map => self.map_entries(),
            PhonePage::Home | PhonePage::Lamp => Vec::new(),
        }
    }

    /// A mais nova primeiro; as que chegaram desde a última vez vão em `Tone::Gold`.
    fn message_entries(&self) -> Vec<Entry> {
        let read = &self.speech.read;
        let new = read.len().saturating_sub(self.player.handset.new_from);
        let all: Vec<Entry> = read
            .iter()
            .enumerate()
            .rev()
            .enumerate()
            .map(|(i, (at, (sender, text)))| {
                let hour = phone_clock(self.speech.read_at.get(at).copied().unwrap_or(0.0));
                Entry { hour, ..entry(sender, text, if i < new { Tone::Gold } else { Tone::Plain }) }
            })
            .collect();
        if all.is_empty() { vec![entry("Sem mensagens", "O que chegar fica guardado aqui.", Tone::Plain)] } else { all }
    }

    /// Ao lado do painel aberto, o que ele leu e viu do assunto dele, em poucas palavras, sem ordenar nem juntar.
    pub fn clue_card(&self, job: Job) -> Option<Entry> {
        // Só o que já foi visto do lado em que está escrito: o cartão, por exemplo, diz o dia atrás.
        let read = CLUES.into_iter().filter(|clue| clue.job() == Some(job) && self.has_read_whole(*clue));
        let subject = match job {
            Job::Network => Some(Subject::Network),
            Job::Power => Some(Subject::Power),
            Job::Mail => Some(Subject::Badge),
            Job::Screen => None,
        };
        let seen = subject.into_iter().flat_map(|subject| self.notebook.about(subject)).map(|(jot, _)| self.jot_text(jot));
        let mut told: Vec<String> =
            read.map(|clue| clue_jotting(clue, &self.puzzles.solutions)).filter(|text| !text.is_empty()).collect();
        told.extend(seen);
        (!told.is_empty()).then(|| Entry { job: Some(job), ..entry("ANOTADO", &told.join("\n"), Tone::Plain) })
    }

    /// Só o passo de agora: nem o que já foi, nem o que vem depois.
    fn objective_entries(&self) -> Vec<Entry> {
        vec![entry("Agora", &self.objective(), Tone::Gold)]
    }
}
