//! Os objetos do escritório que se leem: onde cada um está, o que diz e o modelo dele. Cada um tem o seu
//! formato, e nenhum traz uma resposta inteira. A pintura de cada um, frente e verso, está em `gfx/sheets.rs`.

use crate::prelude::*;

/// Onde um objeto está.
#[derive(Clone, Copy, Debug)]
pub struct CluePlace {
    pub at: Vec3,
    /// Em graus: para onde ele olha, na parede, ou como caiu sobre a mesa.
    pub turn: f32,
    pub flat: bool,
    /// Onde ficar, no chão, para ler.
    pub front: Vec3,
}

fn on_table(x: f32, top: f32, z: f32, turn: f32, front: (f32, f32)) -> CluePlace {
    CluePlace { at: v3(x, top + 0.006, z), turn, flat: true, front: v3(front.0, 0.0, front.1) }
}

fn on_wall(x: f32, y: f32, z: f32, turn: f32, front: (f32, f32)) -> CluePlace {
    CluePlace { at: v3(x, y, z), turn, flat: false, front: v3(front.0, 0.0, front.1) }
}

/// As salas do terceiro ato, atrás da fechadura eletrônica.
pub fn piece_zone(room: u8) -> usize {
    Z_ROOM_3 + room as usize
}

/// A ponta sul de uma mesa comprida da sala, longe das cadeiras, e quanto se fica ao sul dela.
pub fn table_of(room: u8) -> (Vec3, f32) {
    let zone = piece_zone(room);
    let a = ZONES[zone].area;
    let at = if zone == Z_ROOM_5 { v3(a.x + 5.6, 0.76, a.z + 6.5 + 2.45) } else { v3(a.x + 4.5, 0.76, a.z + 4.5 + 1.9) };
    (at, 1.1)
}

/// Todos se alcançam antes do puzzle que ajudam.
pub fn clue_place(clue: Clue, rooms: [u8; 2]) -> CluePlace {
    let on_long_table = |room: u8, turn: f32| {
        let (at, south) = table_of(room);
        on_table(at.x, at.y, at.z, turn, (at.x, at.z + south))
    };
    match clue {
        // Ao lado do relógio de ponto.
        Clue::Email => on_wall(15.88, 1.45, -18.3, -90.0, (14.9, -18.3)),
        // Dentro do armário emperrado do RH.
        Clue::Card => on_wall(15.33, 1.2, -16.6, -90.0, (14.6, -16.6)),
        // Na parede do fundo das mesas do sul.
        Clue::Roster => on_wall(-5.0, 1.5, -7.62, 180.0, (-5.0, -8.7)),
        // Pendurado ao lado da porta do depósito.
        Clue::Receipt => on_wall(8.88, 1.4, -27.3, -90.0, (7.9, -27.3)),
        // No aparelho que ficou na frente da estante da TI.
        Clue::Tag => on_wall(-27.5, 1.3, -29.47, 0.0, (-27.5, -28.7)),
        // Na segunda gaveta do arquivo ao lado dos televisores.
        Clue::Planner => filed(PLANNER_FILE, 8.0),
        // No balcão da recepção, a caminho de quem sai da escada: é o primeiro que se vê.
        Clue::Badge => on_table(1.62, 1.14, -36.9, -65.0, (0.8, -36.9)),
        Clue::WorkOrder => on_long_table(rooms[0], -14.0),
        Clue::Minutes => on_long_table(rooms[1], 6.0),
        // No vidro ao lado do quadro geral.
        Clue::Legend => on_wall(-29.88, 1.5, -73.2, 90.0, (-28.9, -73.2)),
        // A parede do palco.
        Clue::PostIt => on_wall(10.4, 1.45, -47.38, 0.0, (10.4, -46.5)),
        // A parede dos servidores, de frente para o elevador.
        Clue::Photo => on_wall(-7.6, 1.5, -42.88, 0.0, (-7.6, -41.9)),
        Clue::Menu => on_wall(-21.0, 1.5, -68.62, 180.0, (-21.0, -69.6)),
        // Arquivado no RH.
        Clue::Record => filed(NOTICE_FILE, -12.0),
        // Na ponta de uma mesa da copa.
        Clue::Napkin => on_table(-4.15, 0.76, -75.05, 24.0, (-5.0, -75.0)),
        // Na parede da TI, perto do disjuntor.
        Clue::Inventory => on_wall(-29.88, 1.5, -22.3, 90.0, (-28.9, -22.3)),
        // Do outro lado do relógio de ponto: quem vai pelo crachá passa por ela.
        Clue::Rite => on_wall(15.88, 1.45, -20.75, -90.0, (14.9, -20.75)),
        // Colado na sala dos servidores, atrás de quem confirma.
        Clue::History => on_wall(-4.2, 1.45, -43.12, 180.0, (-4.2, -44.1)),
        // Na mesma parede da TI, ao lado da mesa de quem joga.
        Clue::Versions => on_wall(-29.88, 1.45, -26.6, 90.0, (-28.9, -26.6)),
    }
}

