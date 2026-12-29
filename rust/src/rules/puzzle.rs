//! Os puzzles do que se religa e o do rollback: as soluções sorteadas, o que cada toque faz no painel e os objetos já
//! lidos. Só regras: nada de andar, barulho nem desenho.
//!
//! Tudo o que um salvamento precisa está em `Puzzles` e são números e sim-ou-não; as soluções saem de
//! novo da mesma semente.

use crate::prelude::*;

pub const CODE: usize = 4;
pub const CABLES: usize = 4;
pub const LEVERS: usize = 6;
/// As salas de vidro do terceiro ato, onde se sorteia o que fica sobre as mesas.
pub const ROOMS_FOR_PIECES: usize = 3;
/// O teclado: 1 a 9, apagar, 0 e um vazio, em três colunas.
pub const KEYPAD: [Option<u8>; 12] =
    [Some(1), Some(2), Some(3), Some(4), Some(5), Some(6), Some(7), Some(8), Some(9), Some(ERASE), Some(0), None];
pub const ERASE: u8 = 10;
/// Os deploys do dia, do mais novo ao mais velho.
pub const VERSIONS: usize = 6;
/// A hora em que a tarefa mudou de ritmo, em minutos: 17:12.
pub const RHYTHM_CHANGED: u16 = 17 * 60 + 12;

/// O que passa em cada cabo da rede.
pub const SERVICES: [&str; CABLES] = ["câmeras", "ramais", "ponto", "wi-fi"];
/// As salas que se reservam, uma para cada alavanca.
pub const BOOKED: [&str; LEVERS] = ["Sala 1", "Sala 2", "Sala 3", "Sala 4", "Sala 5", "Auditório"];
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
    /// O que passa em cada cabo, em `SERVICES`: a agenda diz isto, e a etiqueta diz a porta de cada serviço.
    pub services: [u8; CABLES],
    /// As alavancas, na ordem de subir.
    pub breakers: [u8; LEVERS],
    /// A sala de cada alavanca, em `BOOKED`: o cartão diz isto, e a ata diz a ordem das salas.
    pub lever_rooms: [u8; LEVERS],
    /// Em quais salas ficaram a ordem de serviço e a ata.
    pub rooms: [u8; 2],
    /// E a chave da despensa.
    pub pantry: u8,
    /// O número da versão mais nova; cada uma antes dela tem um a menos.
    pub build: u16,
    /// A hora de cada deploy, em minutos, na ordem da lista.
    pub deploys: [u16; VERSIONS],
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
        let mut rooms: [u8; ROOMS_FOR_PIECES] = std::array::from_fn(|i| i as u8);
        rng.shuffle(&mut rooms);
        let pantry = rng.below(ROOMS_FOR_PIECES) as u8;
        rng.shuffle(&mut services);
        rng.shuffle(&mut lever_rooms);
        let build = 2140 + rng.below(700) as u16;
        // De um a três depois da mudança de ritmo; o que a causou, minutos antes dela; o resto, ao longo do dia.
        let after = 1 + rng.below(3);
        let mut late = RHYTHM_CHANGED + 20 + rng.below(20) as u16;
        let mut early = RHYTHM_CHANGED - 4 - rng.below(9) as u16;
        let mut deploys = [0; VERSIONS];
        for deploy in deploys[..after].iter_mut().rev() {
            *deploy = late;
            late += 22 + rng.below(40) as u16
        }
        for deploy in &mut deploys[after..] {
            *deploy = early;
            early -= 35 + rng.below(70) as u16
        }
        Solutions {
            terminal: [d, e, m, n],
            keypad: [h, i, j, k],
            cables,
            services,
            breakers,
            lever_rooms,
            rooms: [rooms[0], rooms[1]],
            pantry,
            build,
            deploys,
        }
    }

    /// A linha da versão que serve: a que estava no ar antes do último deploy que veio antes da mudança.
    pub fn safe_version(&self) -> usize {
        self.deploys.iter().position(|at| *at <= RHYTHM_CHANGED).map_or(VERSIONS - 1, |moved| moved + 1)
    }

    pub fn version_name(&self, row: usize) -> String {
        format!("r{}", usize::from(self.build) - row)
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

    /// As salas, na ordem em que foram reservadas.
    pub fn bookings(&self) -> [usize; LEVERS] {
        self.breakers.map(|lever| self.lever_rooms[lever as usize] as usize)
    }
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
    /// Telão: a regra da senha.
    PostIt,
    /// A hora.
    Photo,
    /// Do dia a dia, sem puzzle nenhum.
    Menu,
    /// A ficha sem nome, no arquivo do RH.
    Record,
    /// Quem levou a chave da despensa.
    Napkin,
    /// O inventário da TI, com o servidor que ninguém conhece.
    Inventory,
    /// A folha que o RH imprimiu, numa língua que não é nenhuma.
    Rite,
    /// Rollback: a hora em que o ritmo da tarefa mudou.
    History,
    /// A hora de cada versão do dia.
    Versions,
}

pub const CLUES: [Clue; 19] = [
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
    Clue::PostIt,
    Clue::Photo,
    Clue::Menu,
    Clue::Record,
    Clue::Napkin,
    Clue::Inventory,
    Clue::Rite,
    Clue::History,
    Clue::Versions,
];

