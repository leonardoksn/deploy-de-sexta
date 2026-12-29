//! As telas do jogo por inteiro, na ordem em que se pintam.

use super::rl::{self, RenderTexture};
use crate::prelude::*;

/// Com quantos pixels da tela as letras se desenham para cada um da fonte.
const FINE: (i32, i32) = (2, 9);

pub struct Screens {
    pub ui: Interface,
    /// A tela do celular.
    pub phone: RenderTexture,
}

impl Screens {
    /// `None` se uma das figuras não puder ser lida.
    pub fn new(font: Font) -> Option<Screens> {
        Some(Screens {
            ui: Interface::new(font)?,
            phone: rl::render_texture(PHONE_SCREEN.0 as i32, PHONE_SCREEN.1 as i32),
        })
    }

    pub fn fit(&mut self, frame: Frame) {
        self.ui.frame = frame;
        self.ui.fit((frame.scale as i32).clamp(FINE.0, FINE.1))
    }

    /// Anota a tela na folha `SCREEN_PAGE` e, com o celular na mão, a dele na folha dele.
    pub fn draw(&self, s: &Session) {
        let (ui, o) = (&self.ui, &s.office);
        if matches!(s.screen, Screen::Playing | Screen::Paused) {
            if o.shows_phone() && s.screen == Screen::Playing {
                ui.paint_phone(self.phone, o)
            }
            if s.screen == Screen::Playing {
                ui.draw_plan(o)
            }
            if o.pack.is_open && s.screen == Screen::Playing {
                ui.draw_pack(o, &s.hud)
            }
            if o.chest.is_open && s.screen == Screen::Playing {
                ui.draw_chest(o, &s.hud)
            }
            ui.draw_hud(&s.hud, o, s.screen == Screen::Paused);
            // Atingido, a imagem fica vermelha, e volta ao normal com o controle.
            if s.screen == Screen::Playing && o.helpless_left > 0.0 {
                ui.cover(ink(0.5, 0.0, 0.0, 0.1 * o.helpless_left / o.villain.strike.tuning.helpless_seconds))
            }
            if s.screen == Screen::Playing && s.hud.fade > 0.0 {
                ui.cover(ink(0.0, 0.0, 0.0, s.hud.fade))
            }
        }
        match s.screen {
            Screen::Paused => ui.cover(ink(0.0, 0.0, 0.0, 0.72)),
            // Lá fora não há mais andar nenhum para ver.
            Screen::Won if !s.in_options => ui.cover(ink(0.0, 0.0, 0.0, 1.0)),
            // O golpe se vê; depois, só o chão.
            Screen::Caught => ui.cover(ink(0.004, 0.004, 0.005, (s.shown_for / FALLS).min(1.0))),
            Screen::Title if s.in_options => ui.cover(ink(0.0, 0.0, 0.0, 0.5)),
            _ => {}
        }
        ui.in_middle(|| self.draw_menu(s));
        if s.screen == Screen::Title {
            ui.draw_version(" Bevy")
        }
    }

    /// O aviso do print, no alto e por cima de qualquer tela.
    pub fn print_notice(&self, text: &str) {
        let ui = &self.ui;
        ui.in_middle(|| {
            ui.text(text, 160.0, 14.0, 0.0, Anchor::Middle, 1.0, ink(0.86, 0.86, 0.8, 0.85));
        })
    }

    /// Enquanto o jogo se prepara; `part` vai de 0 a 1.
    pub fn loading(&self, part: f32) {
        let ui = &self.ui;
        ui.cover(ink(0.012, 0.012, 0.016, 1.0));
        ui.in_middle(|| {
            ui.text("DEPLOY DE SEXTA", 160.0, 84.0, 0.0, Anchor::Middle, 2.0, ink(0.86, 0.22, 0.17, 1.0));
            ui.text("Preparando os gráficos", 160.0, 118.0, 300.0, Anchor::Middle, 1.0, ink(0.7, 0.7, 0.66, 1.0));
            ui.fill(90.0, 146.0, 140.0, 3.0, ink(0.16, 0.16, 0.17, 1.0));
            ui.fill(90.0, 146.0, 140.0 * part, 3.0, ink(0.86, 0.22, 0.17, 1.0))
        })
    }

