//! Os passos de quem joga que o resto do jogo escuta: o que as criaturas, o monstro e as cenas esperam para mudar.
//! Quem dá o passo chama `Office::mark`; quem escuta pergunta `has`, `since` ou, para reagir uma vez só, `is_new`.

use crate::prelude::*;

/// Na ordem em que costumam acontecer. São salvos por esta ordem: um novo entra no fim.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Marco {
    /// Pegou o pé de cabra.
    Crowbar,
    /// Pegou a ordem de serviço, na manutenção.
    ServiceOrder,
    /// A energia voltou.
    Power,
    /// Pegou o cartão, na diretoria.
    BoardCard,
    /// Pegou a escala, no financeiro.
    Roster,
    /// Imprimiu o crachá 2.
    SecondBadge,
    /// O leitor da saída aceitou o crachá, e a trava voltou sozinha.
    ExitHeld,
    /// Copiou o primeiro pedaço da chave na máquina velha, o segundo e o terceiro.
    FirstPiece,
    SecondPiece,
    ThirdPiece,
    /// Tirou o pendrive copiado: a armadilha.
    FirstDrive,
    /// Arrancou o terceiro cabo: ele morreu.
    Defeated,
}

pub const MARCOS: [Marco; 12] = [
    Marco::Crowbar,
    Marco::ServiceOrder,
    Marco::Power,
    Marco::BoardCard,
    Marco::Roster,
    Marco::SecondBadge,
    Marco::ExitHeld,
    Marco::FirstPiece,
    Marco::SecondPiece,
    Marco::ThirdPiece,
    Marco::FirstDrive,
    Marco::Defeated,
];

/// Quando cada um aconteceu, em segundos de noite.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Marcos {
    at: [Option<f32>; MARCOS.len()],
    /// Os deste passo, e os que valem no próximo: todos os que escutam os veem uma vez, qualquer que seja a ordem.
    new: [bool; MARCOS.len()],
    next: [bool; MARCOS.len()],
}

impl Marcos {
    pub fn has(&self, marco: Marco) -> bool {
        self.at[marco as usize].is_some()
    }

    /// Verdadeiro durante um passo inteiro do jogo, o seguinte a ele acontecer. Não se repete ao abrir um salvamento.
    pub fn is_new(&self, marco: Marco) -> bool {
        self.new[marco as usize]
    }

    pub(crate) fn turn(&mut self) {
        self.new = std::mem::take(&mut self.next)
    }

    pub(crate) fn saved(&self) -> Vec<Option<f32>> {
        self.at.to_vec()
    }

    pub(crate) fn restored(saved: &[Option<f32>]) -> Marcos {
        let at = std::array::from_fn(|i| saved.get(i).copied().flatten());
        Marcos { at, ..Marcos::default() }
    }
}

impl Office {
    /// Quem joga deu este passo. O segundo não conta.
    pub fn mark(&mut self, marco: Marco) {
        if !self.marcos.has(marco) {
            self.marcos.at[marco as usize] = Some(self.elapsed);
            self.marcos.next[marco as usize] = true
        }
    }

    /// Há quantos segundos foi, se já foi.
    pub fn since(&self, marco: Marco) -> Option<f32> {
        self.marcos.at[marco as usize].map(|at| self.elapsed - at)
    }
}
