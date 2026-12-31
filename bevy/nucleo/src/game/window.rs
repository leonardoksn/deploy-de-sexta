//! O jogo em volta da partida, sem a janela: a câmera, e quem desenha posto por fora.

use crate::gfx::rl::{RenderTexture, render_texture};
use crate::prelude::*;

/// Onde estão os olhos do jogador, e para onde vai a luz dele.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub eye: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub torch: f32,
    pub torch_reach: f32,
    /// Metade do cone, em graus.
    pub torch_angle: f32,
}

impl Camera {
    pub fn of(s: &Session) -> Camera {
        if s.screen == Screen::Title {
            let eye = if s.office.map == Map::Market { v3(12.0, 1.7, 41.0) } else { v3(4.6, 1.5, -8.9) };
            let yaw = if s.office.map == Map::Market { PI } else { radians(60.0) };
            return Camera { eye, yaw, pitch: 0.0, torch: 0.0, torch_reach: 13.0, torch_angle: 27.0 };
        }
        let o = &s.office;
        let p = &o.player;
        let bob = if p.spot.is_none() { p.bob.sin().abs() * p.tuning.head_bob } else { 0.0 };
        // Uma cena longe de quem joga: os olhos e a luz são os dela, e o andar é o de lá.
        if let Some(shot) = s.office.scene_shot.filter(|shot| shot.is_apart) {
            let way = shot.lit.sub(shot.eye);
            let pitch = way.y.atan2(way.x.hypot(way.z));
            return Camera { eye: shot.eye, yaw: yaw_of(way), pitch, torch: shot.torch, torch_reach: 13.0, torch_angle: 38.0 };
        }
        let (torch_reach, torch_angle) = match () {
            () if p.battery.is_empty() => (6.0, 36.0),
            () => (13.0, 27.0),
        };
        Camera {
            eye: o.eye().sub(v3(0.0, bob, 0.0)),
            yaw: p.yaw,
            // Um olhar para baixo, para a mão que vai ao bolso.
            pitch: p.pitch - 0.07 * (p.handset.raise * PI).sin(),
            torch: p.light_level() * p.tuning.flashlight_energy,
            torch_reach,
            torch_angle,
        }
    }

    pub fn ahead(&self) -> Vec3 {
        let flat = forward_of(self.yaw);
        v3(flat.x * self.pitch.cos(), self.pitch.sin(), flat.z * self.pitch.cos())
    }

    pub fn right(&self) -> Vec3 {
        let flat = forward_of(self.yaw);
        v3(-flat.z, 0.0, flat.x)
    }
}

/// De 0 a 1, o quanto as bordas da imagem avermelham.
pub fn danger_of(s: &Session) -> f32 {
    match s.screen {
        Screen::Playing | Screen::Paused => s.office.danger(),
        Screen::Caught => 1.0,
        _ => 0.0,
    }
}

/// Quem desenha: o motor.
pub trait Palco {
    /// Uma imagem da partida como está, sem que o tempo passe. Diz quantas malhas ela tem.
    fn draw(&mut self, session: &mut Session) -> usize;
    /// Joga até o piloto parar. Diz se deu certo.
    fn run(&mut self, session: &mut Session, pilot: &mut Pilot);
}

/// O que as fotos (`tools.rs`) e as medições (`measure.rs`) precisam conhecer do jogo.
pub struct Game {
    pub session: Session,
    pub renderer: Renderer,
    palco: Box<dyn Palco>,
}

pub struct Renderer {
    pub screen: RenderTexture,
    /// Quantas malhas teve a última imagem.
    pub drawn: usize,
}

impl Renderer {
    /// Quem desenha já deixa alguns quadros passarem antes de cada foto.
    pub fn settle(&mut self, _: &mut Office) {}
}

impl Game {
    pub fn new(plan: &Plan, seed: usize, palco: Box<dyn Palco>) -> Game {
        let renderer = Renderer { screen: render_texture(1, 1), drawn: 0 };
        Game { session: Session::new(plan, seed), renderer, palco }
    }

    pub fn draw(&mut self) {
        self.renderer.drawn = self.palco.draw(&mut self.session)
    }

    /// Desenhar já mostra.
    pub fn present(&mut self) {}

    pub fn run(&mut self, pilot: Option<&mut Pilot>) {
        if let Some(pilot) = pilot {
            self.palco.run(&mut self.session, pilot)
        }
    }
}