impl Clue {
    /// O post-it e a foto são da câmera do auditório, que ainda não há: estão no andar, e ninguém os vê.
    pub fn is_dormant(self) -> bool {
        matches!(self, Clue::PostIt | Clue::Photo)
    }

    /// O painel de que ele fala.
    pub fn job(self) -> Option<Job> {
        match self {
            Clue::Email | Clue::Card | Clue::Roster => Some(Job::Mail),
            Clue::Tag | Clue::Planner | Clue::Badge => Some(Job::Network),
            Clue::WorkOrder | Clue::Minutes | Clue::Legend => Some(Job::Power),
            Clue::PostIt | Clue::Photo => Some(Job::Screen),
            Clue::History | Clue::Versions => Some(Job::Version),
            Clue::Receipt | Clue::Menu | Clue::Record | Clue::Napkin | Clue::Inventory | Clue::Rite => None,
        }
    }

    /// Sem ele não se sabe a resposta. O crachá só encurta o caminho.
    pub fn is_needed_for(self, job: Job) -> bool {
        self.job() == Some(job) && self != Clue::Badge
    }

    /// Os objetos de que este fala, pelo que está escrito nele.
    pub fn points_to(self) -> &'static [Clue] {
        match self {
            Clue::Email => &[Clue::Card],
            Clue::Card => &[Clue::Roster],
            Clue::Badge | Clue::Tag => &[Clue::Planner],
            Clue::Planner => &[Clue::Tag],
            Clue::WorkOrder => &[Clue::Minutes, Clue::Legend],
            Clue::PostIt => &[Clue::Photo],
            Clue::Versions => &[Clue::History],
            _ => &[],
        }
    }

    /// Onde começa o percurso de cada painel.
    pub fn first_of(job: Job) -> Clue {
        match job {
            Job::Mail => Clue::Email,
            Job::Network => Clue::Badge,
            Job::Power => Clue::WorkOrder,
            Job::Screen => Clue::PostIt,
            Job::Version => Clue::Versions,
        }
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
    /// Aqueles de que ele já sabe: um painel o fez procurar, ou outro objeto falou dele.
    pub wanted: [bool; CLUES.len()],
    pub terminal: [u8; CODE],
    pub typed: [u8; CODE],
    pub typed_len: usize,
    /// A porta em que cada cabo está.
    pub cables: [Option<u8>; CABLES],
    /// Quantas alavancas estão em cima; são as primeiras da ordem.
    pub flipped: usize,
    /// A linha escolhida na lista de versões.
    pub version: usize,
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
            wanted: [false; CLUES.len()],
            terminal: [0; CODE],
            typed: [0; CODE],
            typed_len: 0,
            cables: [None; CABLES],
            flipped: 0,
            version: 0,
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

    pub fn is_wanted(&self, clue: Clue) -> bool {
        self.wanted[clue as usize]
    }

    /// Diante do painel sem saber a resposta: procura-se por onde começar.
    pub fn want(&mut self, job: Job) {
        let first = Clue::first_of(job);
        self.wanted[first as usize] |= !self.has_read(first) && !self.knows(job);
    }

    /// Ler um objeto é saber dos outros de que ele fala.
    pub fn read_clue(&mut self, clue: Clue) {
        self.read[clue as usize] = true;
        for other in clue.points_to() {
            self.wanted[*other as usize] |= !self.has_read(*other)
        }
    }

    /// O primeiro objeto que ainda falta para saber esta.
    pub fn missing(&self, job: Job) -> Option<Clue> {
        CLUES.into_iter().find(|clue| clue.is_needed_for(job) && !self.has_read(*clue))
    }

    pub fn knows(&self, job: Job) -> bool {
        self.missing(job).is_none()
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
            Job::Version => self.press_versions(press),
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
                    if self.cables.contains(&Some(port)) {
                        return Outcome::Nothing;
                    }
                    self.cables[cable] = Some(port);
                    self.holding = None;
                    self.cursor = cable;
                    if self.cables.iter().any(Option::is_none) {
                        return Outcome::Step;
                    }
                    if self.cables == self.solutions.cables.map(Some) {
                        return Outcome::Solved;
                    }
                    self.cables = [None; CABLES];
                    return Outcome::Wrong;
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

    /// A lista não dá a volta: cima é mais nova, baixo é mais velha.
    fn press_versions(&mut self, press: Press) -> Outcome {
        match press {
            Press::Up | Press::Left => self.version = self.version.saturating_sub(1),
            Press::Down | Press::Right => self.version = (self.version + 1).min(VERSIONS - 1),
            Press::Use if self.version == self.solutions.safe_version() => return Outcome::Solved,
            Press::Use => return Outcome::Wrong,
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
            Job::Version => match self.version.cmp(&answer.safe_version()) {
                std::cmp::Ordering::Less => Press::Down,
                std::cmp::Ordering::Equal => Press::Use,
                std::cmp::Ordering::Greater => Press::Up,
            },
            Job::Power => go(*answer.breakers.get(self.flipped)? as usize, Press::Use),
        })
    }
}
