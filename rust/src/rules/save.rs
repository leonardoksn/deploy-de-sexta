//! The saved game, as text: `key=value` lines between `version=` and `end`, like the options. A new
//! field is one line in `saved_fields!`, one in `Office::snapshot` and one in `Office::restore`; old files
//! still load, with the default given here. When the floor itself changes, so do the version and `OLDEST_VERSION`:
//! the doors and the rooms are kept by their numbers, and the ones of another floor mean nothing.

use crate::prelude::*;

pub const SAVE_VERSION: u32 = 8;
/// The first one of this floor and of this story.
pub const OLDEST_VERSION: u32 = 8;

fn version_of(text: &str) -> Option<u32> {
    text.lines().next()?.strip_prefix("version=")?.parse().ok()
}

/// A night saved on a floor that no longer exists.
pub fn is_of_another_floor(text: &str) -> bool {
    version_of(text).is_some_and(|version| version < OLDEST_VERSION)
}

/// How one value is written and read back. `None` when the text is not one.
pub trait Stored: Sized {
    fn write(&self) -> String;
    fn read(text: &str) -> Option<Self>;
}

macro_rules! stored_as_printed {
    ($($type:ty),*) => {$(
        impl Stored for $type {
            fn write(&self) -> String {
                self.to_string()
            }
            fn read(text: &str) -> Option<$type> {
                text.parse().ok()
            }
        }
    )*};
}

stored_as_printed!(u8, u64, usize);

impl Stored for f32 {
    fn write(&self) -> String {
        self.to_string()
    }
    fn read(text: &str) -> Option<f32> {
        text.parse().ok().filter(|value: &f32| value.is_finite())
    }
}

impl Stored for bool {
    fn write(&self) -> String {
        if *self { "1" } else { "0" }.to_string()
    }
    fn read(text: &str) -> Option<bool> {
        match text {
            "1" => Some(true),
            "0" => Some(false),
            _ => None,
        }
    }
}

/// Empty for nothing.
impl<T: Stored> Stored for Option<T> {
    fn write(&self) -> String {
        self.as_ref().map_or_else(String::new, Stored::write)
    }
    fn read(text: &str) -> Option<Option<T>> {
        if text.is_empty() { Some(None) } else { T::read(text).map(Some) }
    }
}

/// A fixed number of values, between commas.
impl<T: Stored, const N: usize> Stored for [T; N] {
    fn write(&self) -> String {
        self.iter().map(Stored::write).collect::<Vec<_>>().join(",")
    }
    fn read(text: &str) -> Option<[T; N]> {
        let all: Option<Vec<T>> = text.split(',').map(T::read).collect();
        all?.try_into().ok()
    }
}

/// As many as there are, between semicolons.
impl<T: Stored> Stored for Vec<T> {
    fn write(&self) -> String {
        self.iter().map(Stored::write).collect::<Vec<_>>().join(";")
    }
    fn read(text: &str) -> Option<Vec<T>> {
        if text.is_empty() {
            return Some(Vec::new());
        }
        text.split(';').map(T::read).collect()
    }
}

const THINGS: [(&str, Thing); 7] = [
    ("mug", Thing::Mug),
    ("bandage", Thing::Bandage),
    ("fuse", Thing::Fuse),
    ("key", Thing::Key),
    ("crowbar", Thing::Crowbar),
    ("gun", Thing::Gun),
    ("rounds", Thing::Rounds),
];

impl Stored for Thing {
    fn write(&self) -> String {
        THINGS.into_iter().find(|(_, thing)| thing == self).map_or("", |(name, _)| name).to_string()
    }
    fn read(text: &str) -> Option<Thing> {
        THINGS.into_iter().find(|(name, _)| *name == text).map(|(_, thing)| thing)
    }
}

impl Stored for Carried {
    fn write(&self) -> String {
        self.thing.write()
    }
    fn read(text: &str) -> Option<Carried> {
        Thing::read(text).map(|thing| Carried { thing })
    }
}

/// Something lying on the floor or on a table.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SavedLoose {
    pub thing: Thing,
    pub at: [f32; 3],
    pub yaw: f32,
    /// Quantos há no monte. Só os cartuchos o escrevem.
    pub count: u8,
}

