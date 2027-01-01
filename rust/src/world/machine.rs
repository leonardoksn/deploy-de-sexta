//! A máquina velha, no data center antigo: recebe o disco da primeira noite e o pendrive vazio, e refaz aquela noite na
//! mão de quem joga. A e D a levam para trás e para frente, e E copia. Os três momentos do papel de instalação se
//! reconhecem pelo som, pelas luzes dela ou pela tela; dois outros enganam, e copiar fora de hora só faz barulho.

use crate::prelude::*;

/// De costas para a parede sul.
pub const MACHINE: Stand = Stand { at: Vec3 { x: 47.5, y: 0.0, z: -56.02 }, yaw: 0.0 };
pub const MACHINE_SIZE: Vec3 = v3(1.1, 1.75, 0.72);

/// O que aconteceu naquela noite. Os três primeiros são os do papel, na ordem dele.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Beat {
    /// Deram força: o estalo, todas as luzes de uma vez, e os símbolos surgem do preto.
    Power,
    /// O disco pegou giro: o motor sobe até firmar, e os símbolos soltos param nas linhas.
    Spin,
    /// Ela chamou: o zumbido, e os símbolos se alinham em colunas.
    Call,
    /// Uma queda de luz, que volta aos poucos.
    Outage,
    /// Um reinício: a tela limpa e as luzes voltam uma a uma, sem estalo.
    Restart,
}

pub const BEATS: [Beat; 5] = [Beat::Power, Beat::Spin, Beat::Call, Beat::Outage, Beat::Restart];
pub const PIECES: u8 = 3;

/// Como a máquina está num instante daquela noite. Tudo de 0 a 1.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Night {
    /// As luzes da frente dela: quantas, e com que força.
    pub lamps: f32,
    pub glow: f32,
    /// Quanto dos símbolos já surgiu.
    pub shown: f32,
    pub trembling: f32,
    /// Quanto se alinharam em colunas.
    pub aligned: f32,
    /// O giro do disco.
    pub spin: f32,
}

/// Onde o pendrive está.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Plug {
    #[default]
    Away,
    /// Na boca de baixo do disco, onde se grava.
    Slot,
    /// Na entrada "Escritório".
    Office,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Machine {
    /// O disco na gaveta. Só o certo fica.
    pub disc: Option<u8>,
    pub plug: Plug,
    /// Quantos pedaços já foram copiados, na ordem do papel.
    pub pieces: u8,
    /// Em que segundo daquela noite ela está, e a que velocidade anda.
    pub at: f32,
    pub speed: f32,
    /// Quanto falta para ela decidir sobre o disco que acabou de entrar.
    pub settling: f32,
    /// A gaveta que volta, depois do tranco.
    pub thrown: f32,
    /// Quanto ela já puxou para dentro o disco certo, de 0 a 1.
    pub pulled: f32,
    /// A luz do pendrive, enquanto grava.
    pub writing: f32,
    /// De 1 a 0: copiou-se fora de hora, e o que ainda não foi copiado se apaga e volta aos poucos.
    pub refused: f32,
    pub seen: bool,
    /// O último disco posto voltou: a tela o diz até entrar outro.
    pub rejected: bool,
    /// Quanto do primeiro terço já virou palavra, em linhas.
    pub decoded: f32,
    noise_left: f32,
}

impl Machine {
    pub fn has_written(&self) -> bool {
        self.pieces >= PIECES
    }

    /// O disco certo na gaveta, o pendrive na boca e os pedaços. Um disco que ela ainda ia recusar não se guarda aqui.
    pub(crate) fn saved(&self) -> [u8; 3] {
        [u8::from(self.is_fed()), u8::from(self.plug == Plug::Slot), self.pieces]
    }

    pub(crate) fn restored([disc, plug, pieces]: [u8; 3], first_night: u8, is_read: bool) -> Machine {
        Machine {
            disc: (disc == 1).then_some(first_night),
            plug: if plug == 1 { Plug::Slot } else { Plug::Away },
            pieces: pieces.min(PIECES),
            seen: disc == 1,
            pulled: f32::from(disc),
            decoded: if is_read { READ_LINES } else { 0.0 },
            ..Machine::default()
        }
    }

