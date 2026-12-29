//! The two safe rooms, the storeroom and the pantry: the villain never walks into them. In each, a printer that
//! saves the night and the chest.

use crate::prelude::*;

pub const HAVEN_ZONES: [usize; 2] = [Z_STORAGE, Z_PANTRY];
/// Their doors, by their places in `DOORS`. Both are left unlocked until the keys of part 1.
pub const HAVEN_DOORS: [usize; 2] = [D_STORAGE, D_PANTRY];
/// Where the printer and the chest stand, against the walls, looking into the room.
pub const SAVE_SPOTS: [Stand; 2] = [
    Stand { at: Vec3 { x: 9.75, y: 0.0, z: -26.05 }, yaw: 180.0 },
    Stand { at: Vec3 { x: 15.95, y: 0.0, z: -73.4 }, yaw: -90.0 },
];
pub const CHESTS: [Stand; 2] = [
    Stand { at: Vec3 { x: 15.95, y: 0.0, z: -29.0 }, yaw: -90.0 },
    Stand { at: Vec3 { x: 12.4, y: 0.0, z: -70.05 }, yaw: 180.0 },
];
/// This far inside the walls one is safe: in the doorway, not yet.
const INSET: f32 = 0.1;

/// What `E` aims at.
pub fn printer_box(i: usize) -> Solid {
    SAVE_SPOTS[i].case(v3(1.14, 1.3, 0.8), v3(0.0, 0.72, 0.4))
}

pub fn chest_box(i: usize) -> Solid {
    CHESTS[i].case(v3(0.96, 0.75, 0.62), v3(0.0, 0.38, 0.31))
}

/// Where one is safe.
pub fn haven_at(at: Vec3) -> Option<usize> {
    HAVEN_ZONES.iter().position(|zone| {
        let a = ZONES[*zone].area;
        Area { x: a.x + INSET, z: a.z + INSET, width: a.width - INSET * 2.0, depth: a.depth - INSET * 2.0 }.holds(at)
    })
}

/// The rooms he does not set foot in, up to the middle of their walls.
pub fn off_limits() -> Vec<Area> {
    HAVEN_ZONES.iter().map(|zone| ZONES[*zone].area).collect()
}

pub fn is_off_limits(at: Vec3) -> bool {
    HAVEN_ZONES.iter().any(|zone| ZONES[*zone].area.holds(at))
}

/// Just outside the door, where he stops.
pub fn door_front(i: usize) -> Vec3 {
    [v3(8.2, 0.0, -29.0), v3(8.2, 0.0, -72.0)][i]
}

/// His way through the floor: the rooms are walls, with room for his body.
pub fn his_navigation(floor: &NavGrid) -> NavGrid {
    let mut grid = floor.clone();
    for room in off_limits() {
        let grown = Area {
            x: room.x - CLEARANCE,
            z: room.z - CLEARANCE,
            width: room.width + CLEARANCE * 2.0,
            depth: room.depth + CLEARANCE * 2.0,
        };
        for cell in 0..grid.open.len() {
            if grown.holds(grid.center(cell)) {
                grid.open[cell] = false
            }
        }
    }
    grid
}

/// A step or a shove that would take him in does not happen.
pub fn kept_out(before: Vec3, after: Vec3) -> Vec3 {
    if is_off_limits(after) && !is_off_limits(before) { before } else { after }
}

impl Office {
    pub fn is_safe(&self) -> bool {
        haven_at(self.player.at).is_some()
    }

    /// Notices the player getting into a room, before the villain thinks again.
    pub fn tick_haven(&mut self) {
        let now = haven_at(self.player.at);
        if now.is_none() {
            self.chest.is_open = false
        }
        if let Some(i) = now
            && self.haven != now
            && self.villain.active
        {
            self.villain.brain.give_up(door_front(i), HAVEN.linger_seconds);
            self.villain.path_target = None;
            self.villain.noise = None;
            self.villain.sees_player = false;
            // Or the director would send him elsewhere in the same step.
            self.villain.pull = Pull::Away;
        }
        self.haven = now;
    }

    /// The printer. With the gun already taken there is no going back.
    pub fn use_save_spot(&mut self) {
        if self.can_save() {
            self.sting(S_PRINT_DONE, -2.0);
            self.cues.push(Cue::Save)
        } else {
            self.notice("Agora não dá para salvar.")
        }
    }

    pub fn can_save(&self) -> bool {
        self.showdown.stage == Stage::Peace && self.fire.is_none() && self.downed.is_none()
    }

    pub fn open_chest(&mut self) {
        let pack = &mut self.pack;
        pack.is_open = false;
        pack.drinking = 0.0;
        self.chest.is_open = true;
        self.chest.on_chest = false;
        self.chest.cursor = 0;
        self.chest.held_ahead = 0.0;
        self.put_phone_away();
        self.sting(S_LOCKER, -8.0)
    }