impl Stored for SavedLoose {
    fn write(&self) -> String {
        let SavedLoose { thing, at, yaw, count } = self;
        // A quarta coluna dizia se foi arremessado; fica para o arquivo continuar igual.
        let text = format!("{}:{}:{yaw}:{}", thing.write(), at.write(), false.write());
        if *thing == Thing::Rounds { format!("{text}:{count}") } else { text }
    }
    fn read(text: &str) -> Option<SavedLoose> {
        let mut parts = text.split(':');
        let thing = Thing::read(parts.next()?)?;
        let loose = SavedLoose {
            thing,
            at: Stored::read(parts.next()?)?,
            yaw: {
                let yaw = f32::read(parts.next()?)?;
                bool::read(parts.next()?)?;
                yaw
            },
            // Nos arquivos de antes, o que estava no chão era uma caixa.
            count: match parts.next() {
                Some(text) => u8::read(text)?,
                None if thing == Thing::Rounds => ArmsTuning::default().box_rounds as u8,
                None => 1,
            },
        };
        parts.next().is_none().then_some(loose)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SavedBreaker {
    pub dark_left: f32,
    pub rest_left: f32,
    pub is_powered: bool,
}

impl Stored for SavedBreaker {
    fn write(&self) -> String {
        let SavedBreaker { dark_left, rest_left, is_powered } = self;
        format!("{dark_left}:{rest_left}:{}", is_powered.write())
    }
    fn read(text: &str) -> Option<SavedBreaker> {
        let mut parts = text.split(':');
        let breaker = SavedBreaker {
            dark_left: f32::read(parts.next()?)?,
            rest_left: f32::read(parts.next()?)?,
            is_powered: bool::read(parts.next()?)?,
        };
        parts.next().is_none().then_some(breaker)
    }
}

/// A hiding place the villain remembers.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SavedMark {
    pub spot: usize,
    pub armed: bool,
    pub seen: f32,
    pub wear: Wear,
}

const WEARS: [Wear; 4] = [Wear::None, Wear::Once, Wear::Passed, Wear::Again];

impl Stored for SavedMark {
    fn write(&self) -> String {
        let SavedMark { spot, armed, seen, wear } = self;
        format!("{spot}:{}:{seen}:{}", armed.write(), *wear as usize)
    }
    fn read(text: &str) -> Option<SavedMark> {
        let mut parts = text.split(':');
        let mark = SavedMark {
            spot: usize::read(parts.next()?)?,
            armed: bool::read(parts.next()?)?,
            seen: f32::read(parts.next()?)?,
            // Os salvamentos de antes não o têm.
            wear: parts.next().map_or(Some(Wear::None), |text| WEARS.get(usize::read(text)?).copied())?,
        };
        parts.next().is_none().then_some(mark)
    }
}

/// Uma criatura menor: o estado, por seu número, onde está e quantos golpes levou.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SavedCloth {
    pub state: usize,
    pub at: [f32; 2],
    pub yaw: f32,
    pub hits: usize,
}

impl Stored for SavedCloth {
    fn write(&self) -> String {
        let SavedCloth { state, at, yaw, hits } = self;
        format!("{state}:{}:{yaw}:{hits}", at.write())
    }
    fn read(text: &str) -> Option<SavedCloth> {
        let mut parts = text.split(':');
        let cloth = SavedCloth {
            state: usize::read(parts.next()?)?,
            at: <[f32; 2]>::read(parts.next()?)?,
            yaw: f32::read(parts.next()?)?,
            hits: usize::read(parts.next()?)?,
        };
        parts.next().is_none().then_some(cloth)
    }
}

/// O que saiu do jogo. Num arquivo de antes, some da mochila e do chão, e o resto carrega.
const RETIRED: &str = "stapler";

fn without_retired(key: &str, value: &str) -> String {
    match key {
        "pack" => value.split(',').map(|item| if item == RETIRED { "" } else { item }).collect::<Vec<_>>().join(","),
        "loose" => {
            value.split(';').filter(|item| item.split(':').next() != Some(RETIRED)).collect::<Vec<_>>().join(";")
        }
        _ => value.to_string(),
    }
}

