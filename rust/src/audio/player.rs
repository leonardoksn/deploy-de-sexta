//! Plays the cues. Distance, side and reach follow Godot's 3D players; without a sound card
//! everything stays silent and the game goes on.

use super::{Clip, Mixer, Reaching, SAMPLE_RATE, dullness};
use crate::gfx::rl;
use crate::prelude::*;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

/// Where a sound comes from. Voices follow whoever speaks.
#[derive(Clone, Copy)]
enum Origin {
    Head,
    Point(Vec3),
}

/// What a sound is doing: its own volume and where it comes from.
#[derive(Clone, Copy)]
struct Source {
    gain: f32,
    from: Origin,
}

const NOWHERE: Source = Source { gain: 0.0, from: Origin::Head };

pub struct Audio {
    /// Without a card there is nothing to play on.
    mixer: Option<&'static Mutex<Mixer>>,
    sources: [Source; SOUNDS.len()],
    chase_db: f32,
}

#[derive(Clone, Copy)]
pub struct Ear {
    pub at: Vec3,
    pub yaw: f32,
}

/// De cada camada do zumbido do andar: a do meio é a que mais se nota, e nenhuma cobre os passos dele.
const FLOOR_HUM_DB: [f32; PILLARS] = [-17.0, -21.0, -27.0];
/// Of the hiss of the phone at its loudest.
const STATIC_DB: f32 = -8.0;

/// Shared with the thread of the sound card, which has no other way to reach it.
static MIXER: OnceLock<Mutex<Mixer>> = OnceLock::new();

/// Called from the thread of the sound card whenever the card wants more.
extern "C" fn feed(out: *mut std::ffi::c_void, frames: u32) {
    // SAFETY: whoever opened the card gives room for `frames` pairs of 16-bit samples, as the stream was opened.
    let out = unsafe { std::slice::from_raw_parts_mut(out.cast::<i16>(), frames as usize * 2) };
    match MIXER.get() {
        Some(mixer) => lock(mixer).render(out),
        None => out.fill(0),
    }
}

fn lock(mixer: &Mutex<Mixer>) -> MutexGuard<'_, Mixer> {
    mixer.lock().unwrap_or_else(PoisonError::into_inner)
}

fn gain_of(db: f32) -> f32 {
    10.0_f32.powf(db / 20.0)
}

/// Quanto a laje tira do que soa no outro andar, em decibéis. Os passos dele já têm a conta de uma parede.
const THROUGH_THE_SLAB: f32 = -9.0;
/// E quanto tira do agudo, no mínimo, de 0 a 1.
const SLAB_DULLS: f32 = 0.85;

impl SoundSpec {
    /// How loud a source at a distance is, from 0 to 1.41.
    pub fn loudness(&self, distance: f32) -> f32 {
        if self.reach <= 0.0 {
            return 1.0;
        }
        (self.unit / distance.max(0.01)).min(1.41) * (1.0 - distance / self.reach).max(0.0)
    }
}

/// His steps, his claw and his throat are the only ones that walls muffle, as in the Godot version.
fn is_villains(id: usize) -> bool {
    (S_STEP_MANAGER..S_STEP_MANAGER + 3).contains(&id) || (S_CLAW_UP..=S_CLAW_BACK).contains(&id) || (S_CHARGE_UP..=S_REFORM).contains(&id) || GROWLS.contains(&id) || BROKEN_GROWLS.contains(&id) || id == S_SCREECH
}

/// The voices of all the sounds of the game. The recordings are part of the program, so a missing
/// or strange one fails in the tests.
pub fn new_mixer() -> Mixer {
    let sounds = SOUNDS.iter().map(|spec| {
        let file = sound_file(spec.file).unwrap_or_default();
        (Clip::parse(file).unwrap_or(Clip::SILENCE), spec.reach > 0.0)
    });
    Mixer::new(sounds, ManagerTuning::default().occluded_cutoff)
}

impl Audio {
    pub fn new() -> Audio {
        let mixer = rl::open_sound(SAMPLE_RATE as u32, feed).then(|| MIXER.get_or_init(|| Mutex::new(new_mixer())));
        Audio { mixer, sources: [NOWHERE; SOUNDS.len()], chase_db: -60.0 }
    }

    pub fn close(&self) {
        if self.mixer.is_some() {
            rl::close_sound();
        }
    }

