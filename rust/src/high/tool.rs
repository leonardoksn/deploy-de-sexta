//! The same places in each graphics: pictures to compare, and what each one costs.

use crate::gfx::rl::{self, Image};
use crate::prelude::*;
use std::io::Write;
use std::path::Path;
use std::time::Instant;

/// Pictures of the size of the window, so that each one shows as it is played.
const WINDOW: (i32, i32) = (960, 720);

fn status(line: &str) -> f64 {
    let all = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let found = all.lines().find_map(|l| l.strip_prefix(line)).unwrap_or("");
    found.split_whitespace().find_map(|n| n.parse::<f64>().ok()).unwrap_or(0.0) / 1024.0
}

/// Seconds of all the processors that the program took so far, those of the video driver included.
fn processor() -> f64 {
    let all = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
    let fields: Vec<&str> = all.rsplit(')').next().unwrap_or("").split_whitespace().collect();
    // After the name, user time is the twelfth and system time the thirteenth, in hundredths.
    [11, 12].iter().filter_map(|i| fields.get(*i)?.parse::<f64>().ok()).sum::<f64>() / 100.0
}

/// Where the fire is seen from, and what is looked at.
const FIRE_FROM: Vec3 = v3(3.2, 0.0, -12.6);
const FIRE_TO: Vec3 = v3(-3.5, 1.1, -19.0);

impl Game {
    /// False when something could not be done, or nobody knows how to do it.
    pub fn sample(&mut self, what: &str, rest: &[String], started: Instant) -> bool {
        let number = |i: usize, other: f32| rest.get(i).and_then(|n| n.parse().ok()).unwrap_or(other);
        match what {
            "fotos" => self.sample_pictures(Path::new(rest.first().map_or(".", String::as_str))),
            "video" => self.sample_video(Path::new(rest.first().map_or("amostra.rgba", String::as_str))),
            "abrir" => {
                eprintln!(
                    "abriu em {:.2} s; {:.0} MB depois de abrir, {:.0} MB no pico",
                    started.elapsed().as_secs_f64(),
                    status("VmRSS:"),
                    status("VmHWM:")
                );
                true
            }
            "trocar" => {
                // Whether what one leaves behind grows.
                for i in 0..number(0, 3.0) as u32 * 2 {
                    self.session.settings.graphics = if i % 2 == 0 { Graphics::High } else { Graphics::Light };
                    let clock = Instant::now();
                    if !self.change_look() {
                        return false;
                    }
                    self.draw();
                    let name = if i % 2 == 0 { "Alto" } else { "Leve" };
                    eprintln!("{name}: {:.2} s, {:.0} MB", clock.elapsed().as_secs_f64(), status("VmRSS:"))
                }
                true
            }
            "medir" => {
                let scene = rest.first().map_or("vilao", String::as_str).to_string();
                let (clock, before) = (Instant::now(), processor());
                let done = self.measure(&scene, number(1, 30.0) as u32, number(2, 20.0));
                let share = (processor() - before) / clock.elapsed().as_secs_f64() * 100.0;
                eprintln!(
                    "{scene}: {share:.0}% de um núcleo, {:.0} MB em uso, {:.0} MB no pico",
                    status("VmRSS:"),
                    status("VmHWM:")
                );
                done
            }
            "paredes" => self.check_hidden(rest.first().map(Path::new)),
            "andar" => {
                self.bench();
                true
            }
            other => {
                eprintln!("deploy: amostra <fotos|video|medir|andar|abrir|trocar|paredes>, e não \"{other}\"");
                false
            }
        }
    }