macro_rules! saved_fields {
    ($($(#[$note:meta])* $name:ident: $type:ty = $default:expr,)*) => {
        #[derive(Clone, PartialEq, Debug)]
        pub struct Snapshot {
            $($(#[$note])* pub $name: $type,)*
        }

        impl Default for Snapshot {
            fn default() -> Snapshot {
                Snapshot { $($name: $default,)* }
            }
        }

        impl Snapshot {
            pub fn format(&self) -> String {
                let mut text = format!("version={SAVE_VERSION}\n");
                $(text += &format!("{}={}\n", stringify!($name), self.$name.write());)*
                text + "end\n"
            }

            /// None for a file that is damaged, cut short, of another floor or written by a newer game.
            pub fn parse(text: &str) -> Option<Snapshot> {
                if !(OLDEST_VERSION..=SAVE_VERSION).contains(&version_of(text)?) {
                    return None;
                }
                let mut snapshot = Snapshot::default();
                for line in text.lines().skip(1) {
                    if line == "end" {
                        return Some(snapshot);
                    }
                    let (key, value) = line.split_once('=')?;
                    let value = &without_retired(key, value);
                    match key {
                        $(stringify!($name) => snapshot.$name = Stored::read(value)?,)*
                        _ => {}
                    }
                }
                None
            }
        }
    };
}

saved_fields! {
    seed: u64 = 1,
    /// O escritório nos arquivos de antes do mercado.
    map: Map = Map::Office,
    /// Seconds played, as the end tells them.
    play_time: f32 = 0.0,
    elapsed: f32 = 0.0,
    /// x, z, yaw and pitch.
    player: [f32; 4] = [START_AT.x, START_AT.z, 0.0, 0.0],
    crouching: bool = false,
    crouch_latched: bool = false,
    battery_charge: f32 = PlayerTuning::default().battery_seconds,
    battery_on: bool = false,
    life: u8 = LifeTuning::default().full,
    /// O meio quarto que um golpe aparado tirou do de cima. Os arquivos de antes não o têm.
    life_chip: bool = false,
    /// A arma de fogo e os tiros nela. `spare` e a falta de `ammo_stacks` são dos arquivos em que os cartuchos iam
    /// com a arma, sem vaga, e cada vaga deles era uma caixa.
    gun: bool = false,
    rounds: usize = 0,
    spare: usize = 0,
    ammo_stacks: bool = false,
    /// Quando quem joga deu cada passo de `MARCOS`.
    marcos: Vec<Option<f32>> = Vec::new(),
    /// O caderno: em que segundo da noite se escreveu cada linha, pelo número dela.
    notes: Vec<Option<f32>> = Vec::new(),
    /// Os pontos já examinados.
    looked: Vec<bool> = Vec::new(),
    cloths: Vec<SavedCloth> = Vec::new(),
    visits: [bool; 3] = [false; 3],
    /// A da energia e a do primeiro pendrive, que vieram depois.
    later_visits: [bool; 2] = [false; 2],
    /// Quanto ele ainda fica, com ele no andar, e quanto falta da trégua.
    stays: f32 = WaveTuning::default().noise_seconds,
    truce_left: f32 = 0.0,
    /// As arrombadas: para que lado cada uma caiu.
    doors_fallen: Vec<f32> = Vec::new(),
    jobs_done: [bool; 4] = [false; 4],
    /// Os puzzles: os objetos lidos e o que ficou feito em cada painel. As soluções saem da semente. São listas, e
    /// não um número certo deles, para que um objeto novo não estrague os salvamentos.
    papers_read: Vec<bool> = Vec::new(),
    terminal: [u8; CODE] = [0; CODE],
    typed: [u8; CODE] = [0; CODE],
    typed_len: usize = 0,
    cables: [Option<u8>; CABLES] = [None; CABLES],
    flipped: usize = 0,
    doors_open: Vec<bool> = Vec::new(),
    doors_locked: Vec<bool> = Vec::new(),
    doors_his: Vec<bool> = Vec::new(),
    finds: [bool; FINDS.len()] = [false; FINDS.len()],
    /// As portas que a planta de papel mostra com um X.
    doors_tried: Vec<bool> = Vec::new(),
    /// As que ela mostra com a seta.
    doors_crossed: Vec<bool> = Vec::new(),
    /// O mercado: os passos dados, o que se pegou e o que já saiu do bolso, as alavancas, os armários e a guia.
    quest_marcos: Vec<Option<f32>> = Vec::new(),
    quest_taken: [bool; MARKET_FINDS.len()] = [false; MARKET_FINDS.len()],
    quest_spent: [bool; MARKET_FINDS.len()] = [false; MARKET_FINDS.len()],
    quest_levers: [bool; 4] = [true, true, false, false],
    quest_lockers: [bool; LOCKERS] = [false; LOCKERS],
    quest_printing: f32 = 0.0,
    stashes: [bool; STASHES.len()] = [false; STASHES.len()],
    /// O disco de backup que se leva.
    disc: Option<u8> = None,
    /// O que já está na máquina velha: o disco certo, o pendrive e os pedaços copiados.
    machine: [u8; 3] = [0; 3],
    /// Os armários e as gavetas do cenário: abertos agora, e os que já foram abertos alguma vez.
    cupboards_open: Vec<bool> = Vec::new(),
    cupboards_opened: Vec<bool> = Vec::new(),
    pickups_taken: Vec<bool> = Vec::new(),
    loose: Vec<SavedLoose> = Vec::new(),
    pack: [Option<Carried>; PACK_SLOTS] = [None; PACK_SLOTS],
    /// Os curativos e os cartuchos empilhados em cada vaga, além do primeiro.
    pack_extra: [u8; PACK_SLOTS] = [0; PACK_SLOTS],
    hand: Option<usize> = None,
    breakers: Vec<SavedBreaker> = Vec::new(),
    /// As caixas de primeiros socorros já esvaziadas.
    aid_taken: [bool; 2] = [false; 2],
    visited: Vec<bool> = Vec::new(),
    searched: Vec<bool> = Vec::new(),
    /// Os painéis já descobertos, pela ordem de `JOBS`.
    discovered: [bool; JOBS.len()] = [false; JOBS.len()],
    intro_sent: usize = 0,
    announced: bool = false,
    arrived: bool = false,
    /// What the villain remembers: hiding places, doors as he saw them and when the last thing was thrown.
    marks: Vec<SavedMark> = Vec::new(),
    doors_seen: Vec<Option<bool>> = Vec::new(),
    last_throw: Option<f32> = None,
    /// A porta da escada: se o leitor já aceitou o crachá, e os trancos dados.
    villain_active: bool = false,
    scare: u8 = 0,
    /// x, z and yaw.
    villain: [f32; 3] = [MANAGER_ENTRY.x, MANAGER_ENTRY.z, MANAGER_YAW],
}
