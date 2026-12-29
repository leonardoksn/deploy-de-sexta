//! Each place of the floor, as the notes of the approved plan ask: what stands there, its lamps, where to
//! hide and the spare batteries. Coordinates are the ones of the plan.

use super::*;

/// The pillar with the gun case, at the east edge of the main corridor. It stays a centimetre inside the wall: with
/// both faces in the same plane, the wall and the pillar would take turns in the picture.
const PILLARS: [(f32, f32); 3] = [(5.4, -10.0), (5.4, -23.0), (9.29, -32.0)];

impl Plan {
    fn zone_layers(at: Vec3) -> u32 {
        zone_of(at).map_or(L_OPEN, layers_of)
    }

    pub(super) fn lamps_and_signs(&mut self) {
        use Condition::{Dead, Faulty, Steady};
        let strips: [(f32, f32, Condition, f32); 12] = [
            (7.5, -10.0, Dead, 0.6),
            (7.5, -18.0, Steady, 0.45),
            (7.5, -34.0, Steady, 0.4),
            (7.5, -45.0, Dead, 0.8),
            (7.5, -54.0, Faulty, 0.6),
            (7.5, -65.0, Dead, 0.7),
            (-13.5, -11.0, Dead, 0.8),
            (-13.5, -24.0, Faulty, 0.6),
            (-13.5, -43.0, Steady, 0.35),
            (-14.0, -61.0, Faulty, 0.6),
            (-7.0, -58.0, Dead, 0.8),
            (2.0, -58.0, Faulty, 0.5),
        ];
        for (x, z, condition, energy) in strips {
            let at = v3(x, HEIGHT, z);
            self.lamp(at, condition, energy, Plan::zone_layers(at), true)
        }
        let panels: [(f32, f32, Condition, f32); 20] = [
            (-7.0, -12.0, Dead, 0.8),
            (1.0, -27.0, Dead, 0.5),
            (-7.0, -17.0, Faulty, 0.6),
            (-24.0, -23.7, Dead, 0.45),
            (-22.0, -12.5, Faulty, 0.5),
            (12.5, -28.2, Faulty, 0.6),
            (12.5, -20.5, Dead, 0.8),
            (12.0, -10.0, Faulty, 0.6),
            (-6.0, -45.5, Dead, 0.7),
            (-3.0, -34.5, Faulty, 0.6),
            (16.5, -38.0, Dead, 0.6),
            (-23.0, -62.5, Faulty, 0.6),
            (-10.0, -52.0, Dead, 0.5),
            (0.5, -52.0, Faulty, 0.5),
            (-7.5, -64.0, Dead, 0.8),
            (1.5, -64.0, Faulty, 0.5),
            (-25.0, -75.0, Faulty, 0.7),
            (-10.0, -75.0, Dead, 0.8),
            (1.5, -75.0, Faulty, 0.7),
            (12.5, -73.5, Faulty, 0.5),
        ];
        for (x, z, condition, energy) in panels {
            let at = v3(x, HEIGHT, z);
            self.lamp(at, condition, energy, Plan::zone_layers(at), false)
        }
        // The ones that do not work any more, in rows over the desks.
        for (from, north, rows) in [(-9.0_f32, -29.0_f32, 5), (-26.5, -79.0, 3)] {
            for row in 0..rows {
                for column in 0..2 {
                    let at = v3(from + 8.4 * column as f32, HEIGHT, north + 4.4 * row as f32);
                    let hangs = [1, 6].contains(&(row * 2 + column));
                    self.thing("luminária morta", u64::from(hangs), placed_yaw(at, 0.0), L_OPEN, Mesh::dead_lamp)
                }
            }
        }
        // The way out, hanging over the corridors: across Z, then across X.
        for (x, z) in [(7.5, -16.0), (7.5, -29.0), (7.5, -43.0), (7.5, -60.0), (-13.5, -20.0), (-14.0, -65.0)] {
            self.exit_sign(v3(x, HEIGHT - 0.4, z), 0.0)
        }
        for (x, z) in [(-8.0, -58.0), (2.0, -58.0), (-12.0, -34.0), (-2.0, -76.7), (18.0, -41.5)] {
            self.exit_sign(v3(x, HEIGHT - 0.4, z), 90.0)
        }
    }

