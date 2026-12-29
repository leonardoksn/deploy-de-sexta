//! Os painéis como objetos: o relógio de ponto, o quadro de força, o rack de rede, a mesa do telão e o computador, e as
//! peças que se mexem neles. Aqui só se pinta; `gfx/close_up.rs` junta as peças na imagem.

use super::pen::{Letters, Tint, tint};
use super::relief::{Age, GRAIN, Relief, clouds, rgb, stuff};
use crate::prelude::*;

const fn area(x: f32, z: f32, width: f32, depth: f32) -> Area {
    Area { x, z, width, depth }
}

/// As figuras de um painel: em repouso, com todas as teclas no fundo e só o realce de cada peça.
pub struct Sheets {
    pub width: usize,
    pub rest: Vec<[u8; 4]>,
    pub down: Option<Vec<[u8; 4]>>,
    pub glow: Vec<[u8; 4]>,
}

/// As lâmpadas do quadro ficam nesta altura, acima de cada alavanca.
pub const LAMP_Y: f32 = 53.0;
/// O eixo das alavancas.
pub const LEVER_AXIS: f32 = 98.0;
/// Onde o cabo sai da chapa.
pub const GROMMET_Y: f32 = 177.0;
/// As lâmpadas de acerto e de erro de cada painel: a verde e a vermelha.
pub fn signal_lamps(job: Job) -> [(f32, f32); 2] {
    match job {
        Job::Mail => [(147.0, 64.0), (159.0, 64.0)],
        Job::Power => [(186.0, 27.0), (200.0, 27.0)],
        Job::Network => [(178.0, 111.0), (190.0, 111.0)],
        Job::Screen => [(152.0, 38.0), (168.0, 38.0)],
        Job::Version => [(181.0, 167.6), (191.0, 167.6)],
    }
}
/// As luzinhas do rack, que piscam sozinhas.
pub fn rack_lights() -> impl Iterator<Item = (f32, f32)> {
    (0..24).map(|i| (32.0 + 5.6 * (i % 12) as f32 + if i % 12 > 5 { 5.0 } else { 0.0 }, 105.0 + 9.0 * (i / 12) as f32))
}

pub fn paint_object(letters: &Letters, job: Job) -> Sheets {
    let keyed = matches!(job, Job::Mail | Job::Screen);
    let rest = object(letters, job, false);
    let width = rest.width;
    let rest = rest.lit(true);
    let down = keyed.then(|| object(letters, job, true).lit(true));
    let glow = glow_of(job, &rest, width);
    Sheets { width, rest, down, glow }
}

/// Cada peça mais clara, com um fio de luz em volta; o resto, vazio.
fn glow_of(job: Job, rest: &[[u8; 4]], width: usize) -> Vec<[u8; 4]> {
    let parts = panel_parts(job);
    let mut all = vec![[0; 4]; rest.len()];
    for (i, (over, under)) in all.iter_mut().zip(rest).enumerate() {
        let x = OBJECT.x + ((i % width) as f32 + 0.5) / GRAIN;
        let y = OBJECT.z + ((i / width) as f32 + 0.5) / GRAIN;
        let inside = |a: &Area| (x - a.x).min(a.x + a.width - x).min(y - a.z).min(a.z + a.depth - y);
        let Some(deep) = parts.iter().map(|(_, a)| inside(a)).max_by(f32::total_cmp).filter(|deep| *deep > -1.4) else {
            continue;
        };
        let rim = (1.0 - (deep - 0.1).abs() / 1.3).max(0.0);
        let level = |k: usize| {
            let warm = [46.0, 32.0, 10.0][k];
            let lit = (f32::from(under[k]) * 1.5 + warm).min(255.0);
            (lit + ([255.0, 190.0, 82.0][k] - lit) * rim * 0.8) as u8
        };
        let cover = if deep > 0.0 { 0.8 } else { rim * 0.8 };
        *over = [level(0), level(1), level(2), (cover * 255.0) as u8]
    }
    all
}

fn object(letters: &Letters, job: Job, down: bool) -> Relief {
    let mut r = Relief::new(OBJECT);
    match job {
        Job::Mail => clock(&mut r, letters, down),
        Job::Power => board(&mut r, letters),
        Job::Network => rack(&mut r, letters),
        Job::Screen => desk(&mut r, letters, down),
        Job::Version => computer(&mut r, letters),
    }
    r
}

/// Escreve impresso no meio de um ponto do bloco; `bold` engrossa o traço.
fn print(r: &mut Relief, letters: &Letters, text: &str, at: (f32, f32), size: f32, color: Tint, bold: bool) {
    let (x, y) = r.spot(at);
    for off in if bold { &[-0.7_f32, 0.0, 0.7][..] } else { &[0.0][..] } {
        r.ink.print(letters, text, (x + off, y), size * GRAIN, false, color)
    }
}

