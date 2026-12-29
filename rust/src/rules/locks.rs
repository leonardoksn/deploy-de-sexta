//! As trancas: o que segura cada porta e o que, nos bolsos, a abre. Onde estão as portas é com o andar.

/// Uma chave.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Key {
    Storage,
    Pantry,
    /// A chave solta de antes: a primeira sala de vidro.
    Offices,
}

/// O que segura uma porta.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bolt {
    Free,
    /// Só solta com a rede de volta.
    Electronic,
    Key(Key),
    /// Barrada: só abre por um lado.
    Bar,
}

/// O que se pega e vai para os bolsos, fora dos espaços da mochila.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Find {
    Card,
    StorageKey,
    PantryKey,
    OfficeKey,
    /// A planta de papel do andar.
    Plan,
    /// A bolsa de ombro: cabe mais na mochila.
    Bag,
}

pub const FINDS: [Find; 6] = [Find::Card, Find::StorageKey, Find::PantryKey, Find::OfficeKey, Find::Plan, Find::Bag];
/// Os primeiros de `FINDS`, que abrem portas. São salvos juntos: a lista não pode crescer sem perder os
/// salvamentos de antes, e o que vier depois deles tem o próprio campo.
pub const DOOR_FINDS: usize = 4;

impl Find {
    pub fn name(self) -> &'static str {
        match self {
            Find::Card => "segunda via do crachá",
            Find::StorageKey => "chave do depósito",
            Find::PantryKey => "chave da despensa",
            Find::OfficeKey => "chave",
            Find::Plan => "mapa",
            Find::Bag => "bolsa de ombro",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Pockets {
    pub finds: [bool; FINDS.len()],
}

impl Pockets {
    pub fn has(&self, find: Find) -> bool {
        self.finds[find as usize]
    }

    pub fn take(&mut self, find: Find) {
        self.finds[find as usize] = true
    }

    /// Se o que se leva abre a tranca, do lado que não abre sozinho.
    pub fn opens(&self, bolt: Bolt) -> bool {
        match bolt {
            Bolt::Free => true,
            Bolt::Key(Key::Storage) => self.has(Find::StorageKey),
            Bolt::Key(Key::Pantry) => self.has(Find::PantryKey),
            Bolt::Key(Key::Offices) => self.has(Find::OfficeKey),
            Bolt::Electronic | Bolt::Bar => false,
        }
    }
}