    // --- The open parts
    pub(super) fn open_floor_props(&mut self) {
        for (x, z) in PILLARS {
            self.solid(v3(x, HEIGHT * 0.5, z), v3(0.56, HEIGHT, 0.56));
            self.thing("pilar", 0, placed_yaw(v3(x, 0.0, z), 0.0), L_OPEN, Mesh::pillar)
        }
        for (x, z, tall) in [(5.4, -8.1, 1.0), (-11.4, -8.1, 1.3), (-14.4, -46.9, 1.0), (-29.4, -80.4, 1.3), (-19.6, -69.1, 1.0)]
        {
            self.plant(x, z, tall, L_OPEN)
        }
        for (i, (x, z)) in
            [(-6.9, -17.0), (1.6, -22.0), (-6.2, -34.5), (15.0, -41.5), (-10.8, -73.3), (-25.0, -73.3)].into_iter().enumerate()
        {
            // Every third one moves by itself.
            self.balloons.push(Balloons {
                at: v3(x, HEIGHT, z),
                seed: ((z * -10.0) as usize),
                idle: if i % 3 == 0 { 6.0 } else { 0.0 },
                turn: (i as f32) * 1.7,
                disturbance: 0.0,
                clock: 0.0,
                tilt_x: 0.0,
                tilt_z: 0.0,
            })
        }
        // Water cooler and printer in the main corridor.
        self.thing("bebedouro", 0, placed_yaw(v3(8.7, 0.0, -56.0), -90.0), L_OPEN, Mesh::cooler);
        self.solid(v3(8.7, 0.65, -56.0), v3(0.34, 1.3, 0.36));
        self.thing("impressora", 0, placed_yaw(v3(8.6, 0.0, -59.0), -90.0), L_OPEN, Mesh::printer);
        self.solid(v3(8.6, 0.5, -59.0), v3(0.5, 1.0, 0.7));
        self.thing("caixa da arma", 0, GUN_CASE.place(), L_OPEN, Mesh::gun_case);
        // Around the exit: the sign, the reader and their lights.
        self.panel(1.16, 0.46, EXIT.point(v3(0.0, DOOR_HEIGHT + 0.27, 0.115)), EXIT_SIGN, EXIT.yaw, L_OPEN);
        self.light(EXIT.point(v3(0.0, 2.2, 0.6)), v3(1.0, 0.2, 0.14), 1.3, 7.0, L_OPEN);
        // The panel of the elevator, on its own battery like the exit: what tells the west of the reception apart.
        self.thing("painel do elevador", 0, ELEVATOR.place(), L_OPEN, Mesh::elevator_panel);
        // Nem verde nem vermelha: ao lado de uma porta, seria lida como aberta ou trancada.
        self.light(ELEVATOR.point(v3(1.1, 1.35, 0.5)), v3(1.0, 0.7, 0.46), 0.8, 5.0, L_OPEN);
        self.thing("leitor", 0, EXIT.place(), L_OPEN, Mesh::badge_reader);
        self.light(EXIT.point(v3(0.0, 2.2, -1.7)), v3(0.6, 1.0, 0.75), 1.4, 5.0, L_STAIRS)
    }

    /// The long counter of the reception, the sofa, the tree and the coffee tables.
    pub(super) fn reception_props(&mut self) {
        // The counter drawn by the entrance, with its screen and chair behind.
        self.solid(v3(2.0, 0.55, -37.0), v3(1.2, 1.1, 6.8));
        self.show_bulk(v3(1.2, 1.14, 6.8), v3(2.0, 0.0, -37.0), Bulk::Counter, L_OPEN);
        self.thing("tela", 0, placed_yaw(v3(2.0, 1.14, -35.5), 90.0), L_OPEN, Mesh::lone_screen);
        self.chair(v3(3.5, 0.0, -35.7), 80.0, L_OPEN);
        self.chair(v3(3.4, 0.0, -38.5), 100.0, L_OPEN);
        self.flower(v3(2.0, 1.14, -38.9), L_OPEN);
        self.sofa(v3(-5.0, 0.0, -31.5), 180.0, 2.4, Bulk::Sofa, L_OPEN);
        self.solid(v3(-5.0, 0.4, -31.5), v3(2.4, 0.8, 0.78));
        self.bulk(v3(0.9, 0.4, 0.5), v3(-5.0, 0.0, -32.9), Bulk::Table, L_OPEN);
        self.flower(v3(-5.0, 0.4, -32.9), L_OPEN);
        self.case(v3(3.2, 0.012, 2.4), v3(-5.0, 0.006, -32.5), FABRIC_DARK, L_OPEN);
        self.mount("primeiros socorros", AID_BOXES[0], L_OPEN, Mesh::aid_case);
        self.mount("guirlanda", Stand { at: v3(-11.3, 1.65, -40.66), yaw: 180.0 }, L_OPEN, Mesh::wreath);
        self.low_cupboard(v3(-7.4, 0.0, -30.82), 180.0, Holds::Thing(Thing::Fuse), L_OPEN);
        self.thing("árvore", 0, placed_yaw(TREE_AT, 0.0), L_OPEN, Mesh::christmas_tree);
        self.solid(TREE_AT.add(v3(0.0, 1.0, 0.0)), v3(1.0, 2.0, 1.0));
        self.solid(TREE_AT.add(v3(-0.9, 0.15, 0.5)), v3(0.4, 0.3, 0.36))
    }

