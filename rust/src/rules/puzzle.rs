//! Os puzzles do que se religa: as soluções sorteadas, o que cada toque faz no painel e os objetos já
//! lidos. Só regras: nada de andar, barulho nem desenho.
//!
//! Tudo o que um salvamento precisa está em `Puzzles` e são números e sim-ou-não; as soluções saem de
//! novo da mesma semente.

use crate::prelude::*;

pub const CODE: usize = 4;
pub const CABLES: usize = 4;
pub const LEVERS: usize = 6;
/// As salas de vidro onde se sorteia o que fica sobre as mesas: da 2 à 5.
pub const ROOMS_FOR_PIECES: usize = 4;
/// Os anos das gavetas de discos, e quantos discos há em cada uma: um por mês.
pub const DISC_YEARS: [u16; 5] = [2013, 2014, 2015, 2016, 2017];
pub const DISCS: usize = DISC_YEARS.len() * 12;
/// O teclado: 1 a 9, apagar, 0 e um vazio, em três colunas.
pub const KEYPAD: [Option<u8>; 12] =
    [Some(1), Some(2), Some(3), Some(4), Some(5), Some(6), Some(7), Some(8), Some(9), Some(ERASE), Some(0), None];
pub const ERASE: u8 = 10;
/// A hora em que a tarefa mudou de ritmo, em minutos: 17:12.
pub const RHYTHM_CHANGED: u16 = 17 * 60 + 12;

/// O que passa em cada cabo da rede.
pub const SERVICES: [&str; CABLES] = ["câmeras", "ramais", "ponto", "wi-fi"];
/// O dos ramais, em `SERVICES`.
pub const PHONE_SERVICE: u8 = 1;
/// As salas que se reservam, uma para cada alavanca.
pub const BOOKED: [&str; LEVERS] = ["Sala 1", "Sala 2", "Sala 3", "Sala 4", "Sala 5", "Auditório"];
/// A que horas se reservou cada sala, da primeira à última.
pub const BOOKED_AT: [&str; LEVERS] = ["07:50", "08:05", "08:20", "08:40", "09:15", "09:30"];
pub const MONTHS: [&str; 12] = [
    "janeiro",
    "fevereiro",
    "março",
    "abril",
    "maio",
    "junho",
    "julho",
    "agosto",
    "setembro",
    "outubro",
    "novembro",
    "dezembro",
];

/// As respostas. Nenhum objeto do andar traz uma inteira: cada um traz uma parte, e a resposta é juntar duas.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Solutions {
    /// Um aniversário: dois números do dia e dois do mês.
    pub terminal: [u8; CODE],
    /// A hora de uma foto: dois números das horas e dois dos minutos.
    pub keypad: [u8; CODE],
    /// A porta de cada cabo.
    pub cables: [u8; CABLES],
    /// O que passa em cada cabo agora, em `SERVICES`. A etiqueta diz a porta de cada serviço; a agenda, o que passava
    /// antes de uma troca, em `services_before`.
    pub services: [u8; CABLES],
    /// As alavancas, na ordem de subir.
    pub breakers: [u8; LEVERS],
    /// A sala de cada alavanca, em `BOOKED`: o cartão diz isto; o quadro branco e o papel na porta, a hora de cada sala.
    pub lever_rooms: [u8; LEVERS],
    /// Em quais salas ficaram a chave da escada de serviço e a ata.
    pub rooms: [u8; 2],
    /// E a chave da despensa.
    pub pantry: u8,
    /// O disco da noite em que a máquina velha foi ligada: o ano vezes doze, mais o mês.
    pub first_night: u8,
    /// Se o pendrive ficou no almoxarifado, e não no arquivo morto.
    pub drive_in_supplies: bool,
    /// Quando foi cada momento daquela noite, em quartos de segundo, na ordem de `BEATS`.
    pub beats: [u8; 5],
    /// O mês em que a máquina velha foi entregue, contado como `first_night`: de 1 a 4 meses antes dela.
    pub delivered: u8,
    /// O cabo que o suporte trocou hoje com o dos ramais.
    pub swapped: u8,
    /// A sala de vidro cujo horário se apagou do quadro branco: está num papel na porta dela. Contada como `rooms`.
    pub erased: u8,
}

/// O mês e o ano de um disco.
pub fn disc_date(disc: u8) -> (usize, u16) {
    let disc = usize::from(disc) % DISCS;
    (disc % 12, DISC_YEARS[disc / 12])
}

fn two_digits(n: usize) -> [u8; 2] {
    [(n / 10) as u8, (n % 10) as u8]
}

