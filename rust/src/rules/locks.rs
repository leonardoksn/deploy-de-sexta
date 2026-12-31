//! As trancas: o que segura cada porta e o que, nos bolsos, a abre. Onde estão as portas é com o andar.

/// Uma chave.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Key {
    Storage,
    Pantry,
    /// A da escada de serviço.
    Service,
}

/// O nível de um crachá.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Level {
    /// O esquecido no balcão.
    One,
    /// A segunda via, que o ponto do RH imprime.
    Two,
}

/// O que segura uma porta.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bolt {
    Free,
    /// Só solta com a rede de volta.
    Electronic,
    /// Um leitor, que só acende com a energia de volta e pede este nível.
    Badge(Level),
    Key(Key),
    /// Barrada: só abre por um lado.
    Bar,
    /// Com um cano na maçaneta, por dentro: por fora, só o pé de cabra.
    Piped,
    /// Com um armário encostado: só quem está dentro o arrasta.
    Blocked,
}

/// O que se pega e vai para os bolsos, fora dos espaços da mochila.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Find {
    Card,
    StorageKey,
    PantryKey,
    ServiceKey,
    /// A planta de papel do andar.
    Plan,
    /// A bolsa de ombro: cabe mais na mochila.
    Bag,
    /// O crachá esquecido: vem com a leitura dele.
    FirstBadge,
    /// De USB para USB-C: liga um pendrive no celular.
    Adapter,
    /// O primeiro pendrive.
    Drive,
}

pub const FINDS: [Find; 9] = [
    Find::Card,
    Find::StorageKey,
    Find::PantryKey,
    Find::ServiceKey,
    Find::Plan,
    Find::Bag,
    Find::FirstBadge,
    Find::Adapter,
    Find::Drive,
];

impl Find {
    pub fn name(self) -> &'static str {
        match self {
            Find::Card => "segunda via do crachá",
            Find::StorageKey => "chave do depósito",
            Find::PantryKey => "chave da despensa",
            Find::ServiceKey => "chave da escada de serviço",
            Find::Plan => "mapa",
            Find::Bag => "bolsa de ombro",
            Find::FirstBadge => "crachá esquecido",
            Find::Adapter => "adaptador de USB para USB-C",
            Find::Drive => "pendrive",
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
            Bolt::Key(Key::Service) => self.has(Find::ServiceKey),
            Bolt::Badge(Level::One) => self.has(Find::FirstBadge) || self.has(Find::Card),
            Bolt::Badge(Level::Two) => self.has(Find::Card),
            Bolt::Electronic | Bolt::Bar | Bolt::Piped | Bolt::Blocked => false,
        }
    }
}
