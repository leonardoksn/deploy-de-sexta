//! Os móveis do andar de cima: poucos, encostados nas paredes, só nas salas em que se vai buscar alguma coisa. O meio
//! fica livre, para se passar e para fugir.

use super::*;

/// As estantes de cima são a mesma, em poucos comprimentos: cada uma diferente custaria um modelo.
const UPSTAIRS_SHELF: u64 = 201;

impl Plan {
    pub(super) fn props_upstairs(&mut self) {
        self.board_room();
        self.finance_desks();
        self.computer_stock();
        self.dead_files();
        self.watch_desks();
        self.supply_shelves();
        self.maintenance_bench();
        self.backup_room();
        self.old_data_center()
    }

    /// A mesa da diretoria, com o cartão por assinar em cima.
    fn board_room(&mut self) {
        let layers = layers_of(Z_BOARD);
        self.bulk(v3(2.4, 0.76, 1.1), v3(36.0, 0.0, -24.4), Bulk::DarkTable, layers);
        self.chair(v3(36.0, 0.0, -25.5), 180.0, layers);
        self.shelf(v3(32.2, 0.0, -30.0), 0.0, 3.6, UPSTAIRS_SHELF, layers);
        self.plant(41.3, -17.0, 1.3, layers)
    }

    fn finance_desks(&mut self) {
        let layers = layers_of(Z_FINANCE);
        self.office_desk(v3(35.0, 0.0, -8.6), 0.0, layers);
        for x in [43.6_f32, 44.35] {
            self.cabinet(v3(x, 0.0, -8.05), 180.0, None, layers)
        }
    }

    /// O que sobrou de cada troca de máquinas.
    fn computer_stock(&mut self) {
        let layers = layers_of(Z_IT_STOCK);
        self.bulk(v3(1.8, 0.76, 0.7), v3(56.0, 0.0, -39.4), Bulk::Table, layers);
        for (x, turn) in [(55.4_f32, 184.0_f32), (55.95, 171.0), (56.5, 178.0)] {
            self.thing("computador", 0, placed_yaw(v3(x, 0.76, -39.4), turn), layers, Mesh::old_computer)
        }
        // A prateleira dos monitores e a tampa desta são de `evidence.rs`.
        self.bulk(v3(0.7, 0.6, 0.7), v3(53.6, 0.0, -38.9), Bulk::Crate, layers);
        // Luz de emergência nos dois lados da porta, que está aberta: quem passa na galeria, mesmo sem lanterna, vê o vão
        // e as marcas que saem dele.
        let inside = v3(59.94, 1.98, -38.3);
        self.case(v3(0.09, 0.18, 0.5), inside, PLASTIC_LIGHT, layers);
        self.case(v3(0.02, 0.11, 0.42), inside.sub(v3(0.05, 0.0, 0.0)), EMERGENCY, layers);
        self.light(inside.sub(v3(0.3, 0.05, 0.0)), v3(0.8, 0.92, 0.86), 3.5, 6.5, layers);
        let outside = v3(57.6, HEIGHT - 1.3, -41.3);
        self.emergency_lamp(outside, L_OPEN);
        for x in [-0.2_f32, 0.2] {
            self.case(v3(0.02, 1.3, 0.02), outside.add(v3(x, 0.65, 0.0)), IRON, L_OPEN)
        }
        self.light(outside.sub(v3(0.0, 0.3, 0.0)), v3(0.8, 0.92, 0.86), 6.0, 6.5, L_OPEN | layers)
    }

    /// Fileiras de caixas de papel, e a gaveta que emperrou.
    fn dead_files(&mut self) {
        let layers = layers_of(Z_DEAD_FILES);
        for x in [38.4_f32, 43.4] {
            self.shelf(v3(x, 0.0, -75.6), 90.0, 6.0, UPSTAIRS_SHELF, layers)
        }
        self.shelf(v3(34.0, 0.0, -80.6), 0.0, 5.0, UPSTAIRS_SHELF, layers);
        self.steel_drawer(ST_FILES, layers);
        self.cabinet(v3(53.62, 0.0, -74.25), -90.0, None, layers)
    }