    /// No miolo de 320 por 240, como o mouse conta.
    fn draw_menu(&self, s: &Session) {
        let ui = &self.ui;
        let red = ink(0.86, 0.22, 0.17, 1.0);
        let pale = ink(0.86, 0.86, 0.8, 1.0);
        let grey = ink(0.6, 0.6, 0.56, 1.0);
        let green = ink(0.6, 0.85, 0.65, 1.0);
        let title = |text: &str, y, color| ui.text(text, 160.0, y, 0.0, Anchor::Middle, 2.0, color);
        let line = |text: &str, y, limit, color| ui.text(text, 160.0, y, limit, Anchor::Middle, 1.0, color);
        if s.in_options {
            title("OPÇÕES", 38.0, pale);
            self.draw_rows(s);
            return;
        }
        match s.screen {
            Screen::Title => {
                title("DEPLOY DE SEXTA", 38.0, red);
                let n = names();
                if s.has_old_save {
                    line(OLD_SAVE, 68.0, 300.0, ink(1.0, 0.82, 0.3, 1.0));
                } else {
                    line(&format!("{}. Sexta, 21:47. Um rollback do {}.", n.company_long, n.deploy_system), 68.0, 300.0, pale);
                }
                line(KEYS, 176.0, 0.0, grey);
            }
            Screen::Playing => {}
            Screen::Paused => {
                title("PAUSA", 50.0, pale);
                line(&s.jobs_text(), 142.0, 312.0, grey);
                line(&s.office.short_objective(), 204.0, 296.0, green);
            }
            Screen::Caught => {
                self.draw_torch_on_the_floor(s.shown_for - FALLS);
                ui.text(defeat_heading(s.attempts), 160.0, 14.0, 316.0, Anchor::Middle, 2.0, red);
                line(&reason_text(s.reason), 180.0, 296.0, pale);
            }
            Screen::Won => {
                match s.office.ending() {
                    Ending::Fled => self.draw_phone_at_home(s),
                    Ending::Silenced => self.draw_old_screen(s),
                }
                if s.locked_left <= 0.0 {
                    line(&clock_text(s.play_time), 184.0, 0.0, ink(0.4, 0.4, 0.38, 1.0));
                }
            }
        }
        self.draw_rows(s)
    }

    /// Em casa, com o celular na mão: o registro corre, para sozinho numa linha, e surge outra.
    fn draw_phone_at_home(&self, s: &Session) {
        let ui = &self.ui;
        let glass = (64.0, 10.0, 192.0, 164.0);
        ui.fill(glass.0 - 5.0, glass.1 - 5.0, glass.2 + 10.0, glass.3 + 10.0, ink(0.05, 0.05, 0.055, 1.0));
        ui.fill(glass.0, glass.1, glass.2, glass.3, ink(0.018, 0.026, 0.034, 1.0));
        for (i, (text, is_read)) in log_at_home(s.office.elapsed, s.shown_for).into_iter().enumerate() {
            let color = if is_read { ink(0.93, 0.95, 0.96, 1.0) } else { ink(0.34, 0.42, 0.47, 1.0) };
            ui.text(&text, glass.0 + 8.0, glass.1 + 5.0 + 14.0 * i as f32, 0.0, Anchor::Left, 1.0, color);
        }
    }

    /// A sala dos servidores, sem ninguém: a tela velha anda, uma linha por segundo.
    fn draw_old_screen(&self, s: &Session) {
        let ui = &self.ui;
        let glass = (58.0, 10.0, 204.0, 164.0);
        for (grown, light) in [(16.0, 0.012), (10.0, 0.022), (5.0, 0.05)] {
            let green = ink(light * 0.75, light, light * 0.8, 1.0);
            ui.fill(glass.0 - grown, glass.1 - grown.min(8.0), glass.2 + grown * 2.0, glass.3 + grown * 2.0, green)
        }
        ui.fill(glass.0, glass.1, glass.2, glass.3, ink(0.012, 0.03, 0.018, 1.0));
        for (i, text) in log_in_the_dark(s.office.elapsed, s.shown_for).into_iter().enumerate() {
            ui.text(&text, glass.0 + 14.0, glass.1 + 5.0 + 14.0 * i as f32, 0.0, Anchor::Left, 1.0, ink(0.5, 0.9, 0.6, 1.0));
        }
        // As linhas da imagem do tubo.
        for i in 0..(glass.3 / 3.0) as usize {
            ui.fill(glass.0, glass.1 + 3.0 * i as f32, glass.2, 1.0, ink(0.0, 0.0, 0.0, 0.28))
        }
    }