    /// Looks around from many places of the floor, in the shape of the window, and compares each picture with the
    /// one where nothing was left out for being beside the picture or behind a wall.
    /// The pairs that differ go to the folder, if there is one.
    fn check_hidden(&mut self, folder: Option<&Path>) -> bool {
        let frame = Frame::of_window();
        self.renderer.fit(frame);
        self.session.start_attempt();
        self.session.office.player.battery.toggle();
        self.session.office.player.flicker = 1.0;
        let (mut worst, mut pictures, mut few, mut all) = (0, 0, 0, 0);
        for (i, zone) in ZONES.iter().enumerate() {
            let a = zone.area;
            for (across, down) in [(0.5, 0.5), (0.12, 0.15), (0.88, 0.85)] {
                let middle = v3(a.x + a.width * across, 0.0, a.z + a.depth * down);
                let at = self.session.office.grid.nearest_point(middle);
                self.session.office.player.at = at;
                // Half of the doors open, for what shows through them.
                for (k, door) in self.session.office.doors.iter_mut().enumerate() {
                    door.angle = if (k + i) % 2 == 0 { 95.0 } else { 0.0 }
                }
                for turn in 0..8 {
                    self.session.office.player.yaw = (turn as f32 + across) * TAU / 8.0;
                    let camera = self.camera();
                    let [usual, whole] = [false, true].map(|draws_all| {
                        self.renderer.draws_all = draws_all;
                        self.renderer.draw(&self.session.office, camera, 0.0);
                        (Image::from_render(self.renderer.screen), self.renderer.drawn)
                    });
                    let (Some(one), Some(other)) = (usual.0, whole.0) else { return false };
                    let is_other = |(a, b): &(&[u8; 4], &[u8; 4])| (0..3).any(|c| a[c].abs_diff(b[c]) > 24);
                    let wrong = one.pixels().iter().zip(other.pixels()).filter(is_other).count();
                    if wrong > 0 {
                        eprintln!("{}, olhando para {turn}: {wrong} pixels diferentes", place_name(i));
                        for (image, name) in [(&one, "com"), (&other, "sem")] {
                            if let Some(folder) = folder {
                                image.save(&folder.join(format!("{wrong:06}-{i}-{across}-{turn}-{name}.png")));
                            }
                        }
                    }
                    worst = worst.max(wrong);
                    pictures += 1;
                    few += usual.1;
                    all += whole.1
                }
            }
        }
        self.renderer.draws_all = false;
        eprintln!(
            "{pictures} imagens de {}x{}: na pior, {worst} pixels mudam sem o descarte; {} malhas por imagem, e {} sem ele",
            frame.width,
            frame.height,
            few / pictures,
            all / pictures
        );
        // Between two corners that went to whole pixels, a crack may show what is behind.
        worst * 2000 <= (frame.width * frame.height) as usize
    }

    /// A fresh attempt with the player somewhere, looking at a point, and nothing written over the picture.
    fn sample_stand(&mut self, at: Vec3, look: Vec3, torch: bool, fused: &[usize]) {
        let s = &mut self.session;
        s.start_attempt();
        let o = &mut s.office;
        for i in fused {
            o.breakers[*i].is_powered = true;
        }
        o.player.at = at;
        if torch {
            o.player.battery.toggle();
        }
        for _ in 0..30 {
            let controls = Bot::look_at(o, look);
            o.tick(TICK, controls);
        }
        o.player.at = at;
        let controls = Bot::look_at(o, look);
        o.tick(TICK, controls);
        o.player.flicker = 1.0;
        s.hud = Hud::default();
    }

    fn sample_villain(&mut self, at: Vec3, yaw: f32, stance: Stance, stride: f32) {
        let o = &mut self.session.office;
        o.arrived = true;
        o.villain.pose = Pose { at, yaw: radians(yaw), stance, stride, moving: stance == Stance::Walk || stance == Stance::Chase };
    }

    fn sample_pictures(&mut self, folder: &Path) -> bool {
        let mut all_saved = true;
        let mut save = |game: &mut Game, name: &str| {
            all_saved &= game.sample_save(&folder.join(format!("{name}.png")));
        };
        self.sample_stand(v3(-3.7, 0.0, -15.6), v3(-7.6, 1.0, -21.0), false, &[0, 1]);
        save(self, "1-area-de-trabalho");
        self.sample_stand(v3(7.4, 0.0, -31.5), v3(7.4, 1.25, -46.0), true, &[1]);
        save(self, "2-corredor");
        self.sample_stand(v3(7.4, 0.0, -28.35), v3(7.42, 1.52, -26.6), true, &[]);
        self.sample_villain(v3(7.46, 0.0, -26.5), 4.0, Stance::Walk, 0.4);
        save(self, "3-vilao-de-perto");
        self.sample_stand(v3(-3.6, 0.0, -18.8), v3(2.6, 0.9, -21.6), true, &[]);
        save(self, "5-lanterna-no-escuro");
        self.sample_fire();
        save(self, "extra-incendio");
        // More of what changes, to look at without comparing.
        self.sample_stand(v3(7.5, 0.0, -29.3), v3(7.5, 1.0, -26.6), true, &[]);
        self.sample_villain(v3(7.5, 0.0, -26.6), 0.0, Stance::Chase, 0.5);
        save(self, "extra-vilao-persegue");
        self.sample_stand(v3(7.5, 0.0, -27.55), v3(7.4, 1.7, -26.6), true, &[]);
        self.sample_villain(v3(7.5, 0.0, -26.6), 0.0, Stance::Reach, 0.0);
        save(self, "extra-vilao-rosto");
        self.sample_stand(v3(-5.5, 0.0, -60.4), v3(-11.0, 1.2, -63.6), true, &[]);
        save(self, "extra-servidores");
        all_saved
    }