    /// The counter of the coffee, with the glass behind: two machines, the water and the cupboards under it.
    pub(super) fn coffee_corner(&mut self) {
        self.solid(v3(0.5, 0.48, -43.75), v3(6.0, 0.96, 0.9));
        self.show_bulk(v3(6.0, 0.96, 0.9), v3(0.5, 0.0, -43.75), Bulk::Counter, L_OPEN);
        for x in [-1.6_f32, -0.4] {
            self.thing("cafeteira", 0, placed_yaw(v3(x, 0.96, -43.9), 0.0), L_OPEN, Mesh::coffee_maker)
        }
        self.thing("bebedouro", 0, placed_yaw(v3(4.1, 0.0, -43.8), 0.0), L_OPEN, Mesh::cooler);
        self.solid(v3(4.1, 0.65, -43.8), v3(0.34, 1.3, 0.36));
        // The lit displays of the two machines are what lights the corner.
        for x in [-1.6_f32, -0.4] {
            self.panel(0.22, 0.09, v3(x, 1.32, -43.732), COFFEE_DISPLAY, 0.0, L_OPEN)
        }
        self.light(v3(-1.0, 1.45, -43.2), v3(1.0, 0.75, 0.45), 0.8, 4.0, L_OPEN)
    }

    pub(super) fn server_props(&mut self) {
        let dead: [(f32, f32, f32); 5] = [
            (-11.4, -46.95, 0.0),
            (-10.65, -46.95, 0.0),
            (-9.9, -46.95, 0.0),
            (-6.75, -46.95, 0.0),
            (-6.75, -44.4, 180.0),
        ];
        for (x, z, yaw) in RACKS.into_iter().chain(dead) {
            let at = v3(x, 0.0, z);
            self.thing("servidor", 0, placed_yaw(at, yaw), L_SERVERS, Mesh::rack);
            self.solid(at.add(v3(0.0, 1.0, 0.0)), v3(0.75, 2.0, 0.7))
        }
        // O servidor velho: mais baixo que os racks, sem luzinhas, com a única tela da sala.
        let at = OLD_SERVER.at;
        self.case(v3(0.72, 1.86, 0.68), at.add(v3(0.0, 0.93, 0.0)), Look { tint: v3(0.62, 0.58, 0.48), ..METAL }, L_SERVERS);
        self.solid(at.add(v3(0.0, 0.93, 0.0)), v3(0.72, 1.86, 0.7));
        self.panel(0.6, 0.44, OLD_SERVER.point(v3(0.0, 1.4, 0.346)), Look { tint: v3(0.1, 0.1, 0.09), ..METAL }, OLD_SERVER.yaw, L_SERVERS);
        self.panel(0.52, 0.36, OLD_SERVER.point(v3(0.0, 1.4, 0.352)), SCREEN_BLANK, OLD_SERVER.yaw, L_SERVERS);
        for i in 0..5 {
            let y = 0.32 + 0.13 * i as f32;
            self.panel(0.56, 0.02, OLD_SERVER.point(v3(0.0, y, 0.347)), Look { tint: v3(0.05, 0.05, 0.05), ..METAL }, OLD_SERVER.yaw, L_SERVERS)
        }
        self.case(v3(5.6, 0.06, 0.3), v3(-8.8, HEIGHT - 0.3, -45.7), METAL, L_SERVERS);
        self.bulk(v3(0.7, 1.1, 0.7), v3(-3.1, 0.0, -43.7), Bulk::Crate, L_SERVERS)
    }