    /// A lanterna que rolou pelo chão e, no facho, a barra do manto; acima dela, a fenda.
    fn draw_torch_on_the_floor(&self, time: f32) {
        if time <= 0.0 {
            return;
        }
        let ui = &self.ui;
        // Rola, balança e para.
        let sway = (time * 5.0).sin() * 7.0 * (-time * 1.6).exp();
        let (x, y) = (62.0, 122.0);
        let warm = |light: f32| ink(0.95 * light, 0.78 * light, 0.5 * light, 1.0);
        const STRIP: f32 = 3.0;
        for i in 0..78 {
            let far = i as f32 / 78.0;
            let middle = y + sway * far * 2.0;
            let half = 3.0 + 40.0 * far;
            let light = 0.42 * (1.0 - far).powf(1.5) + 0.02;
            // As juntas do piso cortam o facho.
            let light = if i % 17 == 9 { light * 0.55 } else { light };
            let left = x + 8.0 + STRIP * i as f32;
            ui.fill(left, middle - half, STRIP, half * 2.0, warm(light * 0.45));
            ui.fill(left, middle - half * 0.62, STRIP, half * 1.24, warm(light))
        }
        ui.fill(x - 24.0, y - 5.0, 26.0, 10.0, ink(0.06, 0.06, 0.065, 1.0));
        ui.fill(x + 2.0, y - 7.0, 7.0, 14.0, ink(0.09, 0.09, 0.095, 1.0));
        ui.fill(x + 8.0, y - 5.0, 2.0, 10.0, ink(1.0, 0.95, 0.8, 1.0));
        // A barra do manto entra pela direita, devagar, e para no facho.
        let into = ((time - 1.0) / 1.5).clamp(0.0, 1.0);
        let into = into * into * (3.0 - 2.0 * into);
        let edge = 306.0 - 116.0 * into;
        let ragged = |i: i32| (hash(i / 2, 3, 41) * 11.0 + hash(i, 7, 41) * 5.0).round();
        for i in 0..40 {
            let left = edge + STRIP * i as f32;
            if into <= 0.0 || left > 312.0 {
                break;
            }
            let far = ((left - x - 8.0) / 234.0).clamp(0.0, 1.0);
            let half = 3.0 + 40.0 * far;
            let hem = y + half * 0.55 - ragged(i);
            // Acima do facho não há luz: o manto tapa o que houver atrás.
            ui.fill(left, y - 60.0, STRIP, hem - y + 60.0, ink(0.0, 0.0, 0.0, 1.0));
            // As dobras, e um fio do forro na barra.
            let fold = 0.35 + 0.65 * (i as f32 * 0.9 + hash(i / 3, 1, 43) * 3.0).sin().abs();
            let light = 0.17 * fold * (1.0 - far * 0.55) * if i == 0 { 1.9 } else { 1.0 };
            ui.fill(left, y - half, STRIP, hem - y + half, ink(light * 0.62, light * 0.52, light * 0.5, 1.0));
            ui.fill(left, hem - 2.0, STRIP, 2.0, ink(light * 1.5, light * 0.2, light * 0.16, 1.0))
        }
        // No escuro, acima, a fenda desce até perto.
        let near = ((time - 2.3) / 1.5).clamp(0.0, 1.0);
        if near > 0.0 {
            let near = near * near * (3.0 - 2.0 * near);
            let (top, long, wide) = (40.0 + 6.0 * near, 9.0 + 21.0 * near, 1.0 + 2.0 * near);
            let at = 226.0 - wide * 0.5;
            ui.fill(at - 2.0, top - 1.0, wide + 4.0, long + 2.0, ink(0.1, 0.004, 0.003, 1.0));
            ui.fill(at, top, wide, long, ink(0.95, 0.09, 0.05, 1.0))
        }
    }

    fn draw_rows(&self, s: &Session) {
        let ui = &self.ui;
        let rows = s.rows();
        for (i, row) in rows.iter().enumerate() {
            let chosen = i == s.cursor;
            let color = if chosen { ink(1.0, 0.92, 0.6, 1.0) } else { ink(0.7, 0.7, 0.66, 1.0) };
            let label = if chosen && rows.len() > 1 { &format!("> {} <", row.label) } else { &row.label };
            ui.text(label, 160.0, row.y, 0.0, Anchor::Middle, 1.0, color);
            let ratio = match row.action {
                Action::Volume => s.settings.volume,
                Action::Sensitivity => (s.settings.mouse_sensitivity - MIN_SENSITIVITY) / (MAX_SENSITIVITY - MIN_SENSITIVITY),
                _ => continue,
            };
            ui.fill(SLIDER_LEFT, row.y + 17.0, SLIDER_WIDTH, 2.0, ink(0.3, 0.3, 0.3, 1.0));
            ui.fill(SLIDER_LEFT, row.y + 17.0, SLIDER_WIDTH * ratio, 2.0, color);
            ui.fill(SLIDER_LEFT + SLIDER_WIDTH * ratio - 2.0, row.y + 14.0, 4.0, 8.0, color)
        }
    }
}

/// Segundos do golpe até só restar o chão.
const FALLS: f32 = 0.7;

const KEYS: &str = "WASD anda   Shift corre   Ctrl/C agacha
E usa   F lanterna   Q bate a porta   Esc pausa
Tab celular   M mapa   B mochila   1 a 4 na mão
Espaço usa a mão e atira   G mira   R arremessa
Agachado + E: embaixo das mesas";
