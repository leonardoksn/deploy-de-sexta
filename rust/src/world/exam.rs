//! O inventário aberto e o exame de um item: o que há em cada fileira, onde fica cada vaga, o que o cursor e as
//! teclas fazem e para que lado o item está virado. Nada aqui desenha: as telas estão em `gfx/pack_screen.rs` e
//! `gfx/exam_screen.rs`.
//!
//! As medidas são as do bloco de 320 por 240, como o mouse conta.

use crate::prelude::*;

/// Quanto o item gira de cada vez. É de propósito: ele anda em degraus, como nos jogos da época.
pub const TURN_STEP: i32 = 5;
/// Até onde ele se inclina para cima e para baixo.
pub const TILT_LIMIT: i32 = 65;
/// Os degraus de aproximar: do mais longe ao mais perto.
pub const ZOOM_FAR: i32 = -2;
pub const ZOOM_NEAR: i32 = 5;
/// Graus por ponto da janela que o mouse anda, ao arrastar: o mesmo em qualquer tamanho de janela.
pub const DRAG_TURN: f32 = 0.6;
/// Com a tecla no fundo: quanto espera antes de repetir, e de quanto em quanto tempo repete.
const HOLD_WAIT: f32 = 0.22;
const HOLD_EVERY: f32 = 0.045;

/// Quantas vagas de papel cabem numa linha, e quantas linhas.
pub const PAPER_COLUMNS: usize = 10;

/// Uma coisa do inventário.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kept {
    /// Da mochila.
    Carried(Thing),
    /// Dos bolsos.
    Pocket(Find),
    /// Um papel ou objeto de pista já lido.
    Paper(Clue),
    /// O que está escrito pelo mercado. Lê-se no lugar, e não se leva.
    Sheet(MarketSheet),
    /// O disco de backup que se leva.
    Disc(u8),
    /// O caderno: folheia-se, e não gira.
    Notebook,
}

/// As fileiras do inventário, de cima para baixo.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Tier {
    #[default]
    Pack,
    Pockets,
    Papers,
}

/// As seções em que o inventário se divide na tela, de cima para baixo. A mochila continua uma só, com as mesmas
/// vagas: a seção em que uma vaga aparece depende do que há nela.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Section {
    Weapons,
    /// O que se gasta ou se arremessa, e as vagas livres.
    Items,
    /// As chaves e o que está nos bolsos.
    Keys,
    Papers,
}

pub const SECTIONS: [Section; 4] = [Section::Weapons, Section::Items, Section::Keys, Section::Papers];

impl Section {
    pub fn of(thing: Thing) -> Section {
        match thing {
            Thing::Crowbar | Thing::Gun | Thing::Rounds => Section::Weapons,
            Thing::Key => Section::Keys,
            Thing::Mug | Thing::Stapler | Thing::Fuse | Thing::Bandage => Section::Items,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Section::Weapons => "ARMAS",
            Section::Items => "ITENS DE USO",
            Section::Keys => "ITENS-CHAVE",
            Section::Papers => "DOCUMENTOS",
        }
    }

    /// Onde fica a barra com o nome dela.
    pub fn top(self) -> f32 {
        [18.0, 59.0, 100.0, 157.0][self as usize]
    }

    /// O lado das vagas e quantas cabem numa linha.
    fn cells(self) -> (f32, usize) {
        match self {
            Section::Weapons | Section::Items => (CELL_SIDE, PACK_SLOTS),
            Section::Keys => (KEY_SIDE, 9),
            Section::Papers => (PAPER_SIDE, PAPER_COLUMNS),
        }
    }

    /// A `n`-ésima vaga dela.
    fn cell(self, n: usize) -> Area {
        let (side, columns) = self.cells();
        let (x, z) = ((n % columns) as f32, (n / columns) as f32);
        area(8.0 + (side + 2.0) * x, self.top() + SECTION_HEAD + (side + 2.0) * z, side, side)
    }
}

/// A altura da barra do nome de uma seção, com o vão até as vagas.
pub const SECTION_HEAD: f32 = 12.0;

