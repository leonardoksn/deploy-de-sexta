//! What changes on the floor without walking: the screens and their texts, the small
//! lamps, the Christmas lights and the balloons. The renderer only draws the lists made here.

use crate::prelude::*;

pub const P_BIG_SCREEN: usize = 0;
pub const P_LENS: usize = 1;
pub const P_SWITCH_LAMP: usize = 2;
pub const P_TREE_STRINGS: usize = 3;
pub const P_RACK_STRINGS: usize = 5;
pub const P_BALLOONS: usize = 7;
pub const TREE_AT: Vec3 = Vec3 { x: 4.6, y: 0.0, z: -32.1 };
pub const TREE_SWAP: f32 = 0.9;
pub const RACK_SWAP: f32 = 0.37;
/// Enquanto a tarefa corre nas máquinas novas.
const RACK_RACE: f32 = 0.09;

/// What the camera takes in.
#[derive(Clone, Copy)]
pub struct View {
    pub eye: Vec3,
    pub ahead: Vec3,
    /// Nothing farther than this counts.
    pub reach: f32,
    /// Sine and cosine of half of the cone that holds the picture.
    pub cone: (f32, f32),
}

impl View {
    /// What the player sees, out to the corners of a picture of this shape.
    pub fn of_player(eye: Vec3, ahead: Vec3, frame: Frame) -> View {
        let (across, up) = frame.lens();
        // A little more than half of the diagonal: 50.4 degrees in the block of 320 by 240.
        View { eye, ahead, reach: 60.0, cone: (across.hypot(up).atan() + 0.002).sin_cos() }
    }

    /// Whether a ball may show in the picture: a cone around the view that holds its corners.
    pub fn holds(&self, center: Vec3, radius: f32) -> bool {
        let to = center.sub(self.eye);
        let along = to.dot(self.ahead);
        if along > self.reach + radius {
            return false;
        }
        if along < -radius {
            return false;
        }
        let aside = (to.length_sq() - along * along).max(0.0).sqrt();
        aside * self.cone.1 - along * self.cone.0 <= radius
    }
}

/// Things drawn together, lit as one.
pub struct Cluster {
    pub center: Vec3,
    pub radius: f32,
    /// Its props are those from this one to the first of the next cluster.
    first: usize,
}

/// The clusters that may show, in lists that are used again in every picture.
#[derive(Default)]
pub struct Scene {
    /// None takes everything, wherever it is.
    pub view: Option<View>,
    clusters: Vec<Cluster>,
    props: Vec<Prop>,
}

impl Scene {
    /// Whatever is added next belongs to this cluster. False when it would not show.
    pub fn open(&mut self, center: Vec3, radius: f32, reach: f32) -> bool {
        // With some room for what casts a shadow from just outside the picture.
        let shows = self.view.is_none_or(|v| v.eye.distance(center) <= reach && v.holds(center, radius + 0.3));
        if shows {
            self.clusters.push(Cluster { center, radius, first: self.props.len() });
        }
        shows
    }

    pub fn put(&mut self, mesh: usize, at: Transform) {
        self.props.push(Prop { mesh, at });
    }

    pub fn clusters(&self) -> impl Iterator<Item = (&Cluster, &[Prop])> {
        self.clusters.iter().enumerate().map(|(i, c)| {
            let end = self.clusters.get(i + 1).map_or(self.props.len(), |next| next.first);
            (c, &self.props[c.first..end])
        })
    }
}

/// A text that may change, drawn on a screen.
pub struct Board {
    pub how: Lettering,
    pub text: String,
}