    /// A small library on the north side, with four screens beside it: two on top of two.
    pub(super) fn it_props(&mut self) {
        // The top of the room is open: what stands there has a partition behind it.
        self.case(
            v3(9.6, 2.3, 0.1),
            v3(-25.2, 1.15, -30.2),
            Look { offset: Vec2::new(0.0, 1.0 - 1.15 / HEIGHT), ..PANELLING },
            L_IT,
        );
        self.solid(v3(-25.2, 1.15, -30.2), v3(9.6, 2.3, 0.1));
        self.shelf(v3(-27.5, 0.0, -29.75), 0.0, 4.0, 41, L_IT);
        self.bulk(v3(3.4, 0.62, 1.1), v3(-22.5, 0.0, -29.6), Bulk::DarkTable, L_IT);
        for x in [-23.25_f32, -21.75] {
            self.solid(v3(x, 0.31, -29.7), v3(1.1, 0.62, 1.0));
        }
        for (x, y) in [(-23.25_f32, 1.1), (-21.75, 1.1), (-23.25, 2.0), (-21.75, 2.0)] {
            self.thing("televisão", 1, placed_yaw(v3(x, y, -30.1), 0.0), L_IT, Mesh::small_television);
            let dots = Dots { color: SCREEN_GREEN, red: 12, size: 0.026, seed: (x * -100.0 + y * 7.0) as u64 };
            self.lit_screen((1.3, 0.72), v3(x, y, -30.062), 0.0, dots, L_IT)
        }
        self.light(v3(-22.5, 1.6, -29.1), v3(0.5, 0.75, 0.9), 0.8, 3.6, L_IT);
        let rack = v3(-29.5, 0.0, -20.5);
        self.thing("servidor", 0, placed_yaw(rack, 90.0), L_IT, Mesh::rack);
        self.solid(rack.add(v3(0.0, 1.0, 0.0)), v3(0.7, 2.0, 0.7));
        // Old machines waiting for somebody.
        self.bulk(v3(1.8, 0.76, 0.7), v3(-19.5, 0.0, -17.7), Bulk::Table, L_IT);
        for x in [-20.1_f32, -19.6, -19.0] {
            self.thing("computador", 0, placed_yaw(v3(x, 0.76, -17.7), 180.0 + x * 40.0 % 9.0), L_IT, Mesh::old_computer)
        }
        // O arquivo da agenda, entre a estante e os televisores, e um armário baixo na parede oeste.
        self.cabinet(PLANNER_FILE.at, PLANNER_FILE.yaw, Holds::Clue(Clue::Planner), L_IT);
        self.low_cupboard(v3(-29.73, 0.0, -24.5), 90.0, Holds::Nothing, L_IT);
        self.plant(-29.5, -17.5, 1.3, L_IT);
        self.plant(-15.6, -29.7, 1.0, L_IT)
    }

    /// Binders up to the ceiling.
    pub(super) fn legal_props(&mut self) {
        for (i, x) in [-26.6_f32, -22.2, -17.6].into_iter().enumerate() {
            self.shelf(v3(x, 0.0, -7.9), 0.0, 3.4, 60 + i as u64, L_LEGAL)
        }
        self.cabinet(v3(-24.4, 0.0, -8.0), 180.0, Holds::Thing(Thing::Stapler), L_LEGAL);
        self.cabinet(v3(-20.0, 0.0, -8.0), 180.0, Holds::Nothing, L_LEGAL);
        self.low_cupboard(v3(-15.27, 0.0, -13.5), -90.0, Holds::Sheets, L_LEGAL);
        self.plant(-15.6, -16.3, 1.3, L_LEGAL)
    }

    pub(super) fn storage_props(&mut self) {
        self.shelf(v3(12.4, 0.0, -30.05), 0.0, 4.0, 77, L_STORAGE);
        self.shelf(v3(12.4, 0.0, -26.45), 0.0, 4.0, 78, L_STORAGE);
        for (x, z, tall, turn) in [(15.4_f32, -27.0, 0.9, 2.0), (15.4, -28.2, 0.6, -3.0), (10.0, -30.0, 0.8, 4.0)] {
            let size = v3(0.7, tall, 0.7);
            self.thing("caixote", size_code(size, Bulk::Carton as u64), placed_yaw(v3(x, 0.0, z), turn), L_STORAGE, Mesh::bulk);
            self.solid(v3(x, tall * 0.5, z), size)
        }
    }

    /// Glass to the corridor, with the blinds shut.
    pub(super) fn hr_props(&mut self) {
        // The slats, on both faces.
        for x in [8.88_f32, 9.12] {
            for i in 0..11 {
                let y = 0.12 + 0.2 * i as f32;
                for (from, to) in [(-25.9_f32, -21.2), (-19.8, -15.1)] {
                    let layers = if x < 9.0 { L_OPEN } else { L_HR };
                    self.case(v3(0.02, 0.14, to - from), v3(x, y, (from + to) * 0.5), BLINDS, layers)
                }
            }
        }
        self.office_desk(v3(12.4, 0.0, -23.2), 180.0, L_HR);
        self.office_desk(v3(12.4, 0.0, -18.4), 0.0, L_HR);
        for (z, holds) in [
            (-24.6_f32, Holds::Batteries),
            (NOTICE_FILE.at.z, Holds::Clue(Clue::Record)),
            (-23.2, Holds::Nothing),
            (-22.5, Holds::Sheets),
        ] {
            self.cabinet(v3(NOTICE_FILE.at.x, 0.0, z), NOTICE_FILE.yaw, holds, L_HR)
        }
        self.hang(1.6, 0.9, Stand { at: v3(12.5, 1.55, -25.88), yaw: 0.0 }, WHITEBOARD, L_HR);
        self.plant(15.5, -25.4, 1.3, L_HR);
        self.plant(9.6, -15.6, 1.0, L_HR);
        self.flower(v3(12.9, 0.76, -23.1), L_HR)
    }