/// Um botão da ficha do item escolhido.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CardKey {
    Examine,
    Hold,
    Drop,
}

pub const CARD_KEYS: [CardKey; 3] = [CardKey::Examine, CardKey::Hold, CardKey::Drop];

/// O que há debaixo do cursor no inventário.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Spot {
    Cell(Tier, usize),
    Key(CardKey),
    /// O `Esc` do canto, que fecha.
    Leave,
}

const fn area(x: f32, z: f32, width: f32, depth: f32) -> Area {
    Area { x, z, width, depth }
}

/// A ficha do item, à direita.
pub const CARD: Area = area(202.0, 18.0, 114.0, 188.0);
/// Onde o item aparece no exame, e a faixa de baixo com o nome e a descrição.
pub const STAGE: Area = area(0.0, 0.0, 320.0, 200.0);
/// Onde acaba a legenda do item: o nome e a frase dele, sem painel, no pé da tela.
pub const LEGEND_FOOT: f32 = 238.0;
/// O `Esc` pequeno do canto, que se clica para guardar o item: no alto, à direita.
pub const EXAM_LEAVE: Area = area(294.0, 3.0, 23.0, 13.0);
/// O do inventário, na barra do título.
pub const PACK_LEAVE: Area = area(294.0, 2.0, 23.0, 13.0);
/// Quanto o mouse pode andar, em pontos da janela, entre apertar e soltar para ainda ser um clique.
const CLICK_SLACK: f32 = 6.0;

/// O lado das vagas de arma e de item, das chaves e dos papéis.
const CELL_SIDE: f32 = 26.0;
const KEY_SIDE: f32 = 19.0;
pub const PAPER_SIDE: f32 = 17.0;

pub fn card_key_area(key: CardKey) -> Area {
    // De baixo para cima: examinar é o que todo item tem.
    area(CARD.x + 6.0, CARD.z + CARD.depth - 18.0 - 15.0 * key as usize as f32, CARD.width - 12.0, 13.0)
}

fn holds(a: Area, (x, y): (f32, f32)) -> bool {
    x >= a.x && x < a.x + a.width && y >= a.z && y < a.z + a.depth
}

/// O que o ponteiro e as teclas que não andam fizeram num quadro, nas medidas do bloco.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct PackTouch {
    pub at: (f32, f32),
    pub moved: bool,
    pub click: bool,
    pub held: bool,
    /// Quanto o mouse andou neste quadro, em pontos da janela, para a direita e para baixo. Não é a diferença de
    /// `at`: com o cursor parado na beirada da janela, o arrasto continua.
    pub dragged: (f32, f32),
    /// `V`: vira o item ao contrário.
    pub flip: bool,
    /// A roda do mouse: para a frente aproxima.
    pub wheel: i32,
    /// As setas no fundo: para a direita e para cima.
    pub spin: (i32, i32),
}

/// Um item diante dos olhos.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Exam {
    pub item: Kept,
    /// Em graus, sempre um múltiplo de `TURN_STEP`: de 0 a 355 em volta, e de `-TILT_LIMIT` a `TILT_LIMIT`.
    pub yaw: i32,
    pub pitch: i32,
    pub zoom: i32,
    /// A página do caderno.
    pub page: usize,
    /// Pego do andar agora, e não reaberto do inventário: largar volta ao andar.
    pub from_floor: bool,
    /// O cursor está em cima do `Esc` do canto.
    pub hover: bool,
    /// O botão do mouse desceu em cima do `Esc`, e quanto o mouse andou desde então.
    pressed_leave: bool,
    swept: f32,
    /// Para onde o arrasto aponta, em graus sem degrau: o item mostra o degrau mais perto disto.
    aim: (f32, f32),
    is_dragging: bool,
    /// Quanto falta para a tecla no fundo repetir.
    hold_left: f32,
}