/// Largura e altura do objeto.
pub fn clue_size(clue: Clue) -> (f32, f32) {
    match clue {
        Clue::Email => (0.23, 0.31),
        Clue::Card => (0.24, 0.17),
        Clue::Roster => (0.62, 0.42),
        Clue::Receipt => (0.2, 0.31),
        Clue::Tag => (0.36, 0.15),
        Clue::Planner => (0.38, 0.26),
        Clue::Badge => (0.1, 0.15),
        Clue::WorkOrder => (0.21, 0.29),
        Clue::Minutes => (0.5, 0.35),
        Clue::Legend => (0.27, 0.2),
        Clue::PostIt => (0.13, 0.13),
        Clue::Photo => (0.3, 0.22),
        Clue::Menu => (0.34, 0.24),
        Clue::Record => (0.21, 0.3),
        Clue::Napkin => (0.17, 0.17),
        Clue::Inventory => (0.29, 0.21),
        Clue::Rite => (0.22, 0.31),
        Clue::History => (0.3, 0.21),
        Clue::Versions => (0.2, 0.28),
    }
}

/// O que ele é, com o verbo de quem o lê.
pub fn clue_verb(clue: Clue) -> &'static str {
    match clue {
        Clue::Email => "Ler o e-mail impresso",
        Clue::Card => "Abrir o cartão",
        Clue::Roster => "Ver a escala",
        Clue::Receipt => "Ler o recibo",
        Clue::Tag => "Ler a etiqueta",
        Clue::Planner => "Ler a agenda",
        Clue::Badge => "Ver o crachá esquecido",
        Clue::WorkOrder => "Ler a ordem de serviço",
        Clue::Minutes => "Ler o quadro branco",
        Clue::Legend => "Ler o cartão dos disjuntores",
        Clue::PostIt => "Ler o post-it",
        Clue::Photo => "Ver a foto",
        Clue::Menu => "Ler o cardápio",
        Clue::Record => "Ler a ficha",
        Clue::Napkin => "Ler o guardanapo",
        Clue::Inventory => "Ler o inventário",
        Clue::Rite => "Ler a folha impressa",
        Clue::History => "Ler o registro impresso",
        Clue::Versions => "Ler a lista de versões",
    }
}

/// O nome dos cabos, na agenda e no painel.
pub const CABLE_NAMES: [&str; CABLES] = ["vermelho", "amarelo", "azul", "branco"];
/// A que horas se reservou cada sala.
const BOOKED_AT: [&str; LEVERS] = ["07:50", "08:05", "08:20", "08:40", "09:15", "09:30"];

/// De quem é o aniversário, e os outros da escala com a distância, em meses, até o dele. Ninguém tem nome.
pub const BIRTHDAY_OF: &str = "Recepção";
const ROSTER: [(&str, usize); 5] = [("Copa", 5), ("Recepção", 0), ("Jurídico", 8), ("Suporte", 3), ("RH", 10)];