    /// Quantas linhas da tela já não se mexem: um bloco por pedaço, enquanto o pendrive está na boca; fora dela, só o
    /// primeiro terço do programa, que é o que a chave abre.
    pub fn kept_rows(&self) -> usize {
        match self.plug {
            Plug::Slot => usize::from(self.pieces) * 4,
            _ => usize::from(self.has_written()) * 4,
        }
    }

    /// Com o disco daquela noite: o errado ela devolve assim que acaba de pesar.
    pub fn is_fed(&self) -> bool {
        self.disc.is_some() && self.settling <= 0.0
    }

    /// Refazendo a noite, à espera da mão de quem joga.
    pub fn is_playing(&self) -> bool {
        self.is_fed() && self.plug == Plug::Slot && !self.has_written()
    }
}

impl Solutions {
    pub fn beat_at(&self, beat: Beat) -> f32 {
        f32::from(self.beats[beat as usize]) * 0.25
    }

    /// Como ela está naquele instante.
    pub fn night_at(&self, t: f32) -> Night {
        let since = |beat: Beat| t - self.beat_at(beat);
        let power = since(Beat::Power);
        if power < 0.0 {
            return Night::default();
        }
        let ramp = |x: f32, long: f32| (x / long).clamp(0.0, 1.0);
        let (spin, call) = (since(Beat::Spin), since(Beat::Call));
        let mut n = Night {
            lamps: 1.0,
            glow: 1.0,
            shown: ramp(power, 1.4),
            trembling: 1.0 - ramp(spin + 1.6, 1.8),
            aligned: ramp(call + 0.3, 1.5),
            spin: 0.15 + 0.85 * ramp(spin + 1.6, 1.8),
        };
        let fell = since(Beat::Outage);
        if (0.0..OUTAGE_SECONDS).contains(&fell) {
            // Cai de uma vez e volta devagar.
            let back = ramp(fell - 1.0, OUTAGE_SECONDS - 1.0);
            (n.glow, n.shown, n.spin) = (back, n.shown * back, n.spin * (0.4 + 0.6 * back))
        }
        let again = since(Beat::Restart);
        if (0.0..RESTART_SECONDS).contains(&again) {
            let back = ramp(again - 0.5, RESTART_SECONDS - 0.5);
            (n.lamps, n.shown) = (back, n.shown * back)
        }
        n
    }

    /// O que se passa agora, se for um dos cinco.
    pub fn beat_near(&self, t: f32) -> Option<Beat> {
        let tuning = MachineTuning::default();
        BEATS.into_iter().find(|beat| {
            let since = t - self.beat_at(*beat);
            since >= -tuning.early_seconds && since <= tuning.late_seconds
        })
    }
}

/// Em linhas: as quatro do primeiro terço, e o tempo de mais duas para acabar de ler.
const READ_LINES: f32 = 6.0;
const OUTAGE_SECONDS: f32 = 3.0;
const RESTART_SECONDS: f32 = 3.2;

impl Office {
    /// A caixa que `E` pega.
    pub fn machine_box() -> Solid {
        MACHINE.case(v3(MACHINE_SIZE.x, 1.0, 0.2), v3(0.0, 1.15, MACHINE_SIZE.z * 0.5))
    }

    /// De onde sai o barulho dela.
    fn machine_mouth() -> Vec3 {
        MACHINE.point(v3(0.0, 1.0, 0.4))
    }

    pub fn open_machine(&mut self) {
        self.panel = Some(Panel::Machine);
        self.machine.seen = true;
        self.machine.speed = 0.0;
        self.drop_act();
        self.sting(S_FLASHLIGHT, -12.0);
        if self.machine.is_playing() {
            self.miss_the_paper()
        }
    }

    /// Quem chegou aqui sem ler o papel de instalação não sabe o que procurar.
    fn miss_the_paper(&mut self) {
        if !self.puzzles.has_read(Clue::Install) {
            self.chat(Speaker::Player, PLAYER_AT_THE_MACHINE, 9)
        }
    }

