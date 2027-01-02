//! What stands in each part of the floor: the desks, the furniture that tells one room from the other,
//! the hiding places, the lamps and the batteries. The shapes are in `meshes.rs`.

use crate::prelude::*;
use meshes::MIRROR;

mod canteen;
mod chokes;
mod meshes;
mod rooms;
mod upstairs;

#[cfg(test)]
pub use canteen::{DIVISIONS, SHELF_THICK};
#[cfg(test)]
pub use chokes::{CHOKES, Choke};

/// Closed desks to hide under.
pub const HIDING_SLOTS: [Slot; 2] = [slot(0, 0, -1), slot(3, 5, -1)];

/// Where each rack with its small lamps is, and its yaw.
pub const RACKS: [(f32, f32, f32); 5] =
    [(-9.0, -46.95, 0.0), (-8.25, -46.95, 0.0), (-7.5, -46.95, 0.0), (-9.0, -44.4, 180.0), (-8.25, -44.4, 180.0)];

/// The market's totem, in the kitchen.
pub const MARKET_TOTEM: Stand = Stand { at: Vec3 { x: 7.2, y: 0.0, z: -80.5 }, yaw: -90.0 };

/// What the boxes that somebody bumps into are made of: see `Mesh::bulk`.
#[derive(Clone, Copy)]
enum Bulk {
    Table,
    DarkTable,
    Counter,
    Sinks,
    CafeTable,
    Sofa,
    BlackSofa,
    Carton,
    Crate,
    Stall,
    Fridge,
    Vending,
}

/// Up to 100 m by 100 m by 100 m, in centimetres.
fn size_code(size: Vec3, kind: u64) -> u64 {
    let cm = |l: f32| (l * 100.0 + 0.5) as u64;
    kind * 1_000_000_000_000 + cm(size.y) * 100_000_000 + cm(size.z) * 10_000 + cm(size.x)
}

impl Plan {
    pub fn furniture(&mut self) {
        self.desk_islands();
        self.choke_the_corridors();
        self.divide_the_canteen();
        self.lamps_and_signs();
        self.open_floor_props();
        self.reception_props();
        self.coffee_corner();
        self.server_props();
        self.it_props();
        self.legal_props();
        self.storage_props();
        self.hr_props();
        self.locker_areas();
        self.bathroom_props();
        self.auditorium_props();
        self.glass_room_props();
        self.canteen_props();
        self.kitchen_props();
        self.pantry_props();
        self.props_upstairs();
        self.reception_evidence();
        self.legal_evidence();
        self.canteen_evidence();
        self.watch_evidence();
        self.engine_room_evidence();
        self.stock_evidence();
        self.hiding_marks();
        self.spare_batteries();
        self.ammunition();
    }

    // --- Desks
    /// The islands where they were drawn: the backs of the two rows meet, and a chest of drawers and a low
    /// divider take what is left between neighbours.
    fn desk_islands(&mut self) {
        let mut rng = Rng::seeded(1312);
        for (bank, island) in ISLANDS.iter().enumerate() {
            let layers = bank_layer(bank);
            let deep = DESK_DEPTH * island.rows as f32;
            let z = if island.rows == 2 { island.middle() } else { island.middle() + DESK_DEPTH * 0.5 };
            let middle = v3(island.x + island.length() * 0.5, 0.0, z);
            // From the outer edge of the first desk to the one of the last.
            let long = island.length() - (DESK_SPAN - DESK_WIDTH);
            self.solid(middle.add(v3(0.0, DESK_HEIGHT * 0.5, 0.0)), v3(long, DESK_HEIGHT, deep));
            self.solids.push(Solid::centered(middle.add(v3(0.0, 0.625, 0.0)), v3(long, 1.25, 0.12), ON_COVER));
            for desk in 0..island.desks {
                for side in island.sides() {
                    self.desk_slot(Slot { bank, desk, side: *side }, &mut rng)
                }
                if desk + 1 < island.desks {
                    let x = island.x + DESK_SPAN * (desk + 1) as f32;
                    let variant = (bank + desk) as u64 % 4;
                    self.thing(
                        "gaveteiro",
                        variant * 10 + island.rows as u64,
                        placed_yaw(v3(x, 0.0, z), 0.0),
                        layers,
                        Mesh::divider,
                    )
                }
            }
        }
    }

