//! The shapes of the furniture.

use super::*;

/// Nobody shows in it any more.
pub(super) const MIRROR: Look = Look { tile: T_SCREEN_OFF, tint: Vec3 { x: 1.9, y: 2.1, z: 2.1 }, ..PAINT };

impl Mesh {
    /// Metal shelves along X, with boxes on them; `variant` is a seed and the length in decimetres.
    pub fn shelf(&mut self, variant: u64) {
        let at = HERE;
        let length = (variant % 100) as f32 * 0.1;
        let mut rng = Rng::seeded(variant / 100);
        for x in [-0.5_f32, 0.5] {
            for z in [-0.22_f32, 0.22] {
                let post = v3(x * (length - 0.05), 1.05, z);
                self.box_of(at, v3(0.045, 2.1, 0.045), post, IRON);
                if self.is_rich() {
                    // The holes of the shelves, and the bolts in some of them.
                    let face = placed(v3(post.x, 1.05, z * 1.105), v3(0.0, if z > 0.0 { 0.0 } else { 180.0 }, 0.0));
                    for k in 0..20 {
                        self.face_with(at_point(face, 0.0, -0.95 + 0.1 * k as f32, 0.0006), 0.012, 0.03, HOLE)
                    }
                    self.screws(face, &[(0.0, -0.92), (0.0, -0.3), (0.0, 0.32), (0.0, 0.94)], 0.011)
                }
            }
        }
        // Closed at the back: the boxes of both sides touch it.
        self.box_of(at, v3(length, 2.0, 0.02), v3(0.0, 1.05, 0.0), METAL);
        for level in 0..4 {
            let y = 0.12 + 0.62 * level as f32;
            self.box_of(at, v3(length, 0.04, 0.48), v3(0.0, y, 0.0), METAL);
            if level == 3 {
                continue;
            }
            let mut x = -length * 0.5 + 0.1;
            loop {
                let width = rng.range_f32(0.35, 0.75);
                if x + width > length * 0.5 - 0.05 {
                    break;
                }
                let tall = rng.range_f32(0.25, 0.5);
                if rng.unit_f32() < 0.75 {
                    let look = Look { tint: grey(rng.range_f32(0.7, 1.05)), ..CARDBOARD };
                    let center = v3(x + width * 0.5, y + 0.02 + tall * 0.5, 0.0);
                    let turn = v3(0.0, rng.range_f32(-3.0, 3.0), 0.0);
                    self.block(at, v3(width - 0.05, tall, 0.42), center, WHITE, look, turn);
                    if self.is_rich() {
                        // The tape over the flaps, and the label.
                        let place = at.mul(placed(center, turn));
                        let tape = stuff(T_PLASTIC, v3(1.15, 0.95, 0.6), 2.0);
                        self.box_of(place, v3(width - 0.047, 0.003, 0.055), v3(0.0, tall * 0.5, 0.0), tape);
                        for side in [-1.0, 1.0] {
                            self.box_of(place, v3(0.055, tall * 0.35, 0.003), v3(0.0, tall * 0.325, side * 0.21), tape);
                            self.box_of(place, v3(0.1, 0.07, 0.003), v3(width * 0.2, -tall * 0.1, side * 0.21), SHEET)
                        }
                    }
                } else if rng.unit_f32() < 0.8 {
                    // Binders, some of them leaning.
                    let count = (width / 0.075) as usize;
                    for i in 0..count {
                        let tint =
                            [v3(0.36, 0.42, 0.62), v3(0.66, 0.2, 0.17), v3(0.3, 0.32, 0.3), v3(0.72, 0.66, 0.5)][rng.below(4)];
                        let lean = if i + 1 == count { 14.0 } else { rng.range_f32(-2.0, 2.0) };
                        let center = v3(x + 0.04 + 0.07 * i as f32, y + 0.175, 0.05);
                        self.block(at, v3(0.06, 0.31, 0.28), center, tint, PAINT, v3(0.0, 0.0, lean));
                        if self.is_rich() {
                            let spine = at.mul(placed(center, v3(0.0, 0.0, lean))).mul(placed(v3(0.0, 0.0, 0.1405), NONE));
                            self.box_of(spine, v3(0.036, 0.11, 0.002), v3(0.0, 0.05, 0.0), SHEET);
                            self.turned(
                                spine.mul(placed(v3(0.0, -0.1, 0.0), v3(90.0, 0.0, 0.0))),
                                &[(0.013, 0.0), (0.013, 0.003), (0.009, 0.003), (0.0085, 0.0005), (0.0005, 0.0005)],
                                7,
                                METAL,
                            )
                        }
                    }
                }
                x += width;
            }
        }
    }

    /// Four drawers; the front is +Z. One of them may be open: never the second from the top, which is the
    /// one that `E` pulls.
    pub fn cabinet(&mut self, variant: u64) {
        self.soft(HERE, v3(0.68, 1.28, 0.58), v3(0.0, 0.64, 0.0), 0.015, DRAWERS);
        for i in 0..4 {
            let y = 0.17 + 0.31 * i as f32;
            let out = if variant == 1 && i == 1 { 0.22 } else { 0.0 };
            self.box_of(HERE, v3(0.62, 0.28, 0.02 + out), v3(0.0, y, 0.295 + out * 0.5), Look { tint: grey(1.1), ..DRAWERS });
            let z = 0.31 + out;
            if self.is_rich() {
                let face = at_point(HERE, 0.0, y, z - 0.005);
                self.border(face, (0.6, 0.26), 0.005, Look { tint: grey(1.1), ..DRAWERS });
                self.box_of(face, v3(0.11, 0.045, 0.003), v3(0.0, -0.03, 0.002), SHEET);
                self.border(at_point(face, 0.0, -0.03, 0.002), (0.115, 0.05), 0.0035, METAL);
                if i == 3 {
                    self.lock(at_point(face, 0.26, 0.09, 0.0), 0.011)
                }
            }
            self.wire(
                HERE,
                &[(-0.08, y + 0.06, z), (-0.07, y + 0.06, z + 0.025), (0.07, y + 0.06, z + 0.025), (0.08, y + 0.06, z)],
                0.009,
                5,
                IRON,
            );
            if out > 0.0 && self.is_rich() {
                // Folders, with their tabs.
                for k in 0..11 {
                    let deep = 0.32 + 0.0155 * k as f32;
                    let tint = [v3(0.75, 0.62, 0.36), v3(0.6, 0.66, 0.5), v3(0.7, 0.42, 0.32)][k % 3];
                    let lean = v3(-6.0 + (k as f32 * 2.7).sin() * 5.0, 0.0, 0.0);
                    self.block(HERE, v3(0.54, 0.2, 0.004), v3(0.0, y + 0.035, deep), tint, stuff(T_PAPER, WHITE, 1.5), lean);
                    self.block(
                        HERE,
                        v3(0.09, 0.03, 0.004),
                        v3(-0.2 + 0.1 * (k % 5) as f32, y + 0.148, deep),
                        tint,
                        stuff(T_PAPER, WHITE, 1.5),
                        lean,
                    )
                }
            } else if out > 0.0 {
                self.box_of(HERE, v3(0.5, 0.2, 0.17), v3(0.0, y + 0.03, 0.4), SHEET)
            }
        }
    }