    /// O que as teclas fazem agora, para a beirada da tela.
    pub fn machine_keys(&self) -> &'static str {
        let m = &self.machine;
        match m.plug {
            _ if self.marcos.has(Marco::FirstDrive) => "",
            _ if m.is_playing() => "[A] volta  [D] avança  [Shift] depressa  [E] copia",
            _ if m.has_written() => "[E] tira o pendrive",
            _ if m.disc.is_none() && self.discs.carried.is_some() => "[E] põe o disco",
            Plug::Away if m.disc.is_some() && self.pockets.has(Find::Drive) => "[E] põe o pendrive",
            _ => "[E] examina",
        }
    }

    /// O que ela escreve embaixo do programa: o que houve com o disco e em que pé está a cópia. Nunca onde fica um momento.
    pub fn machine_status(&self) -> &'static str {
        let m = &self.machine;
        match m.disc {
            _ if self.marcos.has(Marco::FirstDrive) && m.decoded < READ_LINES => "LENDO TAREFA 0001...",
            _ if self.marcos.has(Marco::FirstDrive) => "TAREFA 0001.",
            _ if m.has_written() => "COPIA COMPLETA.",
            _ if m.settling > 0.0 => "LENDO O DISCO...",
            None if m.rejected => "DISCO RECUSADO. DEVOLVIDO.",
            None => "SEM DISCO.",
            Some(_) if m.plug != Plug::Slot => "DISCO ACEITO. SEM UNIDADE.",
            Some(_) => "DISCO ACEITO. COPIA",
        }
    }

    /// Por onde a gravação está, de 0 a 1, e onde ficou cada pedaço já copiado. Os que faltam não aparecem.
    pub fn machine_tape(&self) -> (f32, Vec<f32>) {
        let long = self.tuning.machine.night_seconds;
        let copied = BEATS.into_iter().take(usize::from(self.machine.pieces));
        (self.machine.at / long, copied.map(|beat| self.puzzles.solutions.beat_at(beat) / long).collect())
    }

    /// No começo da gravação a tela é preta: enquanto nada foi copiado, ela diz ali que há o que andar.
    pub fn is_machine_waiting(&self) -> bool {
        let m = &self.machine;
        m.is_playing() && m.pieces == 0 && m.at < self.puzzles.solutions.beat_at(Beat::Power)
    }

    /// `E` diante dela: o que falta primeiro.
    pub fn use_machine(&mut self) {
        let m = self.machine;
        if m.settling > 0.0 || m.writing > 0.0 {
            return;
        }
        let mouth = Office::machine_mouth();
        if m.disc.is_none() {
            let Some(disc) = self.discs.carried.take() else {
                self.chat(Speaker::Player, PLAYER_AT_THE_MACHINE, 0);
                self.miss_the_paper();
                return;
            };
            self.machine.disc = Some(disc);
            self.machine.rejected = false;
            self.machine.settling = self.tuning.machine.settle_seconds;
            self.machine.at = 0.0;
            self.sound(S_DRAWER_SHUT, mouth, -2.0)
        } else if m.plug == Plug::Away && !m.has_written() {
            if !self.pockets.has(Find::Drive) {
                self.chat(Speaker::Player, PLAYER_AT_THE_MACHINE, 1);
                return;
            }
            self.machine.plug = Plug::Slot;
            self.sound(S_PANEL_PLUG, mouth, 0.0);
            self.miss_the_paper()
        } else if !m.has_written() {
            self.copy_piece()
        } else if !self.marcos.has(Marco::FirstDrive) {
            // De mãos vazias não há luta que se vença: o pé de cabra tem de estar com ele.
            if !self.pack.has(Thing::Crowbar) {
                self.cut_in(Speaker::Player, PLAYER_AT_THE_MACHINE, &[10]);
                return;
            }
            self.machine.plug = Plug::Away;
            self.sound(S_PANEL_UNPLUG, mouth, 0.0);
            self.mark(Marco::FirstDrive)
        }
    }

    /// Só o momento que o papel diz a seguir se copia. O resto é barulho.
    fn copy_piece(&mut self) {
        let wanted = BEATS[self.machine.pieces as usize];
        let mouth = Office::machine_mouth();
        if self.puzzles.solutions.beat_near(self.machine.at) != Some(wanted) {
            self.panel_alarm = ALARM_SECONDS;
            self.machine.refused = 1.0;
            self.sound(S_MACHINE_THROW, mouth, 0.0);
            self.call_him_to(MACHINE.at);
            self.raise_a_din(MACHINE.at, Din::Forced);
            let line = match self.puzzles.solutions.beat_near(self.machine.at).map(|beat| beat as u8) {
                Some(beat) if beat < self.machine.pieces => 8,
                Some(beat) if beat < PIECES => 7,
                _ => 6,
            };
            self.cut_in(Speaker::Player, PLAYER_AT_THE_MACHINE, &[line]);
            return;
        }
        self.machine.pieces += 1;
        self.machine.writing = self.tuning.machine.write_seconds;
        self.sound(S_MACHINE_COPY, mouth, 0.0);
        match wanted {
            Beat::Power => {
                self.mark(Marco::FirstPiece);
                self.cut_in(Speaker::Player, PLAYER_AT_THE_MACHINE, &[4]);
                // Longe, alguma coisa se mexe.
                self.sound(S_CLOAK_FALLS, v3(57.5, 0.4, -45.0), -4.0)
            }
            Beat::Spin => {
                self.mark(Marco::SecondPiece);
                self.cut_in(Speaker::Player, PLAYER_AT_THE_MACHINE, &[5])
            }
            _ => {
                self.mark(Marco::ThirdPiece);
                // Desta vez ela chama de verdade.
                // Perto do ouvido e com o som inteiro, seria mais alto do que o guincho do corte que vem depois.
                self.sound(S_MACHINE_CALL, mouth, -9.0);
                self.call_him_to(MACHINE.at)
            }
        }
    }

    /// O disco que não é o daquela noite volta para a mão de quem o pôs.
    fn weigh_the_disc(&mut self) {
        let Some(disc) = self.machine.disc else { return };
        let mouth = Office::machine_mouth();
        if disc == self.puzzles.solutions.first_night {
            self.sound(S_PANEL_RIGHT, mouth, -4.0);
            self.sound(S_DRAWER_SHUT, mouth, 0.0);
            return;
        }
        self.machine.disc = None;
        self.machine.rejected = true;
        self.machine.thrown = 1.0;
        self.discs.carried = Some(disc);
        self.panel_alarm = ALARM_SECONDS;
        self.sound(S_MACHINE_THROW, mouth, 4.0);
        self.call_him_to(MACHINE.at);
        self.raise_a_din(MACHINE.at, Din::Forced)
    }

    /// A noite como se vê agora: a que está na mão, apagada enquanto ela recusa.
    pub fn machine_night(&self) -> Night {
        let m = &self.machine;
        if !m.is_playing() {
            return IDLE;
        }
        let (n, left) = (self.puzzles.solutions.night_at(m.at), 1.0 - m.refused);
        Night { glow: n.glow * left, shown: n.shown * left, ..n }
    }

    /// Com o painel aberto: a noite anda enquanto se segura.
    pub fn tick_machine_panel(&mut self, delta: f32, c: Controls) {
        let t = self.tuning.machine;
        if c.use_pressed {
            self.use_machine()
        }
        let way = if self.machine.is_playing() && self.machine.writing <= 0.0 { c.right.clamp(-1.0, 1.0) } else { 0.0 };
        let pace = if c.run { t.fast } else { t.slow };
        self.machine.speed = move_toward(self.machine.speed, way * pace, delta * t.fast * 5.0);
        let (from, to) = (self.machine.at, (self.machine.at + self.machine.speed * delta).clamp(0.0, t.night_seconds));
        self.machine.at = to;
        if from == to {
            return;
        }
        // A fita que corre se ouve mesmo com a tela preta: um toque por segundo, mais agudo para a frente.
        if from.floor() != to.floor() {
            let pitch = if to > from { 1.7 } else { 1.2 };
            self.cues.push(Cue::Sound { id: S_SWITCH, at: Some(Office::machine_mouth()), db: -18.0, pitch })
        }
        let is_fast = self.machine.speed.abs() > t.slow * 1.2;
        self.machine.noise_left -= delta;
        if self.machine.noise_left <= 0.0 {
            self.machine.noise_left = 0.4;
            self.make_noise(MACHINE.at, if is_fast { t.fast_noise } else { t.slow_noise })
        }
        let db = if is_fast { 2.0 } else { -5.0 };
        for beat in BEATS {
            // O motor começa a subir antes de firmar.
            let lead = if beat == Beat::Spin { 1.6 } else { 0.0 };
            let when = self.puzzles.solutions.beat_at(beat) - lead;
            let id = [S_MACHINE_POWER, S_MACHINE_SPIN, S_MACHINE_CALL, S_RACKS_FALL, S_MACHINE_RESTART][beat as usize];
            if from < when && to >= when {
                self.sound(id, Office::machine_mouth(), db)
            } else if from >= when && to < when {
                self.cues.push(Cue::Sound { id, at: Some(Office::machine_mouth()), db: db - 3.0, pitch: 0.8 })
            }
        }
    }

    /// A cada passo do jogo, aberta ou não.
    pub fn tick_machine(&mut self, delta: f32) {
        let t = self.tuning.machine;
        self.machine.thrown = (self.machine.thrown - delta * 1.6).max(0.0);
        self.machine.pulled = move_toward(self.machine.pulled, f32::from(self.machine.is_fed()), delta * 1.6);
        self.machine.writing = (self.machine.writing - delta).max(0.0);
        self.machine.refused = (self.machine.refused - delta / t.refuse_seconds).max(0.0);
        if self.panel != Some(Panel::Machine) {
            self.machine.speed = 0.0
        }
        if self.machine.settling > 0.0 {
            self.machine.settling -= delta;
            if self.machine.settling <= 0.0 {
                self.weigh_the_disc()
            }
        }
        if self.marcos.has(Marco::FirstDrive) {
            self.machine.decoded = (self.machine.decoded + delta / t.line_seconds).min(READ_LINES);
            if self.machine.decoded >= READ_LINES && self.reading == Reading::None {
                self.begin_reading_scene()
            }
        }
        // O disco dela e, quando ela chama, o zumbido de sempre.
        if self.panel == Some(Panel::Machine) && self.machine.is_playing() {
            let n = self.puzzles.solutions.night_at(self.machine.at);
            let hurry = (self.machine.speed.abs() / t.fast).min(1.0);
            if n.spin > 0.0 {
                let db = -20.0 + 8.0 * n.spin * n.glow + 10.0 * hurry;
                self.cues.push(Cue::Keep { id: S_MACHINE_RUN, at: Office::machine_mouth(), db })
            }
        }
    }

    /// O que quem leu o papel faria agora, para quem joga sozinho: `None` é só esperar. `knows` já sabe onde cada
    /// momento fica; quem não sabe vai devagar e para onde a máquina der sinal.
    pub fn machine_hands(&self, knows: bool) -> Controls {
        let m = &self.machine;
        let touch = Controls { use_pressed: true, ..Controls::default() };
        if m.settling > 0.0 || m.writing > 0.0 {
            return Controls::default();
        }
        if self.marcos.has(Marco::FirstDrive) {
            return Controls::default();
        }
        if !m.is_playing() {
            return touch;
        }
        let s = &self.puzzles.solutions;
        let wanted = BEATS[m.pieces as usize];
        if s.beat_near(m.at) == Some(wanted) && (knows || m.at >= s.beat_at(wanted) + 0.4) {
            return if m.speed.abs() < 0.2 { touch } else { Controls::default() };
        }
        let gap = s.beat_at(wanted) + 0.6 - m.at;
        let run = if knows { gap.abs() > 2.5 } else { false };
        Controls { right: gap.signum(), run, ..Controls::default() }
    }
}