fn by_hand(r: &mut Relief, letters: &Letters, text: &str, at: (f32, f32), size: f32, color: Tint, seed: u64) {
    let at = r.spot(at);
    r.ink.hand(letters, &mut Rng::seeded(seed), text, at, size * GRAIN, color)
}

/// Uma lente apagada no aro dela.
fn lens(r: &mut Relief, at: (f32, f32), radius: f32, color: u32) {
    r.disc(at, radius + 1.4, 0.9, 0.7, stuff(0x4b4840, 0.5));
    r.disc(at, radius + 0.3, -1.0, 0.4, stuff(0x0c0b0a, 0.0));
    r.disc(at, radius, 1.5, radius, stuff(color, 1.0))
}

/// O vidro escuro de um visor, afundado na moldura.
fn glass(r: &mut Relief, a: Area, color: u32) {
    let rim = area(a.x - 5.0, a.z - 5.0, a.width + 10.0, a.depth + 10.0);
    r.block(rim, 4.0, 1.4, 1.6, stuff(0x26241f, 0.35));
    r.block(a, 2.0, -3.4, 1.2, stuff(color, 0.5))
}

/// Uma tecla no buraco dela. `sink` de 0 a 1 é o quanto está no fundo.
fn key(r: &mut Relief, a: Area, round: f32, lift: f32, color: u32, down: bool) {
    r.block(area(a.x - 1.2, a.z - 1.2, a.width + 2.4, a.depth + 2.4), round + 1.0, -1.6, 0.8, stuff(0x0e0d0b, 0.0));
    let lift = if down { lift * 0.3 } else { lift };
    r.block(a, round, lift + 1.4, 2.4, stuff(color, if down { 0.1 } else { 0.32 }));
    // O meio é um pouco fundo: onde o dedo assenta.
    r.block(area(a.x + 4.0, a.z + 3.0, a.width - 8.0, a.depth - 6.0), round, -0.5, 4.0, stuff(color, 0.25))
}

/// O relógio de ponto: caixa de plástico encardida, visor, teclado de borracha e a fenda do crachá.
fn clock(r: &mut Relief, letters: &Letters, down: bool) {
    // A chapa da parede em que ele está preso, com os cabos que sobem.
    r.block(area(46.0, 6.5, 132.0, 203.0), 3.0, 1.0, 1.5, stuff(0x4a463c, 0.2));
    r.weather(area(46.0, 6.5, 132.0, 203.0), Age { dirt: 1.0, rust: 0.8, scratches: 30 }, 5);
    let case = area(39.0, 10.0, 146.0, 194.0);
    r.block(case, 9.0, 5.0, 4.5, stuff(0x8c8468, 0.3));
    r.block(area(46.0, 68.0, 132.0, 102.0), 5.0, -1.0, 1.6, stuff(0x6d6752, 0.2));
    glass(r, area(57.0, 21.0, 110.0, 35.0), 0x10100c);
    // A fenda por onde o crachá passa e sai, gasta em volta.
    r.block(area(58.0, 176.0, 108.0, 17.0), 3.0, 1.6, 1.8, stuff(0x57523f, 0.3));
    r.block(area(66.0, 182.0, 92.0, 5.0), 2.0, -4.2, 1.0, stuff(0x080706, 0.0));
    for (x, y, turn) in [(46.5, 17.5, 0.4), (177.5, 17.5, 1.3), (46.5, 197.0, 2.2), (177.5, 197.0, 0.9)] {
        r.screw((x, y), 2.7, turn)
    }
    r.weather(case, Age { dirt: 0.85, rust: 0.0, scratches: 70 }, 21);
    // Trinca de quem já bateu nele.
    for pair in [(184.0, 128.0), (174.0, 136.0), (176.0, 147.0), (168.0, 158.0)].windows(2) {
        r.groove(pair[0], pair[1], 0.9, 1.6)
    }
    r.groove((174.0, 136.0), (167.0, 133.0), 0.6, 1.2);
    let [right, wrong] = signal_lamps(Job::Mail);
    lens(r, right, 2.3, 0x1d3a1f);
    lens(r, wrong, 2.3, 0x4a1512);
    // A plaquinha da casa, entre as teclas e a fenda.
    let badge = area(66.0, 163.6, 92.0, 11.8);
    r.block(badge, 1.5, 1.8, 1.0, stuff(0x9a917a, 0.7));
    r.weather(badge, Age { dirt: 0.4, rust: 0.0, scratches: 6 }, 27);
    print(r, letters, &names().company_long, (112.0, 169.8), 12.5, tint(0x1c1912, 0.95), true);
    for i in 0..KEYPAD.len() {
        let a = key_area(Job::Mail, i);
        let (color, sign) = match key_part(Job::Mail, i) {
            Some(Part::Enter) => (0x3d5a36, "OK".to_string()),
            Some(Part::Erase) => (0x7a3226, "C".to_string()),
            Some(Part::Digit(digit)) => (0x3a3932, digit.to_string()),
            _ => continue,
        };
        key(r, a, 4.5, 3.6, color, down);
        r.greasy(a, 0.35 + 0.3 * clouds(i as f32 * 3.7, 1.0, 8), 40 + i as u32);
        r.weather(a, Age { dirt: 0.35, rust: 0.0, scratches: 3 }, 60 + i as u32);
        let drop = if down { 0.7 } else { 0.0 };
        print(r, letters, &sign, (a.x + a.width * 0.5, a.z + a.depth * 0.5 + drop), 15.0, tint(0xd8cfae, 0.95), true)
    }
    // Os números gastos, mas ainda legíveis.
    r.ink.wear(&mut Rng::seeded(31), 9000, 3.0, [0.5, 0.3]);
    r.settle_ink()
}