    /// Whatever is a large box: its kind and its size come in the number.
    pub fn bulk(&mut self, code: u64) {
        let m = |digits: u64| (digits % 10_000) as f32 * 0.01;
        let (w, d, h) = (m(code), m(code / 10_000), m(code / 100_000_000));
        let kind = code / 1_000_000_000_000;
        let is = |other: Bulk| kind == other as u64;
        match () {
            () if is(Bulk::Table) || is(Bulk::DarkTable) => {
                let look = if is(Bulk::Table) { WOOD } else { WOOD_DARK };
                self.soft(HERE, v3(w, 0.05, d), v3(0.0, h - 0.025, 0.0), 0.02, look);
                self.box_of(
                    HERE,
                    v3(w - 0.24, h - 0.05, d - 0.24),
                    v3(0.0, (h - 0.05) * 0.5, 0.0),
                    Look { tint: look.tint.scale(0.8), ..look },
                );
                if self.is_rich() {
                    let dark = Look { tint: look.tint.scale(0.62), ..look };
                    for (turn, long, deep) in [(0.0, w, d), (90.0, d, w), (180.0, w, d), (270.0, d, w)] {
                        // A seam under the top, and the panels of the foot.
                        let face = placed(v3(0.0, 0.0, 0.0), v3(0.0, turn, 0.0));
                        self.wire(
                            face,
                            &[
                                (-long * 0.5 + 0.03, h - 0.056, deep * 0.5 - 0.03),
                                (long * 0.5 - 0.03, h - 0.056, deep * 0.5 - 0.03),
                            ],
                            0.009,
                            5,
                            dark,
                        );
                        let count = ((long - 0.24) / 0.8).ceil().max(1.0) as usize;
                        let each = (long - 0.24) / count as f32;
                        for i in 0..count {
                            let x = (i as f32 + 0.5) * each - (long - 0.24) * 0.5;
                            self.border(
                                at_point(face, x, (h - 0.05) * 0.5, deep * 0.5 - 0.12),
                                (each - 0.14, h - 0.22),
                                0.01,
                                dark,
                            )
                        }
                    }
                }
                self.leftovers(w, d, h, code)
            }
            () if is(Bulk::Counter) => {
                self.box_of(HERE, v3(w - 0.02, h - 0.14, d - 0.02), v3(0.0, (h - 0.14) * 0.5 + 0.1, 0.0), WOOD_DARK);
                self.box_of(HERE, v3(w - 0.1, 0.1, d - 0.1), v3(0.0, 0.05, 0.0), PLASTIC_DARK);
                self.soft(HERE, v3(w + 0.05, 0.045, d + 0.05), v3(0.0, h - 0.0225, 0.0), 0.018, PLASTIC_LIGHT);
                // The doors, along the longer side.
                let long = w.max(d);
                let count = (long / 0.65).round().max(1.0) as usize;
                for i in 0..count {
                    let along = (i as f32 + 0.5) / count as f32 * long - long * 0.5;
                    for turn in [0.0, 180.0] {
                        let place = placed_yaw(Vec3::ZERO, turn + if d > w { 90.0 } else { 0.0 });
                        let deep = w.min(d) * 0.5;
                        self.box_of(
                            place,
                            v3(long / count as f32 - 0.03, h - 0.24, 0.015),
                            v3(along, (h - 0.14) * 0.5 + 0.1, deep),
                            WOOD_DARK,
                        );
                        let door = at_point(place, along, (h - 0.14) * 0.5 + 0.1, deep + 0.0075);
                        self.border(door, (long / count as f32 - 0.15, h - 0.38), 0.009, WOOD_DARK);
                        for y in [-0.2, 0.2] {
                            self.hinge(at_point(door, 0.03 - long / count as f32 * 0.5, y, 0.0), 0.05, 0.006)
                        }
                        if self.is_fine() {
                            let (x, y) = (along + 0.2, h - 0.28);
                            self.wire(
                                place,
                                &[(x, y, deep), (x, y - 0.01, deep + 0.035), (x, y - 0.13, deep + 0.035), (x, y - 0.14, deep)],
                                0.007,
                                4,
                                METAL,
                            )
                        }
                    }
                }
            }
            () if is(Bulk::Sinks) => {
                self.soft(HERE, v3(w, 0.06, d), v3(0.0, h - 0.03, 0.0), 0.025, stuff(T_PLASTIC, v3(1.15, 1.12, 1.0), 1.0));
                self.box_of(HERE, v3(w - 0.06, h - 0.3, d - 0.1), v3(0.0, (h - 0.3) * 0.5 + 0.24, -0.02), PLASTIC_LIGHT);
                self.box_of(HERE, v3(w - 0.2, 0.24, d - 0.25), v3(0.0, 0.12, -0.04), PLASTIC_DARK)
            }
            () if is(Bulk::CafeTable) => {
                self.soft(HERE, v3(w, 0.04, d), v3(0.0, h - 0.02, 0.0), 0.018, LAMINATE);
                self.turned(
                    HERE,
                    &[(0.3, 0.0), (0.3, 0.02), (0.08, 0.05), (0.045, 0.1), (0.045, 0.66), (0.16, h - 0.04)],
                    12,
                    IRON,
                );
                self.leftovers(w, d, h, code)
            }
            () if is(Bulk::Sofa) || is(Bulk::BlackSofa) => {
                let look = if is(Bulk::Sofa) {
                    stuff(T_WEAVE, v3(0.55, 0.68, 1.15), 1.4)
                } else {
                    stuff(T_WEAVE, v3(0.5, 0.42, 0.4), 1.4)
                };
                self.soft(HERE, v3(w, 0.26, d - 0.06), v3(0.0, 0.19, 0.0), 0.04, look);
                let count = 2;
                for i in 0..count {
                    let wide = (w - 0.28) / count as f32;
                    let x = (i as f32 - 0.5) * wide;
                    let sunk = if i == 0 { 3.0 } else { -1.0 };
                    self.rounded(placed(v3(x, 0.38, 0.05), v3(sunk, 0.0, sunk)), v3(wide - 0.01, 0.15, d - 0.2), 0.06, look);
                    self.rounded(placed(v3(x, 0.6, -d * 0.5 + 0.2), v3(-12.0, 0.0, sunk)), v3(wide - 0.01, 0.4, 0.16), 0.07, look)
                }
                for side in [-1.0, 1.0] {
                    self.soft(HERE, v3(0.15, 0.56, d - 0.04), v3(side * (w * 0.5 - 0.075), 0.3, 0.0), 0.06, look);
                    for z in [-0.28, 0.28] {
                        self.box_of(HERE, v3(0.05, 0.07, 0.05), v3(side * (w * 0.5 - 0.1), 0.035, z), WOOD_DARK)
                    }
                }
                self.soft(HERE, v3(w - 0.1, 0.62, 0.12), v3(0.0, 0.42, -d * 0.5 + 0.08), 0.05, look);
                if self.is_rich() {
                    // The piping, the buttons of the back and the seam in front.
                    let seam = Look { tint: look.tint.scale(0.6), ..look };
                    for i in 0..count {
                        let wide = (w - 0.28) / count as f32;
                        let x = (i as f32 - 0.5) * wide;
                        self.border(
                            placed(v3(x, 0.4, 0.05 + (d - 0.2) * 0.5 - 0.012), Vec3::ZERO),
                            (wide - 0.07, 0.09),
                            0.006,
                            seam,
                        );
                        let back = placed(v3(x, 0.6, -d * 0.5 + 0.2), v3(-12.0, 0.0, if i == 0 { 3.0 } else { -1.0 }));
                        for (bx, by) in [(-0.2, 0.06), (0.2, 0.06), (0.0, -0.05)] {
                            self.ball(at_point(back, bx, by, 0.079), v3(0.016, 0.016, 0.009), 7, seam)
                        }
                        self.border(at_point(back, 0.0, 0.0, 0.066), (wide - 0.08, 0.33), 0.006, seam)
                    }
                    for side in [-1.0, 1.0] {
                        self.border(at_point(HERE, side * (w * 0.5 - 0.075), 0.3, d * 0.5 - 0.022), (0.09, 0.48), 0.005, seam)
                    }
                }
                // Somebody cut it.
                self.ball(
                    placed(v3(0.3, 0.45, 0.12), v3(0.0, 30.0, 0.0)),
                    v3(0.13, 0.022, 0.035),
                    8,
                    stuff(T_PLAIN, v3(0.72, 0.6, 0.38), 3.0),
                )
            }
            () if is(Bulk::Carton) => {
                self.soft(HERE, v3(w, h, d), v3(0.0, h * 0.5, 0.0), 0.02, CARDBOARD);
                // The flaps.
                for side in [-1.0, 1.0] {
                    let place = placed(v3(side * w * 0.5, h, 0.0), v3(0.0, 0.0, side * -38.0));
                    self.box_of(place, v3(0.22, 0.008, d - 0.03), v3(side * 0.11, 0.0, 0.0), CARDBOARD)
                }
            }
            () if is(Bulk::Stall) => {
                self.box_of(HERE, v3(w, h - 0.18, d), v3(0.0, (h + 0.18) * 0.5, 0.0), LOCKER);
                for side in [-1.0, 1.0] {
                    self.box_of(HERE, v3(0.05, h, d + 0.015), v3(side * (w * 0.5 - 0.025), h * 0.5, 0.0), IRON);
                    for turn in [0.0, 180.0] {
                        let face = placed(NONE, v3(0.0, turn, 0.0))
                            .mul(placed(v3(side * (w * 0.5 - 0.025), h * 0.5, d * 0.5 + 0.008), NONE));
                        self.screws(face, &[(0.0, -0.8), (0.0, -0.3), (0.0, 0.3), (0.0, 0.8)], 0.01)
                    }
                }
            }
            () if is(Bulk::Fridge) => {
                self.soft(HERE, v3(w, h, d - 0.05), v3(0.0, h * 0.5, -0.025), 0.03, PLASTIC_LIGHT);
                for (y, tall) in [(0.6, 1.12), (1.49, 0.58)] {
                    self.soft(HERE, v3(w - 0.01, tall, 0.05), v3(0.0, y, d * 0.5 - 0.025), 0.02, PLASTIC_LIGHT);
                    let (x, z) = (-w * 0.5 + 0.08, d * 0.5);
                    // The rubber around the door, and its hinges.
                    self.border(at_point(HERE, 0.0, y, d * 0.5 - 0.052), (w - 0.015, tall - 0.01), 0.008, PLASTIC_DARK);
                    self.hinge(at_point(HERE, w * 0.5 - 0.012, y + tall * 0.5 - 0.05, d * 0.5 - 0.02), 0.06, 0.012);
                    self.wire(
                        HERE,
                        &[(x, y - 0.13, z), (x, y - 0.12, z + 0.04), (x, y + 0.12, z + 0.04), (x, y + 0.13, z)],
                        0.011,
                        5,
                        METAL,
                    )
                }
                // Something leaks from it.
                self.face_with(
                    placed(v3(0.1, 0.12, d * 0.5 + 0.004), Vec3::ZERO),
                    0.2,
                    0.22,
                    stuff(T_BLOOD, v3(0.3, 0.12, 0.07), 1.0),
                );
                self.panel(placed(v3(0.1, 1.35, d * 0.5 + 0.004), v3(0.0, 0.0, 6.0)), 0.15, 0.2, SHEET)
            }
            () if is(Bulk::Vending) => {
                self.soft(HERE, v3(w, h, d - 0.03), v3(0.0, h * 0.5, -0.015), 0.03, stuff(T_METAL, v3(1.0, 0.36, 0.3), 0.9));
                let front = Look { tile: T_VENDING, glow: WHITE, energy: 0.55, ..PAINT };
                self.face_with(at_z(v3(0.0, h * 0.5, d * 0.5 - 0.02)), w - 0.06, h - 0.08, front);
                let face = at_z(v3(0.0, h * 0.5, d * 0.5 - 0.022));
                self.border(face, (w - 0.05, h - 0.07), 0.014, METAL);
                self.corner_screws(at_point(face, 0.0, 0.0, 0.012), (w - 0.05, h - 0.07), 0.0, 0.01)
            }
            () => {
                self.soft(HERE, v3(w, h, d), v3(0.0, h * 0.5, 0.0), 0.02, METAL);
                for turn in 0..4 {
                    let place = placed_yaw(Vec3::ZERO, turn as f32 * 90.0);
                    self.box_of(place, v3(w - 0.12, h - 0.16, 0.012), v3(0.0, h * 0.5, d * 0.5), IRON);
                    let face = at_point(place, 0.0, h * 0.5, d * 0.5 + 0.006);
                    self.border(face, (w - 0.13, h - 0.17), 0.009, METAL);
                    self.corner_screws(face, (w - 0.13, h - 0.17), 0.035, 0.011);
                    self.grip(at_point(face, 0.0, h * 0.25, 0.0), 0.16, 0.009, METAL)
                }
            }
        }
    }

