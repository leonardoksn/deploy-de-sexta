//! Procura defeito de imagem; só saem pedidas pelo nome (`pisca`, `varredura`, `cintila`).

use super::tools::Shots;
use crate::gfx::rl::Image;
use crate::prelude::*;

/// O lado de cada pedaço em que a imagem é dividida para se achar o que pisca.
const BLOCK: usize = 32;

/// A luz média de cada pedaço da imagem, de 0 a 255.
fn block_lights(image: &Image) -> Vec<f32> {
    let (columns, rows) = (image.width() / BLOCK, image.height() / BLOCK);
    let mut sums = vec![0_u32; columns * rows];
    for (y, line) in image.pixels().chunks(image.width()).take(rows * BLOCK).enumerate() {
        for (x, [r, g, b, _]) in line.iter().take(columns * BLOCK).enumerate() {
            sums[y / BLOCK * columns + x / BLOCK] += u32::from(*r) + u32::from(*g) + u32::from(*b)
        }
    }
    sums.into_iter().map(|sum| sum as f32 / (3 * BLOCK * BLOCK) as f32).collect()
}

impl Shots<'_> {
    /// Um quadro por foto (`DEPLOY_QUADROS=1`), para contar os que saem sem a figura: o item girando e de perto, o
    /// cursor andando no inventário e no celular. Só quando pedida pelo nome.
    pub(super) fn flicker(&mut self) {
        if !self.asked("pisca") {
            return;
        }
        self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), true);
        self.office().without_villain();
        self.wait(20);
        self.office().stow(Carried { thing: Thing::Crowbar });
        self.office().pockets.take(Find::StorageKey);
        for clue in [Clue::Email, Clue::Card, Clue::Receipt] {
            self.office().read_clue(clue);
            self.office().close_panel()
        }
        self.session().hud = Hud::default();
        self.office().tick(TICK, Controls { pack_pressed: true, ..Controls::default() });
        self.office().examine(Kept::Pocket(Find::StorageKey), false);
        for _ in 0..4 {
            self.save("pisca-0-aquece")
        }
        // O mouse arrasta o item: oito pontos do bloco por quadro.
        let drag = |at: (f32, f32), click: bool| {
            let dragged = if click { (0.0, 0.0) } else { (15.0, 0.0) };
            PackTouch { at, moved: true, click, held: true, dragged, ..PackTouch::default() }
        };
        self.office().touch_pack(drag((60.0, 90.0), true));
        self.wait(1);
        for i in 0..40 {
            self.office().touch_pack(drag((60.0 + 5.0 * (i + 1) as f32, 90.0), false));
            self.wait(1);
            self.save(&format!("pisca-1-giro-{i:02}"))
        }
        for i in 0..12 {
            let wheel = if i < 6 { 1 } else { -1 };
            self.office().touch_pack(PackTouch { at: (160.0, 90.0), wheel, ..PackTouch::default() });
            self.wait(1);
            self.save(&format!("pisca-2-zoom-{i:02}"))
        }
        // O cursor passando pelas vagas e pelos botões do inventário.
        self.office().pack.exam = None;
        self.save("pisca-0-aquece");
        for i in 0..40 {
            let at = (10.0 + 7.5 * i as f32, 30.0 + 3.2 * i as f32);
            self.office().touch_pack(PackTouch { at, moved: true, ..PackTouch::default() });
            self.wait(1);
            self.save(&format!("pisca-3-mochila-{i:02}"))
        }
        self.office().pack = Pack::default();
        // E pela tela do celular, de canto a canto, em cada aplicativo.
        let margin = Frame::of_window().middle();
        let corner = phone_corner_in_block(margin);
        for (n, page) in [PhonePage::Home, PhonePage::Objectives, PhonePage::Lamp].into_iter().enumerate() {
            self.office().player.handset = Handset { page, ..Handset::held(1.0) };
            self.save("pisca-0-aquece");
            for i in 0..30 {
                let part = i as f32 / 29.0;
                let at = (corner.0 + PHONE_SCREEN.0 * PHONE_ZOOM * part, corner.1 + PHONE_SCREEN.1 * PHONE_ZOOM * (1.0 - part));
                self.office().touch_phone(PhoneTouch { at, moved: true, click: false, margin });
                self.wait(1);
                self.save(&format!("pisca-4-celular-{n}-{i:02}"))
            }
        }
        self.office().player.handset = Handset::default()
    }

    /// Every area of the floor, from a point every 12 m of it, to the four sides, with and without the
    /// flashlight. Only when asked for by name: `scripts/varredura-de-fundo.sh` looks in them for the
    /// background showing through.
    pub(super) fn sweep(&mut self) {
        if !self.asked("varredura") {
            return;
        }
        for (i, zone) in ZONES[Map::Office.zones()].iter().enumerate() {
            let a = zone.area;
            let count = (a.width.max(a.depth) / 12.0).ceil().max(1.0) as usize;
            for part in 0..count {
                let along = (part as f32 + 0.5) / count as f32;
                let (x, z) = if a.width >= a.depth { (along, 0.5) } else { (0.5, along) };
                for torch in [false, true] {
                    self.pose(v3(a.x + a.width * x, 0.0, a.z + a.depth * z), Vec3::ZERO, torch);
                    let at = self.office().player.at;
                    let stand = self.office().grid.nearest_point(at);
                    for (side, way) in
                        [v3(0.0, 0.0, -4.0), v3(4.0, 0.0, 0.0), v3(0.0, 0.0, 4.0), v3(-4.0, 0.0, 0.0)].into_iter().enumerate()
                    {
                        self.office().player.at = stand;
                        self.look(stand.add(way).add(v3(0.0, 1.6, 0.0)));
                        self.session().hud = Hud::default();
                        let state = if torch { "acesa" } else { "apagada" };
                        self.save(&format!("varredura-{i:02}-{part}-{side}-{state}"));
                    }
                }
            }
        }
    }

    /// Procura o que pisca: a cena parada, quadro depois de quadro, do lugar em que o dono viu e do meio de cada área.
    /// Só quando pedida (`cintila`), com `DEPLOY_QUADROS=1`. Falha se um pedaço da imagem pula mais do que `BLINK` e
    /// volta, e grava os dois quadros em que ele mais mudou.
    pub(super) fn shimmer(&mut self) {
        const FRAMES: usize = 24;
        /// Os primeiros ainda trazem a cena anterior.
        const SETTLED: usize = 40;
        const BLINK: f32 = 5.0;
        if !self.asked("cintila") {
            return;
        }
        // No fim do confronto, junto do pilar da arma (print de 27/12/2026 às 22:50).
        self.pose(v3(7.32, 0.0, -34.08), v3(7.32, 1.4, -40.0), false);
        let o = self.office();
        for job in JOBS {
            o.finish_job(job);
        }
        o.take_gun();
        o.summon(v3(7.68, 0.0, -64.21), 0.0);
        o.player.yaw = -753.0_f32.to_radians();
        self.wait(30);
        self.pass_cues();
        self.still_frames("cintila-print", SETTLED, FRAMES, BLINK);
        for (i, zone) in ZONES[Map::Office.zones()].iter().enumerate() {
            let a = zone.area;
            for (side, way) in
                [v3(0.0, 0.0, -4.0), v3(4.0, 0.0, 0.0), v3(0.0, 0.0, 4.0), v3(-4.0, 0.0, 0.0)].into_iter().enumerate()
            {
                self.pose(v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5), Vec3::ZERO, true);
                let at = self.office().player.at;
                let stand = self.office().grid.nearest_point(at);
                self.office().player.at = stand;
                self.look(stand.add(way).add(v3(0.0, 1.6, 0.0)));
                self.still_frames(&format!("cintila-{i:02}-{side}"), SETTLED, FRAMES, BLINK)
            }
        }
    }

    pub(super) fn still_frames(&mut self, name: &str, settled: usize, frames: usize, limit: f32) {
        if self.listing {
            if self.wanted.is_empty() || self.wanted.iter().any(|part| name.contains(part.as_str())) {
                self.tell(name)
            }
            return;
        }
        if !self.wanted.iter().any(|part| name.contains(part.as_str())) {
            return;
        }
        self.session().hud = Hud::default();
        (0..settled).for_each(|_| self.game.draw());
        let mut before: Option<(Image, Vec<f32>)> = None;
        // De cada pedaço, o quanto já subiu e o quanto já desceu de um quadro para o outro. O que só vai para um lado é a
        // câmera que se acomoda; o que pisca vai e volta.
        let mut swings: Vec<(f32, f32)> = Vec::new();
        let (mut worst, mut worst_at) = (0.0, (0, 0));
        for _ in 0..frames {
            self.game.draw();
            let Some(image) = Image::from_render(self.game.renderer.screen) else {
                self.all_saved = false;
                return;
            };
            let blocks = block_lights(&image);
            swings.resize(blocks.len(), (0.0, 0.0));
            if let Some((last, known)) = &before {
                for (place, swing) in swings.iter_mut().enumerate() {
                    let step = blocks[place] - known[place];
                    *swing = (swing.0.max(step), swing.1.max(-step));
                    let blink = swing.0.min(swing.1);
                    if blink > worst {
                        let columns = image.width() / BLOCK;
                        (worst, worst_at) = (blink, (place % columns * BLOCK, place / columns * BLOCK));
                        if blink > limit {
                            last.save(&self.folder.join(format!("{name}-antes.png")));
                            image.save(&self.folder.join(format!("{name}-depois.png")));
                        }
                    }
                }
            }
            before = Some((image, blocks))
        }
        let blinks = worst > limit;
        eprintln!("{name}: maior salto {worst:.1} em {worst_at:?}{}", if blinks { ", PISCA" } else { "" });
        self.all_saved &= !blinks
    }
}