    /// The lockers for helmets and riding clothes: each one is a place to hide.
    pub(super) fn locker_areas(&mut self) {
        for x in [11.9_f32, 12.65, 13.4, 14.15, 14.9] {
            self.locker(v3(x, 0.0, -14.7), 0.0, L_OPEN)
        }
        // Closes the nook between the last one and the wall.
        self.cabinet(v3(15.62, 0.0, -14.65), 0.0, Holds::Nothing, L_OPEN)
    }

    /// Stalls and sinks under a mirror.
    pub(super) fn bathroom_props(&mut self) {
        // Stalls against the far wall from the door, sinks on the west.
        let far = BATHROOM.z + BATHROOM.depth;
        for i in 0..4 {
            let x = 10.9 + 1.2 * i as f32;
            self.partition(v3(x, 0.0, far - 0.8), 1.5, false, L_BATHROOM);
            if i < 3 {
                let bowl = v3(x + 0.6, 0.0, far - 0.45);
                self.thing("vaso", 0, placed_yaw(bowl, 180.0), L_BATHROOM, Mesh::toilet);
                self.solid(bowl.add(v3(0.0, 0.4, 0.0)), v3(0.42, 0.8, 0.7))
            }
        }
        let middle = BATHROOM.z + BATHROOM.depth * 0.5;
        self.sinks(v3(BATHROOM.x + 0.3, 0.0, middle), 90.0, 3.0, L_BATHROOM)
    }

    /// The wall of a stall, from the floor: along Z, or along X.
    fn partition(&mut self, at: Vec3, length: f32, along_x: bool, layers: u32) {
        let yaw = if along_x { 0.0 } else { 90.0 };
        self.solids.push(Solid::turned(at, radians(yaw), v3(0.0, 1.0, 0.0), v3(length, 1.9, 0.05), ON_WORLD));
        let size = v3(length, 1.95, 0.05);
        self.thing("volume", size_code(size, Bulk::Stall as u64), placed_yaw(at, yaw), layers, Mesh::bulk)
    }

    /// A counter with its basins and the mirror behind it; `yaw` is where it faces.
    fn sinks(&mut self, at: Vec3, yaw: f32, length: f32, layers: u32) {
        let place = placed_yaw(at, yaw);
        let size = v3(length, 0.85, 0.55);
        self.solids.push(Solid::turned(at, radians(yaw), v3(0.0, 0.425, 0.0), size, ON_WORLD));
        self.thing("volume", size_code(size, Bulk::Sinks as u64), place, layers, Mesh::bulk);
        let count = (length / 1.1).floor().max(1.0) as usize;
        for i in 0..count {
            let x = (i as f32 + 0.5) * length / count as f32 - length * 0.5;
            self.thing("cuba", 0, placed_yaw(place.transform_point3(v3(x, 0.85, 0.0)), yaw), layers, Mesh::basin)
        }
        self.hang(length - 0.2, 0.9, Stand { at: place.transform_point3(v3(0.0, 1.55, -0.27)), yaw }, MIRROR, layers)
    }

    /// Rows of tables facing a raised stage and the screen.
    pub(super) fn auditorium_props(&mut self) {
        let stage = ZONES[Z_STAGE].area;
        let middle = v3(stage.x + stage.width * 0.5, STAGE_HEIGHT * 0.5, stage.z + stage.depth * 0.5);
        self.case(v3(stage.width, STAGE_HEIGHT, stage.depth), middle, WOOD_DARK, L_AUDITORIUM);
        self.thing("telão", 0, WALL_SCREEN.place(), L_AUDITORIUM, Mesh::big_frame);
        // The lectern on the stage.
        self.bulk(v3(0.7, 1.1, 0.5), v3(15.5, 0.0, -45.5), Bulk::DarkTable, L_AUDITORIUM);
        for (row, z) in [-39.0_f32, -37.0, -35.0].into_iter().enumerate() {
            for (side, x) in [13.3_f32, 19.7].into_iter().enumerate() {
                self.bulk(v3(5.0, 0.76, 0.55), v3(x, 0.0, z), Bulk::Table, L_AUDITORIUM);
                for i in 0..4 {
                    // Behind the last row only the wall.
                    if row < 2 && (row * 7 + side * 3 + i) % 6 != 1 {
                        let turn = ((row + i) % 3) as f32 * 11.0 - 11.0;
                        self.chair(v3(x - 1.8 + 1.2 * i as f32, 0.0, z + 0.65), turn, L_AUDITORIUM)
                    }
                }
            }
        }
        self.low_cupboard(v3(16.5, 0.0, -33.77), 180.0, Holds::Batteries, L_AUDITORIUM);
        self.plant(23.4, -42.4, 1.0, L_AUDITORIUM)
    }