/// O nome do objeto e o que está escrito nele, linha por linha: é o que se lê de perto, e o que o inventário
/// guarda. As linhas do verso vêm por último, a partir de `clue_back_from`.
pub fn clue_text(clue: Clue, s: &Solutions) -> (&'static str, Vec<String>) {
    let lines = |all: &[&str]| all.iter().map(|line| line.to_string()).collect::<Vec<_>>();
    let (day, month) = s.birthday();
    match clue {
        Clue::Email => (
            "E-mail impresso",
            lines(&[
                "De: TI. Para: RH.",
                "O ponto agora pede uma senha de 4 números para imprimir segunda via: dia e mês de uma data que a equipe saiba.",
                "Pus o aniversário da recepcionista. O cartão dela está no armário aqui do RH, falta assinar.",
            ]),
        ),
        Clue::Card => (
            "Cartão de aniversário",
            vec![
                // A frente, impressa; o resto está escrito à mão do outro lado.
                "Parabéns!".into(),
                format!("{BIRTHDAY_OF},"),
                format!("no dia {day} a gente comemora."),
                "A folga do mês já está na escala, nas mesas do sul.".into(),
                "Todos do RH".into(),
            ],
        ),
        Clue::Roster => {
            let of = |(name, off): (&str, usize)| format!("{name}: {}", MONTHS[(month - 1 + off) % 12]);
            let mut all = lines(&["Folga no mês do aniversário"]);
            all.extend(ROSTER.map(of));
            ("Escala de plantão", all)
        }
        Clue::Receipt => (
            "Recibo de entrega",
            lines(&["1 chave, depósito.", "Recebido: jurídico.", "Deixei na segunda gaveta."]),
        ),
        Clue::Tag => {
            let mut all = lines(&["Patrimônio 004417"]);
            all.extend(s.ports().iter().enumerate().map(|(port, of)| format!("Porta {}: {}", port + 1, SERVICES[*of])));
            all.push("Cores: ver a agenda do suporte.".into());
            ("Etiqueta de patrimônio", all)
        }
        Clue::Planner => {
            let mut all = lines(&["Sexta: refazer os cabos."]);
            all.extend((0..CABLES).map(|i| format!("{}: {}", CABLE_NAMES[i], SERVICES[s.services[i] as usize])));
            all.push("As portas estão na etiqueta do aparelho, na estante.".into());
            ("Agenda do suporte", all)
        }
        Clue::Badge => (
            "Crachá esquecido",
            lines(&["Suporte", "Tecnologia da Informação", "Se a rede cair: está tudo na minha agenda, no arquivo ao lado das TVs."]),
        ),
        Clue::WorkOrder => (
            "Ordem de serviço",
            lines(&[
                "Quadro geral da copa",
                "Religar: subir as alavancas na ordem em que as salas foram reservadas hoje.",
                "Reservas: quadro branco da reunião. Alavancas: cartão ao lado do quadro.",
                "Consumo dos servidores triplicou às 21:47. O resto do andar apagou.",
            ]),
        ),
        Clue::Minutes => {
            let mut all = lines(&["Reservas de hoje"]);
            all.extend(s.bookings().iter().zip(BOOKED_AT).map(|(room, when)| format!("{when} {}", BOOKED[*room])));
            ("Ata no quadro branco", all)
        }
        Clue::Legend => {
            let of = |(lever, room): (usize, &u8)| format!("{}: {}", lever + 1, BOOKED[*room as usize]);
            ("Cartão dos disjuntores", s.lever_rooms.iter().enumerate().map(of).collect())
        }
        Clue::PostIt => {
            ("Post-it", lines(&["Telão: a senha é a hora da foto da festa.", "A da parede, em frente ao elevador."]))
        }
        Clue::Photo => {
            let [h, i, j, k] = s.keypad;
            ("Foto da confraternização", vec![format!("{h}{i}:{j}{k}"), "Fim de ano.".into()])
        }
        Clue::Menu => (
            "Cardápio da copa",
            lines(&[
                "Segunda: frango",
                "Terça: carne de panela",
                "Quarta: feijoada",
                "Quinta: peixe",
                "Sexta: a copa fecha às 15h",
            ]),
        ),
        Clue::Record => (
            "Ficha de funcionário",
            lines(&[
                "Cargo: analista de sistemas",
                "Admissão: março de 2009",
                "Desligamento: agosto de 2015",
                "Acesso aos servidores: nunca revogado",
            ]),
        ),
        Clue::Napkin => {
            ("Guardanapo", lines(&["Levei a chave da despensa para a reunião.", "Depois devolvo."]))
        }
        Clue::Inventory => (
            "Inventário da TI",
            lines(&[
                "Servidores",
                "01 a 05: nuvem. Em uso.",
                "06: arquivos. Em uso.",
                "Servidor antigo: não desligar. Ninguém sabe o que roda nele.",
            ]),
        ),
        // Inventado aqui: não é língua, nem oração, nem de religião nenhuma. As barras são de quem marcou o fôlego.
        Clue::Rite => (
            "Folha impressa",
            lines(&[
                "tarefa 0001, corpo da mensagem",
                "ossur vethame / ossur vethane",
                "ilmarrod u teshk / anneb u teshk",
                "vethame orruim / vethane orruim",
                "dhessa / dhessa / dhessa",
                "sem pausa",
            ]),
        ),
        Clue::History => (
            "Registro da tarefa 0001",
            lines(&[
                "Uma chamada por segundo.",
                "347 milhões em onze anos. Respostas: 0.",
                "Hoje, a partir de 17:12: 347 milhões a cada quinze minutos.",
                "21:47: resposta",
            ]),
        ),
        Clue::Versions => {
            let mut all = lines(&["Deploys de hoje"]);
            let row = |i: usize| format!("{} {:02}:{:02}", s.version_name(i), s.deploys[i] / 60, s.deploys[i] % 60);
            all.extend((0..VERSIONS).map(row));
            all.push("Um destes levou a tarefa 0001 para as máquinas novas.".into());
            ("Lista de versões", all)
        }
    }
}

