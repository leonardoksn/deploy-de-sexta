//! As texturas do mercado, pintadas em código como as de `paint.rs`. As de parede vão do teto do escritório ao chão uma
//! vez só, na altura; as outras se repetem por metro.

use super::paint::{Art, SIDE, cloud, hash, noise, step};
use crate::prelude::*;

const S: f32 = SIDE as f32;
const RUST: Vec3 = v3(0.3, 0.15, 0.07);
const GRIME: Vec3 = v3(0.08, 0.07, 0.055);

/// Quanto falta, em pixels, para a borda da célula em que se está, e qual é ela.
fn cell(x: f32, y: f32, across: f32, down: f32) -> (f32, i32, i32) {
    let (u, v) = ((x * across).fract(), (y * down).fract());
    let edge = (u.min(1.0 - u) * S / across).min(v.min(1.0 - v) * S / down);
    (edge, (x * across) as i32, (y * down) as i32)
}

/// Como `cell`, com uma fiada deslocada de meia peça a cada duas.
fn course(x: f32, y: f32, across: f32, down: f32) -> (f32, i32, i32) {
    let row = (y * down) as i32;
    let x = (x + if row % 2 == 0 { 0.0 } else { 0.5 / across }).fract();
    cell(x, y, across, down)
}

/// Água que escorreu do teto.
fn runs(a: &mut Art, color: Vec3, strength: f32, seed: u32) {
    a.each(|x, y, p| {
        let long = noise(x, 0.0, 24, 1, seed).powi(3) * 1.3;
        p.lerp(color, (1.0 - step(long * 0.5, long + 0.03, y)) * noise(x, y, 50, 5, seed + 1) * strength)
    })
}

/// A sujeira que sobe do chão.
fn dirty_foot(a: &mut Art, from: f32, strength: f32, seed: u32) {
    a.each(|x, y, p| p.lerp(GRIME, step(from, 1.0, y) * (0.3 + 0.7 * cloud(x, y, 8, seed)) * strength))
}

/// Porcelanato claro de loja, riscado pelas rodas dos carrinhos.
pub fn shop_floor(a: &mut Art) {
    a.each(|x, y, _| {
        let (edge, i, k) = cell(x, y, 4.0, 4.0);
        let speck = hash((x * S * 1.4) as i32, (y * S * 1.4) as i32, 901);
        let own = v3(0.64, 0.62, 0.56).scale(0.9 + 0.1 * hash(i, k, 902) + 0.08 * cloud(x, y, 4, 903));
        let stone = if speck > 0.93 { own.scale(0.72) } else if speck < 0.06 { own.scale(1.12) } else { own };
        if edge < 0.7 { v3(0.27, 0.25, 0.21) } else { stone }
    });
    for i in 0..9 {
        let (x, y) = (hash(i, 1, 905) * 100.0, hash(i, 2, 905) * S);
        let lean = (hash(i, 3, 905) - 0.5) * 30.0;
        for off in [0.0, 5.0] {
            a.stroke((x, y + off), (x + 28.0, y + off + lean), 0.6, v3(0.16, 0.15, 0.14), 0.3)
        }
    }
    a.stains(v3(0.3, 0.26, 0.19), 3, 0.4, 0.5, 907);
    a.grain(0.07, 908)
}

/// Placas de forro leves em perfis de metal, uma delas caída.
pub fn panel_ceiling(a: &mut Art) {
    a.each(|x, y, _| {
        let (edge, i, k) = cell(x, y, 4.0, 4.0);
        let pits = hash((x * S) as i32, (y * S) as i32, 911) > 0.9;
        let sheet = v3(0.72, 0.72, 0.68).scale(0.88 + 0.14 * hash(i, k, 912)).scale(if pits { 0.82 } else { 1.0 });
        match () {
            () if edge < 1.0 => v3(0.82, 0.82, 0.78),
            () if (i, k) == (2, 1) => v3(0.035, 0.035, 0.035),
            () if edge < 1.8 => sheet.scale(0.6),
            () => sheet,
        }
    });
    a.spot((20.0, 84.0), (14.0, 12.0), v3(0.42, 0.31, 0.16), 0.6);
    a.halo((20.0, 84.0), 13.0, 2.0, v3(0.3, 0.19, 0.08), 0.7);
    a.stains(v3(0.34, 0.31, 0.24), 3, 0.3, 0.35, 914);
    a.grain(0.06, 915)
}