/// O quadro de força aberto: chapa enferrujada, seis alavancas, etiquetas de fita e os fusíveis embaixo.
fn board(r: &mut Relief, letters: &Letters) {
    let case = area(5.0, 7.0, 214.0, 202.0);
    r.block(case, 3.0, 6.0, 2.5, stuff(0x4d5346, 0.25));
    r.weather(case, Age { dirt: 0.9, rust: 1.0, scratches: 60 }, 101);
    // As dobradiças da porta, que está aberta para fora da vista.
    for y in [34.0, 164.0] {
        r.block(area(5.5, y, 6.0, 26.0), 2.5, 3.0, 3.0, stuff(0x55503f, 0.6));
        r.groove((5.5, y + 9.0), (11.5, y + 9.0), 0.8, 2.0);
        r.groove((5.5, y + 17.0), (11.5, y + 17.0), 0.8, 2.0)
    }
    let well = area(14.0, 15.0, 198.0, 187.0);
    r.block(well, 2.0, -5.0, 2.0, stuff(0x34362d, 0.1));
    r.weather(well, Age { dirt: 1.0, rust: 0.85, scratches: 30 }, 113);
    // O barramento e os fios grossos que descem dele.
    r.block(area(20.0, 37.0, 186.0, 4.0), 1.0, 1.6, 1.2, stuff(0x8a5a2c, 0.8));
    r.stripes(area(20.0, 19.0, 104.0, 13.0), 6.5, [0xa8851c, 0x15130f], 7);
    let sign = [(141.0, 32.0), (149.0, 18.5), (157.0, 32.0)];
    for y in 0..14 {
        let half = 8.0 * y as f32 / 13.0;
        r.stain(area(149.0 - half, 18.5 + y as f32, half * 2.0 + 0.4, 1.1), 0.0, 0xb8901e, 0.95)
    }
    r.groove(sign[0], sign[1], 0.7, 0.3);
    r.groove(sign[1], sign[2], 0.7, 0.3);
    r.groove(sign[2], sign[0], 0.7, 0.3);
    for pair in [(150.5, 22.0), (147.5, 27.0), (150.5, 27.0), (148.0, 31.0)].windows(2) {
        r.groove(pair[0], pair[1], 1.1, 0.2)
    }
    for i in 0..LEVERS {
        let x = lever_x(i);
        // A chapa de cada disjuntor, a fenda e a lente.
        let plate = area(x - 13.5, 44.5, 27.0, 95.0);
        r.block(plate, 1.5, 2.6, 1.4, stuff(0x24231f, 0.45));
        r.weather(plate, Age { dirt: 0.75, rust: 0.55, scratches: 9 }, 130 + i as u32);
        r.block(area(x - 4.2, 63.0, 8.4, 70.0), 3.5, -4.5, 1.6, stuff(0x050504, 0.0));
        r.greasy(area(x - 9.0, 64.0, 18.0, 66.0), 0.35, 150 + i as u32);
        lens(r, (x, LAMP_Y), 3.0, 0x3b2a12);
        // A etiqueta de fita com o número a caneta.
        let lean = [0.0, -1.0, 0.6, -0.4, 1.0, -0.7][i];
        r.tape(area(x - 11.0, 142.0 + lean, 22.0, 14.0), 170 + i as u32);
        by_hand(r, letters, &(i + 1).to_string(), (x, 149.0 + lean), 17.0, tint(0x14110d, 0.95), 190 + i as u64)
    }
    // Os fusíveis de porcelana; um deles já queimou e outro não está mais.
    for i in 0..4 {
        let x = 26.0 + 46.0 * i as f32;
        let holder = area(x, 164.0, 40.0, 32.0);
        r.block(holder, 2.0, 1.6, 1.4, stuff(0x1f1d1a, 0.3));
        for side in [x + 2.5, x + 31.5] {
            r.block(area(side, 172.0, 6.0, 16.0), 1.0, 2.0, 1.2, stuff(0x94683a, 0.8))
        }
        if i == 2 {
            r.weather(holder, Age { dirt: 1.0, rust: 0.7, scratches: 6 }, 221);
            continue;
        }
        r.block(area(x + 5.0, 174.0, 30.0, 12.0), 5.0, 4.5, 6.0, stuff(if i == 1 { 0x5e503d } else { 0xb3ab93 }, 0.7));
        r.block(area(x + 5.0, 173.5, 6.0, 13.0), 2.0, 0.8, 1.0, stuff(0x8d8371, 0.9));
        r.block(area(x + 29.0, 173.5, 6.0, 13.0), 2.0, 0.8, 1.0, stuff(0x8d8371, 0.9));
        r.weather(holder, Age { dirt: if i == 1 { 1.0 } else { 0.55 }, rust: 0.45, scratches: 5 }, 220 + i as u32)
    }
    let [right, wrong] = signal_lamps(Job::Power);
    lens(r, right, 3.0, 0x1d3a1f);
    lens(r, wrong, 3.0, 0x4a1512);
    r.ink.wear(&mut Rng::seeded(33), 5000, 2.4, [0.4, 0.25]);
    r.settle_ink()
}