/// O mesmo em poucas palavras, para o canto do painel aberto. Vazio: não cabe ali, ou não serve.
pub fn clue_jotting(clue: Clue, s: &Solutions) -> String {
    let (_, lines) = clue_text(clue, s);
    let middle = |from: usize, many: usize| lines[from..from + many].join("\n");
    match clue {
        Clue::Email => "Dia e mês: aniversário da recepcionista".into(),
        Clue::Card => format!("Recepção: dia {}", s.birthday().0),
        Clue::Roster => lines[2].clone(),
        Clue::Tag => lines[1..=CABLES].iter().map(|line| line.replace("Porta ", "")).collect::<Vec<_>>().join("\n"),
        Clue::Planner => middle(1, CABLES),
        Clue::WorkOrder => "Ordem das reservas".into(),
        Clue::Minutes => s.bookings().map(|room| BOOKED[room].replace("Sala ", "").replace("Auditório", "Aud")).join(" "),
        Clue::Legend => middle(0, LEVERS),
        Clue::PostIt => "A hora da foto da festa".into(),
        Clue::Photo => format!("Foto: {}", lines[0]),
        Clue::History => "O ritmo mudou às 17:12".into(),
        Clue::Versions => middle(1, VERSIONS),
        _ => String::new(),
    }
}

impl CluePlace {
    /// Onde desenhar: o modelo é feito de pé, virado para +Z.
    pub fn place(&self) -> Transform {
        placed(self.at, v3(if self.flat { -90.0 } else { 0.0 }, self.turn, 0.0))
    }
}

const fn ink_of(r: f32, g: f32, b: f32) -> Look {
    Look { tint: v3(r, g, b), ..SHEET }
}

const TYPED: Look = ink_of(0.16, 0.15, 0.17);
const BLUE_PEN: Look = ink_of(0.1, 0.14, 0.45);

/// Uma mão que desenha chapas finas sobre o objeto, em frações da largura e da altura dele.
struct Hand<'a> {
    mesh: &'a mut Mesh,
    at: Transform,
    size: (f32, f32),
    /// Cada camada um pouco à frente da anterior.
    lift: f32,
}

impl Hand<'_> {
    fn patch(&mut self, (x, y): (f32, f32), (w, h): (f32, f32), roll: f32, look: Look) {
        self.lift += 0.0004;
        let at = v3((x - 0.5) * self.size.0, (0.5 - y) * self.size.1, self.lift);
        self.mesh.panel(self.at.mul(placed(at, v3(0.0, 0.0, roll))), w * self.size.0, h * self.size.1, look)
    }

    /// Linhas de escrita, com o fim de cada uma num lugar.
    fn lines(&mut self, (x, y): (f32, f32), wide: f32, step: f32, ends: &[f32], look: Look) {
        for (i, end) in ends.iter().enumerate() {
            let w = wide * end;
            self.patch((x + w * 0.5, y + step * i as f32), (w, step * 0.34), 0.0, look)
        }
    }

    /// Escrita à mão: palavras soltas e tortas.
    fn scrawl(&mut self, (x, y): (f32, f32), wide: f32, step: f32, rows: usize, look: Look) {
        for row in 0..rows {
            let mut left = x;
            let mut k = row * 3;
            while left < x + wide * (1.0 - 0.12 * (row % 3) as f32) {
                let w = [0.13, 0.08, 0.17, 0.1, 0.06][k % 5] * wide;
                let off = [0.0, 0.12, -0.1, 0.06][k % 4] * step;
                self.patch((left + w * 0.5, y + step * row as f32 + off), (w, step * 0.4), [3.0, -4.0, 1.0][k % 3], look);
                left += w + 0.04 * wide;
                k += 1
            }
        }
    }
}