    /// With the chest open the hands are busy, as with the bag. Returns what is left to do.
    pub fn tick_chest(&mut self, c: Controls) -> Controls {
        if !self.chest.is_open {
            return c;
        }
        let ahead = if c.ahead > 0.0 {
            1.0
        } else if c.ahead < 0.0 {
            -1.0
        } else {
            0.0
        };
        let down = if ahead != self.chest.held_ahead { -ahead as i32 } else { 0 };
        self.chest.held_ahead = ahead;
        if down != 0 || c.step != 0 {
            self.chest.walk(down, c.step);
            self.sting(S_STEP_PLAYER, -16.0)
        }
        if c.pack_pressed {
            self.chest.is_open = false
        } else if c.use_pressed || c.fire_pressed {
            self.move_chosen()
        }
        Controls { crouch: c.crouch, ..Controls::default() }
    }

    fn move_chosen(&mut self) {
        let slot = self.chest.cursor;
        let moved = if self.chest.on_chest {
            let moved = transfer(&mut self.chest.slots, slot, &mut self.pack.slots);
            if moved == Moved::Done {
                self.pack.hand = self.pack.hand.or_else(|| self.pack.slots.iter().position(Option::is_some))
            }
            moved
        } else {
            let moved = transfer(&mut self.pack.slots, slot, &mut self.chest.slots);
            if moved == Moved::Done && self.pack.hand == Some(slot) {
                self.pack.hand = None
            }
            moved
        };
        match moved {
            Moved::Done => self.sting(S_PICKUP, -6.0),
            Moved::Full if self.chest.on_chest => self.notice("Mochila cheia."),
            Moved::Full => self.notice("Baú cheio."),
            Moved::Nothing => {}
        }
    }
}

const PAPER: Look = Look { tint: v3(0.66, 0.65, 0.56), glow: WHITE, energy: 0.05, ..PAINT };
/// The green bars of the continuous paper.
const BAR: Look = Look { tint: v3(0.2, 0.46, 0.26), glow: WHITE, energy: 0.05, ..PAINT };
const BEIGE: Look = Look { tint: v3(0.68, 0.64, 0.5), glow: WHITE, energy: 0.07, ..PAINT };
const BLACK_PLASTIC: Look = Look { tint: v3(0.08, 0.08, 0.08), ..PAINT };
const CHEST_GREEN: Look = Look { tint: v3(0.12, 0.3, 0.18), glow: WHITE, energy: 0.04, ..PAINT };
const BRASS: Look = Look { tint: v3(0.95, 0.7, 0.24), glow: WHITE, energy: 0.14, ..PAINT };