    /// What was on a table when everybody left.
    fn leftovers(&mut self, w: f32, d: f32, h: f32, code: u64) {
        if self.detail == ROUGH {
            return;
        }
        let mut rng = Rng::seeded(code);
        for _ in 0..(w * d * 1.4).ceil() as usize {
            let at = v3(rng.range_f32(-0.4, 0.4) * w, h + 0.003, rng.range_f32(-0.42, 0.42) * d);
            self.panel(placed(at, v3(-90.0, rng.range_f32(0.0, 360.0), 0.0)), 0.21, 0.297, SHEET)
        }
    }

    // --- Corridors and reception
    pub fn pillar(&mut self, _: u64) {
        self.soft(HERE, v3(0.56, HEIGHT, 0.56), v3(0.0, HEIGHT * 0.5, 0.0), 0.03, Look { offset: TOP, ..WALL_WHITE });
        self.box_of(HERE, v3(0.59, 0.1, 0.59), v3(0.0, 0.05, 0.0), PLASTIC_DARK);
        for turn in [0.0, 90.0, 180.0, 270.0] {
            if self.is_rich() {
                self.wire(placed(NONE, v3(0.0, turn, 0.0)), &[(-0.295, 0.1, 0.29), (0.295, 0.1, 0.29)], 0.008, 5, PLASTIC_DARK)
            }
        }
    }