/// Parede de loja: painel claro, uma faixa de cor gasta no alto e a barra de borracha onde os carrinhos batem.
pub fn shop_wall(a: &mut Art) {
    a.each(|x, y, _| {
        let seam = (x * 2.0).fract().min(1.0 - (x * 2.0).fract()) * S * 0.5;
        let base = v3(0.7, 0.67, 0.58).scale(0.86 + cloud(x, y, 3, 921) * 0.24);
        if seam < 0.6 { base.scale(0.5) } else { base }
    });
    a.block(0.0, 13.0, 128.0, 13.0, v3(0.44, 0.1, 0.07), 0.9);
    a.block(0.0, 27.0, 128.0, 2.0, v3(0.44, 0.1, 0.07), 0.8);
    a.block(0.0, 100.0, 128.0, 5.0, v3(0.12, 0.12, 0.13), 1.0);
    a.block(0.0, 100.0, 128.0, 1.0, v3(0.34, 0.34, 0.34), 0.8);
    a.block(0.0, 123.0, 128.0, 5.0, v3(0.14, 0.13, 0.12), 1.0);
    for i in 0..14 {
        let (x, y) = (hash(i, 1, 923) * 110.0, 94.0 + hash(i, 2, 923) * 26.0);
        a.stroke((x, y), (x + 6.0 + hash(i, 3, 923) * 18.0, y + hash(i, 4, 923) * 2.0), 0.5, v3(0.15, 0.14, 0.13), 0.45)
    }
    a.stains(v3(0.36, 0.31, 0.22), 4, 0.34, 0.45, 925);
    runs(a, v3(0.32, 0.24, 0.13), 0.55, 926);
    dirty_foot(a, 0.8, 0.7, 928);
    a.grain(0.06, 929)
}

/// Azulejo branco de cozinha industrial, com a chapa de inox embaixo.
pub fn white_tiles(a: &mut Art) {
    a.each(|x, y, _| {
        let (edge, i, k) = course(x, y, 9.0, 20.0);
        let own = v3(0.8, 0.82, 0.78).scale(0.88 + 0.12 * hash(i, k, 931));
        let gone = hash(i, k, 932) > 0.975;
        match () {
            () if edge < 0.55 => v3(0.3, 0.27, 0.2),
            () if gone => v3(0.33, 0.3, 0.25).scale(0.8 + 0.4 * noise(x, y, 40, 40, 933)),
            () => own,
        }
    });
    a.stains(v3(0.5, 0.42, 0.25), 4, 0.32, 0.45, 934);
    runs(a, RUST, 0.7, 935);
    a.each(|x, y, p| p.lerp(v3(0.06, 0.07, 0.045), (1.0 - step(0.0, 0.22, y)) * step(0.46, 0.7, cloud(x, y, 6, 937)) * 0.8));
    // A chapa, com os arranhões ao comprido.
    a.each(|x, y, p| {
        if y < 0.845 {
            return p;
        }
        let steel = v3(0.46, 0.49, 0.5).scale(0.78 + noise(x, y, 4, 60, 938) * 0.36);
        if y < 0.853 { v3(0.14, 0.14, 0.14) } else { steel }
    });
    dirty_foot(a, 0.88, 0.8, 939);
    a.grain(0.07, 940)
}

/// Lajota vermelha antiderrapante, com a água suja que não secou.
pub fn quarry_tiles(a: &mut Art) {
    a.each(|x, y, _| {
        let (edge, i, k) = cell(x, y, 8.0, 8.0);
        let own = v3(0.36, 0.17, 0.12).scale(0.75 + 0.4 * hash(i, k, 941)).scale(0.8 + 0.35 * cloud(x, y, 5, 942));
        if edge < 0.9 { v3(0.1, 0.085, 0.07) } else { own }
    });
    a.stains(v3(0.07, 0.05, 0.045), 3, 0.44, 0.75, 943);
    a.stains(v3(0.42, 0.36, 0.3), 6, 0.24, 0.3, 944);
    a.grain(0.16, 945)
}