impl Exam {
    pub fn of(item: Kept, from_floor: bool) -> Exam {
        // Um papel vem de frente, para ser lido; uma coisa, de três quartos, para se ver que tem volume.
        let (yaw, pitch) = if matches!(item, Kept::Paper(_) | Kept::Sheet(_)) { (0, 0) } else { (25, 10) };
        // O modelo de uma coisa é medido para caber inteiro de qualquer lado: o que é baixo e comprido, ou pequeno,
        // começa mais perto.
        let zoom = match item {
            Kept::Carried(Thing::Key) | Kept::Pocket(Find::StorageKey | Find::PantryKey | Find::ServiceKey) => 2,
            Kept::Carried(Thing::Stapler | Thing::Mug | Thing::Bandage) => 1,
            _ => 0,
        };
        Exam {
            item,
            yaw,
            pitch,
            zoom,
            page: 0,
            from_floor,
            hover: false,
            pressed_leave: false,
            swept: 0.0,
            aim: (0.0, 0.0),
            is_dragging: false,
            hold_left: 0.0,
        }
    }

    /// Se o lado de trás é o que está à vista.
    pub fn shows_back(&self) -> bool {
        self.yaw > 90 && self.yaw < 270
    }

    /// Gira em degraus inteiros: para a direita e para cima.
    pub fn turn(&mut self, right: i32, up: i32) {
        self.yaw = (self.yaw + right * TURN_STEP).rem_euclid(360);
        self.pitch = (self.pitch + up * TURN_STEP).clamp(-TILT_LIMIT, TILT_LIMIT)
    }

    pub fn flip(&mut self) {
        self.yaw = (self.yaw + 180).rem_euclid(360)
    }

    /// Devolve se mudou.
    pub fn zoom_by(&mut self, steps: i32) -> bool {
        let before = self.zoom;
        self.zoom = (self.zoom + steps).clamp(ZOOM_FAR, ZOOM_NEAR);
        self.zoom != before
    }

    /// Quantas vezes maior que o normal.
    pub fn scale(&self) -> f32 {
        1.0 + 0.15 * self.zoom as f32
    }
}

/// A linha de `clue_text` em que começa o que está escrito no verso. Quem não tem nada atrás devolve o fim.
pub fn clue_back_from(clue: Clue) -> usize {
    match clue {
        Clue::Card | Clue::Photo => 1,
        Clue::Receipt | Clue::Badge => 2,
        _ => usize::MAX,
    }
}

impl Kept {
    pub fn name(self, s: &Solutions) -> String {
        match self {
            Kept::Carried(thing) => capital(thing.name()),
            Kept::Pocket(find) => capital(find.name()),
            Kept::Paper(clue) => clue_text(clue, s).0.to_string(),
            Kept::Sheet(sheet) => sheet.title().to_string(),
            Kept::Disc(disc) => format!("Disco de {}", disc_label(disc)),
            Kept::Notebook => "Caderno".to_string(),
        }
    }

    /// Uma frase sobre o lado que está à vista.
    pub fn told(self, back: bool) -> String {
        let (front, behind) = self.sides();
        (if back { behind } else { front }).to_string()
    }