impl Solutions {
    pub fn draw(seed: usize) -> Solutions {
        // Um sorteio à parte: o resto da noite continua igual para a mesma semente.
        let mut rng = Rng::seeded(seed as u64 * 131 + 7103);
        let ([d, e], [m, n]) = (two_digits(1 + rng.below(28)), two_digits(1 + rng.below(12)));
        // De noite, que é quando há festa.
        let ([h, i], [j, k]) = (two_digits(18 + rng.below(6)), two_digits(rng.below(60)));
        let (mut cables, mut services) = ([0, 1, 2, 3], [0, 1, 2, 3]);
        rng.shuffle(&mut cables);
        let (mut breakers, mut lever_rooms) = ([0, 1, 2, 3, 4, 5], [0, 1, 2, 3, 4, 5]);
        rng.shuffle(&mut breakers);
        rng.shuffle(&mut services);
        rng.shuffle(&mut lever_rooms);
        let mut rooms: [u8; ROOMS_FOR_PIECES] = std::array::from_fn(|i| i as u8);
        rng.shuffle(&mut rooms);
        // Nunca o primeiro nem o último ano: há sempre discos de antes e de depois.
        let first_night = (12 * (1 + rng.below(DISC_YEARS.len() - 2)) + rng.below(12)) as u8;
        Solutions {
            terminal: [d, e, m, n],
            keypad: [h, i, j, k],
            cables,
            services,
            breakers,
            lever_rooms,
            rooms: [rooms[0], rooms[1]],
            pantry: rooms[2],
            first_night,
            drive_in_supplies: rng.below(2) == 1,
            beats: draw_beats(&mut rng),
            delivered: first_night - (1 + rng.below(4)) as u8,
            swapped: {
                let phones = services.iter().position(|service| *service == PHONE_SERVICE).unwrap_or(0);
                ((phones + 1 + rng.below(CABLES - 1)) % CABLES) as u8
            },
            // Nunca a sala em que o quadro está.
            erased: ((usize::from(rooms[1]) + 1 + rng.below(ROOMS_FOR_PIECES - 1)) % ROOMS_FOR_PIECES) as u8,
        }
    }

    pub fn birthday(&self) -> (usize, usize) {
        let [d, e, m, n] = self.terminal.map(usize::from);
        (d * 10 + e, m * 10 + n)
    }

    /// O serviço de cada porta.
    pub fn ports(&self) -> [usize; CABLES] {
        std::array::from_fn(|port| {
            let cable = self.cables.iter().position(|p| *p as usize == port).unwrap_or(0);
            self.services[cable] as usize
        })
    }

    /// O cabo em que passam os ramais: é a cor do fio do interfone da recepção.
    pub fn phone_cable(&self) -> u8 {
        self.services.iter().position(|service| *service == PHONE_SERVICE).unwrap_or(0) as u8
    }

    /// O que passava em cada cabo antes da troca: é o que está na agenda.
    pub fn services_before(&self) -> [u8; CABLES] {
        let mut before = self.services;
        before.swap(usize::from(self.phone_cable()), usize::from(self.swapped));
        before
    }

    /// A que horas uma sala, em `BOOKED`, foi reservada.
    pub fn booked_at(&self, room: usize) -> &'static str {
        BOOKED_AT[self.bookings().iter().position(|other| *other == room).unwrap_or(0)]
    }

    /// A sala do horário apagado, em `BOOKED`: a sala 1 não conta entre as de vidro que se sorteiam.
    pub fn erased_room(&self) -> usize {
        usize::from(self.erased) + 1
    }

    /// As salas, na ordem em que foram reservadas.
    pub fn bookings(&self) -> [usize; LEVERS] {
        self.breakers.map(|lever| self.lever_rooms[lever as usize] as usize)
    }
}

/// Os cinco momentos da primeira noite, em quartos de segundo: os três do papel, sempre na ordem dele, e os dois que
/// enganam, em qualquer lugar depois do primeiro. Dois nunca se encostam.
fn draw_beats(rng: &mut Rng) -> [u8; 5] {
    let places: [u8; 5] = std::array::from_fn(|i| (24 + 42 * i + rng.below(21)) as u8);
    // Os lugares dos falsos, entre os quatro últimos.
    let first = 1 + rng.below(4);
    let second = 1 + (first + rng.below(3)) % 4;
    let mut real = (0..5).filter(|i| *i != first && *i != second).map(|i| places[i]);
    let mut next = || real.next().unwrap_or(0);
    [next(), next(), next(), places[first], places[second]]
}