    pub fn cooler(&mut self, _: u64) {
        self.soft(HERE, v3(0.34, 0.95, 0.34), v3(0.0, 0.475, 0.0), 0.03, PLASTIC_LIGHT);
        self.box_of(HERE, v3(0.24, 0.2, 0.012), v3(0.0, 0.72, 0.17), PLASTIC_DARK);
        for x in [-0.06, 0.06] {
            self.box_of(HERE, v3(0.03, 0.04, 0.05), v3(x, 0.77, 0.19), if x < 0.0 { WATER } else { CERAMIC });
            if self.is_rich() {
                self.wire(HERE, &[(x, 0.755, 0.2), (x, 0.735, 0.2)], 0.009, 6, CERAMIC)
            }
        }
        self.border(at_point(HERE, 0.0, 0.72, 0.174), (0.25, 0.21), 0.008, PLASTIC_LIGHT);
        self.slits(placed(v3(0.0, 0.625, 0.19), v3(-90.0, 0.0, 0.0)), (0.2, 0.05), 5);
        self.border(at_point(HERE, 0.0, 0.3, 0.17), (0.27, 0.46), 0.005, PLASTIC_LIGHT);
        let bottle =
            [(0.06, 0.94), (0.07, 1.0), (0.135, 1.05), (0.14, 1.18), (0.132, 1.2), (0.14, 1.22), (0.135, 1.36), (0.05, 1.4)];
        self.turned(HERE, &bottle, 14, WATER)
    }

    pub fn printer(&mut self, _: u64) {
        self.soft(HERE, v3(0.68, 0.84, 0.48), v3(0.0, 0.42, 0.0), 0.025, PLASTIC_LIGHT);
        self.soft(HERE, v3(0.64, 0.1, 0.46), v3(0.0, 0.91, 0.0), 0.02, PLASTIC_DARK);
        for y in [0.16, 0.34] {
            self.box_of(HERE, v3(0.6, 0.15, 0.015), v3(0.0, y, 0.24), DRAWERS);
            self.grip(at_point(HERE, 0.0, y + 0.03, 0.247), 0.2, 0.007, PLASTIC_DARK);
            self.border(at_point(HERE, 0.0, y, 0.246), (0.58, 0.13), 0.004, DRAWERS)
        }
        self.slits(at_point(HERE, 0.22, 0.6, 0.241), (0.14, 0.1), 6);
        self.border(at_point(HERE, -0.04, 0.6, 0.243), (0.35, 0.06), 0.006, PLASTIC_DARK);
        self.keys(placed(v3(0.2, 0.9755, 0.14), v3(-90.0, 0.0, 0.0)), (0.14, 0.085), (6, 4), stuff(T_KEYS, grey(2.0), 1.0));
        self.box_of(HERE, v3(0.34, 0.05, 0.02), v3(-0.04, 0.6, 0.236), HOLE);
        // The last page never came out.
        self.block(HERE, v3(0.21, 0.004, 0.26), v3(-0.04, 0.59, 0.34), WHITE, SHEET, v3(22.0, 0.0, 0.0));
        self.box_of(HERE, v3(0.16, 0.02, 0.1), v3(0.2, 0.965, 0.14), stuff(T_KEYS, WHITE, 5.0))
    }