    /// O que se diz da frente e do verso.
    fn sides(self) -> (&'static str, &'static str) {
        match self {
            Kept::Carried(Thing::Mug) => {
                ("Caneca. O barulho dela quebrando se ouve longe.", "No fundo, um resto de café seco. Nada escrito.")
            }
            Kept::Carried(Thing::Stapler) => {
                ("Grampeador. Faz menos barulho, e dá para pegar de volta.", "Embaixo, a etiqueta de patrimônio descascou.")
            }
            Kept::Carried(Thing::Fuse) => {
                ("Fusível de vidro. Religa as luzes de um setor.", "Do outro lado, o filamento inteiro. Este ainda serve.")
            }
            Kept::Carried(Thing::Bandage) => {
                ("Gaze e uma faixa enrolada. Fecha um corte fundo.", "Atrás, o lacre inteiro. A data de validade se apagou.")
            }
            Kept::Carried(Thing::Crowbar) => {
                ("Pé de cabra. Na mão, força o que está emperrado.", "Na outra face, a tinta lascada e um nome riscado a prego.")
            }
            Kept::Carried(Thing::Gun) => {
                ("O revólver que estava trancado na Vigilância.", "Do outro lado, o número de série raspado.")
            }
            Kept::Carried(Thing::Rounds) => {
                ("Cartuchos do revólver, numa caixa aberta.", "Embaixo, o papelão úmido. Os cartuchos estão secos.")
            }
            Kept::Carried(Thing::Key) | Kept::Pocket(Find::ServiceKey) => (
                "Uma chave num chaveiro vermelho. É a da escada de serviço.",
                "Atrás do chaveiro, nada. Nem nome, nem porta.",
            ),
            Kept::Pocket(Find::FirstBadge) => (
                "O crachá esquecido no balcão. O acesso dele continua valendo.",
                "Colado atrás, um bilhete para quem achar.",
            ),
            Kept::Pocket(Find::Adapter) => (
                "De USB para USB-C. Estava na minha mesa, junto da agenda.",
                "Nada escrito. O plástico ficou amarelo de um lado.",
            ),
            Kept::Pocket(Find::Drive) => (
                "Um pendrive preto. Na etiqueta: \"Parte 1. Escritório. Vazio.\"",
                "Embaixo, só o plástico riscado.",
            ),
            Kept::Pocket(Find::StorageKey) => (
                "Uma chave pequena, de cadeado. Tem algo colado do outro lado.",
                "Uma fita crepe, escrita a caneta: \"DEP.\" É a do depósito.",
            ),
            Kept::Pocket(Find::PantryKey) => (
                "Chave chata, de armário de cozinha.",
                "Do outro lado, gordura e um número gasto. Nada que ajude.",
            ),
            Kept::Pocket(Find::Card) => (
                "A segunda via do meu crachá. A foto saiu toda preta.",
                "No verso, as regras de uso em letra miúda.",
            ),
            Kept::Pocket(Find::Bag) => ("Uma bolsa de lona, de alça comprida.", "Atrás, um bolso vazio."),
            Kept::Pocket(Find::Plan) => ("A planta do andar, dobrada em quatro.", "O verso em branco."),
            Kept::Sheet(_) => ("", "Verso em branco."),
            Kept::Notebook => ("O que eu vi esta noite, com a hora.", "A capa preta, gasta nos cantos."),
            Kept::Disc(_) => ("Um disco de backup, no estojo. Cada um guarda um mês.", "Atrás, o plástico liso."),
            Kept::Paper(Clue::Email) => {
                ("Um e-mail do TI para o RH, com uma resposta à caneta no pé.", "Verso em branco. Só a marca de uma caneca.")
            }
            Kept::Paper(Clue::Card) => (
                "Um cartão vermelho, com a frente impressa. Falta ver o que escreveram do outro lado.",
                "Do outro lado, à caneta: um dia, e quem assina.",
            ),
            Kept::Paper(Clue::Roster) => {
                ("A escala de plantão, com as folgas marcadas.", "Atrás, quatro furos de tachinha e mais nada.")
            }
            Kept::Paper(Clue::Receipt) => {
                ("Uma via de recibo. Diz quem ficou com uma chave.", "Atrás, a letra dela: onde a chave ficou.")
            }
            Kept::Paper(Clue::Tag) => (
                "A frente do aparelho da estante, com as portas anotadas em fita.",
                "Por trás, só o plástico e a poeira da estante.",
            ),
            Kept::Paper(Clue::Planner) => ("A agenda do suporte, aberta na sexta.", "A capa, de couro falso, gasta nos cantos."),
            Kept::Paper(Clue::Badge) => {
                ("Crachá de plástico, com a foto meio apagada.", "Colado atrás, um bilhete para quem achar.")
            }
            Kept::Paper(Clue::WorkOrder) => {
                ("A via rosa de uma ordem de serviço do eletricista.", "No verso, o carbono borrado da via de cima.")
            }
            Kept::Paper(Clue::Minutes) => {
                ("As reservas do dia, como estavam no quadro branco da reunião.", "As costas do quadro: chapa e dois ganchos.")
            }
            Kept::Paper(Clue::Legend) => {
                ("O cartão plastificado que fica ao lado do quadro geral.", "O verso, sem nada. O plástico amarelou.")
            }
            Kept::Paper(Clue::Install) => (
                "Uma folha antiga, de quem instalou os servidores.",
                "Atrás, a tinta da parede, que saiu com a fita.",
            ),
            Kept::Paper(Clue::Photo) => {
                ("A máquina velha, ligada. Na parede, um calendário.", "Atrás, uma frase à caneta.")
            }
        }
    }
}

