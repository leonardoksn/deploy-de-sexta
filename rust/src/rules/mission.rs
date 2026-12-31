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
    /// Do outro lado da porta.
    pub won: bool,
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
    /// True only the first time.
    pub fn win(&mut self) -> bool {
        !std::mem::replace(&mut self.won, true)
    }
}