// --- O que a tela mostra

/// Os três momentos, como estão no papel de instalação: quem já o leu o prende debaixo da tela.
pub const MOMENTS: [&str; 3] = ["quando deram força", "quando o disco pegou giro", "quando ela chamou"];

/// Linhas e colunas da tela, em três blocos.
pub const ROWS: usize = 12;
pub const COLUMNS: usize = 28;
/// Uma barra da tela alinhada, e o vão preto depois dela.
pub const BAR: usize = 4;
pub const BAR_STEP: usize = 7;
/// As luzes da frente, num quadrado.
pub const LAMPS: usize = 7;
const SYMBOLS: &[u8] = b"0123456789ABCDEF#%&*+=<>/";
/// O que o primeiro terço diz.
pub const FIRST_THIRD: [&str; 4] = ["TAREFA 0001", "FECHAR AS SAIDAS", "CHAMAR ATE ALGUEM RESPONDER", "ELE AINDA ESTA CHEGANDO"];

/// Um acaso que é sempre o mesmo para a mesma conta.
fn chance(a: usize, b: usize, c: usize) -> usize {
    let mut x = (a as u32).wrapping_mul(0x9E37_79B1) ^ (b as u32).wrapping_mul(0x85EB_CA77) ^ (c as u32).wrapping_mul(0xC2B2_AE3D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    (x ^ (x >> 13)) as usize
}

fn symbol_of(luck: usize) -> char {
    char::from(SYMBOLS[luck % SYMBOLS.len()])
}

/// Uma casa da tela: o que está escrito nela, se já é palavra, e quanto saiu do lugar.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cell {
    pub letter: char,
    pub is_word: bool,
    /// De um pedaço já copiado.
    pub is_kept: bool,
    pub off: (f32, f32),
}