impl Office {
    /// A frase do item diante dos olhos.
    pub fn exam_told(&self, exam: &Exam) -> String {
        match exam.item {
            Kept::Carried(Thing::Gun) if !exam.shows_back() => self.gun_examined(),
            item @ Kept::Carried(Thing::Rounds) if !exam.shows_back() => {
                format!("{} Na mochila: {}.", item.told(false), self.pack.cartridges())
            }
            item => item.told(exam.shows_back()),
        }
    }

    /// O que está nos bolsos e se pode examinar. A planta tem a tela dela, a bolsa se vê nas vagas, e o crachá esquecido
    /// está entre os papéis lidos.
    pub fn pocket_items(&self) -> Vec<Kept> {
        let is_plugged = self.machine.plug != Plug::Away;
        let finds = FINDS.into_iter().filter(|find| !(is_plugged && *find == Find::Drive)).filter(|find| !matches!(find, Find::Plan | Find::Bag | Find::FirstBadge) && self.pockets.has(*find)).map(Kept::Pocket);
        finds.chain(self.discs.carried.map(Kept::Disc)).collect()
    }

    /// Os papéis e objetos de pista já lidos, pela ordem de `CLUES`.
    pub fn paper_items(&self) -> Vec<Kept> {
        // O caderno na frente, sempre na mesma vaga. É do escritório.
        let notebook = (self.map == Map::Office).then_some(Kept::Notebook);
        notebook.into_iter().chain(CLUES.into_iter().filter(|clue| self.puzzles.has_read(*clue)).map(Kept::Paper)).collect()
    }

    /// O que há numa fileira. Uma vaga vazia da mochila também se escolhe.
    pub fn row_items(&self, row: Tier) -> Vec<Option<Kept>> {
        match row {
            Tier::Pack => self.pack.slots[..self.pack_slots()].iter().map(|slot| slot.map(|carried| Kept::Carried(carried.thing))).collect(),
            Tier::Pockets => self.pocket_items().into_iter().map(Some).collect(),
            Tier::Papers => self.paper_items().into_iter().map(Some).collect(),
        }
    }

    /// As vagas de cada seção, na ordem em que aparecem: a fileira e a posição de cada uma. Na mochila, as vagas
    /// livres vêm depois dos itens de uso, e é ali que se vê quanto ainda cabe.
    pub fn section_cells(&self, section: Section) -> Vec<(Tier, usize)> {
        let slots = &self.pack.slots[..self.pack_slots()];
        let of_pack = |wanted: Option<Section>| {
            let fits = move |i: &usize| slots[*i].map(|carried| Section::of(carried.thing)) == wanted;
            (0..slots.len()).filter(fits).map(|i| (Tier::Pack, i))
        };
        match section {
            Section::Weapons => of_pack(Some(section)).collect(),
            Section::Items => of_pack(Some(section)).chain(of_pack(None)).collect(),
            Section::Keys => {
                let pockets = (0..self.pocket_items().len()).map(|i| (Tier::Pockets, i));
                of_pack(Some(section)).chain(pockets).collect()
            }
            Section::Papers => (0..self.paper_items().len()).map(|i| (Tier::Papers, i)).collect(),
        }
    }

    /// Todas as vagas da tela, na ordem de leitura, com o lugar de cada uma.
    pub fn cells(&self) -> Vec<((Tier, usize), Area)> {
        let of = |section: Section| {
            self.section_cells(section).into_iter().enumerate().map(move |(n, cell)| (cell, section.cell(n)))
        };
        SECTIONS.into_iter().flat_map(of).collect()
    }

    /// Onde fica uma vaga. Uma que não está na tela não toma lugar nenhum.
    pub fn cell_area(&self, row: Tier, i: usize) -> Area {
        self.cells().into_iter().find(|(cell, _)| *cell == (row, i)).map_or(area(0.0, 0.0, 0.0, 0.0), |(_, a)| a)
    }