/// O rack dos servidores: os trilhos furados, o painel das portas, o equipamento que pisca e o lugar dos cabos soltos.
fn rack(r: &mut Relief, letters: &Letters) {
    r.block(area(5.0, 7.0, 214.0, 202.0), 1.0, 1.0, 1.0, stuff(0x0c0d0e, 0.1));
    for x in [5.0, 206.0] {
        let rail = area(x, 7.0, 13.0, 202.0);
        r.block(rail, 1.0, 5.0, 1.6, stuff(0x4a4e50, 0.6));
        r.weather(rail, Age { dirt: 0.8, rust: 0.75, scratches: 22 }, 300 + x as u32);
        for k in 0..16 {
            r.block(area(x + 4.0, 11.0 + 12.4 * k as f32, 5.0, 5.0), 0.6, -4.0, 0.7, stuff(0x050505, 0.0))
        }
    }
    let unit = |r: &mut Relief, z: f32, depth: f32, color: u32, rust: f32, seed: u32| {
        let a = area(16.0, z, 192.0, depth);
        r.block(a, 1.5, 6.5, 2.0, stuff(color, 0.4));
        r.weather(a, Age { dirt: 0.85, rust, scratches: 40 }, seed);
        for (x, y) in [(21.0, z + 5.0), (203.0, z + 5.0), (21.0, z + depth - 5.0), (203.0, z + depth - 5.0)] {
            r.screw((x, y), 2.0, x * 0.3 + y)
        }
    };
    unit(r, 13.0, 78.0, 0x3b4245, 0.45, 311);
    unit(r, 95.0, 30.0, 0x23272b, 0.2, 322);
    unit(r, 129.0, 74.0, 0x34383a, 0.6, 333);
    for i in 0..CABLES {
        let x = port_x(i);
        // O número numa plaquinha, e a porta com os contatos dourados no fundo.
        r.block(area(x - 10.0, 20.0, 20.0, 16.0), 1.5, 1.2, 1.0, stuff(0xa9a48e, 0.3));
        r.weather(area(x - 10.0, 20.0, 20.0, 16.0), Age { dirt: 0.55, rust: 0.0, scratches: 4 }, 340 + i as u32);
        print(r, letters, &(i + 1).to_string(), (x, 28.0), 17.0, tint(0x14120e, 0.95), true);
        r.block(area(x - 15.0, 41.0, 30.0, 38.0), 2.0, 2.2, 1.6, stuff(0x17191a, 0.5));
        r.block(area(x - 10.0, 46.0, 20.0, 28.0), 1.0, -7.0, 1.4, stuff(0x040404, 0.0));
        r.block(area(x - 4.5, 72.0, 9.0, 4.5), 0.5, -4.0, 0.8, stuff(0x040404, 0.0));
        for k in 0..6 {
            r.stain(area(x - 7.6 + 2.7 * k as f32, 47.0, 1.3, 7.0), 0.0, 0x9a7a2c, 0.9)
        }
        r.greasy(area(x - 12.0, 44.0, 24.0, 32.0), 0.3, 350 + i as u32);
        // O descanso do cabo, com o furo da chapa por onde ele sai.
        r.block(area(x - 13.0, 133.0, 26.0, 33.0), 2.5, -2.4, 1.6, stuff(0x191b1c, 0.2));
        r.disc((x, GROMMET_Y), 6.5, 1.6, 1.4, stuff(0x111111, 0.4));
        r.disc((x, GROMMET_Y), 3.9, -4.0, 1.0, stuff(0x020202, 0.0));
        // A etiqueta com a cor escrita: nem todo mundo distingue o fio no escuro.
        r.tape(area(x - 21.0, 187.0, 42.0, 12.0), 370 + i as u32);
        let name = ["vermelho", "amarelo", "azul", "branco"][i];
        by_hand(r, letters, name, (x, 193.0), 12.0, tint(0x14110d, 0.95), 380 + i as u64)
    }
    // O equipamento do meio: a grade, o visor morto e as luzinhas.
    for (x, y) in rack_lights() {
        r.block(area(x - 1.4, y - 1.0, 2.8, 2.0), 0.4, -0.8, 0.5, stuff(0x14201a, 0.6))
    }
    for k in 0..9 {
        r.groove((115.0 + 6.0 * k as f32, 101.0), (115.0 + 6.0 * k as f32, 119.0), 2.4, 2.6)
    }
    let [right, wrong] = signal_lamps(Job::Network);
    lens(r, right, 2.4, 0x1d3a1f);
    lens(r, wrong, 2.4, 0x4a1512);
    r.ink.wear(&mut Rng::seeded(35), 5000, 2.4, [0.45, 0.25]);
    r.settle_ink()
}