    /// O leitor de crachá: a caixa clara numa chapa de aço, com o visor, o desenho do crachá, a fenda e a etiqueta. Vêm à
    /// parte os traços dela, um por nível, e a luz do visor, que só acende com a energia: `LockPart::ReaderLight`.
    pub fn badge_reader(&mut self, _: u64) {
        self.box_of(HERE, v3(0.19, 0.4, 0.012), v3(READER_X, READER_Y, 0.106), METAL);
        self.soft(HERE, v3(0.155, 0.33, 0.08), v3(READER_X, READER_Y, READER_FRONT - 0.04), 0.012, READER_SHELL);
        let face = at_point(HERE, READER_X, READER_Y, READER_FRONT);
        self.corner_screws(at_point(HERE, READER_X, READER_Y, 0.112), (0.19, 0.4), 0.01, 0.006);
        self.box_of(face, v3(0.12, 0.05, 0.006), v3(0.0, READER_WINDOW, 0.0), HOLE);
        self.border(at_point(face, 0.0, READER_WINDOW, 0.0), (0.124, 0.054), 0.005, IRON);
        self.panel(at_point(face, 0.0, 0.015, 0.0015), 0.062, 0.088, Look { energy: 0.0, ..BADGE });
        self.box_of(face, v3(0.12, 0.016, 0.008), v3(0.0, -0.06, 0.0), HOLE);
        self.border(at_point(face, 0.0, -0.06, 0.0), (0.126, 0.022), 0.005, IRON);
        self.box_of(face, v3(0.09, 0.036, 0.002), v3(0.0, -0.115, 0.0), SHEET);
        let top = READER_Y + 0.2;
        self.wire(HERE, &[(READER_X, top, 0.11), (READER_X, 1.9, 0.11), (READER_X, HEIGHT, 0.11)], 0.013, 4, IRON)
    }

    /// O visor aceso, na origem: branco morno, que não se lê como porta aberta nem trancada.
    pub fn reader_light(&mut self) {
        self.box_of(HERE, v3(0.11, 0.042, 0.004), Vec3::ZERO, WARM_BULB)
    }

    /// Beside the doors of the elevator: a steel plate, the call button lit by a tired bulb and the dead one under it.
    pub fn elevator_panel(&mut self, _: u64) {
        self.soft(HERE, v3(0.2, 0.42, 0.04), v3(1.1, 1.25, 0.12), 0.01, METAL);
        let face = at_point(HERE, 1.1, 1.25, 0.141);
        self.border(face, (0.17, 0.39), 0.005, IRON);
        self.corner_screws(face, (0.2, 0.42), 0.012, 0.005);
        self.box_of(HERE, v3(0.09, 0.09, 0.016), v3(1.1, 1.35, 0.146), CALL_BUTTON);
        self.box_of(HERE, v3(0.09, 0.09, 0.016), v3(1.1, 1.18, 0.146), HOLE)
    }

    pub fn lone_screen(&mut self, _: u64) {
        self.turned(HERE, &[(0.12, 0.0), (0.12, 0.01), (0.03, 0.02), (0.02, 0.16)], 10, PLASTIC_DARK);
        self.rounded(placed(v3(0.0, 0.28, 0.0), v3(-4.0, 0.0, 2.0)), v3(0.55, 0.34, 0.04), 0.015, PLASTIC_DARK);
        let glass = placed(v3(0.0, 0.28, 0.0), v3(-4.0, 0.0, 2.0)).mul(at_z(v3(0.0, 0.0, 0.021)));
        self.face_with(glass, 0.5, 0.29, stuff(T_SCREEN_OFF, WHITE, 1.0));
        self.screen_rim(glass, (0.5, 0.29))
    }

    /// The front is +Z.
    pub fn old_computer(&mut self, _: u64) {
        self.soft(HERE, v3(0.19, 0.42, 0.42), v3(0.0, 0.21, 0.0), 0.012, PLASTIC_LIGHT);
        for y in [0.36, 0.3] {
            self.box_of(HERE, v3(0.15, 0.045, 0.01), v3(0.0, y, 0.21), PLASTIC_LIGHT)
        }
        self.box_of(HERE, v3(0.12, 0.1, 0.006), v3(0.0, 0.1, 0.21), HOLE);
        self.slits(at_point(HERE, 0.0, 0.1, 0.213), (0.115, 0.095), 8);
        self.screws(at_point(HERE, 0.0, 0.22, 0.21), &[(-0.04, 0.0), (0.04, 0.0)], 0.009);
        for y in [0.36, 0.3] {
            self.box_of(HERE, v3(0.13, 0.004, 0.004), v3(0.0, y, 0.2155), HOLE);
            self.screws(at_point(HERE, 0.055, y - 0.013, 0.215), &[(0.0, 0.0)], 0.005)
        }
    }

