//! Who speaks and when: one line at a time, each one once in a match. The phone waits for whoever is speaking, except for what cannot wait.

use crate::prelude::*;
use std::collections::VecDeque;

/// Between two lines.
const PAUSE: f32 = 0.25;
/// A line that waited longer than this is about something that is over.
const STALE: f32 = 7.0;
/// Between two of the villain's lines with words.
const HIS_REST: f32 = 35.0;

struct Waiting {
    who: Speaker,
    text: String,
    since: f32,
    /// Never gets old: it waits for the end of the conversation.
    keeps: bool,
}

/// What a message is about: once that is over, nobody gets it any more.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum About {
    Anything,
    /// The talk of the office, before the gun.
    News,
    /// The system that is down.
    Outage,
}

pub struct Mail {
    pub sender: String,
    pub text: String,
    pub about: About,
    /// Shows at once, whoever is speaking.
    pub urgent: bool,
}

impl Mail {
    pub fn new(sender: &str, text: &str, about: About) -> Mail {
        Mail { sender: sender.to_string(), text: text.to_string(), about, urgent: false }
    }

    pub fn urgent(self) -> Mail {
        Mail { urgent: true, ..self }
    }
}

pub struct Speech {
    /// Apart from the simulation: what is said changes nothing in it.
    rng: Rng,
    /// Of the line being read, with the pause after it.
    pub busy: f32,
    waiting: VecDeque<Waiting>,
    /// The lines of this match, which do not come back.
    said: Vec<(Pool, usize)>,
    /// Messages that still did not arrive.
    inbox: VecDeque<Mail>,
    reading: Option<Mail>,
    /// Until the phone is free for the next one.
    message_left: f32,
    /// How many of the waiting messages the phone already buzzed for.
    buzzed: usize,
    /// Who sent and what it said, of every message already read, the oldest first: the phone keeps them.
    pub read: Vec<(String, String)>,
    /// A hora da noite em que cada uma delas chegou, na mesma ordem.
    pub read_at: Vec<f32>,
    /// Quantas delas já foram vistas na página de mensagens.
    seen: usize,
    /// Until the villain's words can come again.
    rest: f32,
    sent: usize,
    hidden_for: f32,
    was_chased: bool,
    /// He gave up the chase, and nothing was said about it yet.
    escaped: bool,
}

/// What the phone gets along the night: when, from whom and which line.
const NEWS: [(f32, Pool, usize); 1] = [(110.0, FROM_THE_BOARD, 0)];

impl Speech {
    pub fn new(seed: usize) -> Speech {
        Speech {
            rng: Rng::seeded(seed as u64 + 4021),
            busy: 0.0,
            waiting: VecDeque::new(),
            said: Vec::new(),
            inbox: VecDeque::new(),
            reading: None,
            message_left: 0.0,
            buzzed: 0,
            read: Vec::new(),
            read_at: Vec::new(),
            seen: 0,
            rest: 0.0,
            sent: 0,
            hidden_for: 0.0,
            was_chased: false,
            escaped: false,
        }
    }

    /// Entregues e ainda não vistas.
    pub fn unread_read(&self) -> usize {
        self.read.len().saturating_sub(self.seen)
    }

    /// Com as que ainda esperam para chegar.
    pub fn unread(&self) -> usize {
        self.unread_read() + self.inbox.len()
    }

    pub fn see(&mut self) {
        self.seen = self.read.len()
    }

    /// Alguma que não podia esperar chegou e não foi vista.
    pub fn has_urgent(&self) -> bool {
        self.inbox.iter().any(|mail| mail.urgent) || self.unread_read() > 0 && self.reading.as_ref().is_some_and(|m| m.urgent)
    }

    /// Nobody is speaking nor about to.
    pub fn is_quiet(&self) -> bool {
        self.busy <= 0.0 && self.waiting.is_empty()
    }

    /// One of the lines `from` allows that nobody said yet.
    pub fn pick(&mut self, pool: Pool, from: &[usize]) -> Option<usize> {
        let fresh: Vec<usize> = from.iter().copied().filter(|i| !self.said.contains(&(pool, *i))).collect();
        if fresh.is_empty() {
            return None;
        }
        let i = fresh[self.rng.below(fresh.len())];
        self.note(pool, i);
        Some(i)
    }

