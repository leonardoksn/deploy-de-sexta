//! A noite, como fatos: religar a rede, religar a energia, refazer o crachá e sair.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Goal {
    Network,
    Power,
    /// A segunda via do crachá de quem joga.
    Badge,
    /// A saída aceitou o crachá e não abriu: é a máquina velha que a segura.
    Machine,
    Exit,
    Done,
}

#[derive(Clone, Copy, Default)]
pub struct Mission {
    /// A caixa da arma. Ninguém a abre nesta fase: a arma volta na fase 2.
    pub case_open: bool,
    pub villain_fell: bool,
    /// Do outro lado da porta.
    pub won: bool,
}

/// True only the first time.
fn note(fact: &mut bool) -> bool {
    !std::mem::replace(fact, true)
}

impl Goal {
    /// O que o andar pede agora, na ordem em que as portas se abrem.
    pub fn of(network: bool, power: bool, badge: bool, held: bool, won: bool) -> Goal {
        match (won, network, power, badge, held) {
            (true, ..) => Goal::Done,
            (_, false, ..) => Goal::Network,
            (_, _, false, ..) => Goal::Power,
            (_, _, _, false, _) => Goal::Badge,
            (.., true) => Goal::Machine,
            _ => Goal::Exit,
        }
    }
}

impl Mission {
    // Each returns true only the first time.
    pub fn open_case(&mut self) -> bool {
        note(&mut self.case_open)
    }

    pub fn fell_villain(&mut self) -> bool {
        self.case_open && note(&mut self.villain_fell)
    }

    pub fn win(&mut self) -> bool {
        note(&mut self.won)
    }
}