/// Um objeto do escritório que se lê. Nem todos servem para algo: quem lê é que julga.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Clue {
    /// Ponto: a regra da senha, num e-mail impresso com resposta à caneta.
    Email,
    /// O dia do aniversário.
    Card,
    /// E o mês.
    Roster,
    /// Quem ficou com a chave do depósito.
    Receipt,
    /// Rede: o serviço de cada porta.
    Tag,
    /// O serviço de cada cor.
    Planner,
    /// Só diz de quem é a agenda.
    Badge,
    /// Quadro geral: a regra da ordem.
    WorkOrder,
    /// A ordem das salas.
    Minutes,
    /// A sala de cada alavanca.
    Legend,
    /// O papel de instalação, nos servidores: a chave nasceu na primeira noite, em três momentos.
    Install,
    /// A máquina velha no primeiro dia, com o calendário atrás.
    Photo,
}

pub const CLUES: [Clue; 12] = [
    Clue::Email,
    Clue::Card,
    Clue::Roster,
    Clue::Receipt,
    Clue::Tag,
    Clue::Planner,
    Clue::Badge,
    Clue::WorkOrder,
    Clue::Minutes,
    Clue::Legend,
    Clue::Install,
    Clue::Photo,
];

impl Clue {
    /// O painel de que ele fala.
    pub fn job(self) -> Option<Job> {
        match self {
            Clue::Email | Clue::Card | Clue::Roster => Some(Job::Mail),
            Clue::Tag | Clue::Planner | Clue::Badge => Some(Job::Network),
            Clue::WorkOrder | Clue::Minutes | Clue::Legend => Some(Job::Power),
            // Não abre painel nenhum.
            Clue::Receipt | Clue::Install | Clue::Photo => None,
        }
    }

    /// Sem ele não se sabe a resposta. O crachá só encurta o caminho.
    pub fn is_needed_for(self, job: Job) -> bool {
        self.job() == Some(job) && self != Clue::Badge
    }
}