    fn note(&mut self, pool: Pool, i: usize) {
        debug_assert!(spoken(pool).contains(&i), "{pool:?} {i} was cut");
        self.said.push((pool, i))
    }

    /// Whether it is time for more of the villain's words, and not only for his voice.
    pub fn may_have_words(&mut self) -> bool {
        let may = self.rest <= 0.0;
        if may {
            self.rest = HIS_REST;
        }
        may
    }

    /// The last line that was put to wait does it for as long as it takes.
    pub fn keep_last(&mut self) {
        if let Some(w) = self.waiting.back_mut() {
            w.keeps = true
        }
    }
}

impl Office {
    // --- Saying
    /// As soon as whoever is speaking ends; nothing if it was already said.
    pub fn chat(&mut self, who: Speaker, pool: Pool, i: usize) {
        self.chat_one_of(who, pool, &[i]);
    }

    /// Any line of the moment.
    pub fn chat_any(&mut self, who: Speaker, pool: Pool) {
        self.chat_one_of(who, pool, spoken(pool));
    }

    /// Whether there was still one to say.
    pub fn chat_one_of(&mut self, who: Speaker, pool: Pool, from: &[usize]) -> bool {
        let Some(i) = self.speech.pick(pool, from) else { return false };
        let text = line_of(pool, i).to_string();
        self.speech.waiting.push_back(Waiting { who, text, since: self.elapsed, keeps: false });
        true
    }

    /// Cuts whoever is speaking, and whoever was about to.
    pub fn cut_in(&mut self, who: Speaker, pool: Pool, from: &[usize]) {
        let Some(i) = self.speech.pick(pool, from) else { return };
        self.speech.waiting.clear();
        self.utter(who, line_of(pool, i).to_string())
    }

    fn utter(&mut self, who: Speaker, text: String) {
        let seconds = line_seconds(who, &text);
        self.speech.busy = seconds + PAUSE;
        self.cues.push(Cue::Line { who, text, seconds, subtitle: true })
    }

    pub fn is_hunted(&self) -> bool {
        self.villain.active && self.villain.brain.mood == Mood::Chase
    }

    // --- Every step
    pub fn tick_speech(&mut self, delta: f32) {
        self.speech.busy = (self.speech.busy - delta).max(0.0);
        self.speech.rest = (self.speech.rest - delta).max(0.0);
        self.tick_remarks(delta);
        if self.speech.busy <= 0.0 {
            let now = self.elapsed;
            self.speech.waiting.retain(|w| w.keeps || now - w.since < STALE);
            if let Some(w) = self.speech.waiting.pop_front() {
                self.utter(w.who, w.text)
            }
        }
        self.tick_phone(delta)
    }

    fn is_over(&self, about: About) -> bool {
        match about {
            About::Anything => false,
            // Nobody asks for an agent once the gun is in the hand.
            About::News => self.mission.case_open,
            About::Outage => self.sabotage.is_done(Job::Network),
        }
    }

    /// Hands over one message at a time, and only to whoever has the phone in the hand: in the pocket it
    /// just buzzes, once for each message that arrives. Nothing comes up on the screen by itself.
    fn tick_phone(&mut self, delta: f32) {
        while let Some((when, pool, i)) = NEWS.get(self.speech.sent)
            && self.elapsed >= *when
        {
            self.speech.sent += 1;
            self.post(Mail::new(name_of(*pool), line_of(*pool, *i), About::News))
        }
        let mut inbox = std::mem::take(&mut self.speech.inbox);
        inbox.retain(|mail| !self.is_over(mail.about));
        let is_busy = self.speech.busy > 0.0;
        let is_urgent = self.speech.reading.as_ref().is_some_and(|mail| mail.urgent);
        if !is_busy || is_urgent {
            self.speech.message_left = (self.speech.message_left - delta).max(0.0)
        }
        let is_reading = self.speech.message_left > 0.0;
        if !self.player.handset.is_in_hand() {
            if inbox.len() > self.speech.buzzed {
                self.sting(S_PHONE, -5.0);
                self.cues.push(Cue::Vibrate)
            }
            self.speech.buzzed = inbox.len();
            self.speech.inbox = inbox;
            return;
        }
        self.speech.buzzed = inbox.len().saturating_sub(1);
        let next = match inbox.iter().position(|mail| mail.urgent) {
            Some(_) if is_reading && is_urgent => None,
            Some(i) => inbox.remove(i),
            None if is_busy || is_reading => None,
            None => inbox.pop_front(),
        };
        if let Some(mail) = next {
            // What was hardly read comes again.
            if self.speech.message_left > self.tuning.message_seconds * 0.5
                && let Some(cut) = self.speech.reading.take()
            {
                inbox.push_front(cut)
            }
            self.speech.message_left = self.tuning.message_seconds + 0.6;
            self.cues.push(Cue::Message { sender: mail.sender.clone(), text: mail.text.clone(), urgent: mail.urgent });
            let kept = (mail.sender.clone(), mail.text.clone());
            // The one an urgent message covered comes again, and is kept only once.
            if !self.speech.read.contains(&kept) {
                // Quem pôs mensagens direto na lista não disse a hora delas.
                self.speech.read_at.resize(self.speech.read.len(), 0.0);
                self.speech.read_at.push(self.elapsed);
                self.speech.read.push(kept)
            }
            self.speech.reading = Some(mail)
        }
        self.speech.inbox = inbox
    }

