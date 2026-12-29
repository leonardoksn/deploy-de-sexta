//! Os golpes que ele tem.

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum BlowKind {
    /// De perto e de frente.
    #[default]
    Claw,
    /// De 4 a 7 m, em linha reta.
    Charge,
    /// De perto, para quem está do lado ou atrás.
    Sweep,
    /// A tira do manto, de longe.
    Shard,
}