    fn desk_slot(&mut self, slot: Slot, rng: &mut Rng) {
        let place = slot_place(slot);
        let at = place.translation;
        let layers = bank_layer(slot.bank);
        if HIDING_SLOTS.contains(&slot) {
            self.hiding_desk(at, if slot.side > 0 { 0.0 } else { 180.0 }, layers);
            return;
        }
        // Those with something on the screen have it straight.
        let is_lit = slot == OWN_SLOT || LIT_SLOTS.contains(&slot);
        let variant = if is_lit { 0 } else { (slot.bank * 8 + slot.desk * 2 + usize::from(slot.side > 0)) as u64 * 5 % 6 + 1 };
        if slot == BARE_DESK {
            self.thing("esconderijo", 0, place, layers, Mesh::bare_desk);
            return;
        }
        self.thing("mesa", variant, place, layers, Mesh::desk);
        if let Some((_, holds)) = OPEN_DRAWERS.iter().find(|(of, _)| *of == slot) {
            self.pedestal(Stand { at, yaw: if slot.side > 0 { 0.0 } else { 180.0 } }, *holds)
        }
        if rng.unit_f32() < 0.16 {
            let pot = place.mul(placed_yaw(v3(-0.5, 0.76, -0.05), rng.range_f32(0.0, 360.0)));
            self.thing("flor", 0, pot, layers, Mesh::poinsettia)
        }
        if slot == OWN_SLOT {
            // O gabinete, ao lado do monitor.
            let case = place.mul(placed_yaw(v3(0.52, 0.763, -0.1), -6.0));
            self.thing("gabinete", 0, case, layers, Mesh::old_computer);
            self.panel(0.012, 0.012, case.transform_point3(v3(0.055, 0.235, 0.2125)), POWER_LIGHT, -6.0, layers);
            return;
        }
        let turn = rng.range_f32(-0.5, 0.5) * 180.0 / PI;
        let back = rng.range_f32(0.6, 0.76);
        // Lying along it, hips against the drawers.
        self.covers
            .push(Stand { at: place.transform_point3(v3(0.16, 0.0, -0.05)), yaw: if slot.side > 0 { 90.0 } else { 270.0 } });
        let pushed = place.mul(placed_yaw(v3(-0.06, 0.0, back), turn));
        let variant = (turn.abs() * 7.0) as u64 % 5;
        self.thing("cadeira", variant.saturating_sub(2), pushed, layers, Mesh::chair);
        self.solid(pushed.translation.add(v3(0.0, 0.475, 0.0)), v3(0.4, 0.95, 0.4));
    }

    fn exit_sign(&mut self, at: Vec3, yaw: f32) {
        let place = placed_yaw(at, yaw);
        self.thing("placa", 0, place, L_OPEN, Mesh::sign_frame);
        self.panel(0.76, 0.3, place.transform_point3(v3(0.0, 0.0, 0.03)), EXIT_SIGN, yaw, L_OPEN);
        self.panel(0.76, 0.3, place.transform_point3(v3(0.0, 0.0, -0.03)), EXIT_SIGN, yaw + 180.0, L_OPEN)
    }

    // --- Pieces
    fn office_desk(&mut self, at: Vec3, yaw: f32, layers: u32) {
        let place = placed_yaw(at, yaw);
        self.thing("mesa", 3, place, layers, Mesh::desk);
        self.solids.push(Solid::turned(
            at,
            radians(yaw),
            v3(0.0, DESK_HEIGHT * 0.5, 0.0),
            v3(DESK_WIDTH, DESK_HEIGHT, 0.75),
            ON_WORLD,
        ));
        self.chair(place.transform_point3(v3(0.0, 0.0, 0.75)), yaw + 15.0, layers)
    }

    /// Metal shelves from the floor to over his head.
    fn shelf(&mut self, at: Vec3, yaw: f32, length: f32, seed: u64, layers: u32) {
        let variant = seed * 100 + (length * 10.0).round() as u64;
        self.thing("estante", variant, placed_yaw(at, yaw), layers, Mesh::shelf);
        self.solids.push(Solid::turned(at, radians(yaw), v3(0.0, 1.05, 0.0), v3(length, 2.1, 0.5), ON_WORLD))
    }

    /// Um arquivo de aço. Com `holds`, a segunda gaveta de cima abre. A da chave, no jurídico, é de `locks.rs`.
    fn cabinet(&mut self, at: Vec3, yaw: f32, holds: Option<Holds>, layers: u32) {
        self.thing("arquivo", (at.x.abs() * 3.0 + at.z.abs() * 7.0) as u64 % 3, placed_yaw(at, yaw), layers, Mesh::cabinet);
        self.solids.push(Solid::turned(at, radians(yaw), v3(0.0, 0.64, 0.0), v3(0.7, 1.28, 0.6), ON_WORLD));
        if let Some(holds) = holds {
            self.file_drawer(Stand { at, yaw }, holds)
        }
    }

    /// Something with the size of a box, standing on the floor and in the way.
    fn bulk(&mut self, size: Vec3, at: Vec3, kind: Bulk, layers: u32) {
        self.show_bulk(size, at, kind, layers);
        // The machine stands sideways to the axes of the floor: its solid turns with it.
        let solid = if matches!(kind, Bulk::Vending) { v3(size.z, size.y, size.x) } else { size };
        self.solid(at.add(v3(0.0, size.y * 0.5, 0.0)), solid)
    }

    fn show_bulk(&mut self, size: Vec3, at: Vec3, kind: Bulk, layers: u32) {
        // The machine and the fridge have their backs to the wall on the east and their fronts to the kitchen.
        let yaw = match kind {
            Bulk::Vending | Bulk::Fridge => -90.0,
            _ => 0.0,
        };
        self.thing("volume", size_code(size, kind as u64), placed_yaw(at, yaw), layers, Mesh::bulk)
    }

    /// The seat faces +Z of its yaw.
    fn sofa(&mut self, at: Vec3, yaw: f32, width: f32, kind: Bulk, layers: u32) {
        self.thing("sofá", size_code(v3(width, 0.8, 0.78), kind as u64), placed_yaw(at, yaw), layers, Mesh::bulk)
    }
}