    /// Onde o cursor está: a fileira e a vaga dela.
    pub fn chosen_cell(&self) -> (Tier, usize) {
        let pack = &self.pack;
        match pack.row {
            Tier::Pack => (Tier::Pack, pack.cursor),
            row => (row, pack.column.min(self.row_items(row).len().saturating_sub(1))),
        }
    }

    pub fn chosen_item(&self) -> Option<Kept> {
        let (row, i) = self.chosen_cell();
        self.row_items(row).get(i).copied().flatten()
    }

    /// O item que está sendo examinado, com a mochila aberta ou recém-pego do andar.
    pub fn exam(&self) -> Option<&Exam> {
        let is_shown = self.pack.is_open || matches!(self.panel, Some(Panel::Clue(_) | Panel::Sheet(_)));
        self.pack.exam.as_ref().filter(|_| is_shown)
    }

    /// Se o mouse é do inventário ou do exame, e não de quem olha em volta.
    pub fn wants_cursor(&self) -> bool {
        self.pack.is_open || matches!(self.panel, Some(Panel::Clue(_) | Panel::Sheet(_)))
    }

    /// O que o cursor toca no inventário.
    pub fn spot_at(&self, at: (f32, f32)) -> Option<Spot> {
        if holds(PACK_LEAVE, at) {
            return Some(Spot::Leave);
        }
        let key = CARD_KEYS.into_iter().find(|key| self.card_has(*key) && holds(card_key_area(*key), at));
        key.map(Spot::Key).or_else(|| {
            let under = self.cells().into_iter().find(|(_, a)| holds(*a, at));
            under.map(|((row, i), _)| Spot::Cell(row, i))
        })
    }

    /// Os botões que a ficha mostra para o item escolhido.
    pub fn card_has(&self, key: CardKey) -> bool {
        match (key, self.chosen_item()) {
            (_, None) => false,
            (CardKey::Examine, Some(_)) => true,
            (CardKey::Hold | CardKey::Drop, Some(item)) => matches!(item, Kept::Carried(_)),
        }
    }

    /// O mouse e as teclas que não andam, para o inventário e o exame, num quadro da janela.
    ///
    /// As regras andam em passos de tempo fixo, e um quadro pode não ter passo nenhum, ou ter dois. Por isso o
    /// que acontece uma vez só (o clique, o `V`, a roda, o quanto o mouse andou) se junta até um passo o usar: se
    /// cada quadro apagasse o anterior, o clique dado num quadro sem passo sumia e o arrasto nem começava.
    pub fn touch_pack(&mut self, touch: PackTouch) {
        let was = self.pack.touch;
        let dragged = match (touch.click, touch.held) {
            // O que o mouse andou antes de o botão descer não é arrasto.
            (true, _) => touch.dragged,
            (false, true) => (was.dragged.0 + touch.dragged.0, was.dragged.1 + touch.dragged.1),
            (false, false) => was.dragged,
        };
        self.pack.touch = PackTouch {
            at: touch.at,
            moved: was.moved || touch.moved,
            click: was.click || touch.click,
            held: touch.held,
            dragged,
            flip: was.flip || touch.flip,
            wheel: was.wheel + touch.wheel,
            spin: touch.spin,
        }
    }

    /// O toque para este passo. Fica o que dura (onde o cursor está, o botão e as setas no fundo), para o
    /// segundo passo de um mesmo quadro não achar que o botão foi solto.
    pub(crate) fn take_touch(&mut self) -> PackTouch {
        let touch = self.pack.touch;
        self.pack.touch = PackTouch { at: touch.at, held: touch.held, spin: touch.spin, ..PackTouch::default() };
        touch
    }

    /// Põe o item diante dos olhos.
    pub fn examine(&mut self, item: Kept, from_floor: bool) {
        let page = if item == Kept::Notebook { self.newest_page() } else { 0 };
        self.pack.exam = Some(Exam { page, ..Exam::of(item, from_floor) });
        // O clique que abriu não é o começo de um arrasto.
        self.pack.touch = PackTouch { at: self.pack.touch.at, ..PackTouch::default() };
        self.sting(S_PICKUP, -10.0)
    }

