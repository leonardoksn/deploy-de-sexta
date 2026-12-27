//! As telas do jogo por inteiro, na ordem em que se pintam: a parte de `rust/src/game/window.rs` que não
//! depende da janela.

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
            // Agarrado, a imagem fica vermelha e volta ao normal enquanto ele se solta.
            if s.screen == Screen::Playing && o.grabbed_left > 0.0 {
                ui.cover(ink(0.5, 0.0, 0.0, 0.12 * o.grabbed_left / o.life.tuning.grab_seconds))
            }
            if s.screen == Screen::Playing && s.hud.fade > 0.0 {
                ui.cover(ink(0.0, 0.0, 0.0, s.hud.fade))
            }
        }
        match s.screen {
            Screen::Paused => ui.cover(ink(0.0, 0.0, 0.0, 0.72)),
            // O que sobrou dele continua à vista atrás do texto.
            Screen::Won if !s.in_options => ui.cover(ink(0.05, 0.0, 0.0, 0.72)),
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
                    line(&format!("{}. Sexta, seis da tarde. O {} caiu.", n.company_long, n.deploy_system), 68.0, 300.0, pale);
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
                ui.text(defeat_heading(s.reason, s.attempts), 160.0, 14.0, 316.0, Anchor::Middle, 2.0, red);
                line(&reason_text(s.reason), 180.0, 296.0, pale);
                // A última coisa que ele diz.
                if s.reason != Reason::Fire {
                    line(&s.hud.subtitle, 152.0, 300.0, ink(0.95, 0.72, 0.6, 1.0));
                }
            }
            Screen::Won => {
                let gold = ink(1.0, 0.82, 0.3, 1.0);
                let (heading, rest) = victory_heading();
                title(heading, 16.0, gold);
                line(rest, 40.0, 0.0, gold);
                line(&victory_summary(), 56.0, 304.0, pale);
                let y: f32 = 76.0;
                let score = format!("Tempo: {}   Tiros: {}", clock_text(s.play_time), s.office.showdown.shots);
                line(&score, y.max(138.0) + 6.0, 0.0, green);
            }
        }
        self.draw_rows(s)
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

const KEYS: &str = "WASD anda   Shift corre   Ctrl/C agacha
E usa   F lanterna   Q bate a porta   Esc pausa
Tab celular   M mapa   B mochila   1 a 4 na mão
Espaço usa a mão e atira   G mira   R arremessa
Agachado + E: embaixo das mesas";