impl Mesh {
    /// A wide dot-matrix printer on a low bench: the sheet of continuous paper standing out of it, the
    /// strip that comes down to a pile on the floor and a lamp high enough to light all of it. The wall
    /// is at z = 0.
    pub fn save_printer(&mut self, _: u64) {
        for (x, z) in [(-0.5_f32, 0.08_f32), (0.5, 0.08), (-0.5, 0.52), (0.5, 0.52)] {
            self.box_of(HERE, v3(0.06, 0.58, 0.06), v3(x, 0.29, z), IRON)
        }
        self.box_of(HERE, v3(1.1, 0.05, 0.56), v3(0.0, 0.6, 0.3), WOOD_DARK);
        // The machine: low and wide, the smoked cover over the head and the thick roller behind.
        self.soft(HERE, v3(0.92, 0.24, 0.42), v3(0.0, 0.75, 0.29), 0.04, BEIGE);
        self.box_of(HERE, v3(0.72, 0.05, 0.2), v3(0.0, 0.885, 0.32), BLACK_PLASTIC);
        self.wire(HERE, &[(-0.5, 0.91, 0.15), (0.5, 0.91, 0.15)], 0.045, 8, BLACK_PLASTIC);
        for x in [-0.51_f32, 0.51] {
            self.wire(HERE, &[(x - 0.04, 0.91, 0.15), (x + 0.04, 0.91, 0.15)], 0.085, 10, BLACK_PLASTIC)
        }
        let green = Look { tint: v3(0.2, 1.0, 0.4), glow: WHITE, energy: 0.9, ..PAINT };
        for x in [0.3_f32, 0.37] {
            self.box_of(HERE, v3(0.04, 0.025, 0.012), v3(x, 0.77, 0.502), green)
        }
        // The sheet that stands behind.
        self.box_of(HERE, v3(0.62, 0.46, 0.004), v3(0.0, 1.17, 0.12), PAPER);
        for row in 0..3 {
            self.box_of(HERE, v3(0.54, 0.06, 0.004), v3(0.0, 1.02 + 0.14 * row as f32, 0.125), BAR)
        }
        // Out over the front, to one side, down to the floor.
        self.box_of(HERE, v3(0.36, 0.005, 0.24), v3(-0.22, 0.913, 0.5), PAPER);
        self.box_of(HERE, v3(0.36, 0.82, 0.004), v3(-0.22, 0.505, 0.62), PAPER);
        for row in 0..5 {
            self.box_of(HERE, v3(0.3, 0.07, 0.004), v3(-0.22, 0.18 + 0.16 * row as f32, 0.625), BAR)
        }
        // The pile it folds into.
        for i in 0..7 {
            let shift = if i % 2 == 0 { 0.03 } else { -0.03 };
            let look = if i % 2 == 0 { PAPER } else { BAR };
            self.box_of(HERE, v3(0.42, 0.028, 0.3), v3(-0.22, 0.015 + 0.03 * i as f32, 0.74 + shift), look)
        }
        // The holes along both edges, which say continuous paper.
        for x in [-0.285_f32, 0.285] {
            for i in 0..8 {
                self.box_of(HERE, v3(0.022, 0.022, 0.004), v3(x, 0.97 + 0.055 * i as f32, 0.127), BLACK_PLASTIC)
            }
        }
        for x in [-0.375_f32, -0.065] {
            for i in 0..13 {
                self.box_of(HERE, v3(0.022, 0.022, 0.004), v3(x, 0.13 + 0.06 * i as f32, 0.628), BLACK_PLASTIC)
            }
        }
        // The lamp: an arm from the wall over everything, the bulb showing under the shade.
        self.wire(HERE, &[(0.5, 0.62, 0.06), (0.5, 1.72, 0.06), (0.26, 1.82, 0.42)], 0.018, 6, IRON);
        let shade = placed(v3(0.24, 1.72, 0.45), v3(0.0, 0.0, 0.0));
        self.turned(shade, &[(0.18, 0.0), (0.07, 0.15), (0.001, 0.155)], 12, IRON);
        let bulb = Look { tint: v3(1.0, 0.76, 0.34), glow: WHITE, energy: 1.0, ..PAINT };
        self.ball(placed_yaw(v3(0.24, 1.71, 0.45), 0.0), v3(0.13, 0.08, 0.13), 9, bulb)
    }

    /// A trunk with a rounded lid, two brass bands and the latch. The wall is at z = 0.
    pub fn save_chest(&mut self, _: u64) {
        self.soft(HERE, v3(0.86, 0.4, 0.46), v3(0.0, 0.22, 0.27), 0.02, CHEST_GREEN);
        self.soft(HERE, v3(0.9, 0.2, 0.5), v3(0.0, 0.51, 0.27), 0.09, CHEST_GREEN);
        // The seam of the lid.
        self.box_of(HERE, v3(0.9, 0.025, 0.5), v3(0.0, 0.43, 0.27), BRASS);
        for x in [-0.29_f32, 0.29] {
            self.box_of(HERE, v3(0.07, 0.42, 0.49), v3(x, 0.22, 0.27), BRASS);
            self.box_of(HERE, v3(0.07, 0.035, 0.42), v3(x, 0.615, 0.27), BRASS)
        }
        self.box_of(HERE, v3(0.13, 0.15, 0.03), v3(0.0, 0.41, 0.525), BRASS);
        self.box_of(HERE, v3(0.025, 0.05, 0.012), v3(0.0, 0.39, 0.542), BLACK_PLASTIC);
        for x in [-0.455_f32, 0.455] {
            self.wire(HERE, &[(x, 0.34, 0.17), (x * 1.08, 0.29, 0.27), (x, 0.34, 0.37)], 0.012, 5, IRON)
        }
    }
}

impl Plan {
    /// In each safe room: the printer with its amber light and the chest under a cold one.
    pub fn havens(&mut self) {
        for stand in SAVE_SPOTS {
            self.thing("impressora de salvar", 0, stand.place(), L_STORAGE, Mesh::save_printer);
            self.solids.push(Solid::turned(stand.at, radians(stand.yaw), v3(0.0, 0.5, 0.3), v3(1.1, 1.0, 0.56), ON_WORLD));
            // Well in front of the paper that comes down, or its face would be dark.
            self.light(stand.point(v3(0.0, 1.55, 1.05)), v3(1.0, 0.7, 0.32), 1.7, 3.6, L_STORAGE)
        }
        for stand in CHESTS {
            self.thing("baú", 0, stand.place(), L_STORAGE, Mesh::save_chest);
            self.solids.push(Solid::turned(stand.at, radians(stand.yaw), v3(0.0, 0.3, 0.27), v3(0.9, 0.6, 0.5), ON_WORLD));
            self.light(stand.point(v3(0.0, 1.35, 0.75)), v3(0.45, 0.7, 1.0), 0.8, 2.6, L_STORAGE)
        }
    }
}