/// O computador de mesa de quem joga: o monitor no pé dele e, à frente, o teclado solto. O que a tela
/// diz se escreve por cima.
fn computer(r: &mut Relief, letters: &Letters) {
    // O pé, atrás do teclado.
    r.block(area(66.0, 172.0, 92.0, 7.0), 3.0, 2.0, 1.2, stuff(0x35342f, 0.4));
    r.block(area(92.0, 168.0, 40.0, 8.0), 2.0, 2.0, 1.8, stuff(0x4b4942, 0.4));
    let case = area(12.0, 7.0, 200.0, 164.5);
    r.block(case, 5.0, 4.0, 3.4, stuff(0x6e6a5c, 0.4));
    r.weather(case, Age { dirt: 0.8, rust: 0.0, scratches: 40 }, 501);
    glass(r, area(26.0, 18.0, 172.0, 146.0), 0x0a100d);
    // O botão de ligar.
    r.block(area(196.5, 165.6, 9.0, 4.0), 1.0, 1.0, 1.0, stuff(0x4b4942, 0.4));
    let base = area(9.0, 179.0, 206.0, 31.0);
    r.block(base, 3.0, 3.0, 2.2, stuff(0x67634f, 0.4));
    for row in 0..2 {
        for i in 0..13 {
            let x = 14.0 + 14.6 * i as f32 + 4.0 * row as f32;
            let a = area(x, 182.0 + 13.0 * row as f32, 12.6, 11.0);
            r.block(a, 1.6, 1.6, 1.4, stuff(0x8a8571, 0.4));
            r.greasy(area(a.x + 2.0, a.z + 2.0, 9.0, 7.0), 0.2 + 0.4 * clouds(i as f32 * 1.9, row as f32 * 3.0, 11), 510 + i as u32)
        }
    }
    r.weather(base, Age { dirt: 0.7, rust: 0.0, scratches: 20 }, 505);
    by_hand(r, letters, "não desligar", (60.0, 167.6), 7.0, tint(0x1c1a14, 0.75), 506);
    let [right, wrong] = signal_lamps(Job::Version);
    lens(r, right, 1.8, 0x1d3a1f);
    lens(r, wrong, 1.8, 0x4a1512);
    r.settle_ink()
}