    // --- Bathrooms
    /// 0 is of china and 1 of steel; both sunk in their counter, with the tap at the back.
    pub fn basin(&mut self, variant: u64) {
        let (look, w, d) = if variant == 0 { (CERAMIC, 0.25, 0.18) } else { (METAL, 0.38, 0.2) };
        if self.detail == ROUGH {
            self.box_of(HERE, v3(w * 1.9, 0.02, d * 1.9), v3(0.0, 0.01, 0.03), look);
            return;
        }
        let ring = |y: f32, k: f32| Ring { at: v3(0.0, y, 0.03), x: Vec3::X.scale(w * k), z: Vec3::Z.scale(d * k), shade: 1.0 };
        self.skin(&[ring(0.0, 1.04), ring(0.022, 1.0), ring(0.016, 0.9), ring(0.004, 0.6)], round(16), 1.0, look);
        self.face_with(placed(v3(0.0, 0.0068, 0.03), v3(-90.0, 0.0, 0.0)), 0.06, 0.06, HOLE);
        let tap = [(0.0, 0.0, -0.2), (0.0, 0.17, -0.2), (0.0, 0.21, -0.16), (0.0, 0.2, -0.08), (0.0, 0.17, -0.07)];
        self.wire(HERE, &tap, 0.014, 7, METAL);
        self.ball(placed(v3(0.07, 0.04, -0.2), Vec3::ZERO), v3(0.022, 0.03, 0.022), 7, METAL)
    }

    /// The tank against the wall is -Z.
    pub fn toilet(&mut self, _: u64) {
        let bowl = [
            (v3(0.0, 0.0, 0.0), 0.11, 0.17),
            (v3(0.0, 0.14, 0.01), 0.09, 0.15),
            (v3(0.0, 0.3, 0.04), 0.17, 0.22),
            (v3(0.0, 0.4, 0.05), 0.185, 0.245),
        ];
        self.limb(&bowl, Vec3::X, round(14), 1.0, CERAMIC);
        let seat: Vec<_> = (0..=14)
            .map(|i| {
                let turn = TAU * i as f32 / 14.0;
                (v3(turn.cos() * 0.15, 0.415, 0.05 + turn.sin() * 0.2), 0.035, 0.012)
            })
            .collect();
        self.limb(&seat, Vec3::X, round(6), 1.0, PLASTIC_LIGHT);
        self.ball(at_z(v3(0.0, 0.4, 0.05)), v3(0.12, 0.012, 0.17), 10, HOLE);
        self.soft(HERE, v3(0.4, 0.36, 0.17), v3(0.0, 0.58, -0.27), 0.03, CERAMIC);
        self.soft(HERE, v3(0.42, 0.035, 0.19), v3(0.0, 0.775, -0.27), 0.012, CERAMIC);
        // The lid stayed up.
        self.rounded(placed(v3(0.0, 0.6, -0.15), v3(-8.0, 0.0, 0.0)), v3(0.34, 0.4, 0.025), 0.012, PLASTIC_LIGHT)
    }

    // --- Food
    pub fn coffee_maker(&mut self, _: u64) {
        self.soft(HERE, v3(0.34, 0.1, 0.34), v3(0.0, 0.05, 0.0), 0.02, PLASTIC_DARK);
        self.soft(HERE, v3(0.34, 0.42, 0.14), v3(0.0, 0.21, -0.1), 0.02, PLASTIC_DARK);
        self.soft(HERE, v3(0.34, 0.13, 0.32), v3(0.0, 0.36, 0.0), 0.025, PLASTIC_DARK);
        self.turned(
            at_z(v3(0.0, 0.1, 0.07)),
            &[(0.07, 0.0), (0.085, 0.05), (0.075, 0.13), (0.05, 0.16)],
            11,
            stuff(T_LEAF, v3(0.4, 0.3, 0.25), 3.0),
        );
        // O bico, para fora: a caneca enche embaixo dele.
        self.soft(HERE, v3(0.06, 0.035, 0.13), v3(0.0, 0.315, 0.205), 0.01, PLASTIC_DARK);
        self.box_of(HERE, v3(0.14, 0.008, 0.12), v3(0.0, 0.004, 0.23), IRON);
        self.cup(placed_yaw(v3(0.3, 0.0, 0.05), 40.0), CERAMIC)
    }

    pub fn microwave(&mut self, _: u64) {
        self.soft(HERE, v3(0.52, 0.3, 0.38), v3(0.0, 0.15, 0.0), 0.02, PLASTIC_LIGHT);
        self.face_with(at_z(v3(-0.06, 0.15, 0.192)), 0.34, 0.22, stuff(T_SCREEN_OFF, WHITE, 1.0));
        let pad = at_z(v3(0.19, 0.12, 0.192));
        if self.is_rich() {
            self.face_with(pad, 0.1, 0.14, PLASTIC_DARK);
            self.keys(pad, (0.094, 0.132), (3, 5), stuff(T_KEYS, grey(2.0), 1.0));
            self.border(at_z(v3(-0.06, 0.15, 0.192)), (0.35, 0.23), 0.007, PLASTIC_DARK);
            self.slits(placed(v3(0.261, 0.17, 0.0), v3(0.0, 90.0, 0.0)), (0.2, 0.12), 7);
            // What time it stopped.
            self.box_of(HERE, v3(0.08, 0.03, 0.003), v3(0.19, 0.225, 0.191), HOLE)
        } else {
            self.face_with(pad, 0.1, 0.14, stuff(T_KEYS, WHITE, 1.0))
        }
        self.wire(HERE, &[(0.125, 0.05, 0.19), (0.125, 0.06, 0.215), (0.125, 0.24, 0.215), (0.125, 0.25, 0.19)], 0.008, 5, METAL)
    }

    pub fn sandwich_maker(&mut self, _: u64) {
        self.soft(HERE, v3(0.34, 0.08, 0.34), v3(0.0, 0.05, 0.0), 0.02, METAL);
        self.rounded(placed(v3(0.0, 0.17, -0.05), v3(-24.0, 0.0, 0.0)), v3(0.34, 0.06, 0.34), 0.02, PLASTIC_DARK);
        self.box_of(HERE, v3(0.28, 0.01, 0.28), v3(0.0, 0.094, 0.0), HOLE)
    }