/// A força de uma luz da frente. O desenho delas diz em que parte da noite se está, mesmo de longe: todas acesas, só um
/// anel, com o disco firme, e colunas, quando ela chama.
pub fn lamp_level(n: &Night, row: usize, column: usize) -> f32 {
    let middle = (LAMPS / 2) as f32;
    let far = (row as f32 - middle).hypot(column as f32 - middle);
    let ring = f32::from((2.2..3.7).contains(&far));
    let bars = f32::from(column.is_multiple_of(2));
    let mixed = 1.0 + (ring - 1.0) * (1.0 - n.trembling);
    let lit = mixed + (bars - mixed) * n.aligned;
    let come = (n.lamps * (LAMPS * LAMPS) as f32 - (row * LAMPS + column) as f32).clamp(0.0, 1.0);
    lit * come * n.glow
}

/// Parada, ela mostra o que faz desde aquela noite: chama.
pub const IDLE: Night = Night { lamps: 1.0, glow: 1.0, shown: 1.0, trembling: 0.0, aligned: 1.0, spin: 0.0 };

/// Quanto dos símbolos há na tela enquanto estão soltos.
const LOOSE: f32 = 0.5;

/// O que a tela mostra agora numa casa; `None` é preto.
pub fn cell_of(o: &Office, row: usize, column: usize) -> Option<Cell> {
    let m = &o.machine;
    let own = chance(row, column, 7);
    let cell = |letter: char| Some(Cell { letter, is_word: false, is_kept: false, off: (0.0, 0.0) });
    if row < 4 && m.decoded > row as f32 {
        // Da esquerda para a direita, uma casa atrás da outra.
        let reached = (m.decoded - row as f32) * COLUMNS as f32;
        if (column as f32) < reached {
            let letter = FIRST_THIRD[row].chars().nth(column).filter(|c| *c != ' ')?;
            return Some(Cell { letter, is_word: true, is_kept: false, off: (0.0, 0.0) });
        }
    }
    // O que já foi copiado fica parado e claro, aconteça o que acontecer com o resto.
    if row < m.kept_rows() {
        return Some(Cell { letter: symbol_of(own), is_word: false, is_kept: true, off: (0.0, 0.0) });
    }
    let turn = (o.elapsed * 7.0) as usize;
    if !m.is_playing() {
        // Com o disco certo, cada um para no lugar dele.
        if m.is_fed() {
            return cell(symbol_of(own));
        }
        // Embaralha-se sem pressa, de cada vez poucas casas, e treme.
        let wait = 5 + own % 23;
        let shiver = |pace: f32, from: usize| 1.6 * (o.elapsed * pace + (from % 628) as f32 * 0.01).sin();
        let letter = symbol_of(chance(row, column, (turn + own % wait) / wait));
        return Some(Cell { letter, is_word: false, is_kept: false, off: (shiver(9.0, own), shiver(11.0, own / 7)) });
    }
    let n = o.machine_night();
    if (own % 997) as f32 / 997.0 >= n.shown * (LOOSE + (1.0 - LOOSE) * (1.0 - n.trembling)) {
        return None;
    }
    if (chance(column, row, 3) % 991) as f32 / 991.0 < n.aligned {
        // Em colunas: barras com a mesma coisa de cima a baixo, e preto entre elas.
        return if column % BAR_STEP < BAR { cell(symbol_of(chance(column, 1, 1))) } else { None };
    }
    if n.trembling <= 0.0 {
        return cell(symbol_of(own));
    }
    // Soltos: cada um vagueia longe da casa dele, sem linha nem coluna.
    let (a, b) = ((chance(row, column, 11) % 628) as f32 * 0.01, (chance(row, column, 12) % 628) as f32 * 0.01);
    let wander = |from: f32, pace: f32| (from + o.elapsed * pace).sin() * n.trembling;
    let off = (15.0 * wander(a, 1.9) + 4.0 * wander(b, 7.0), 11.0 * wander(b, 2.3) + 3.0 * wander(a, 8.0));
    Some(Cell { letter: symbol_of(own), is_word: false, is_kept: false, off })
}