/// A mesa de controle do telão: visor, teclado de botões quadrados, um deles arrancado, e os controles de som.
fn desk(r: &mut Relief, letters: &Letters, down: bool) {
    let wood = area(4.5, 6.5, 215.0, 203.0);
    r.block(wood, 2.0, 2.0, 1.5, stuff(0x4a2f1b, 0.35));
    // Os veios da madeira do púlpito.
    let mut dice = Rng::seeded(404);
    for _ in 0..46 {
        let y = dice.range_f32(8.0, 208.0);
        let (x, long) = (dice.range_f32(4.0, 180.0), dice.range_f32(20.0, 90.0));
        r.groove((x, y), ((x + long).min(219.0), y + dice.range_f32(-1.5, 1.5)), 0.7, 0.25)
    }
    r.weather(wood, Age { dirt: 1.0, rust: 0.0, scratches: 50 }, 401);
    let face = area(13.0, 14.0, 198.0, 188.0);
    r.block(face, 4.0, 4.0, 2.6, stuff(0x2f3036, 0.45));
    r.weather(face, Age { dirt: 0.75, rust: 0.3, scratches: 80 }, 411);
    for (x, y, turn) in [(19.0, 20.0, 0.3), (205.0, 20.0, 1.2), (19.0, 196.0, 2.0), (205.0, 196.0, 0.8)] {
        r.screw((x, y), 2.6, turn)
    }
    glass(r, area(28.0, 25.0, 98.0, 28.0), 0x222d1d);
    for i in 0..KEYPAD.len() {
        let a = key_area(Job::Screen, i);
        let Some(part) = key_part(Job::Screen, i) else {
            // Aqui falta a tecla: o buraco, o contato e a cola velha.
            r.block(area(a.x - 1.2, a.z - 1.2, a.width + 2.4, a.depth + 2.4), 2.0, -4.6, 1.2, stuff(0x0a0a0a, 0.0));
            r.block(area(a.x + 6.0, a.z + 6.0, a.width - 12.0, a.depth - 12.0), 1.0, 1.4, 1.0, stuff(0x2e4a34, 0.3));
            r.disc((a.x + 15.0, a.z + 11.0), 3.2, 0.9, 1.2, stuff(0x9a7434, 0.8));
            r.weather(a, Age { dirt: 0.7, rust: 0.3, scratches: 0 }, 480);
            continue;
        };
        let (color, sign) = match part {
            Part::Digit(digit) => (0xa39a80, digit.to_string()),
            _ => (0x8a3a26, "C".to_string()),
        };
        key(r, a, 2.0, 4.6, color, down);
        r.greasy(
            area(a.x + 5.0, a.z + 4.0, a.width - 10.0, a.depth - 8.0),
            0.35 + 0.35 * clouds(i as f32 * 2.9, 5.0, 9),
            430 + i as u32,
        );
        r.weather(a, Age { dirt: 0.5, rust: 0.0, scratches: 4 }, 450 + i as u32);
        let drop = if down { 0.7 } else { 0.0 };
        let color = if part == Part::Erase { tint(0xe0d5b4, 0.95) } else { tint(0x17140f, 0.95) };
        print(r, letters, &sign, (a.x + a.width * 0.5, a.z + a.depth * 0.5 + drop), 17.0, color, true)
    }
    // Do lado: os controles deslizantes, os botões de girar e a saída do microfone. Nada disso responde mais.
    for (i, at) in [0.72, 0.3, 0.55].into_iter().enumerate() {
        let x = 150.0 + 21.0 * i as f32;
        r.block(area(x - 2.0, 60.0, 4.0, 62.0), 1.8, -3.4, 1.0, stuff(0x050505, 0.0));
        for k in 0..7 {
            r.groove((x + 5.0, 62.0 + 9.6 * k as f32), (x + 8.0, 62.0 + 9.6 * k as f32), 0.6, 0.2)
        }
        let y = 62.0 + 50.0 * at;
        r.block(area(x - 6.0, y, 12.0, 9.0), 1.5, 5.0, 1.6, stuff(0x55534c, 0.5));
        r.groove((x - 5.0, y + 4.5), (x + 5.0, y + 4.5), 0.9, 1.0)
    }
    for (x, y, turn) in [(154.0, 143.0, 0.7_f32), (188.0, 143.0, 2.4)] {
        r.disc((x, y), 11.5, -0.8, 1.0, stuff(0x141416, 0.1));
        r.disc((x, y), 10.0, 6.0, 2.6, stuff(0x3c3a36, 0.5));
        r.groove((x, y), (x + turn.cos() * 8.5, y - turn.sin() * 8.5), 1.4, 1.6);
        r.greasy(area(x - 8.0, y - 8.0, 16.0, 16.0), 0.4, 490 + x as u32)
    }
    for x in [152.0, 171.0, 190.0] {
        r.disc((x, 177.0), 7.0, 1.4, 1.2, stuff(0x77736a, 0.8));
        r.disc((x, 177.0), 4.6, -5.0, 1.0, stuff(0x030303, 0.0))
    }
    let [right, wrong] = signal_lamps(Job::Screen);
    lens(r, right, 3.2, 0x1d3a1f);
    lens(r, wrong, 3.2, 0x4a1512);
    r.ink.wear(&mut Rng::seeded(37), 9000, 3.0, [0.45, 0.25]);
    r.settle_ink()
}

