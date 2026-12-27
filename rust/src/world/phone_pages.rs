//! O texto das páginas do celular: mensagens, pistas e objetivos.

use crate::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Tone {
    #[default]
    Plain,
    /// O que ainda falta ler.
    Gold,
    Done,
}

#[derive(Clone, Default)]
pub struct Entry {
    pub heading: String,
    pub text: String,
    pub tone: Tone,
    /// A sabotagem de que o objeto fala.
    pub job: Option<Job>,
}

fn entry(heading: &str, text: &str, tone: Tone) -> Entry {
    Entry { heading: heading.to_string(), text: text.to_string(), tone, ..Entry::default() }
}

/// A que distância de um painel o celular já abre na pista dele.
const BEFORE_PANEL: f32 = 2.5;

impl Office {
    /// O que fazer agora, em poucas palavras: a lista do que há vai ao lado.
    pub fn short_objective(&self) -> String {
        if self.mission.step() != Goal::Sabotage {
            return self.objective();
        }
        let power = if self.sabotage.is_done(Job::Power) { "" } else { " O quadro geral é obrigatório." };
        format!("Sabote o {}: faltam {}.{power}", names().manager, self.sabotage.still_needed())
    }

    /// As mensagens que ainda não foram vistas na página delas, as que esperam na fila inclusive.
    pub fn unread_messages(&self) -> usize {
        self.speech.unread()
    }

    /// As entradas de uma página.
    pub fn page_entries(&self, page: PhonePage) -> Vec<Entry> {
        match page {
            PhonePage::Messages => self.message_entries(),
            PhonePage::Clues => self.clue_entries(),
            PhonePage::Objectives => self.objective_entries(),
        }
    }

    fn message_entries(&self) -> Vec<Entry> {
        let read = &self.speech.read;
        let new = read.len().saturating_sub(self.player.handset.new_from);
        let all: Vec<Entry> = read
            .iter()
            .rev()
            .enumerate()
            .map(|(i, (sender, text))| {
                let fresh = i < new;
                entry(&format!("{}{sender}", if fresh { "* " } else { "" }), text, if fresh { Tone::Gold } else { Tone::Plain })
            })
            .collect();
        if all.is_empty() { vec![entry("Sem mensagens", "O que chegar fica guardado aqui.", Tone::Plain)] } else { all }
    }

    /// O que ele leu, com as palavras do objeto. Juntar as partes é com quem joga.
    fn clue_entries(&self) -> Vec<Entry> {
        let read = CLUES.into_iter().filter(|clue| self.puzzles.has_read(*clue));
        let all: Vec<Entry> = read
            .map(|clue| {
                let (name, lines) = clue_text(clue, &self.puzzles.solutions);
                Entry { job: clue.job(), ..entry(name, &lines.join("\n"), Tone::Plain) }
            })
            .collect();
        if all.is_empty() { vec![entry("Nada ainda", "O que você ler pelo andar fica guardado aqui.", Tone::Plain)] } else { all }
    }

    /// Ao lado do painel aberto, o que ele leu e que fala dessa sabotagem, em poucas palavras.
    pub fn clue_card(&self, job: Job) -> Option<Entry> {
        // Só o que já foi visto do lado em que está escrito: o cartão, por exemplo, diz o dia atrás.
        let read = CLUES.into_iter().filter(|clue| clue.job() == Some(job) && self.has_read_whole(*clue));
        let told: Vec<String> =
            read.map(|clue| clue_jotting(clue, &self.puzzles.solutions)).filter(|text| !text.is_empty()).collect();
        (!told.is_empty()).then(|| Entry { job: Some(job), ..entry("ANOTADO", &told.join("\n"), Tone::Plain) })
    }

    /// Diante de um painel por sabotar, o celular abre no que se leu sobre ele.
    pub(crate) fn turn_to_panel_clue(&mut self) {
        let near = |job: &Job| !self.sabotage.is_done(*job) && flat_distance(self.player.at, job.stand().at) <= BEFORE_PANEL;
        let Some(job) = JOBS.into_iter().find(near) else { return };
        if let Some(at) = self.clue_entries().iter().position(|e| e.job == Some(job)) {
            self.player.handset.page = PhonePage::Clues;
            self.player.handset.scroll = at;
        }
    }

    /// As portas em que ele bateu e que continuam fechadas: o que falta, sem dizer com quê.
    fn shut_out_of(&self) -> Vec<&'static str> {
        let stuck = |i: usize| self.doors[i].tried && self.doors[i].locked && !self.pockets.opens(bolt_of(i));
        let what = [
            (D_STORAGE, "Achar um jeito de abrir o depósito."),
            (D_FIRE_SOUTH, "Achar um jeito de passar da porta corta-fogo."),
            (D_PANTRY, "Achar um jeito de abrir a despensa."),
        ];
        what.into_iter().filter(|(i, _)| stuck(*i)).map(|(_, text)| text).collect()
    }

    fn objective_entries(&self) -> Vec<Entry> {
        let mut all = Vec::new();
        if self.mission.step() == Goal::Sabotage {
            all.push(entry("Agora", &self.short_objective(), Tone::Gold));
            all.extend(self.shut_out_of().into_iter().map(|text| entry("Porta trancada", text, Tone::Gold)));
            for job in JOBS_IN_ORDER {
                let done = self.sabotage.is_done(job);
                let status = self.job_status(job);
                let (name, state) = status.split_once(": ").unwrap_or((status.as_str(), ""));
                all.push(entry(name, state, if done { Tone::Done } else { Tone::Plain }))
            }
            all.push(entry("Para sair", "Sabotar, resolver com ele e descer pela escada.", Tone::Plain))
        } else {
            all.push(entry("Agora", &self.objective(), Tone::Gold))
        }
        all
    }
}
