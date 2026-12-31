//! User preferences kept between sessions, in an ini file. What the file lacks or has wrong falls
//! back to the default; what is out of range is clamped.

use super::pace::Speed;

/// How the player wants the game to look.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Graphics {
    /// High where there is a video card that keeps up with it, light elsewhere.
    Automatic,
    High,
    Light,
}

/// How much of the high graphics there is: its pixels, first of all.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum Quality {
    Low,
    Medium,
    High,
}

impl Quality {
    pub const ALL: [Quality; 3] = [Quality::Low, Quality::Medium, Quality::High];

    pub fn name(self) -> &'static str {
        ["baixa", "média", "alta"][self as usize]
    }

    /// In the file and at the command line, without accents.
    pub fn key(self) -> &'static str {
        ["baixa", "media", "alta"][self as usize]
    }

    pub fn from_key(key: &str) -> Option<Quality> {
        Quality::ALL.into_iter().find(|quality| quality.key() == key)
    }

    pub fn lower(self) -> Option<Quality> {
        (self as usize).checked_sub(1).map(|i| Quality::ALL[i])
    }

    /// The next one, and after the last the first.
    pub fn next(self) -> Quality {
        Quality::ALL[(self as usize + 1) % Quality::ALL.len()]
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Settings {
    /// 0..1, linear, over everything.
    pub volume: f32,
    pub fullscreen: bool,
    /// Pictures per second while playing: 30, or 60 for whoever has a machine to spare.
    pub frame_limit: u32,
    pub graphics: Graphics,
    pub quality: Quality,
    /// The automatic choice already saw that not even the lowest quality keeps up here.
    pub is_high_too_heavy: bool,
    /// The look of an old console: few lines and few colours.
    pub retro: bool,
    /// One touch to get down and another to get up; otherwise the key is held.
    pub crouch_toggle: bool,
    /// A câmera de ombro, que quem joga gira, no lugar dos planos fixos. None: ainda não se disse a ele que ela existe.
    pub own_camera: Option<bool>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            volume: 1.0,
            fullscreen: true,
            frame_limit: 30,
            graphics: Graphics::Automatic,
            quality: Quality::Medium,
            is_high_too_heavy: false,
            retro: true,
            crouch_toggle: true,
            own_camera: None,
        }
    }
}

const GRAPHICS: [(&str, Graphics); 3] = [("auto", Graphics::Automatic), ("alto", Graphics::High), ("leve", Graphics::Light)];

impl Settings {
    pub fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        let mut section = "";
        for raw in text.lines() {
            let line = raw.trim();
            if line.starts_with("[") {
                section = line;
                continue;
            }
            let Some(pair) = line.split_once("=") else { continue };
            let key = pair.0.trim();
            let stored = pair.1.trim();
            // `mouse_sensitivity`, das versões em primeira pessoa, não vale mais nada, como toda chave desconhecida.
            if section == "[input]" && key == "crouch" {
                s.crouch_toggle = stored != "segurar";
            } else if section == "[input]" && key == "camera" && (stored == "ombro" || stored == "planos") {
                s.own_camera = Some(stored == "ombro");
            } else if section == "[audio]" && key == "volume" {
                s.volume = number(stored, s.volume, 0.0, 1.0);
            } else if section == "[video]" && key == "screen" && (stored == "cheia" || stored == "janela") {
                // Older versions wrote `fullscreen=false` even for who never chose: it no longer counts.
                s.fullscreen = stored == "cheia";
            } else if section == "[video]" && key == "fps" && (stored == "30" || stored == "60") {
                s.frame_limit = if stored == "60" { 60 } else { 30 };
            } else if section == "[video]" && key == "graphics" {
                s.graphics = GRAPHICS.into_iter().find(|(name, _)| *name == stored).map_or(s.graphics, |(_, graphics)| graphics);
            } else if section == "[video]" && key == "quality" {
                s.quality = Quality::from_key(stored).unwrap_or(s.quality);
            } else if section == "[video]" && key == "high_too_heavy" {
                s.is_high_too_heavy = stored == "true";
            } else if section == "[video]" && key == "retro" {
                s.retro = stored != "false";
            }
        }
        s
    }

    pub fn format(&self) -> String {
        format!(
            "[input]\ncrouch={}\n{}[audio]\nvolume={}\n[video]\nscreen={}\nfps={}\n\
             graphics={}\nquality={}\nhigh_too_heavy={}\nretro={}\n",
            if self.crouch_toggle { "alternar" } else { "segurar" },
            self.own_camera.map_or("", |own| if own { "camera=ombro\n" } else { "camera=planos\n" }),
            self.volume,
            if self.fullscreen { "cheia" } else { "janela" },
            self.frame_limit,
            GRAPHICS.into_iter().find(|(_, graphics)| *graphics == self.graphics).map_or("", |(name, _)| name),
            self.quality.key(),
            self.is_high_too_heavy,
            self.retro
        )
    }

    /// What to draw with: a quality of the high graphics, or None for the light ones. `has_card` is
    /// whether something besides the processor draws.
    pub fn look(&self, has_card: bool) -> Option<Quality> {
        match self.graphics {
            Graphics::High => Some(self.quality),
            Graphics::Automatic if has_card && !self.is_high_too_heavy => Some(self.quality),
            Graphics::Automatic | Graphics::Light => None,
        }
    }

    /// The player asked for the next one. Back at the automatic choice, it tries again from the start.
    pub fn change_graphics(&mut self) {
        self.graphics = match self.graphics {
            Graphics::Automatic => Graphics::High,
            Graphics::High => Graphics::Light,
            Graphics::Light => Graphics::Automatic,
        };
        self.is_high_too_heavy = false
    }

    /// The pictures come too slowly: one step less, where the choice is ours. False when nothing changed.
    pub fn lighten(&mut self, speed: Speed) -> bool {
        if self.graphics != Graphics::Automatic || self.is_high_too_heavy || speed == Speed::Enough {
            return false;
        }
        match self.quality.lower() {
            Some(lower) => self.quality = lower,
            // At half of the pictures the player asked for, the game can still be played as it should look.
            None if speed == Speed::Unplayable => self.is_high_too_heavy = true,
            None => return false,
        }
        true
    }
}

pub fn number(text: &str, fallback: f32, low: f32, high: f32) -> f32 {
    let Ok(parsed) = text.parse::<f64>() else {
        return fallback;
    };
    let value = parsed as f32;
    if !value.is_finite() {
        return fallback;
    }
    value.clamp(low, high)
}