/// Um toque no painel.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Press {
    Left,
    Right,
    Up,
    Down,
    Use,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Outcome {
    /// Só andou pelo painel.
    Nothing,
    /// Mexeu em algo.
    Step,
    Solved,
    Wrong,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Puzzles {
    pub solutions: Solutions,
    pub read: [bool; CLUES.len()],
    pub terminal: [u8; CODE],
    pub typed: [u8; CODE],
    pub typed_len: usize,
    /// A porta em que cada cabo está.
    pub cables: [Option<u8>; CABLES],
    /// Quantas alavancas estão em cima; são as primeiras da ordem.
    pub flipped: usize,
    /// Onde a mão está no painel aberto, e o cabo que ela segura. Não se salvam.
    pub cursor: usize,
    pub holding: Option<usize>,
}

fn around(at: usize, step: isize, count: usize) -> usize {
    (at as isize + step).rem_euclid(count as isize) as usize
}

impl Puzzles {
    pub fn new(seed: usize) -> Puzzles {
        Puzzles {
            solutions: Solutions::draw(seed),
            read: [false; CLUES.len()],
            terminal: [0; CODE],
            typed: [0; CODE],
            typed_len: 0,
            cables: [None; CABLES],
            flipped: 0,
            cursor: 0,
            holding: None,
        }
    }

    /// A mão volta ao começo: ao abrir um painel.
    pub fn rest_hand(&mut self) {
        self.cursor = 0;
        self.holding = None;
    }

    pub fn has_read(&self, clue: Clue) -> bool {
        self.read[clue as usize]
    }

    pub fn read_clue(&mut self, clue: Clue) {
        self.read[clue as usize] = true
    }

    /// O primeiro objeto que ainda falta para saber esta.
    pub fn missing(&self, job: Job) -> Option<Clue> {
        CLUES.into_iter().find(|clue| clue.is_needed_for(job) && !self.has_read(*clue))
    }

    pub fn knows(&self, job: Job) -> bool {
        // Sem pista nenhuma no andar, a do telão não se sabe.
        job != Job::Screen && self.missing(job).is_none()
    }

    /// As portas com o cabo certo: a luz de cada uma acende na hora.
    pub fn live_ports(&self) -> [bool; CABLES] {
        let mut live = [false; CABLES];
        for (port, right) in self.cables.iter().zip(self.solutions.cables) {
            if *port == Some(right) {
                live[usize::from(right)] = true
            }
        }
        live
    }

    pub fn is_up(&self, lever: usize) -> bool {
        self.solutions.breakers[..self.flipped].contains(&(lever as u8))
    }

    pub fn press(&mut self, job: Job, press: Press) -> Outcome {
        match job {
            Job::Mail => self.press_terminal(press),
            Job::Screen => self.press_keypad(press),
            Job::Network => self.press_cables(press),
            Job::Power => self.press_levers(press),
        }
    }

    /// Lados trocam de casa, cima e baixo giram o dígito, `E` envia.
    fn press_terminal(&mut self, press: Press) -> Outcome {
        let digit = &mut self.terminal[self.cursor % CODE];
        match press {
            Press::Up => *digit = (*digit + 1) % 10,
            Press::Down => *digit = (*digit + 9) % 10,
            Press::Left => self.cursor = around(self.cursor, -1, CODE),
            Press::Right => self.cursor = around(self.cursor, 1, CODE),
            Press::Use if self.terminal == self.solutions.terminal => return Outcome::Solved,
            Press::Use => return Outcome::Wrong,
        }
        Outcome::Nothing
    }

    fn press_keypad(&mut self, press: Press) -> Outcome {
        match press {
            Press::Left => self.cursor = around(self.cursor, -1, KEYPAD.len()),
            Press::Right => self.cursor = around(self.cursor, 1, KEYPAD.len()),
            Press::Up => self.cursor = around(self.cursor, -3, KEYPAD.len()),
            Press::Down => self.cursor = around(self.cursor, 3, KEYPAD.len()),
            Press::Use => match KEYPAD[self.cursor % KEYPAD.len()] {
                None => {}
                Some(ERASE) => {
                    self.typed_len = self.typed_len.saturating_sub(1);
                    return Outcome::Step;
                }
                Some(digit) => {
                    self.typed[self.typed_len] = digit;
                    self.typed_len += 1;
                    if self.typed_len < CODE {
                        return Outcome::Step;
                    }
                    self.typed_len = 0;
                    return if self.typed == self.solutions.keypad { Outcome::Solved } else { Outcome::Wrong };
                }
            },
        }
        Outcome::Nothing
    }

    /// Sem cabo na mão, a mão percorre os cabos; com um, percorre as portas.
    fn press_cables(&mut self, press: Press) -> Outcome {
        match press {
            Press::Up | Press::Left => self.cursor = around(self.cursor, -1, CABLES),
            Press::Down | Press::Right => self.cursor = around(self.cursor, 1, CABLES),
            Press::Use => match self.holding {
                None => {
                    // Pegar o que já está ligado o solta.
                    let cable = self.cursor % CABLES;
                    self.cables[cable] = None;
                    self.holding = Some(cable);
                    self.cursor = 0;
                    return Outcome::Step;
                }
                Some(cable) => {
                    let port = (self.cursor % CABLES) as u8;
                    // Numa porta ocupada entra este e sai o outro, para a mão: é assim que se destrocam dois.
                    let other = self.cables.iter().position(|at| *at == Some(port));
                    self.cables[cable] = Some(port);
                    self.holding = other;
                    if let Some(other) = other {
                        self.cables[other] = None;
                        return Outcome::Step;
                    }
                    self.cursor = cable;
                    // O errado fica onde está, com a porta apagada: tirá-lo é com quem joga.
                    return if self.live_ports() == [true; CABLES] { Outcome::Solved } else { Outcome::Step };
                }
            },
        }
        Outcome::Nothing
    }

    fn press_levers(&mut self, press: Press) -> Outcome {
        match press {
            Press::Left | Press::Up => self.cursor = around(self.cursor, -1, LEVERS),
            Press::Right | Press::Down => self.cursor = around(self.cursor, 1, LEVERS),
            Press::Use => {
                let lever = self.cursor % LEVERS;
                if self.is_up(lever) {
                    return Outcome::Nothing;
                }
                if self.solutions.breakers[self.flipped] as usize != lever {
                    self.flipped = 0;
                    return Outcome::Wrong;
                }
                self.flipped += 1;
                return if self.flipped == LEVERS { Outcome::Solved } else { Outcome::Step };
            }
        }
        Outcome::Nothing
    }

    /// O toque que daria agora quem tem esta resposta na cabeça. Os robôs passam a do que leram.
    pub fn next_press(&self, job: Job, answer: &Solutions) -> Option<Press> {
        // Para a direita até chegar: todos os painéis dão a volta.
        let go = |wanted: usize, then: Press| if self.cursor == wanted { then } else { Press::Right };
        Some(match job {
            Job::Mail => {
                let column = self.cursor % CODE;
                if self.terminal == answer.terminal {
                    Press::Use
                } else if self.terminal[column] == answer.terminal[column] {
                    Press::Right
                } else {
                    Press::Up
                }
            }
            Job::Screen => {
                let typed = &self.typed[..self.typed_len];
                let digit = if answer.keypad.starts_with(typed) { answer.keypad[self.typed_len] } else { ERASE };
                go(KEYPAD.iter().position(|key| *key == Some(digit))?, Press::Use)
            }
            Job::Network => match self.holding {
                Some(cable) => go(answer.cables[cable] as usize, Press::Use),
                None => {
                    let cable = (0..CABLES).find(|i| self.cables[*i] != Some(answer.cables[*i]))?;
                    go(cable, Press::Use)
                }
            },
            Job::Power => go(*answer.breakers.get(self.flipped)? as usize, Press::Use),
        })
    }
}