/// Onde cada peça solta está na figura delas.
pub const PARTS: Area = area(0.0, 0.0, 150.0, 46.0);
pub const GRIP: Area = area(1.0, 1.0, 26.0, 20.0);
pub const ARM: Area = area(30.0, 1.0, 8.0, 40.0);
pub fn plug_picture(cable: usize) -> Area {
    area(42.0 + 26.0 * cable as f32, 1.0, 22.0, 42.0)
}

pub fn cable_ink(cable: usize) -> u32 {
    [0xa8281c, 0xc9961c, 0x2c58b0, 0xbdb8a4][cable]
}

/// O punho e a haste das alavancas, e a ponta de cada cabo.
pub fn paint_parts() -> Relief {
    let mut r = Relief::new(PARTS);
    let grip = area(GRIP.x + 2.0, GRIP.z + 3.0, 22.0, 14.0);
    r.block(grip, 6.0, 5.0, 5.0, stuff(0x7c1f16, 0.8));
    for k in 0..4 {
        r.groove((grip.x + 5.5 + 3.6 * k as f32, grip.z + 2.5), (grip.x + 5.5 + 3.6 * k as f32, grip.z + 11.5), 0.8, 0.9)
    }
    r.weather(grip, Age { dirt: 0.6, rust: 0.0, scratches: 12 }, 501);
    let arm = area(ARM.x + 1.5, ARM.z, 5.0, 40.0);
    r.block(arm, 1.0, 3.0, 2.0, stuff(0x6f6b60, 0.8));
    r.weather(arm, Age { dirt: 0.6, rust: 0.8, scratches: 6 }, 511);
    for i in 0..CABLES {
        let a = plug_picture(i);
        // O conector transparente encardido, com os contatos, e a capa da cor do cabo.
        let head = area(a.x + 3.0, a.z + 1.0, 16.0, 21.0);
        r.block(head, 1.5, 4.0, 1.8, stuff(0x8d8b7c, 0.9));
        for k in 0..6 {
            r.stain(area(head.x + 1.6 + 2.2 * k as f32, head.z + 1.5, 1.2, 7.0), 0.0, 0xc79a34, 0.95)
        }
        r.block(area(head.x + 4.0, head.z + 10.0, 8.0, 9.0), 1.0, 1.4, 1.2, stuff(0xa5a28f, 0.9));
        let boot = area(a.x + 4.0, a.z + 20.0, 14.0, 19.0);
        r.block(boot, 4.0, 4.6, 4.0, stuff(cable_ink(i), 0.5));
        for k in 0..3 {
            r.groove((boot.x + 2.0, boot.z + 6.0 + 4.0 * k as f32), (boot.x + 12.0, boot.z + 6.0 + 4.0 * k as f32), 1.0, 1.0)
        }
        r.weather(area(a.x + 3.0, a.z + 1.0, 16.0, 38.0), Age { dirt: 0.45, rust: 0.0, scratches: 6 }, 520 + i as u32)
    }
    r
}

/// A figura das luzes, em branco para tomar qualquer cor: os sinais do visor, um clarão e um disco cheio.
pub const LIGHTS: (f32, f32) = (24.0 * SIGNS.len() as f32 + 48.0, 34.0);
/// Os sinais que um visor de sete traços sabe mostrar, na ordem da figura.
const SIGNS: [(char, u8); 14] = [
    ('0', 0b011_1111),
    ('1', 0b000_0110),
    ('2', 0b101_1011),
    ('3', 0b100_1111),
    ('4', 0b110_0110),
    ('5', 0b110_1101),
    ('6', 0b111_1101),
    ('7', 0b000_0111),
    ('8', 0b111_1111),
    ('9', 0b110_1111),
    ('E', 0b111_1001),
    ('r', 0b101_0000),
    ('o', 0b101_1100),
    ('-', 0b100_0000),
];
pub fn sign_picture(sign: char) -> Option<Area> {
    let which = SIGNS.iter().position(|(of, _)| *of == sign)?;
    Some(area(24.0 * which as f32, 0.0, 24.0, 34.0))
}
pub const FLARE: Area = area(24.0 * SIGNS.len() as f32, 0.0, 24.0, 24.0);
pub const ROUND: Area = area(24.0 * SIGNS.len() as f32 + 25.0, 1.0, 14.0, 14.0);

/// O lado do clarão que banha o objeto inteiro, em medidas do bloco: um ponto em cada uma, para a trama dele ser a
/// mesma do resto.
pub const FLASH: f32 = 316.0;

pub fn paint_flash() -> (Vec<[u8; 4]>, usize) {
    let side = FLASH as usize;
    let dot = |i: usize| {
        let off = ((i % side) as f32 + 0.5 - FLASH * 0.5).hypot((i / side) as f32 + 0.5 - FLASH * 0.5) / (FLASH * 0.5);
        // Nem no meio ele fecha: o que se errou continua à vista.
        [255, 255, 255, (0.5 * (1.0 - off).max(0.0) * 255.0) as u8]
    };
    ((0..side * side).map(dot).collect(), side)
}