impl Mesh {
    /// O objeto no andar, de pé e virado para +Z.
    pub fn clue_object(&mut self, at: Transform, clue: Clue) {
        let size = clue_size(clue);
        let (w, h) = size;
        let mut hand = Hand { mesh: self, at, size, lift: 0.003 };
        let whole = ((0.5, 0.5), (1.0, 1.0));
        match clue {
            Clue::Email => {
                hand.patch(whole.0, whole.1, 0.0, ink_of(0.9, 0.89, 0.83));
                // Dobrada em três e desdobrada.
                for y in [0.34, 0.67] {
                    hand.patch((0.5, y), (1.0, 0.012), 0.0, ink_of(0.66, 0.64, 0.58))
                }
                hand.lines((0.1, 0.09), 0.8, 0.05, &[0.5, 0.42], TYPED);
                hand.patch((0.5, 0.19), (0.8, 0.008), 0.0, TYPED);
                hand.lines((0.1, 0.25), 0.8, 0.05, &[1.0, 0.94, 0.98, 0.5], TYPED);
                hand.scrawl((0.12, 0.6), 0.78, 0.085, 4, BLUE_PEN)
            }
            Clue::Card => {
                // Meio aberto: a capa vem para fora.
                let cover = at.mul(placed(v3(-w * 0.25, 0.0, 0.016), v3(0.0, 14.0, 0.0)));
                hand.patch((0.75, 0.5), (0.5, 1.0), 0.0, ink_of(0.95, 0.9, 0.78));
                hand.scrawl((0.56, 0.2), 0.4, 0.13, 5, ink_of(0.5, 0.1, 0.2));
                let mut cover = Hand { mesh: hand.mesh, at: cover, size: (w * 0.52, h), lift: 0.0 };
                cover.patch((0.5, 0.5), (1.0, 1.0), 0.0, ink_of(0.85, 0.35, 0.42));
                // Um bolo de três andares e a vela.
                for (y, wide, look) in [
                    (0.78, 0.62, ink_of(0.98, 0.9, 0.72)),
                    (0.63, 0.46, ink_of(0.55, 0.28, 0.18)),
                    (0.5, 0.3, ink_of(0.98, 0.9, 0.72)),
                ] {
                    cover.patch((0.5, y), (wide, 0.15), 0.0, look)
                }
                cover.patch((0.5, 0.36), (0.045, 0.14), 0.0, ink_of(0.4, 0.6, 0.85));
                cover.patch((0.5, 0.26), (0.05, 0.06), 45.0, ink_of(1.0, 0.8, 0.2))
            }
            Clue::Roster => {
                hand.patch(whole.0, whole.1, 0.0, ink_of(0.84, 0.85, 0.8));
                hand.patch((0.5, 0.07), (1.0, 0.14), 0.0, ink_of(0.2, 0.33, 0.34));
                hand.lines((0.06, 0.07), 0.5, 0.1, &[1.0], ink_of(0.85, 0.88, 0.84));
                for i in 0..=6 {
                    hand.patch((0.5, 0.2 + 0.125 * i as f32), (0.94, 0.007), 0.0, TYPED)
                }
                for i in 0..=8 {
                    let x = if i == 0 { 0.03 } else { 0.2 + 0.11 * (i - 1) as f32 };
                    hand.patch((x, 0.575), (0.005, 0.75), 0.0, TYPED)
                }
                for (row, column) in [(0, 5), (1, 1), (2, 3), (3, 6), (4, 2)] {
                    let y = 0.387 + 0.125 * row as f32;
                    hand.lines((0.05, y), 0.12, 0.09, &[[0.8, 0.7, 1.0, 0.95, 0.75][row]], TYPED);
                    let marker = [ink_of(0.9, 0.75, 0.2), ink_of(0.75, 0.3, 0.25), ink_of(0.35, 0.6, 0.4)][row % 3];
                    hand.patch((0.255 + 0.11 * (column - 1) as f32, y), (0.1, 0.105), 0.0, marker)
                }
                for (x, y) in [(0.02, 0.03), (0.98, 0.03), (0.02, 0.97), (0.98, 0.97)] {
                    let pin = at.mul(placed(v3((x - 0.5) * w, (0.5 - y) * h, 0.008), Vec3::ZERO));
                    hand.mesh.box_of(pin, v3(0.013, 0.013, 0.012), Vec3::ZERO, ink_of(0.75, 0.1, 0.08))
                }
            }
            Clue::Receipt => {
                hand.mesh.box_of(at, v3(w, h, 0.007), v3(0.0, 0.0, 0.0035), CARDBOARD);
                hand.lift = 0.008;
                hand.patch((0.5, 0.56), (0.66, 0.84), 1.5, ink_of(0.95, 0.88, 0.6));
                hand.lines((0.24, 0.27), 0.52, 0.06, &[0.7, 1.0, 0.85, 0.4], TYPED);
                hand.scrawl((0.24, 0.62), 0.5, 0.1, 3, BLUE_PEN);
                // A presilha.
                hand.mesh.box_of(at, v3(w * 0.5, 0.03, 0.014), v3(0.0, h * 0.44, 0.012), METAL);
                hand.mesh.box_of(at, v3(w * 0.16, 0.022, 0.01), v3(0.0, h * 0.44 + 0.022, 0.012), IRON)
            }
            Clue::Tag => {
                hand.mesh.soft(at, v3(w, h, 0.045), v3(0.0, 0.0, 0.0225), 0.004, PLASTIC_DARK);
                hand.lift = 0.0455;
                for i in 0..CABLES {
                    let x = 0.14 + 0.13 * i as f32;
                    hand.patch((x, 0.36), (0.1, 0.28), 0.0, HOLE);
                    hand.patch((x, 0.68), (0.11, 0.16), [1.0, -2.0, 0.0, 2.0][i], ink_of(0.9, 0.86, 0.66));
                    hand.patch((x, 0.68), (0.07, 0.05), 0.0, BLUE_PEN)
                }
                // A chapinha prateada, com o código de barras.
                hand.patch((0.79, 0.5), (0.32, 0.62), 0.0, Look { tint: v3(1.25, 1.25, 1.2), ..METAL });
                for i in 0..11 {
                    hand.patch((0.67 + 0.024 * i as f32, 0.42), ([0.012, 0.006, 0.015][i % 3], 0.26), 0.0, TYPED)
                }
                hand.lines((0.67, 0.68), 0.24, 0.12, &[0.9], TYPED)
            }
            Clue::Planner => {
                hand.mesh.soft(at, v3(w, h, 0.012), v3(0.0, 0.0, 0.006), 0.003, Look { tint: v3(0.3, 0.12, 0.1), ..SHEET });
                for side in [-1.0_f32, 1.0] {
                    let page = v3(w * 0.465, h * 0.94, 0.012);
                    hand.mesh.box_of(at, page, v3(side * w * 0.241, 0.0, 0.016), ink_of(0.93, 0.89, 0.76))
                }
                hand.lift = 0.0225;
                for side in [0.05, 0.54] {
                    for i in 0..9 {
                        hand.patch((side + 0.205, 0.17 + 0.085 * i as f32), (0.4, 0.006), 0.0, ink_of(0.6, 0.66, 0.72))
                    }
                }
                hand.scrawl((0.07, 0.14), 0.36, 0.085, 3, BLUE_PEN);
                let colors = [ink_of(0.8, 0.15, 0.1), ink_of(0.9, 0.7, 0.1), ink_of(0.15, 0.35, 0.8), ink_of(0.7, 0.7, 0.68)];
                for (i, look) in colors.into_iter().enumerate() {
                    let y = 0.225 + 0.17 * i as f32;
                    hand.patch((0.57, y), (0.05, 0.075), 8.0, look);
                    hand.scrawl((0.62, y), 0.26, 0.09, 1, BLUE_PEN)
                }
                // A espiral.
                for i in 0..11 {
                    let y = h * (0.42 - 0.084 * i as f32);
                    hand.mesh.wire(at, &[(-0.011, y, 0.02), (0.0, y, 0.031), (0.011, y, 0.02)], 0.0016, 4, IRON)
                }
            }
            Clue::Badge => {
                // A cordinha, jogada para trás.
                let points = [
                    (0.0, h * 0.5, 0.004),
                    (-0.06, h * 0.75, 0.003),
                    (-0.05, h * 1.25, 0.003),
                    (0.05, h * 1.35, 0.003),
                    (0.07, h * 0.8, 0.003),
                    (0.0, h * 0.5, 0.004),
                ];
                for pair in points.windows(2) {
                    hand.mesh.wire(at, pair, 0.004, 4, ink_of(0.16, 0.24, 0.5))
                }
                hand.mesh.soft(at, v3(w, h, 0.005), v3(0.0, 0.0, 0.0025), 0.002, PLASTIC_LIGHT);
                hand.lift = 0.0055;
                hand.patch((0.5, 0.11), (0.94, 0.17), 0.0, ink_of(0.16, 0.24, 0.5));
                hand.patch((0.5, 0.43), (0.5, 0.4), 0.0, ink_of(0.55, 0.62, 0.66));
                hand.patch((0.5, 0.39), (0.2, 0.17), 0.0, ink_of(0.75, 0.55, 0.42));
                hand.patch((0.5, 0.56), (0.36, 0.13), 0.0, TYPED);
                hand.lines((0.18, 0.75), 0.64, 0.1, &[1.0, 0.7], TYPED)
            }
            Clue::WorkOrder => {
                // Três vias: a rosa por cima, a amarela aparecendo.
                hand.patch((0.53, 0.52), whole.1, -3.0, ink_of(0.93, 0.85, 0.5));
                hand.patch(whole.0, whole.1, 0.0, ink_of(0.92, 0.6, 0.62));
                for (y, tall) in [(0.13, 0.15), (0.4, 0.33), (0.72, 0.26)] {
                    hand.patch((0.5, y), (0.88, tall), 0.0, ink_of(0.5, 0.25, 0.3));
                    hand.patch((0.5, y), (0.86, tall - 0.014), 0.0, ink_of(0.92, 0.62, 0.64))
                }
                hand.lines((0.1, 0.1), 0.7, 0.06, &[0.8, 0.5], TYPED);
                hand.scrawl((0.11, 0.3), 0.74, 0.07, 4, BLUE_PEN);
                hand.scrawl((0.11, 0.64), 0.74, 0.07, 3, BLUE_PEN);
                hand.scrawl((0.5, 0.93), 0.4, 0.07, 1, BLUE_PEN)
            }
            Clue::Minutes => {
                hand.mesh.soft(at, v3(w, h, 0.016), v3(0.0, 0.0, 0.008), 0.003, METAL);
                hand.lift = 0.0165;
                hand.patch(whole.0, (0.94, 0.92), 0.0, ink_of(1.08, 1.1, 1.08));
                hand.patch((0.62, 0.3), (0.5, 0.2), 12.0, ink_of(0.96, 0.98, 0.99));
                hand.scrawl((0.08, 0.13), 0.5, 0.1, 1, ink_of(0.75, 0.1, 0.1));
                hand.scrawl((0.1, 0.28), 0.56, 0.115, 6, ink_of(0.08, 0.09, 0.14));
                // A caneta esquecida em cima.
                let pen = at.mul(placed(v3(w * 0.3, -h * 0.12, 0.026), v3(0.0, 0.0, 68.0)));
                hand.mesh.box_of(pen, v3(0.12, 0.016, 0.016), Vec3::ZERO, ink_of(0.9, 0.9, 0.88));
                hand.mesh.box_of(pen, v3(0.04, 0.018, 0.018), v3(0.05, 0.0, 0.0), ink_of(0.08, 0.09, 0.12))
            }
            Clue::Legend => {
                hand.patch(whole.0, whole.1, 0.0, ink_of(0.62, 0.62, 0.56));
                hand.patch(whole.0, (0.93, 0.9), 0.0, ink_of(0.88, 0.8, 0.52));
                for i in 0..LEVERS {
                    let (x, y) = (0.27 + 0.46 * (i % 2) as f32, 0.23 + 0.27 * (i / 2) as f32);
                    hand.patch((x, y), (0.42, 0.23), 0.0, TYPED);
                    hand.patch((x, y), (0.405, 0.205), 0.0, ink_of(0.9, 0.84, 0.6));
                    hand.patch((x - 0.14, y), (0.09, 0.15), 0.0, ink_of(0.7, 0.14, 0.1));
                    hand.lines((x - 0.06, y), 0.24, 0.16, &[0.9], TYPED)
                }
                for (x, y) in [(-0.47, 0.45), (0.47, 0.45), (-0.47, -0.45), (0.47, -0.45)] {
                    // Fita nos cantos.
                    hand.patch((x + 0.5, 0.5 - y), (0.2, 0.12), if x * y > 0.0 { -45.0 } else { 45.0 }, ink_of(0.9, 0.84, 0.6))
                }
            }
            Clue::PostIt => {
                let yellow = Look { tint: v3(1.05, 0.88, 0.25), ..SHEET };
                hand.patch((0.5, 0.36), (1.0, 0.72), 0.0, yellow);
                // A ponta de baixo se levanta.
                let curl = at.mul(placed(v3(0.0, -h * 0.35, 0.009), v3(-22.0, 0.0, 0.0)));
                hand.mesh.panel(curl, w, h * 0.32, Look { tint: v3(1.0, 0.82, 0.2), ..SHEET });
                hand.scrawl((0.1, 0.2), 0.8, 0.17, 3, ink_of(0.1, 0.1, 0.16))
            }
            Clue::Photo => {
                hand.patch(whole.0, whole.1, 0.0, ink_of(0.95, 0.94, 0.9));
                hand.patch((0.5, 0.46), (0.92, 0.8), 0.0, ink_of(0.2, 0.13, 0.1));
                hand.patch((0.5, 0.2), (0.92, 0.1), 0.0, ink_of(0.42, 0.27, 0.14));
                // Uma fila de gente estourada pelo flash.
                for (i, tall) in [0.03, 0.0, 0.05, 0.01, 0.04].into_iter().enumerate() {
                    let x = 0.17 + 0.165 * i as f32;
                    let shirt = [ink_of(0.6, 0.62, 0.66), ink_of(0.45, 0.16, 0.15), ink_of(0.2, 0.3, 0.42)][i % 3];
                    hand.patch((x, 0.7 - tall), (0.15, 0.32), 0.0, shirt);
                    hand.patch((x, 0.45 - tall), (0.075, 0.15), 0.0, ink_of(0.98, 0.82, 0.68));
                    hand.patch((x, 0.36 - tall), (0.08, 0.06), 0.0, ink_of(0.16, 0.1, 0.08))
                }
                hand.patch((0.82, 0.8), (0.2, 0.05), 0.0, Look { glow: v3(1.0, 0.4, 0.05), energy: 0.3, ..ink_of(1.0, 0.5, 0.1) });
                // Presa com fita.
                hand.patch((0.5, 0.0), (0.2, 0.1), 3.0, ink_of(0.88, 0.83, 0.6))
            }
            Clue::Menu => {
                hand.patch(whole.0, whole.1, 0.0, ink_of(0.25, 0.42, 0.26));
                hand.patch(whole.0, (0.93, 0.9), 0.0, ink_of(0.92, 0.89, 0.74));
                hand.lines((0.3, 0.15), 0.4, 0.1, &[1.0], ink_of(0.55, 0.15, 0.1));
                hand.lines((0.12, 0.33), 0.6, 0.12, &[0.7, 0.62, 1.0, 0.66, 0.85], TYPED);
                hand.patch((0.82, 0.62), (0.2, 0.3), 0.0, ink_of(0.78, 0.7, 0.45))
            }
            Clue::Record => {
                hand.patch(whole.0, whole.1, 0.0, ink_of(0.88, 0.9, 0.9));
                hand.patch((0.5, 0.12), (1.0, 0.18), 0.0, ink_of(0.45, 0.12, 0.12));
                hand.lines((0.2, 0.12), 0.6, 0.12, &[1.0], ink_of(0.92, 0.9, 0.86));
                for i in 0..3 {
                    hand.lines((0.12, 0.33 + 0.2 * i as f32), 0.76, 0.065, &[1.0, 0.6], TYPED)
                }
                for x in [0.04, 0.96] {
                    hand.patch((x, 0.02), (0.22, 0.05), if x < 0.5 { 40.0 } else { -40.0 }, ink_of(0.85, 0.8, 0.6))
                }
            }
            Clue::Inventory => {
                hand.patch(whole.0, whole.1, 0.0, ink_of(0.86, 0.86, 0.8));
                hand.patch((0.5, 0.1), (0.9, 0.1), 0.0, ink_of(0.3, 0.36, 0.4));
                for i in 0..6 {
                    hand.patch((0.5, 0.24 + 0.12 * i as f32), (0.9, 0.008), 0.0, TYPED);
                    hand.lines((0.08, 0.3 + 0.12 * i as f32), 0.7, 0.1, &[[0.6, 0.72, 0.5, 0.95, 0.4, 0.3][i]], TYPED)
                }
                hand.patch((0.5, 0.66), (0.92, 0.1), 0.0, Look { tint: v3(1.0, 0.86, 0.2), ..SHEET });
                hand.lines((0.08, 0.66), 0.8, 0.1, &[0.95], TYPED)
            }
            Clue::Rite => {
                hand.patch(whole.0, whole.1, 0.0, ink_of(0.9, 0.89, 0.84));
                hand.lines((0.1, 0.08), 0.5, 0.05, &[0.8], TYPED);
                hand.lines((0.1, 0.25), 0.8, 0.14, &[0.9, 0.96, 0.86, 0.7], TYPED);
                // As marcas do fôlego, à mão.
                for (x, y) in [(0.46, 0.25), (0.5, 0.39), (0.47, 0.53), (0.28, 0.67), (0.52, 0.67)] {
                    hand.patch((x, y), (0.016, 0.1), 14.0, ink_of(0.55, 0.08, 0.06))
                }
                hand.scrawl((0.3, 0.86), 0.4, 0.1, 1, ink_of(0.55, 0.08, 0.06))
            }
            Clue::History => {
                hand.patch(whole.0, whole.1, 0.0, ink_of(0.88, 0.9, 0.86));
                // Papel contínuo: as listras e os furos.
                for i in 0..5 {
                    hand.patch((0.5, 0.15 + 0.2 * i as f32), (0.88, 0.09), 0.0, ink_of(0.72, 0.8, 0.74))
                }
                for i in 0..9 {
                    for x in [0.03, 0.97] {
                        hand.patch((x, 0.07 + 0.107 * i as f32), (0.022, 0.034), 0.0, HOLE)
                    }
                }
                hand.lines((0.1, 0.15), 0.8, 0.1, &[0.6, 0.6, 0.6, 0.6, 1.0, 1.0, 1.0, 1.0], TYPED)
            }
            Clue::Versions => {
                hand.patch(whole.0, whole.1, 0.0, ink_of(0.9, 0.9, 0.86));
                hand.lines((0.12, 0.1), 0.6, 0.06, &[0.8], TYPED);
                for i in 0..VERSIONS {
                    let y = 0.24 + 0.09 * i as f32;
                    hand.lines((0.12, y), 0.3, 0.08, &[0.9], TYPED);
                    hand.lines((0.58, y), 0.24, 0.08, &[0.9], TYPED)
                }
                hand.scrawl((0.12, 0.84), 0.74, 0.08, 4, BLUE_PEN)
            }
            Clue::Napkin => {
                hand.patch((0.53, 0.47), whole.1, 7.0, ink_of(0.82, 0.8, 0.74));
                hand.patch(whole.0, whole.1, 0.0, ink_of(0.96, 0.94, 0.88));
                hand.patch((0.5, 0.5), (0.012, 1.0), 0.0, ink_of(0.78, 0.76, 0.7));
                hand.patch((0.5, 0.5), (1.0, 0.012), 0.0, ink_of(0.78, 0.76, 0.7));
                hand.patch((0.76, 0.26), (0.3, 0.3), 30.0, ink_of(0.7, 0.55, 0.36));
                hand.patch((0.76, 0.26), (0.24, 0.24), 30.0, ink_of(0.93, 0.89, 0.8));
                hand.scrawl((0.1, 0.36), 0.78, 0.14, 4, TYPED)
            }
        }
    }
}
