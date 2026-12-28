//! The night, as facts. Three sabotages open the gun case, and nobody leaves the building while
//! The villain stands.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Goal {
    Sabotage,
    /// The case is open: the gun, and then the villain.
    Fight,
    /// In the pocket of the body.
    Badge,
    Exit,
    Done,
}

#[derive(Clone, Copy, Default)]
pub struct Mission {
    /// The gun case.
    pub case_open: bool,
    pub villain_fell: bool,
    pub has_badge: bool,
    /// Out of the door.
    pub won: bool,
}

/// True only the first time.
fn note(fact: &mut bool) -> bool {
    !std::mem::replace(fact, true)
}

impl Mission {
    pub fn step(&self) -> Goal {
        if self.won {
            Goal::Done
        } else if self.has_badge {
            Goal::Exit
        } else if self.villain_fell {
            Goal::Badge
        } else if self.case_open {
            Goal::Fight
        } else {
            Goal::Sabotage
        }
    }

    // Each returns true only the first time.
    pub fn open_case(&mut self) -> bool {
        note(&mut self.case_open)
    }

    pub fn fell_villain(&mut self) -> bool {
        self.case_open && note(&mut self.villain_fell)
    }

    pub fn take_badge(&mut self) -> bool {
        self.villain_fell && note(&mut self.has_badge)
    }

    pub fn win(&mut self) -> bool {
        self.has_badge && note(&mut self.won)
    }
}