    /// Twelve seconds that are the same in all the looks: the villain comes along the corridor, the player goes
    /// through the desks, and everything burns. Goes to the file as it is, 30 pictures of RGBA for each second:
    /// `ffmpeg` can read it. Calling it from here would ask for functions that older systems do not have.
    fn sample_video(&mut self, path: &Path) -> bool {
        let Ok(mut film) = std::fs::File::create(path) else {
            eprintln!("deploy: não consegui gravar {}", path.display());
            return false;
        };
        let mut is_whole = true;
        let mut take =
            |game: &mut Game| is_whole &= game.sample_window().is_some_and(|i| film.write_all(i.as_flattened()).is_ok());

        // The villain comes, runs, and arrives.
        let eye = v3(7.4, 0.0, -29.4);
        self.sample_stand(eye, v3(7.42, 1.45, -20.0), true, &[1]);
        let (mut z, mut stride) = (-19.5_f32, 0.0_f32);
        for frame in 0..160 {
            let time = frame as f32 / 30.0;
            let arrived = z <= -29.65;
            let speed = if arrived {
                0.0
            } else if time < 2.1 {
                1.35
            } else {
                3.6
            };
            z = (z - speed / 30.0).max(-29.65);
            stride += speed / 30.0 / if speed > 2.0 { 1.0 } else { 0.62 };
            let stance = if arrived {
                Stance::Reach
            } else if speed > 2.0 {
                Stance::Chase
            } else {
                Stance::Walk
            };
            let him = v3(7.45 + 0.12 * (z * 0.8).sin(), 0.0, z);
            // The player steps back when he runs.
            let back = ((time - 2.4) * 0.35).clamp(0.0, 0.5);
            self.sample_tick(v3(eye.x, 0.0, eye.z - back), him.add(v3(0.0, 1.5, 0.0)));
            let o = &mut self.session.office;
            o.arrived = true;
            o.villain.pose = Pose { at: him, yaw: 0.0, stance, stride, moving: !arrived };
            take(self)
        }
        // Between the desks, with the flashlight.
        self.sample_stand(v3(5.2, 0.0, -14.6), v3(-3.0, 0.9, -18.5), true, &[]);
        self.session.office.arrived = false;
        for frame in 0..100 {
            let t = frame as f32 / 100.0;
            let at = v3(5.2 - 6.6 * t, 0.0, -14.6 + 0.3 * (t * 5.0).sin());
            self.sample_tick(at, v3(at.x - 4.0, 0.85 + 0.3 * (t * 9.0).sin(), -17.6 - 1.6 * (t * 6.0).sin()));
            take(self)
        }
        // Everything burns.
        self.sample_fire();
        for frame in 0..100 {
            let t = frame as f32 / 100.0;
            self.sample_tick(FIRE_FROM.add(v3(0.5 * t, 0.0, -0.9 * t)), FIRE_TO.add(v3(1.2 * t, 0.0, 0.0)));
            take(self)
        }
        is_whole
    }

    /// One thirtieth of a second with the player at a place, looking at another.
    fn sample_tick(&mut self, at: Vec3, look: Vec3) {
        let o = &mut self.session.office;
        for _ in 0..2 {
            o.player.at = at;
            let controls = Bot::look_at(o, look);
            o.tick(1.0 / 60.0, controls);
        }
        o.player.at = at;
        if let Some(fire) = &mut o.fire {
            fire.heat = 0.0
        }
    }

    fn sample_fire(&mut self) {
        self.sample_stand(FIRE_FROM, FIRE_TO, false, &[]);
        let o = &mut self.session.office;
        o.without_villain();
        o.start_fire();
        if let Some(fire) = &mut o.fire {
            for piece in &mut fire.pieces {
                piece.starts = 0.0
            }
        }
        for _ in 0..60 {
            self.sample_tick(FIRE_FROM, FIRE_TO)
        }
    }

    /// The window as it would be, from the finished picture.
    fn sample_save(&mut self, path: &Path) -> bool {
        let saved = self.sample_window().is_some_and(|mut pixels| rl::save_pixels(&mut pixels, WINDOW.0 as usize, path));
        eprintln!("{}: {} malhas, salvo = {saved}", path.display(), self.renderer.drawn);
        saved
    }

    /// The picture of the window, whatever the graphics: the small one enlarged pixel by pixel.
    fn sample_window(&mut self) -> Option<Vec<[u8; 4]>> {
        // Only the room: what is written over it is the same in all the graphics.
        let camera = self.camera();
        self.renderer.fit(Frame::of(WINDOW.0 as f32, WINDOW.1 as f32));
        self.renderer.draw(&self.session.office, camera, 0.0);
        let image = Image::from_render(self.renderer.screen)?;
        let (from, line) = (image.pixels(), image.width());
        let (wide, tall) = (WINDOW.0 as usize, WINDOW.1 as usize);
        let each = wide / line;
        Some((0..wide * tall).map(|i| from[i / wide / each * line + i % wide / each]).collect())
    }
}