    /// Os monitores das câmeras, apagados.
    fn watch_desks(&mut self) {
        let layers = layers_of(Z_WATCH_ROOM);
        self.bulk(v3(4.2, 0.76, 0.8), v3(58.0, 0.0, -80.4), Bulk::DarkTable, layers);
        for (i, x) in [56.7_f32, 58.0, 59.3].into_iter().enumerate() {
            self.thing("televisão", 1, placed_yaw(v3(x, 1.3, -80.75), 0.0), layers, Mesh::small_television);
            if i == 1 {
                self.chair(v3(x, 0.0, -79.5), 14.0, layers)
            }
        }
    }

    fn supply_shelves(&mut self) {
        let layers = layers_of(Z_SUPPLIES);
        self.shelf(v3(45.6, 0.0, -57.0), 0.0, 3.6, UPSTAIRS_SHELF, layers);
        self.shelf(v3(49.6, 0.0, -62.2), 0.0, 5.0, UPSTAIRS_SHELF, layers);
        self.steel_drawer(ST_SUPPLIES, layers);
        self.cabinet(v3(49.75, 0.0, -56.88), 180.0, None, layers);
        self.bulk(v3(0.8, 0.9, 0.8), v3(43.7, 0.0, -66.3), Bulk::Carton, layers)
    }

    fn maintenance_bench(&mut self) {
        let layers = layers_of(Z_MAINTENANCE);
        self.bulk(v3(2.6, 0.9, 0.7), v3(60.5, 0.0, -57.0), Bulk::Table, layers);
        self.shelf(v3(65.5, 0.0, -64.2), -90.0, 3.6, UPSTAIRS_SHELF, layers);
        self.bulk(v3(0.7, 0.6, 0.7), v3(62.6, 0.0, -57.1), Bulk::Crate, layers)
    }

    /// O arquivo de discos, e as caixas das fitas de antes dele.
    fn backup_room(&mut self) {
        let layers = layers_of(Z_BACKUPS);
        self.thing("discos", 0, DISC_BANK.place(), layers, Mesh::disc_bank);
        let size = DISC_BANK_SIZE;
        self.solids.push(Solid::turned(DISC_BANK.at, radians(DISC_BANK.yaw), v3(0.0, size.y * 0.5, 0.0), size, ON_WORLD));
        self.shelf(v3(60.42, 0.0, -53.4), 90.0, 4.0, UPSTAIRS_SHELF, layers);
        self.shelf(v3(65.58, 0.0, -47.6), -90.0, 4.0, UPSTAIRS_SHELF, layers)
    }

    /// A máquina velha, contra a parede do fundo, e os armários mortos em volta: dois a dois, com passagem entre eles.
    fn old_data_center(&mut self) {
        let layers = layers_of(Z_OLD_DATA_CENTER);
        self.thing("máquina velha", 0, MACHINE.place(), layers, Mesh::old_machine);
        let size = MACHINE_SIZE;
        self.solids.push(Solid::turned(MACHINE.at, radians(MACHINE.yaw), v3(0.0, size.y * 0.5, 0.0), size, ON_WORLD));
        for (x, z) in [(53.0, -55.95), (53.76, -55.95), (54.52, -55.95), (52.4, -47.2), (53.16, -47.2), (58.6, -52.6), (58.6, -53.36)] {
            let yaw = if x > 58.0 { -90.0 } else if z > -50.0 { 180.0 } else { 0.0 };
            self.thing("servidor", 0, placed_yaw(v3(x, 0.0, z), yaw), layers, Mesh::rack);
            self.solid(v3(x, 1.0, z), v3(0.75, 2.0, 0.75))
        }
    }

    /// O arquivo de uma gaveta emperrada de `STASHES`.
    fn steel_drawer(&mut self, stash: usize, layers: u32) {
        let stand = STASHES[stash].stand;
        self.cabinet(stand.at, stand.yaw, None, layers)
    }
}