    /// Para os lados, segue a ordem de leitura e passa de uma seção à outra; para cima e para baixo, vai à vaga
    /// mais perto da linha vizinha.
    fn move_cursor(&mut self, step: i32, lift: i32) {
        let cells = self.cells();
        let chosen = self.chosen_cell();
        let Some(mut at) = cells.iter().position(|(cell, _)| *cell == chosen) else { return };
        if step != 0 {
            at = (at as i32 + step).rem_euclid(cells.len() as i32) as usize
        }
        if lift != 0 {
            let mut lines: Vec<f32> = cells.iter().map(|(_, a)| a.z).collect();
            lines.dedup();
            let from = cells[at].1;
            let line = lines.iter().position(|z| *z == from.z).unwrap_or(0);
            let next = lines[(line as i32 + lift).rem_euclid(lines.len() as i32) as usize];
            let off = |a: Area| (a.x + a.width * 0.5 - from.x - from.width * 0.5).abs();
            let in_line = (0..cells.len()).filter(|i| cells[*i].1.z == next);
            at = in_line.min_by(|a, b| off(cells[*a].1).total_cmp(&off(cells[*b].1))).unwrap_or(at)
        }
        let (row, i) = cells[at].0;
        self.choose_cell(row, i)
    }

    fn choose_cell(&mut self, row: Tier, i: usize) {
        self.pack.row = row;
        match row {
            Tier::Pack => self.pack.cursor = i.min(self.pack_slots() - 1),
            _ => self.pack.column = i,
        }
    }

    /// O que as teclas e o mouse fazem com o inventário aberto.
    pub(crate) fn browse_pack(&mut self, delta: f32, c: Controls) {
        let touch = self.take_touch();
        if self.pack.exam.is_some() {
            if self.turn_exam(delta, c, touch) {
                self.pack.exam = None;
                self.sting(S_PICKUP, -14.0)
            }
            return;
        }
        if touch.moved || touch.click {
            self.pack.pointer = Some(touch.at)
        }
        if c.step != 0 || c.lift != 0 {
            // Quem usa as setas largou o mouse.
            self.pack.pointer = None;
            self.move_cursor(c.step, c.lift);
            self.sting(S_FLASHLIGHT, -22.0)
        }
        if let Some(slot) = c.slot_pressed {
            self.choose_cell(Tier::Pack, slot)
        }
        let mut wanted = None;
        if touch.click {
            match self.spot_at(touch.at) {
                Some(Spot::Key(key)) => wanted = Some(key),
                Some(Spot::Leave) => {
                    self.pack.is_open = false;
                    self.sting(S_STEP_PLAYER, -14.0);
                    return;
                }
                // O clique no que já está escolhido examina.
                Some(Spot::Cell(row, i)) if (row, i) == self.chosen_cell() => wanted = Some(CardKey::Examine),
                Some(Spot::Cell(row, i)) => {
                    self.choose_cell(row, i);
                    self.sting(S_FLASHLIGHT, -22.0)
                }
                None => {}
            }
        }
        let wanted = wanted
            .or(c.use_pressed.then_some(CardKey::Examine))
            .or(c.fire_pressed.then_some(CardKey::Hold))
            .or(c.throw_pressed.then_some(CardKey::Drop));
        match (wanted, self.chosen_item()) {
            (Some(CardKey::Examine), Some(item)) => self.examine(item, false),
            (Some(CardKey::Hold), _) if self.pack.row == Tier::Pack => {
                let slot = self.pack.cursor;
                if self.pack.slots[slot].is_some() && self.pack.hand != Some(slot) {
                    self.choose_slot(slot)
                }
                self.pack.is_open = false
            }
            (Some(CardKey::Drop), _) if self.pack.row == Tier::Pack && self.player.spot.is_none() => {
                self.put_down(self.pack.cursor)
            }
            (Some(_), _) => self.sting(S_DENIED, -18.0),
            (None, _) => {}
        }
    }