/// Painel isolante de câmara fria: chapa branca em faixas de um metro e pouco, com gelo nas juntas.
pub fn cold_panels(a: &mut Art) {
    a.each(|x, y, _| {
        let seam = (x * 3.0).fract().min(1.0 - (x * 3.0).fract()) * S / 3.0;
        let base = v3(0.62, 0.7, 0.72).scale(0.84 + cloud(x, y, 3, 951) * 0.26);
        let groove = if seam < 0.7 { 0.34 } else if seam < 1.7 { 1.16 } else { 1.0 };
        let ice = (1.0 - step(0.5, 9.0, seam)) * step(0.36, 0.62, cloud(x, y, 9, 952));
        base.scale(groove).lerp(v3(0.86, 0.93, 0.96), ice * 0.7)
    });
    a.each(|x, y, p| {
        let ends = (1.0 - step(0.0, 0.16, y)) + step(0.8, 0.98, y);
        p.lerp(v3(0.84, 0.92, 0.96), ends * step(0.34, 0.6, cloud(x, y, 10, 954)) * 0.75)
    });
    a.block(0.0, 108.0, 128.0, 4.0, v3(0.36, 0.4, 0.42), 0.9);
    for i in 0..10 {
        let (x, y) = (hash(i, 1, 955) * 100.0, 70.0 + hash(i, 2, 955) * 45.0);
        a.stroke((x, y), (x + 8.0 + hash(i, 3, 955) * 16.0, y + 2.0), 0.5, v3(0.2, 0.22, 0.23), 0.35)
    }
    runs(a, v3(0.28, 0.24, 0.17), 0.45, 956);
    a.grain(0.06, 957)
}

/// Chapa xadrez de alumínio, com geada pisada.
pub fn tread_plate(a: &mut Art) {
    a.each(|x, y, _| {
        let (i, k) = ((x * 16.0) as i32, (y * 16.0) as i32);
        let (u, v) = ((x * 16.0).fract() - 0.5, (y * 16.0).fract() - 0.5);
        let (long, wide) = if (i + k) % 2 == 0 { (u + v, u - v) } else { (u - v, u + v) };
        let raised = long.abs() < 0.62 && wide.abs() < 0.17;
        v3(0.3, 0.33, 0.35).scale(if raised { 1.45 } else { 0.85 }).scale(0.8 + 0.4 * cloud(x, y, 4, 961))
    });
    a.stains(v3(0.7, 0.78, 0.82), 4, 0.36, 0.45, 962);
    a.stains(v3(0.08, 0.08, 0.075), 3, 0.34, 0.6, 963);
    a.grain(0.1, 964)
}

/// Bloco de concreto aparente, com uma faixa amarela gasta à altura da mão.
pub fn blocks(a: &mut Art) {
    a.each(|x, y, _| {
        let (edge, i, k) = course(x, y, 7.0, 21.0);
        let own = v3(0.4, 0.395, 0.37).scale(0.74 + 0.3 * hash(i, k, 971)).scale(0.8 + 0.4 * noise(x, y, 64, 64, 972));
        if edge < 0.8 { own.scale(0.42) } else { own }
    });
    a.each(|x, y, p| {
        let band = y > 0.69 && y < 0.735 && cloud(x, y, 9, 973) > 0.42;
        if band { p.lerp(v3(0.62, 0.45, 0.08), 0.75) } else { p }
    });
    runs(a, v3(0.12, 0.11, 0.09), 0.85, 974);
    a.stains(v3(0.62, 0.61, 0.57), 6, 0.26, 0.4, 976);
    dirty_foot(a, 0.72, 0.85, 977);
    a.grain(0.18, 978)
}