    /// Bread and fruit that nobody threw away.
    pub fn old_food(&mut self, _: u64) {
        let crust = stuff(T_LEAF, v3(1.3, 0.95, 0.7), 2.0);
        for (z, turn) in [(-1.9, 4.0), (-1.62, -10.0), (-1.33, 13.0)] {
            self.ball(placed(v3(0.0, 0.06, z), v3(0.0, turn, 0.0)), v3(0.16, 0.065, 0.085), 10, crust)
        }
        let bowl = [(0.09, 0.0), (0.18, 0.05), (0.23, 0.11), (0.215, 0.11), (0.15, 0.05), (0.03, 0.03)];
        self.turned(HERE, &bowl, 14, WOOD);
        for (x, z, y, tint) in [
            (-0.08, -0.06, 0.1, v3(0.5, 0.14, 0.1)),
            (0.08, -0.03, 0.1, v3(0.62, 0.36, 0.12)),
            (-0.03, 0.09, 0.1, v3(0.4, 0.4, 0.16)),
            (0.04, 0.0, 0.16, v3(0.2, 0.17, 0.1)),
        ] {
            self.ball(at_z(v3(x, y, z)), v3(0.055, 0.05, 0.055), 8, stuff(T_PLAIN, tint, 3.0))
        }
    }

    pub fn cutlery(&mut self, _: u64) {
        self.soft(HERE, v3(0.34, 0.12, 0.4), v3(0.0, 0.06, 0.0), 0.015, METAL);
        self.box_of(HERE, v3(0.29, 0.01, 0.35), v3(0.0, 0.121, 0.0), HOLE);
        let mut rng = Rng::seeded(3);
        for i in 0..7 {
            let (x, z) = (-0.1 + 0.033 * i as f32, rng.range_f32(-0.1, 0.1));
            let tip = (x + rng.range_f32(-0.05, 0.05), 0.24, z + rng.range_f32(-0.07, 0.07));
            self.wire(HERE, &[(x, 0.08, z), tip], 0.007, 4, METAL)
        }
    }

    pub fn cupboards(&mut self, _: u64) {
        self.box_of(HERE, v3(5.2, 0.6, 0.34), v3(0.0, 0.3, 0.0), WOOD_DARK);
        for i in 0..8 {
            let x = (i as f32 - 3.5) * 0.65;
            // One hangs from a hinge.
            let lean = if i == 5 { 7.0 } else { 0.0 };
            self.block(HERE, v3(0.62, 0.56, 0.02), v3(x, 0.3 - lean * 0.004, 0.18), WHITE, WOOD_DARK, v3(0.0, 0.0, lean));
            self.ball(at_z(v3(x + 0.25, 0.1, 0.2)), v3(0.014, 0.014, 0.014), 6, METAL);
            let door = placed(v3(x, 0.3 - lean * 0.004, 0.19), v3(0.0, 0.0, lean));
            self.border(door, (0.48, 0.42), 0.009, WOOD_DARK);
            for y in [-0.2, 0.2] {
                self.hinge(at_point(door, -0.3, y, 0.0), 0.05, 0.006)
            }
        }
    }

    // --- Glass rooms
    /// Around the big screen, with the two projectors in front of it.
    pub fn big_frame(&mut self, _: u64) {
        self.soft(HERE, v3(9.8, 2.5, 0.05), v3(0.0, 1.55, 0.03), 0.02, PLASTIC_DARK);
        for x in [-1.5_f32, 1.5] {
            self.wire(HERE, &[(x, HEIGHT, 4.2), (x, HEIGHT - 0.3, 4.2)], 0.022, 6, IRON);
            self.soft(HERE, v3(0.42, 0.15, 0.32), v3(x, HEIGHT - 0.36, 4.2), 0.03, PLASTIC_LIGHT);
            self.turned(
                placed(v3(x - 0.08, HEIGHT - 0.36, 4.05), v3(90.0, 0.0, 0.0)),
                &[(0.05, -0.03), (0.055, 0.01), (0.04, 0.01)],
                10,
                PLASTIC_DARK,
            )
        }
    }

    pub fn television(&mut self, _: u64) {
        self.soft(HERE, v3(1.7, 1.0, 0.06), Vec3::ZERO, 0.02, PLASTIC_DARK);
        self.border(at_z(v3(0.0, 0.0, 0.032)), (1.62, 0.92), 0.009, PLASTIC_DARK);
        self.wire(HERE, &[(0.5, -0.5, 0.0), (0.52, -0.9, 0.02), (0.46, -1.5, 0.0)], 0.009, 4, PLASTIC_DARK)
    }
}

fn at_z(at: Vec3) -> Transform {
    placed_yaw(at, 0.0)
}

impl Mesh {
    /// Three metres and sixty by two, with its balls where they stopped.
    pub fn pool_table(&mut self, _: u64) {
        let cloth = stuff(T_CARPET, v3(0.4, 1.3, 0.6), 2.0);
        self.box_of(HERE, v3(3.4, 0.04, 1.8), v3(0.0, 0.8, 0.0), cloth);
        for (size, at) in [
            (v3(3.6, 0.14, 0.12), v3(0.0, 0.8, 0.94)),
            (v3(3.6, 0.14, 0.12), v3(0.0, 0.8, -0.94)),
            (v3(0.12, 0.14, 1.8), v3(1.74, 0.8, 0.0)),
            (v3(0.12, 0.14, 1.8), v3(-1.74, 0.8, 0.0)),
        ] {
            self.box_of(HERE, size, at, WOOD)
        }
        self.box_of(HERE, v3(3.3, 0.18, 1.7), v3(0.0, 0.69, 0.0), WOOD_DARK);
        for x in [-1.55_f32, 1.55] {
            for z in [-0.75_f32, 0.75] {
                self.box_of(HERE, v3(0.16, 0.62, 0.16), v3(x, 0.31, z), WOOD_DARK)
            }
        }
        for (x, z, tint) in [
            (0.4_f32, 0.2_f32, v3(0.9, 0.9, 0.85)),
            (-0.6, -0.3, v3(0.8, 0.1, 0.1)),
            (-0.75, 0.4, v3(0.9, 0.7, 0.1)),
            (1.1, -0.5, v3(0.1, 0.2, 0.7)),
            (-0.2, 0.55, v3(0.05, 0.05, 0.06)),
        ] {
            self.ball(placed_yaw(v3(x, 0.855, z), 0.0), v3(0.035, 0.035, 0.035), 8, Look { tint, ..PAINT })
        }
        // A cue left across it.
        self.wire(HERE, &[(-1.6, 0.9, -0.6), (0.9, 0.86, 0.1)], 0.014, 6, WOOD)
    }