/// O que se vê dela da sala: menos linhas, com letras maiores. Os símbolos, e o que já virou palavra.
pub fn far_rows(is_read: bool) -> (String, String) {
    const FAR: (usize, usize) = (7, 17);
    let row = |r: usize| (0..FAR.1).map(|c| symbol_of(chance(r, c, 7))).collect::<String>();
    let words = if is_read { &FIRST_THIRD[..2] } else { &[] };
    let ciphered: Vec<String> = (0..FAR.0).map(|r| if r < words.len() { " ".to_string() } else { row(r) }).collect();
    (ciphered.join("\n"), words.join("\n"))
}

// --- O que se vê no andar

const CREAM: Look = Look { tint: v3(0.6, 0.57, 0.47), ..METAL };
const SEAM: Look = Look { tint: v3(0.07, 0.07, 0.065), ..METAL };

impl Mesh {
    /// Um armário bege, largo, de outro tempo: a tela funda, a gaveta do disco e três entradas com plaquinhas. A frente é +Z.
    pub fn old_machine(&mut self, _: u64) {
        let size = MACHINE_SIZE;
        self.soft(HERE, size, v3(0.0, size.y * 0.5, 0.0), 0.02, CREAM);
        let front = at_point(HERE, 0.0, 0.0, size.z * 0.5);
        self.box_of(front, v3(0.68, 0.6, 0.02), v3(-0.13, 1.32, 0.006), SEAM);
        self.box_of(front, v3(0.6, 0.5, 0.012), v3(-0.13, 1.32, 0.014), Look { tint: v3(0.035, 0.042, 0.035), ..SCREEN_BLANK });
        // À direita, a janela do disco e, embaixo, o quadrado das luzes, apagadas.
        self.box_of(front, v3(0.24, 0.24, 0.012), v3(0.38, 1.49, 0.004), SEAM);
        self.box_of(front, v3(0.19, 0.19, 0.012), v3(0.38, 1.49, 0.008), HOLE);
        for i in 0..LAMPS * LAMPS {
            let (x, y) = ((i % LAMPS) as f32, (i / LAMPS) as f32);
            self.box_of(front, v3(0.022, 0.022, 0.01), v3(0.287 + 0.031 * x, 1.31 - 0.031 * y, 0.006), SEAM)
        }
        // A gaveta do disco, e a boca em que se grava.
        self.box_of(front, v3(0.3, 0.15, 0.03), v3(-0.24, 0.84, 0.01), Look { tint: grey(0.3), ..METAL });
        self.box_of(front, v3(0.2, 0.05, 0.02), v3(-0.24, 0.85, 0.02), HOLE);
        self.box_of(front, v3(0.05, 0.02, 0.012), v3(-0.24, 0.735, 0.006), HOLE);
        for (i, x) in [0.06_f32, 0.2, 0.34].into_iter().enumerate() {
            self.box_of(front, v3(0.045, 0.018, 0.012), v3(x, 0.83, 0.006), HOLE);
            // A terceira plaquinha foi arrancada: ficou a cola.
            let plate = if i < 2 { SHEET } else { Look { tint: v3(0.36, 0.33, 0.25), ..METAL } };
            self.box_of(front, v3(0.1, 0.03, 0.004), v3(x, 0.885, 0.004), plate);
            if i < 2 {
                self.box_of(front, v3(0.07, 0.007, 0.002), v3(x, 0.885, 0.007), Look { tint: grey(0.12), ..SHEET })
            }
        }
        for i in 0..7 {
            self.box_of(front, v3(0.8, 0.018, 0.01), v3(0.0, 0.2 + 0.06 * i as f32, 0.002), SEAM)
        }
        self.corner_screws(at_point(front, 0.0, size.y * 0.5, 0.0), (size.x, size.y), 0.04, 0.01);
        for x in [-0.4_f32, -0.3, 0.42] {
            self.wire(HERE, &[(x, 0.08, 0.3), (x * 1.3, 0.02, 0.45), (x * 2.1, 0.02, 0.3), (x * 2.9, 0.02, -0.2)], 0.018, 5, PLASTIC_DARK)
        }
    }
}