    /// The glass rooms: a table in each one with chairs around, and a screen on the wall between two.
    pub(super) fn glass_room_props(&mut self) {
        for i in 0..4 {
            let a = ZONES[Z_ROOM_1 + i].area;
            let west = a.x < -5.0;
            let (x, z) = (a.x + if a.width > 10.0 { 5.0 } else { 4.5 }, a.z + 4.5);
            let kind = if i % 3 == 0 { Bulk::Table } else { Bulk::DarkTable };
            self.bulk(v3(2.0, 0.76, 4.4), v3(x, 0.0, z), kind, L_OPEN);
            for (k, along) in [-1.4_f32, 0.0, 1.4].into_iter().enumerate() {
                let turn = ((i + k) % 3) as f32 * 14.0 - 14.0;
                self.chair(v3(x - 1.65, 0.0, z + along), -90.0 + turn, L_OPEN);
                self.chair(v3(x + 1.65, 0.0, z + along + 0.2), 90.0 - turn, L_OPEN)
            }
            // Um armário baixo no fundo de cada sala, longe da porta.
            let (back, yaw) = if i < 2 { (a.z + a.depth - 0.32, 180.0) } else { (a.z + 0.32, 0.0) };
            let holds = [Holds::Nothing, Holds::Sheets, Holds::Thing(Thing::Stapler), Holds::Nothing][i];
            // Na sala 2 esse canto é o do armário de se esconder.
            let along = if i == 1 { a.x + 1.6 } else { a.x + a.width - 1.6 };
            self.low_cupboard(v3(along, 0.0, back), yaw, holds, L_OPEN);
            if i % 2 == 0 {
                let side = if west { -1.0 } else { 1.0 };
                // The wall between the two rooms of the row.
                let between = ZONES[Z_ROOM_1 + i + 1].area.x;
                self.thing("televisão", 0, placed_yaw(v3(between + side * 0.105, 1.5, z), side * 90.0), L_OPEN, Mesh::television);
                let dots = Dots { color: SCREEN_PALE, red: 12, size: 0.032, seed: (z * -10.0 + side * 3.0) as u64 };
                self.lit_screen((1.6, 0.9), v3(between + side * 0.145, 1.5, z), side * 90.0, dots, L_OPEN)
            }
        }
        let a = ZONES[Z_ROOM_5].area;
        let (x, z) = (a.x + 7.0, a.z + 6.5);
        // Two long tables and the aisle between them: nothing left in the middle is out of an arm's reach.
        for side in [-1.0_f32, 1.0] {
            self.bulk(v3(1.6, 0.76, 5.6), v3(x + side * 1.4, 0.0, z), Bulk::DarkTable, L_OPEN)
        }
        for (k, along) in [-2.1_f32, -0.7, 0.7, 2.1].into_iter().enumerate() {
            let turn = (k % 3) as f32 * 12.0 - 12.0;
            self.chair(v3(x - 2.65, 0.0, z + along), -90.0 + turn, L_OPEN);
            self.chair(v3(x + 2.65, 0.0, z + along + 0.2), 90.0 - turn, L_OPEN)
        }
        self.hang(2.4, 1.1, Stand { at: v3(x, 1.5, a.z + 0.07), yaw: 0.0 }, WHITEBOARD, L_OPEN);
        self.low_cupboard(v3(a.x + 0.27, 0.0, a.z + 6.0), 90.0, Holds::Nothing, L_OPEN);
        self.plant(a.x + 0.6, a.z + 0.6, 1.3, L_OPEN);
        self.plant(a.x + 0.6, a.z + a.depth - 0.6, 1.0, L_OPEN);
        self.light(v3(-2.0, 1.5, -64.0), v3(0.5, 0.75, 0.85), 0.9, 4.5, L_OPEN)
    }

    /// Two parts: games and sofas to the west, with the main board behind them, and the tables to the east.
    pub(super) fn canteen_props(&mut self) {
        for (z, yaw) in [(-80.1_f32, 0.0), (-69.4, 180.0)] {
            self.sofa(v3(-25.0, 0.0, z), yaw, 5.6, Bulk::BlackSofa, L_OPEN);
            self.solid(v3(-25.0, 0.4, z), v3(5.6, 0.8, 0.9))
        }
        self.thing("sinuca", 0, placed_yaw(v3(-23.75, 0.0, -75.25), 0.0), L_OPEN, Mesh::pool_table);
        self.solid(v3(-23.75, 0.43, -75.25), v3(3.6, 0.86, 2.0));
        for (i, (x, z)) in [(-20.4_f32, -78.3_f32), (-20.4, -71.4)].into_iter().enumerate() {
            self.thing("puff", i as u64 % 2, placed_yaw(v3(x, 0.0, z), 30.0 * i as f32), L_OPEN, Mesh::beanbag);
            self.solid(v3(x, 0.3, z), v3(1.2, 0.6, 1.2))
        }
        self.low_cupboard(v3(-11.25, 0.0, -80.73), 0.0, Holds::Thing(Thing::Mug), L_OPEN);
        // The tables, on the side of the kitchen.
        let mut i = 0;
        for x in [-14.0_f32, -8.5, -3.0] {
            for z in [-78.5_f32, -75.0, -71.5] {
                self.lunch_table(v3(x, 0.0, z), i);
                i += 1
            }
        }
    }