    fn mixer(&self) -> Option<MutexGuard<'static, Mixer>> {
        self.mixer.map(lock)
    }

    fn start(&mut self, id: usize, source: Source, pitch: f32, o: &Office, ear: Ear) {
        self.sources[id] = source;
        if let Some(mut mixer) = self.mixer() {
            mixer.start(id, pitch, self.reaching(id, o, ear));
        }
    }

    /// A sound inside the player's head, apart from the simulation.
    pub fn sting(&mut self, id: usize, db: f32) {
        let gain = gain_of(db);
        self.sources[id] = Source { gain, from: Origin::Head };
        if let Some(mut mixer) = self.mixer() {
            mixer.start(id, 1.0, Reaching { left: gain, right: gain, ..Default::default() });
        }
    }

    pub fn play(&mut self, cue: &Cue, o: &Office, ear: Ear) {
        match *cue {
            Cue::Sound { id, at, db, pitch } => {
                let from = at.map_or(Origin::Head, Origin::Point);
                let mut voice = id;
                if id == S_CRACKLE
                    && let Some(lamp) = at
                {
                    // Nobody hears it from here, and it would keep a nearer lamp waiting.
                    if lamp.distance(ear.at) >= SOUNDS[id].reach {
                        return;
                    }
                    let Some(free) = free_crackle(self.busy_crackles(), lamp) else {
                        return;
                    };
                    voice = free;
                }
                self.start(voice, Source { gain: gain_of(db), from }, pitch, o, ear);
            }
            Cue::Line { who, ref text, seconds, subtitle } => {
                let recorded = if subtitle { recording_of(who, text) } else { None };
                let id = if recorded.is_some() { S_SAID } else { murmur_of(seconds) };
                // One mouth.
                if let Some(mut mixer) = self.mixer() {
                    (S_VOICE..S_VOICE + MURMURS).chain([S_SAID]).for_each(|id| mixer.stop(id));
                    if let Some(clip) = recorded {
                        mixer.load(id, clip);
                    }
                }
                // The recordings already come quiet or loud, from a whisper to a shout.
                let gain = gain_of(if recorded.is_some() { -4.0 } else { -9.0 });
                self.start(id, Source { gain, from: Origin::Head }, 1.0, o, ear);
            }
            Cue::Keep { id, at, db } => {
                if !self.is_playing(id) {
                    self.start(id, Source { gain: gain_of(db), from: Origin::Point(at) }, 1.0, o, ear);
                }
            }
            // O zumbido de recusa do painel, que se ouve de longe.
            Cue::Mistake { at, .. } => {
                self.start(S_PANEL_WRONG, Source { gain: gain_of(8.0), from: Origin::Point(at) }, 1.0, o, ear)
            }
            Cue::Stop(id) => {
                if let Some(mut mixer) = self.mixer() {
                    mixer.stop(id);
                }
            }
            _ => {}
        }
    }

    fn is_playing(&self, id: usize) -> bool {
        self.mixer().is_some_and(|mixer| mixer.is_playing(id))
    }

    /// The lamp of each crackle that has not finished; the echo does not count.
    fn busy_crackles(&self) -> [Option<Vec3>; 3] {
        CRACKLES.map(|id| match self.sources[id].from {
            Origin::Point(at) if self.is_playing(id) => Some(at),
            _ => None,
        })
    }

    /// The pause holds every sound where it is.
    pub fn hold(&self, still: bool) {
        if let Some(mut mixer) = self.mixer() {
            mixer.is_paused = still;
        }
    }

    pub fn set_volume(&self, volume: f32) {
        if let Some(mut mixer) = self.mixer() {
            mixer.volume = volume;
        }
    }

    /// Another attempt: whatever the last one was still saying or playing is gone. Only the sting of
    /// the capture belongs to the game, not to the floor.
    pub fn clear(&mut self) {
        self.chase_db = -60.0;
        if let Some(mut mixer) = self.mixer() {
            mixer.clear(S_CAUGHT);
        }
    }

    /// How the sound arrives at the ears now.
    fn reaching(&self, id: usize, o: &Office, ear: Ear) -> Reaching {
        let source = self.sources[id];
        let villains = is_villains(id);
        let mut gain = source.gain;
        if villains {
            // Behind a wall, or from inside the server room, one hears him late.
            gain *= gain_of(o.villain_volume_db());
        }
        let (place, is_slabbed) = match source.from {
            Origin::Head => {
                return Reaching { left: gain, right: gain, ..Default::default() };
            }
            // Do outro andar tudo chega abafado, de cima ou de baixo.
            Origin::Point(at) => {
                (stacked(o.player.at, lifted(at)), is_apart(o.player.at, at))
            }
        };
        if is_slabbed && !villains {
            gain *= gain_of(THROUGH_THE_SLAB)
        }
        let to = place.sub(ear.at);
        let loudness = SOUNDS[id].loudness(to.length());
        gain *= loudness;
        let ahead = forward_of(ear.yaw);
        let pan = v3(-ahead.z, 0.0, ahead.x).dot(v3(to.x, 0.0, to.z).normalize_or_zero()) * 0.7;
        Reaching {
            left: gain * share(-pan),
            right: gain * share(pan),
            dull: dullness(loudness).max(if is_slabbed { SLAB_DULLS } else { 0.0 }),
            walled: is_slabbed || villains && o.villain.is_occluded,
        }
    }

    /// Keeps a loop alive, or silences it.
    fn sustain(&mut self, mixer: &mut Mixer, id: usize, wanted: bool, gain: f32, from: Origin) {
        self.sources[id] = Source { gain, from };
        if wanted && !mixer.is_playing(id) {
            mixer.start(id, 1.0, Reaching::default());
        } else if !wanted {
            mixer.stop(id);
        }
    }

    /// Loops, and the volume of what is already playing.
    pub fn update(&mut self, o: &Office, ear: Ear, delta: f32) {
        let Some(mut mixer) = self.mixer() else { return };
        let mixer = &mut *mixer;
        // De cara num painel não se vê quem vem: o fundo cede para que os passos dele se ouçam.
        let ambient = if o.wants_pointer() { -18.0 } else { -13.0 };
        // Com as três paradas o andar silencia, e o que sobra é a máquina velha.
        let is_silent = o.rollback_confirmed;
        let ambient = if is_silent { ambient - 13.0 } else { ambient };
        self.sustain(mixer, S_AMBIENT, true, gain_of(ambient), Origin::Head);
        let chasing = o.running && o.villain.active && o.villain.brain.mood == Mood::Chase;
        let (goal, speed) = if chasing { (-2.0, 120.0) } else { (-60.0, 22.0) };
        self.chase_db = move_toward(self.chase_db, goal, delta * speed);
        self.sustain(mixer, S_CHASE, self.chase_db > -60.0 && o.running, gain_of(self.chase_db), Origin::Head);
        self.sustain(mixer, S_SERVER_HUM, !is_silent, gain_of(2.0), Origin::Point(v3(-9.0, 1.4, -46.7)));
        self.sustain(mixer, S_SERVER_EAST, !is_silent, gain_of(-2.0), Origin::Point(v3(-8.2, 1.4, -44.4)));
        self.sustain(mixer, S_VENDING, true, gain_of(-13.0), Origin::Point(v3(8.45, 1.0, -76.7)));
        for ((id, db), is_on) in FLOOR_HUMS.into_iter().zip(FLOOR_HUM_DB).zip(o.hum_layers()) {
            self.sustain(mixer, id, is_on, gain_of(db), Origin::Head)
        }
        let strained = o.rollback.standing().map(|i| machine_stand(i).point(v3(0.0, 1.0, 0.3)));
        let nearest = strained.min_by(|a, b| a.distance(ear.at).total_cmp(&b.distance(ear.at)));
        let is_heard = nearest.is_some() && o.sabotage.is_done(Job::Network);
        self.sustain(mixer, S_STRAINED, is_heard, gain_of(1.0), Origin::Point(nearest.unwrap_or(ear.at)));
        // O grunhido dura dois segundos, e ele anda enquanto isso.
        for id in GROWLS.into_iter().chain(BROKEN_GROWLS) {
            self.sources[id].from = Origin::Point(o.villain.mouth())
        }
        // In the pocket or in the hand; only the player hears it.
        let hiss = if o.running { o.static_level() } else { 0.0 };
        self.sustain(mixer, S_STATIC, hiss > 0.0, gain_of(STATIC_DB) * hiss, Origin::Head);
        // Every lamp hums; more than the three nearest would not be heard.
        for (id, lamp) in [S_LAMP_HUM, S_LAMP_HUM_2, S_LAMP_HUM_3].into_iter().zip(nearest_lamps(o, ear.at)) {
            if let Some(at) = lamp {
                self.sustain(mixer, id, true, gain_of(-20.0), Origin::Point(at));
            }
        }
        for id in 0..SOUNDS.len() {
            if mixer.is_playing(id) {
                mixer.adjust(id, self.reaching(id, o, ear));
            }
        }
    }
}

/// What one ear gets of a source on its side, from -1 to 1: 0.69 from ahead.
fn share(side: f32) -> f32 {
    let near = (side + 1.0) * 0.5;
    0.5 * near * (3.0 - near * near)
}

/// The three lamps nearest to the ear, dead ones aside.
fn nearest_lamps(o: &Office, ear: Vec3) -> [Option<Vec3>; 3] {
    let mut near: [Option<Vec3>; 3] = [None; 3];
    for lamp in o.lamps.iter().filter(|lamp| lamp.spot.condition != Condition::Dead && !o.is_dark_at(lamp.spot.at)) {
        let mut at = Some(lamp.spot.at);
        for slot in &mut near {
            let closer = |a: Vec3, b: Vec3| a.distance(ear) < b.distance(ear);
            if let Some(this) = at
                && slot.is_none_or(|other| closer(this, other))
            {
                std::mem::swap(slot, &mut at);
            }
        }
    }
    near
}