    /// As setas, a roda, o `V` e o clique no `Esc`, com o caderno aberto. Devolve se ele foi guardado.
    fn leaf_through(&mut self, mut exam: Exam, c: Controls, touch: PackTouch) -> bool {
        let last = self.notebook_pages().len() - 1;
        let by = (c.step + c.lift).signum() - touch.wheel.signum() + i32::from(touch.flip);
        let page = exam.page.saturating_add_signed(by as isize).min(last);
        if page != exam.page {
            self.sting(S_PICKUP, -20.0)
        }
        exam.page = page;
        self.pack.exam = Some(exam);
        c.use_pressed || (touch.click && exam.hover)
    }

    /// As teclas e o mouse sobre o item que se examina. Devolve se ele foi largado.
    pub(crate) fn turn_exam(&mut self, delta: f32, c: Controls, touch: PackTouch) -> bool {
        let Some(mut exam) = self.pack.exam else { return false };
        let before = exam;
        if touch.moved || touch.click {
            self.pack.pointer = Some(touch.at)
        }
        let over_leave = holds(EXAM_LEAVE, touch.at);
        exam.hover = over_leave && self.pack.pointer.is_some();
        if exam.item == Kept::Notebook {
            return self.leaf_through(exam, c, touch)
        }
        // As setas: um degrau no toque, e outros enquanto a tecla fica no fundo.
        let tapped = (c.step, -c.lift);
        if tapped != (0, 0) {
            self.pack.pointer = None;
            exam.hover = false;
            exam.turn(tapped.0, tapped.1);
            exam.hold_left = HOLD_WAIT
        } else if touch.spin != (0, 0) {
            exam.hold_left -= delta;
            while exam.hold_left <= 0.0 {
                exam.turn(touch.spin.0, touch.spin.1);
                exam.hold_left += HOLD_EVERY
            }
        } else {
            exam.hold_left = 0.0
        }
        if touch.flip {
            exam.flip()
        }
        // O arrasto começa em qualquer ponto da tela, o `Esc` do canto inclusive, e dura enquanto o botão do mouse
        // estiver no fundo, passe o cursor por onde passar. O ângulo acompanha o mouse sem degrau; só o desenho
        // anda de cinco em cinco.
        if touch.click {
            (exam.is_dragging, exam.pressed_leave, exam.swept) = (true, over_leave, 0.0)
        }
        let mut leaves = false;
        if exam.is_dragging {
            if touch.click || (exam.yaw, exam.pitch) != (before.yaw, before.pitch) {
                // As teclas e o `V` continuam valendo no meio do arrasto: ele segue de onde elas deixaram.
                exam.aim = (exam.yaw as f32, exam.pitch as f32)
            }
            let limit = TILT_LIMIT as f32;
            exam.aim.0 = (exam.aim.0 + touch.dragged.0 * DRAG_TURN).rem_euclid(360.0);
            exam.aim.1 = (exam.aim.1 - touch.dragged.1 * DRAG_TURN).clamp(-limit, limit);
            exam.swept += touch.dragged.0.abs() + touch.dragged.1.abs();
            let step = |angle: f32| (angle / TURN_STEP as f32).round() as i32 * TURN_STEP;
            (exam.yaw, exam.pitch) = (step(exam.aim.0).rem_euclid(360), step(exam.aim.1));
            if !touch.held {
                exam.is_dragging = false;
                // Apertado e solto em cima do `Esc`, sem arrastar: é um clique nele.
                leaves = exam.pressed_leave && over_leave && exam.swept <= CLICK_SLACK
            }
        }
        let nearer = i32::from(c.wing_pressed) - i32::from(c.here_pressed) + touch.wheel.signum();
        exam.zoom_by(nearer);
        // Girar, virar e aproximar não fazem barulho. Só a primeira vez que aparece um verso com alguma coisa.
        if exam.shows_back()
            && let Kept::Paper(clue) = exam.item
            && std::mem::replace(&mut self.pack.unturned[clue as usize], false)
            && clue_back_from(clue) != usize::MAX
        {
            self.sting(S_PICKUP, -20.0)
        }
        self.pack.exam = Some(exam);
        c.use_pressed || leaves
    }
}