    fn lunch_table(&mut self, at: Vec3, i: usize) {
        self.bulk(v3(2.8, 0.76, 1.0), at, Bulk::CafeTable, L_OPEN);
        let turn = (i % 3) as f32 * 9.0 - 9.0;
        for x in [-0.8_f32, 0.8] {
            if (i + usize::from(x > 0.0)) % 4 != 1 {
                self.chair(at.add(v3(x, 0.0, 0.85)), turn, L_OPEN)
            }
            if (i + usize::from(x > 0.0)) % 5 != 2 {
                self.chair(at.add(v3(x, 0.0, -0.85)), 180.0 - turn, L_OPEN)
            }
        }
    }

    /// Sink, counter, bread and fruit, coffee, microwaves and the little market that sells at its totem.
    pub(super) fn kitchen_props(&mut self) {
        self.bulk(v3(1.0, 0.96, 7.0), v3(4.25, 0.0, -76.0), Bulk::Counter, L_OPEN);
        self.thing("comida", 0, placed_yaw(v3(4.25, 0.96, -74.4), 0.0), L_OPEN, Mesh::old_food);
        self.thing("talheres", 0, placed_yaw(v3(4.25, 0.96, -73.0), 0.0), L_OPEN, Mesh::cutlery);
        for z in [-78.5_f32, -76.5] {
            self.thing("cafeteira", 0, placed_yaw(v3(4.25, 0.96, z), -90.0), L_OPEN, Mesh::coffee_maker)
        }
        self.bulk(v3(4.0, 0.96, 0.8), v3(3.5, 0.0, -68.95), Bulk::Counter, L_OPEN);
        self.thing("cuba", 1, placed_yaw(v3(2.9, 0.96, -68.95), 180.0), L_OPEN, Mesh::basin);
        for x in [4.2_f32, 5.0] {
            self.thing("micro-ondas", 0, placed_yaw(v3(x, 0.96, -68.9), 180.0), L_OPEN, Mesh::microwave)
        }
        // Over the counter of the sink.
        self.mount("armário de parede", Stand { at: v3(3.5, 1.65, -68.55), yaw: 180.0 }, L_OPEN, Mesh::cupboards);
        self.mount("primeiros socorros", AID_BOXES[1], L_OPEN, Mesh::aid_case);
        self.thing("sanduicheira", 0, placed_yaw(v3(1.9, 0.96, -68.95), 180.0), L_OPEN, Mesh::sandwich_maker);
        self.shelf(v3(8.7, 0.0, -78.9), 90.0, 3.0, 90, L_OPEN);
        self.bulk(v3(1.0, 2.0, 0.76), v3(8.45, 0.0, -76.7), Bulk::Vending, L_OPEN);
        self.light(v3(7.4, 1.2, -76.7), v3(1.0, 0.55, 0.4), 1.0, 4.5, L_OPEN);
        self.thing("totem", 0, MARKET_TOTEM.place(), L_OPEN, Mesh::totem);
        self.solid(MARKET_TOTEM.at.add(v3(0.0, 0.75, 0.0)), v3(0.3, 1.5, 0.6));
        self.light(MARKET_TOTEM.point(v3(0.0, 1.4, 0.5)), v3(0.5, 0.9, 1.0), 0.7, 2.6, L_OPEN);
        self.bulk(v3(0.7, 1.8, 0.7), v3(8.55, 0.0, -74.6), Bulk::Fridge, L_OPEN);
        self.plant(-0.4, -69.0, 1.3, L_OPEN)
    }

    /// Shelves against the north wall: the printer and the chest have the rest.
    pub(super) fn pantry_props(&mut self) {
        self.shelf(v3(12.0, 0.0, -76.65), 0.0, 4.6, 110, L_STORAGE);
        for (x, z, tall) in [(9.5_f32, -76.5, 0.9), (15.5, -70.5, 1.0)] {
            self.bulk(v3(0.8, tall, 0.8), v3(x, 0.0, z), Bulk::Carton, L_STORAGE)
        }
    }