/// Every mesh of the clusters, in the order of the constants above.
pub fn build_catalogue(p: &Plan, detail: u8) -> Vec<Mesh> {
    let mut all: Vec<Mesh> = Vec::new();
    let mut add = |build: &dyn Fn(&mut Mesh)| {
        let mut m = Mesh { detail, ..Mesh::default() };
        build(&mut m);
        all.push(m)
    };
    add(&|m| {
        m.panel(HERE, 9.6, 2.3, BIG_SCREEN);
        let dots = Dots { color: SCREEN_PALE, red: 24, size: 0.1, seed: 751 };
        m.lit_dots(placed_yaw(v3(0.0, 0.0, 0.012), 0.0), 9.6, 2.3, dots)
    });
    add(&|m| m.ball(HERE, v3(0.05, 0.045, 0.02), 9, Look { tint: v3(0.7, 0.98, 1.35), ..TUBE }));
    add(&|m| m.ball(HERE, v3(0.045, 0.026, 0.018), 8, Look { tint: v3(1.0, 0.25, 0.15), ..BULB }));
    for which in 0..2 {
        add(&|m| m.tree_string(which))
    }
    for which in 0..2 {
        add(&|m| {
            let mut rng = Rng::seeded(404 + which);
            let colors: [Vec3; 4] = [v3(0.3, 1.0, 0.4), v3(0.3, 1.0, 0.4), v3(0.3, 0.6, 1.0), v3(1.0, 0.5, 0.1)];
            for _ in 0..26 {
                let at = v3(-0.26 + 0.06 * (rng.below(10) as f32), 0.22 + 0.16 * (rng.below(11) as f32), 0.37);
                m.block(HERE, v3(0.022, 0.022, 0.02), at, colors[rng.below(4)], BULB, NO_TURN)
            }
        })
    }
    for b in &p.balloons {
        add(&|m| m.balloons(HERE, b.seed))
    }
    all
}

/// Which of the two strings is lit; the first one begins.
pub fn is_first_string(elapsed: f32, swap: f32) -> bool {
    ((elapsed / swap) as usize) % 2 == 0
}

impl Office {
    /// Fills the scene with what may show in its view.
    pub fn set_scene(&self, all: &mut Scene) {
        all.clusters.clear();
        all.props.clear();
        self.set_screens(all);
        if all.open(TREE_AT.add(v3(0.0, 1.1, 0.0)), 1.5, 21.0) {
            let string = usize::from(!is_first_string(self.elapsed, TREE_SWAP));
            all.put(P_TREE_STRINGS + string, placed_yaw(TREE_AT, 0.0));
        }
        let leds = P_RACK_STRINGS + usize::from(!is_first_string(self.elapsed, self.rack_swap()));
        for (x, z, yaw) in RACKS {
            let stand = Stand { at: v3(x, 0.0, z), yaw };
            if all.open(stand.at.add(Vec3::Y), 1.2, 21.0) {
                all.put(leds, stand.place());
            }
        }
        for (i, b) in self.balloons.iter().enumerate() {
            if all.open(b.at.sub(v3(0.0, 0.6, 0.0)), 1.3, 21.0) {
                all.put(P_BALLOONS + i, placed(b.at, v3(b.tilt_x, 0.0, b.tilt_z)));
            }
        }
    }

    /// The big screen, the projectors and the keypad that turns them off.
    fn set_screens(&self, all: &mut Scene) {
        if self.sabotage.is_done(Job::Screen) {
            return;
        }
        let screen = WALL_SCREEN.point(v3(0.0, 1.55, 0.065));
        if all.open(screen, 5.0, 40.0) {
            all.put(P_BIG_SCREEN, placed_yaw(screen, WALL_SCREEN.yaw));
        }
        for x in [1.42, -1.58] {
            let at = WALL_SCREEN.point(v3(x, HEIGHT - 0.36, 4.03));
            if all.open(at, 0.2, 21.0) {
                all.put(P_LENS, placed_yaw(at, WALL_SCREEN.yaw + 180.0));
            }
        }
        if all.open(PANEL.point(v3(0.0, 1.6, 0.08)), 0.5, 21.0) {
            for i in 0..3 {
                all.put(P_SWITCH_LAMP, PANEL.place().mul(placed_yaw(v3(-0.27 + 0.27 * i as f32, 1.62, 0.085), 0.0)));
            }
        }
    }
}

/// A leaf that turns around a hinge at (x, z) of its frame.
pub fn hinged(at: Vec3, yaw: f32, x: f32, z: f32, angle: f32) -> Transform {
    placed_yaw(at, yaw).mul(placed_yaw(v3(x, 0.0, z), angle))
}

impl Office {
    /// The lights that change with the game. The lamps on the ceiling and the exit are apart.
    pub fn scenery_lights(&self, all: &mut Vec<Light>) {
        let first = all.len();
        self.lights_of_things(all);
        for light in &mut all[first..] {
            if self.is_light_out(light) {
                light.color = Vec3::ZERO;
            }
        }
    }

    /// De quanto em quanto as luzinhas dos racks trocam.
    fn rack_swap(&self) -> f32 {
        if self.racks_race() { RACK_RACE } else { RACK_SWAP }
    }