pub fn paint_lights() -> (Vec<[u8; 4]>, usize) {
    let (wide, tall) = ((LIGHTS.0 * GRAIN) as usize, (LIGHTS.1 * GRAIN) as usize);
    // Os traços, do de cima em roda até o do meio, com o visor um pouco inclinado.
    let bars: [((f32, f32), (f32, f32)); 7] = [
        ((6.6, 4.5), (17.4, 4.5)),
        ((18.4, 5.6), (18.4, 15.9)),
        ((18.4, 18.1), (18.4, 28.4)),
        ((6.6, 29.5), (17.4, 29.5)),
        ((5.6, 18.1), (5.6, 28.4)),
        ((5.6, 5.6), (5.6, 15.9)),
        ((6.9, 17.0), (17.1, 17.0)),
    ];
    let mut all = Vec::with_capacity(wide * tall);
    for i in 0..wide * tall {
        let (x, y) = (((i % wide) as f32 + 0.5) / GRAIN, ((i / wide) as f32 + 0.5) / GRAIN);
        let cell = (x / 24.0) as usize;
        let level = if let Some((_, on)) = SIGNS.get(cell) {
            let u = x - cell as f32 * 24.0 + (y - 17.0) * 0.07;
            let near = bars
                .iter()
                .enumerate()
                .filter(|(k, _)| on >> k & 1 == 1)
                .map(|(_, ((ax, ay), (bx, by)))| {
                    let (dx, dy) = (bx - ax, by - ay);
                    let t = (((u - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
                    (u - ax - dx * t).abs() + (y - ay - dy * t).abs()
                })
                .fold(f32::MAX, f32::min);
            ((1.75 - near) * 2.0).clamp(0.0, 1.0)
        } else if x < FLARE.x + FLARE.width {
            let off = (x - FLARE.x - 12.0).hypot(y - 12.0) / 12.0;
            (1.0 - off).max(0.0).powi(2)
        } else {
            let off = (x - ROUND.x - 7.0).hypot(y - ROUND.z - 7.0);
            ((7.0 - off) * GRAIN + 0.5).clamp(0.0, 1.0)
        };
        all.push([255, 255, 255, (level * 255.0) as u8])
    }
    (all, wide)
}

/// O cursor: uma luva encardida que aponta, em pontos grandes de propósito. A ponta do dedo é o alvo.
const HAND: [&str; 17] = [
    "...##..........",
    "..#oo#.........",
    "..#oo#.........",
    "..#oo#.........",
    "..#o.###.......",
    "..#oo#oo###....",
    "..#oo#oo#oo##..",
    "###oo#oo#oo#o#.",
    "#o#oooooo.o#o#.",
    "#oo#ooooooooo#.",
    ".#ooo.ooooooo#.",
    "..#oooooo.ooo#.",
    "..#.oooooooo.#.",
    "...#oooooooo#..",
    "....#oo.oo.#...",
    "....#xxxxxx#...",
    "....########...",
];
/// Pontos da figura por ponto do desenho, e onde fica a ponta do dedo nele.
const COARSE: usize = 6;
pub const HAND_SIZE: (f32, f32) = (15.0, 17.0);
pub const FINGERTIP: (f32, f32) = (3.6, 0.6);

pub fn paint_hand() -> (Vec<[u8; 4]>, usize) {
    let (wide, tall) = (HAND_SIZE.0 as usize * COARSE, HAND.len() * COARSE);
    let shade = |code: u32, light: f32| rgb(code).map(|k| (k * light * 255.0) as u8);
    let all = (0..wide * tall).map(|i| {
        let (column, row) = (i % wide / COARSE, i / wide / COARSE);
        let light = if column < 5 { 1.0 } else { 0.84 };
        let [r, g, b] = match HAND[row].as_bytes()[column] {
            b'#' => shade(0x120e0a, 1.0),
            b'o' => shade(0xc9b98e, light),
            b'x' => shade(0x7a2a1e, light),
            // Dentro da mão, o ponto é sujeira; fora dela, nada.
            _ => {
                let line = HAND[row].as_bytes();
                let within =
                    line[..column].contains(&b'#') && line[column..].contains(&b'#') && line[column.saturating_sub(1)] != b'#';
                if !within || line[..column].iter().filter(|k| **k == b'o').count() == 0 {
                    return [0; 4];
                }
                shade(0x7d6b48, light)
            }
        };
        [r, g, b, 255]
    });
    (all.collect(), wide)
}