    /// The places drawn to hide in.
    pub(super) fn hiding_marks(&mut self) {
        for (x, z, yaw) in [
            (-29.6_f32, -18.5_f32, 90.0_f32),
            (-29.6, -9.0, 90.0),
            (15.6, -10.4, -90.0),
            (-3.0, -45.5, -90.0),
            (23.55, -34.6, -90.0),
            (-29.6, -58.0, 90.0),
            (-11.5, -61.0, 90.0),
            (5.5, -48.8, -90.0),
            (-29.4, -69.2, 90.0),
            (-17.9, -80.6, 0.0),
            (15.5, -76.2, -90.0),
        ] {
            let layers = Plan::zone_layers(v3(x, 0.0, z));
            self.locker(v3(x, 0.0, z), yaw, layers)
        }
        // The one of the RH is a desk, longe do armário emperrado para o E não confundir os dois.
        self.hiding_desk(v3(11.0, 0.0, -16.5), 0.0, L_HR)
    }

    pub(super) fn spare_batteries(&mut self) {
        for (x, y, z) in [
            (-4.4, 0.77, -13.9),
            (-24.4, 1.29, -8.0),
            (-19.0, 0.77, -17.9),
            (9.4, 0.87, -10.3),
            (2.0, 1.15, -34.5),
            (19.7, 0.77, -37.0),
            (-10.3, 0.77, -52.4),
            (4.25, 0.97, -73.6),
        ] {
            self.items.push(ItemSpot { item: Item::Batteries, at: v3(x, y, z), yaw: x * 40.0 })
        }
    }

    /// What fell, leaked or was left behind: nothing that anybody bumps into.
    pub fn clutter(&mut self) {
        let mut rng = Rng::seeded(2247);
        // Sheets on the floor, thicker along the corridors. They go with the floor: one mesh less for each.
        let strewn = [
            Z_START_DESKS,
            Z_SOUTH_DESKS,
            Z_MAIN_CORRIDOR,
            Z_WEST_CORRIDOR,
            Z_MIDDLE_CORRIDOR,
            Z_NORTH_WEST_CORRIDOR,
            Z_IT,
            Z_LEGAL,
            Z_HR,
            Z_RECEPTION,
            Z_CANTEEN,
            Z_ROOM_1,
            Z_ROOM_3,
            Z_ROOM_5,
            Z_AUDITORIUM,
        ];
        for _ in 0..420 {
            let area = ZONES[strewn[rng.below(strewn.len())]].area;
            let at = v3(
                area.x + rng.range_f32(0.3, area.width - 0.3),
                0.006 + rng.range_f32(0.0, 0.006),
                area.z + rng.range_f32(0.3, area.depth - 0.3),
            );
            let turn = rng.range_f32(0.0, 360.0);
            let Some(zone) = zone_of(at) else { continue };
            let layers = layers_of(zone);
            let i = self.chunk(layers, at, Reach::Always);
            let place = placed(at, v3(-90.0, turn, 0.0));
            self.chunks[i].mesh.panel(place, 0.21, 0.297, Look { tint: grey(rng.range_f32(0.5, 0.9)), ..SHEET })
        }
        // Plates of the ceiling that came down.
        let fallen: [(f32, f32); 12] = [
            (-3.2, -22.4),
            (2.8, -12.0),
            (7.2, -18.6),
            (7.8, -35.2),
            (-13.2, -27.4),
            (-13.3, -42.5),
            (-7.8, -35.1),
            (-14.2, -66.0),
            (7.6, -58.0),
            (1.0, -57.9),
            (-18.4, -74.8),
            (-6.0, -73.2),
        ];
        for (i, (x, z)) in fallen.into_iter().enumerate() {
            let place = placed_yaw(v3(x, HEIGHT, z), [0.0, 90.0, 180.0, 270.0][i % 4]);
            self.thing("forro caído", i as u64 % 3, place, L_OPEN, Mesh::fallen_plate)
        }
        // Along the ceiling of the corridors, near the walls. Some reach into the next: each other one hangs a little
        // lower, so that the two do not share their faces.
        let height = |i: usize| HEIGHT - 0.2 - 0.004 * (i % 2) as f32;
        for (i, z) in [-12.0_f32, -20.0, -26.4, -34.6, -43.4, -51.6, -59.6, -64.4].into_iter().enumerate() {
            self.thing("cano", 0, placed_yaw(v3(6.35, height(i), z), 90.0), L_OPEN, Mesh::pipe)
        }
        for (i, z) in [-12.0_f32, -20.0, -26.4, -34.6, -43.4].into_iter().enumerate() {
            self.thing("cano", 0, placed_yaw(v3(-14.6, height(i), z), 90.0), L_OPEN, Mesh::pipe)
        }
    }
}