    fn lights_of_things(&self, all: &mut Vec<Light>) {
        if !self.sabotage.is_done(Job::Screen) {
            all.push(glow_at(WALL_SCREEN.point(v3(0.0, 1.5, 1.8)), v3(0.4, 0.62, 1.0), 1.5, 7.5, L_OPEN))
        }
        let tree: f32 = if is_first_string(self.elapsed, TREE_SWAP) { 1.3 } else { 1.066 };
        all.push(glow_at(TREE_AT.add(v3(-0.9, 1.5, 0.5)), v3(1.0, 0.62, 0.28), tree * 0.4, 6.5, L_OPEN));
        let racks: f32 = if is_first_string(self.elapsed, self.rack_swap()) { 0.8 } else { 0.656 };
        for (x, z, yaw) in RACKS {
            let at = Stand { at: v3(x, 0.0, z), yaw }.point(v3(0.0, 0.95, 0.85));
            all.push(glow_at(at, v3(0.35, 0.75, 1.0), racks, 3.5, L_SERVERS))
        }
        // A tela do servidor velho nunca apaga.
        if self.has_power() {
            all.push(glow_at(MACHINE.point(v3(0.0, 1.35, 0.95)), v3(0.8, 0.86, 0.66), 0.9, 3.4, layers_of(Z_OLD_DATA_CENTER)))
        }
        all.push(glow_at(OLD_SERVER.point(v3(0.0, 1.4, 0.75)), v3(0.5, 1.0, 0.62), 0.9, 2.8, L_SERVERS));
        if self.has_power() && self.exit.lock != Lock::Open {
            let color = if self.exit.lock == Lock::Locked { v3(1.0, 0.62, 0.25) } else { v3(0.4, 1.0, 0.5) };
            all.push(glow_at(EXIT.point(v3(0.9, 1.3, 0.45)), color, 0.8, 2.6, L_OPEN))
        }
    }
}

pub fn glow_at(at: Vec3, color: Vec3, energy: f32, reach: f32, layers: u32) -> Light {
    Light { at, color: to_linear(color).scale(energy), reach, layers: layers | L_MOVING, decay: 1.0 }
}

// --- Texts

/// Quantas linhas cabem na tela velha, parada desde a tarde.
const OLD_ROWS: usize = 7;

impl Office {
    /// Changes only when some text of the boards does.
    pub fn board_state(&self) -> [usize; 3] {
        let is_read = self.marcos.has(Marco::FirstDrive) && !self.is_escape();
        [usize::from(self.sabotage.is_done(Job::Network)), usize::from(self.has_power()), usize::from(is_read)]
    }

    /// As três únicas telas que se leem, sempre na mesma ordem; um texto vazio é uma tela apagada. A da máquina velha vem
    /// em duas partes: os símbolos e o que já é palavra.
    pub fn boards(&self) -> Vec<Board> {
        let (ciphered, words) = match self.has_power() && !self.is_escape() {
            true => far_rows(self.marcos.has(Marco::FirstDrive)),
            false => Default::default(),
        };
        let machine = |text: String, color: Vec3| Board {
            how: Lettering {
                at: MACHINE.point(v3(-0.4, 1.54, MACHINE_SIZE.z * 0.5 + 0.024)),
                yaw: MACHINE.yaw,
                pixel: 0.0053,
                color,
                centered: false,
                limit: 0.0,
                layers: layers_of(Z_OLD_DATA_CENTER),
            },
            text,
        };
        let green = v3(0.55, 1.0, 0.65);
        vec![
            Board {
                how: Lettering {
                    at: TERMINAL.point(v3(-0.25, 1.21, -0.105)),
                    yaw: TERMINAL.yaw,
                    pixel: 0.0062,
                    color: green,
                    centered: false,
                    limit: 0.0,
                    layers: 2,
                },
                text: match self.has_power() {
                    true => format!("{}\nfora do ar\ndesde 21:47", names().deploy_system),
                    false => String::new(),
                },
            },
            Board {
                how: Lettering {
                    at: OLD_SERVER.point(v3(-0.235, 1.525, 0.4)),
                    yaw: OLD_SERVER.yaw,
                    pixel: 0.0034,
                    color: v3(0.6, 1.0, 0.7),
                    centered: false,
                    limit: 0.0,
                    layers: L_SERVERS,
                },
                text: stopped_rows(OLD_ROWS).join("\n"),
            },
            machine(ciphered, v3(0.5, 0.56, 0.42)),
            machine(words, v3(0.93, 0.91, 0.75)),
        ]
    }
}