    /// What already arrived before a checkpoint.
    pub fn skip_news(&mut self) {
        self.speech.sent = NEWS.len()
    }

    pub fn forget_messages(&mut self) {
        self.speech.inbox.clear();
        self.speech.message_left = 0.0
    }

    #[cfg(test)]
    pub fn send(&mut self, sender: &str, text: &str) {
        self.post(Mail::new(sender, text, About::Anything))
    }

    /// Before everything that waits: the call has to come before whoever it announces.
    pub fn break_in(&mut self, mail: Mail) {
        if self.speech.message_left > self.tuning.message_seconds * 0.5
            && let Some(cut) = self.speech.reading.take()
        {
            self.speech.inbox.push_front(cut)
        }
        self.speech.message_left = 0.0;
        self.speech.inbox.push_front(mail)
    }

    pub fn post(&mut self, mail: Mail) {
        self.speech.inbox.push_back(mail)
    }

    // --- Loose lines
    fn tick_remarks(&mut self, delta: f32) {
        self.speech.hidden_for = if self.player.spot.is_some() { self.speech.hidden_for + delta } else { 0.0 };
        self.remark_on_villain();
        if self.speech.is_quiet() {
            self.remark_on_the_place()
        }
    }

    fn remark_on_villain(&mut self) {
        if !self.villain.active || self.showdown.stage != Stage::Peace {
            return;
        }
        let chased = self.is_hunted();
        if self.speech.was_chased && !chased && self.running {
            self.speech.escaped = true;
        }
        self.speech.was_chased = chased;
        if !self.speech.is_quiet() {
            return;
        }
        let player = Speaker::Player;
        let gap = self.villain.at.distance(self.player.at);
        if chased {
            self.chat(player, PLAYER_AFRAID, 2);
            return;
        }
        if self.speech.hidden_for > 1.5 && gap < 12.0 {
            self.chat_any(player, PLAYER_HIDDEN);
            return;
        }
        let calm = self.villain.brain.mood == Mood::Patrol;
        if calm && std::mem::take(&mut self.speech.escaped) {
            self.chat_any(player, PLAYER_ESCAPED);
            return;
        }
        let to = self.villain.eye().sub(self.eye());
        let in_view = gap < 10.0 && !self.villain.is_occluded && self.player.gaze().dot(to.normalize_or_zero()) > 0.6;
        if in_view && self.player.spot.is_none() {
            self.chat(player, PLAYER_AFRAID, 0)
        }
    }

    fn remark_on_the_place(&mut self) {
        let player = Speaker::Player;
        if self.fire.is_some() {
            if flat_distance(self.player.at, EXIT_AT) < 7.0 {
                self.chat(player, PLAYER_FIGHT, 5)
            }
            return;
        }
        if self.showdown.stage != Stage::Peace {
            return;
        }
        let b = self.player.battery;
        if b.is_on && b.is_empty() {
            self.chat(player, PLAYER_IN_THE_DARK, 2)
        } else if b.is_low() && !b.is_empty() {
            self.chat(player, PLAYER_IN_THE_DARK, 1)
        }
        match zone_of(self.player.at) {
            Some(Z_CANTEEN | Z_KITCHEN) => self.chat(player, PLAYER_EXPLORES, 1),
            Some(zone) if GLASS_ROOMS.contains(&zone) => self.chat(player, PLAYER_EXPLORES, 3),
            _ => {}
        }
    }
}