/// Piso de galpão: juntas serradas, marcas de pneu e óleo. Um lado são quatro metros.
pub fn warehouse_floor(a: &mut Art) {
    a.each(|x, y, _| {
        let (edge, ..) = cell(x, y, 1.0, 1.0);
        let base = v3(0.36, 0.36, 0.34).scale(0.72 + 0.5 * cloud(x, y, 5, 981));
        if edge < 0.6 { base.scale(0.3) } else { base }
    });
    for (x, lean) in [(30.0, 9.0), (46.0, 9.0), (92.0, -14.0), (106.0, -14.0)] {
        a.stroke((x, 0.0), (x + lean, 128.0), 5.0, v3(0.12, 0.12, 0.12), 0.3)
    }
    a.each(|x, y, p| p.lerp(v3(0.05, 0.045, 0.04), step(0.66, 0.74, cloud(x, y, 4, 985)) * 0.7));
    a.stains(v3(0.2, 0.16, 0.11), 4, 0.36, 0.5, 983);
    a.grain(0.18, 984)
}

/// Telha de metal vista por baixo, com as terças que a seguram.
pub fn metal_roof(a: &mut Art) {
    a.each(|x, y, _| {
        let wave = (x * 10.0 * TAU).sin() * 0.5 + 0.5;
        let sheet = v3(0.4, 0.43, 0.43).scale(0.4 + 0.65 * wave).scale(0.8 + 0.4 * cloud(x, y, 3, 991));
        let beam = (y - 0.5).abs();
        match () {
            () if beam < 0.035 => v3(0.2, 0.13, 0.1).scale(0.8 + 0.5 * noise(x, y, 30, 4, 992)),
            () if beam < 0.05 => sheet.scale(0.4),
            () => sheet,
        }
    });
    a.stains(RUST, 4, 0.4, 0.7, 993);
    a.grain(0.14, 994)
}

/// A parede de quem trabalha ali: duas tintas baratas, cinza azulada embaixo, remendos, fita que ficou.
pub fn staff_wall(a: &mut Art) {
    a.each(|x, y, _| {
        let line = 0.56 + (noise(x, 0.0, 30, 1, 1001) - 0.5) * 0.012;
        let paint = if y < line { v3(0.56, 0.52, 0.41) } else { v3(0.24, 0.31, 0.36) };
        paint.scale(0.74 + cloud(x, y, 4, 1002) * 0.46)
    });
    // Remendos de massa que ninguém pintou.
    a.each(|x, y, p| p.lerp(v3(0.5, 0.49, 0.45), step(0.6, 0.66, cloud(x, y, 5, 1010)) * 0.6));
    a.each(|x, y, p| {
        let bare = step(0.64, 0.68, cloud(x, y, 7, 1003)) * step(0.45, 0.6, y);
        p.lerp(v3(0.36, 0.33, 0.28), bare * 0.95)
    });
    for (x, y) in [(30.0, 52.0), (43.0, 52.0), (100.0, 40.0)] {
        a.block(x, y, 4.0, 2.0, v3(0.66, 0.6, 0.42), 0.8)
    }
    for i in 0..8 {
        let (x, y) = (hash(i, 1, 1005) * 112.0, 84.0 + hash(i, 2, 1005) * 40.0);
        a.stroke((x, y), (x + 4.0 + hash(i, 3, 1005) * 14.0, y + hash(i, 4, 1005) * 3.0), 0.6, GRIME, 0.5)
    }
    runs(a, v3(0.2, 0.14, 0.07), 0.95, 1006);
    dirty_foot(a, 0.7, 1.0, 1008);
    a.grain(0.12, 1009)
}

/// Placas de vinil gastas até o contrapiso; faltam algumas.
pub fn worn_vinyl(a: &mut Art) {
    a.each(|x, y, _| {
        let (edge, i, k) = cell(x, y, 6.0, 6.0);
        let own = if (i + k) % 2 == 0 { v3(0.4, 0.38, 0.32) } else { v3(0.25, 0.28, 0.28) };
        let glue = v3(0.11, 0.085, 0.06).scale(0.7 + 0.7 * noise(x, y, 40, 40, 1011));
        match () {
            () if hash(i, k, 1012) > 0.9 => glue,
            () if edge < 0.5 => own.scale(0.4),
            () => own.scale(0.7 + 0.45 * cloud(x, y, 4, 1013)),
        }
    });
    a.stains(v3(0.12, 0.1, 0.07), 3, 0.46, 0.75, 1014);
    a.grain(0.16, 1015)
}
