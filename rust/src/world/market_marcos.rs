//! Os passos de quem joga no mercado que o resto do jogo escuta, no mesmo molde dos marcos do escritório. Quem dá o
//! passo chama `Office::mark_market`; quem escuta pergunta `has`, `since_market` ou, para reagir uma vez só, `is_new`.

use crate::prelude::*;

/// Na ordem em que costumam acontecer. São salvos por esta ordem: um novo entra no fim.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MarketMarco {
    /// Leu os cartões de ponto da padaria.
    TimeCards,
    /// Pegou a chave Preparos, no armário do cartão sem saída.
    PrepKey,
    /// Pôs os caixas e as grades no gerador: a grade do restaurante sobe.
    Lanes,
    /// Leu, no caixa central, o canhoto do chaveiro.
    FiscalNote,
    /// Pegou a haste, na padaria.
    Rod,
    /// Pegou a chave do fiscal, no chaveiro.
    FiscalKey,
    /// A guia do pedido saiu: o primeiro trinco corre.
    Order,
    /// Arrebentou a corrente da porta do controle.
    Shortcut,
    /// Pegou a chave Frio, no monitoramento.
    ColdKey,
    /// Pegou o molho do gerente, na câmara de carnes.
    ManagerKeys,
    /// Devolveu a luz às câmaras, depois do molho.
    ColdAgain,
    /// Pegou o crachá do gerente, na câmara de congelados.
    Badge,
    /// Saiu da câmara pela porta de emergência, que fica aberta.
    FreezerExit,
    /// Autorizou o próprio pedido, na gerência: o segundo trinco corre.
    Authorized,
    /// Liberou o acesso, no recebimento: o terceiro trinco corre.
    Released,
    /// Leu o segundo pendrive: a trava do portão das docas se solta.
    SecondDrive,
    /// Passou pelo portão das docas: fim do ato.
    Docks,
}

pub const MARKET_MARCOS: [MarketMarco; 17] = [
    MarketMarco::TimeCards,
    MarketMarco::PrepKey,
    MarketMarco::Lanes,
    MarketMarco::FiscalNote,
    MarketMarco::Rod,
    MarketMarco::FiscalKey,
    MarketMarco::Order,
    MarketMarco::Shortcut,
    MarketMarco::ColdKey,
    MarketMarco::ManagerKeys,
    MarketMarco::ColdAgain,
    MarketMarco::Badge,
    MarketMarco::FreezerExit,
    MarketMarco::Authorized,
    MarketMarco::Released,
    MarketMarco::SecondDrive,
    MarketMarco::Docks,
];

/// Quando cada um aconteceu, em segundos de noite.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct MarketMarcos {
    at: [Option<f32>; MARKET_MARCOS.len()],
    /// Os deste passo, e os que valem no próximo: todos os que escutam os veem uma vez, qualquer que seja a ordem.
    new: [bool; MARKET_MARCOS.len()],
    next: [bool; MARKET_MARCOS.len()],
}

impl MarketMarcos {
    pub fn has(&self, marco: MarketMarco) -> bool {
        self.at[marco as usize].is_some()
    }

    /// Verdadeiro durante um passo inteiro do jogo, o seguinte a ele acontecer. Não se repete ao abrir um salvamento.
    pub fn is_new(&self, marco: MarketMarco) -> bool {
        self.new[marco as usize]
    }

    pub(crate) fn turn(&mut self) {
        self.new = std::mem::take(&mut self.next)
    }

    pub(crate) fn saved(&self) -> Vec<Option<f32>> {
        self.at.to_vec()
    }

    pub(crate) fn restored(saved: &[Option<f32>]) -> MarketMarcos {
        let at = std::array::from_fn(|i| saved.get(i).copied().flatten());
        MarketMarcos { at, ..MarketMarcos::default() }
    }
}

impl Office {
    /// Quem joga deu este passo. O segundo não conta.
    pub fn mark_market(&mut self, marco: MarketMarco) {
        if !self.quest.marcos.has(marco) {
            self.quest.marcos.at[marco as usize] = Some(self.elapsed);
            self.quest.marcos.next[marco as usize] = true
        }
    }

    /// Há quantos segundos foi, se já foi.
    pub fn since_market(&self, marco: MarketMarco) -> Option<f32> {
        self.quest.marcos.at[marco as usize].map(|at| self.elapsed - at)
    }
}