    pub fn beanbag(&mut self, variant: u64) {
        let tint = if variant == 0 { v3(0.75, 0.22, 0.2) } else { v3(0.2, 0.3, 0.7) };
        let look = stuff(T_WEAVE, tint, 1.4);
        self.ball(placed_yaw(v3(0.0, 0.26, 0.0), 0.0), v3(0.62, 0.27, 0.62), 12, look);
        self.ball(placed(v3(0.0, 0.46, -0.24), v3(-24.0, 0.0, 0.0)), v3(0.45, 0.24, 0.3), 10, look)
    }

    pub fn small_television(&mut self, _: u64) {
        self.soft(HERE, v3(1.4, 0.82, 0.06), Vec3::ZERO, 0.02, PLASTIC_DARK);
        self.border(at_z(v3(0.0, 0.0, 0.032)), (1.32, 0.74), 0.009, PLASTIC_DARK)
    }
}

impl Mesh {
    /// The main board: much bigger than a breaker, with its two doors, the yellow and black stripes under it,
    /// the meters, the amber lamp and the thick pipes up to the ceiling. Told apart with no lettering.
    pub fn main_board(&mut self, _: u64) {
        self.soft(HERE, v3(1.5, 1.6, 0.22), v3(0.0, 1.3, 0.11), 0.02, DRAWERS);
        for x in [-0.37_f32, 0.37] {
            self.box_of(HERE, v3(0.68, 1.3, 0.02), v3(x, 1.24, 0.23), METAL);
            self.box_of(HERE, v3(0.05, 0.22, 0.04), v3(x - x.signum() * 0.27, 1.24, 0.26), IRON);
            let dial = placed(v3(x, 1.96, 0.232), v3(90.0, 0.0, 0.0));
            self.turned(dial, &[(0.11, 0.0), (0.11, 0.02), (0.001, 0.021)], 14, SHEET);
            self.wire(HERE, &[(x, 1.96, 0.26), (x + 0.06, 2.02, 0.26)], 0.006, 4, IRON);
            self.wire(HERE, &[(x, 2.1, 0.1), (x, HEIGHT, 0.1)], 0.05, 8, IRON)
        }
        for i in 0..11 {
            let tint = if i % 2 == 0 { v3(1.0, 0.78, 0.08) } else { v3(0.05, 0.05, 0.05) };
            self.block(HERE, v3(0.14, 0.14, 0.02), v3(-0.68 + 0.136 * i as f32, 0.42, 0.23), tint, PAINT, NONE)
        }
        // The big lever.
        self.block(HERE, v3(0.1, 0.34, 0.08), v3(0.0, 1.6, 0.3), v3(0.85, 0.12, 0.08), PAINT, v3(20.0, 0.0, 0.0));
        let amber = Look { tint: v3(1.0, 0.62, 0.05), glow: WHITE, energy: 0.9, ..PAINT };
        self.ball(placed_yaw(v3(0.0, 2.2, 0.16), 0.0), v3(0.09, 0.09, 0.09), 9, amber)
    }

    /// The network's patch panel on the wall: rows of green lamps and loose cables down to the floor.
    pub fn network_panel(&mut self, _: u64) {
        self.soft(HERE, v3(0.9, 0.9, 0.14), v3(0.0, 1.45, 0.07), 0.02, PLASTIC_DARK);
        let lamp = Look { tint: v3(0.1, 1.0, 0.35), glow: WHITE, energy: 0.8, ..PAINT };
        for row in 0..4 {
            let y = 1.16 + 0.19 * row as f32;
            self.box_of(HERE, v3(0.8, 0.09, 0.02), v3(0.0, y, 0.15), METAL);
            for i in 0..10 {
                let x = -0.34 + 0.075 * i as f32;
                if (row * 3 + i) % 4 != 0 {
                    self.box_of(HERE, v3(0.028, 0.02, 0.012), v3(x, y + 0.02, 0.165), lamp)
                }
                if (row + i * 7) % 5 == 0 {
                    let tint = stuff(T_PLASTIC, [v3(0.2, 0.3, 0.9), v3(0.9, 0.7, 0.1), v3(0.8, 0.15, 0.1)][i % 3], 1.0);
                    self.wire(HERE, &[(x, y - 0.02, 0.165), (x + 0.04, y - 0.4, 0.24), (x * 0.5, 0.03, 0.2)], 0.008, 4, tint)
                }
            }
        }
    }

    /// The clock where the hours are punched: a box with its screen, the keys, the reader and the rack of
    /// cards beside it.
    pub fn time_clock(&mut self, _: u64) {
        self.soft(HERE, v3(0.42, 0.56, 0.12), v3(0.0, 1.38, 0.06), 0.03, PLASTIC_LIGHT);
        self.box_of(HERE, v3(0.34, 0.17, 0.01), v3(0.0, 1.52, 0.122), PLASTIC_DARK);
        self.keys(at_z(v3(-0.05, 1.28, 0.123)), (0.2, 0.18), (3, 4), stuff(T_KEYS, grey(2.0), 1.0));
        let lamp = Look { tint: v3(0.2, 1.0, 0.4), glow: WHITE, energy: 0.9, ..PAINT };
        self.box_of(HERE, v3(0.06, 0.13, 0.02), v3(0.13, 1.28, 0.125), PLASTIC_DARK);
        self.box_of(HERE, v3(0.03, 0.015, 0.012), v3(0.13, 1.36, 0.135), lamp);
        // The cards of who works there.
        self.box_of(HERE, v3(0.34, 0.6, 0.03), v3(0.5, 1.36, 0.015), DRAWERS);
        for row in 0..4 {
            for column in 0..2 {
                let at = v3(0.42 + 0.16 * column as f32, 1.14 + 0.14 * row as f32, 0.045);
                self.box_of(HERE, v3(0.12, 0.09, 0.008), at, SHEET);
                self.box_of(HERE, v3(0.13, 0.05, 0.03), at.add(v3(0.0, -0.035, 0.0)), PLASTIC_DARK)
            }
        }
    }
}
