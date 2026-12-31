//! Optional delivery contracts: one active contract, fixed reward, atomic delivery.
use crate::{
    economy::{Economy, GOODS, TradeError},
    navigation::PORTS,
};

pub const CONTRACT_QUANTITY: u8 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContractOffer {
    pub origin: usize,
    pub destination: usize,
    pub good: usize,
    pub quantity: u8,
    /// Total reward for this delivery; it replaces the ordinary sale of the lot.
    pub reward: u64,
}

/// Deterministic offer tied to each port's specialty.
pub const fn offer_for(port: usize) -> ContractOffer {
    match port {
        0 => ContractOffer {
            origin: 0,
            destination: 1,
            good: 0,
            quantity: CONTRACT_QUANTITY,
            reward: 120,
        },
        1 => ContractOffer {
            origin: 1,
            destination: 2,
            good: 1,
            quantity: CONTRACT_QUANTITY,
            reward: 120,
        },
        _ => ContractOffer {
            origin: 2,
            destination: 0,
            good: 2,
            quantity: CONTRACT_QUANTITY,
            reward: 130,
        },
    }
}

impl ContractOffer {
    pub fn summary(&self) -> String {
        format!(
            "Livrer {} {} à {} - prime fixe de {} OR (récompense totale de la remise, en remplacement de la vente du lot).",
            self.quantity, GOODS[self.good], PORTS[self.destination].name, self.reward
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContractPhase {
    Accepted,
    Delivered,
    Abandoned,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contract {
    pub offer: ContractOffer,
    pub phase: ContractPhase,
    pub closed_day: Option<u64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContractBook {
    pub active: Option<Contract>,
    pub last: Option<Contract>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeliveryError {
    NoContract,
    WrongPort,
    NotEnoughCargo,
    PortFull,
    Port(TradeError),
}

impl DeliveryError {
    pub fn message(self) -> &'static str {
        match self {
            Self::NoContract => "AUCUN CONTRAT ACTIF",
            Self::WrongPort => "MAUVAIS PORT DE LIVRAISON",
            Self::NotEnoughCargo => "CARGAISON INSUFFISANTE POUR LE CONTRAT",
            Self::PortFull => {
                "PORT PLEIN POUR CETTE MARCHANDISE - LIVRAISON REFUSEE, CARGAISON CONSERVEE"
            }
            Self::Port(_) => "LIVRAISON IMPOSSIBLE",
        }
    }
}

impl ContractBook {
    pub fn accept(&mut self, port: usize) -> bool {
        if self.active.is_some() {
            return false;
        }
        self.active = Some(Contract {
            offer: offer_for(port),
            phase: ContractPhase::Accepted,
            closed_day: None,
        });
        true
    }

    pub fn abandon(&mut self, day: u64) -> bool {
        let Some(mut contract) = self.active.take() else {
            return false;
        };
        contract.phase = ContractPhase::Abandoned;
        contract.closed_day = Some(day);
        self.last = Some(contract);
        true
    }

    pub fn deliver(
        &mut self,
        economy: &mut Economy,
        port: usize,
        day: u64,
    ) -> Result<(u64, u8), DeliveryError> {
        let Some(contract) = self.active else {
            return Err(DeliveryError::NoContract);
        };
        if contract.phase != ContractPhase::Accepted {
            return Err(DeliveryError::NoContract);
        }
        if contract.offer.destination != port {
            return Err(DeliveryError::WrongPort);
        }
        match economy.deliver_contract(
            port,
            contract.offer.good,
            contract.offer.quantity,
            contract.offer.reward,
        ) {
            Ok(()) => {
                let mut delivered = contract;
                delivered.phase = ContractPhase::Delivered;
                delivered.closed_day = Some(day);
                self.active = None;
                self.last = Some(delivered);
                Ok((delivered.offer.reward, delivered.offer.quantity))
            }
            Err(TradeError::Cargo) => Err(DeliveryError::NotEnoughCargo),
            Err(TradeError::Stock) => Err(DeliveryError::PortFull),
            Err(error) => Err(DeliveryError::Port(error)),
        }
    }

    pub fn status_line(&self) -> String {
        if let Some(contract) = self.active {
            return format!(
                "Contrat en cours : {} {} → {} - prime {} OR",
                contract.offer.quantity,
                GOODS[contract.offer.good],
                PORTS[contract.offer.destination].name,
                contract.offer.reward
            );
        }
        match self.last {
            Some(Contract {
                phase: ContractPhase::Delivered,
                offer,
                ..
            }) => format!(
                "Dernier contrat livré : {} {} à {} (+{} OR)",
                offer.quantity, GOODS[offer.good], PORTS[offer.destination].name, offer.reward
            ),
            Some(Contract {
                phase: ContractPhase::Abandoned,
                ..
            }) => "Dernier contrat abandonné.".to_owned(),
            _ => "Aucun contrat - Mara vous attend à la taverne.".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::Side;

    fn buy_sugar(economy: &mut Economy, quantity: u8) {
        let quote = economy.quote(0, 0, Side::Buy, quantity).unwrap();
        economy.execute(quote).unwrap();
    }

    #[test]
    fn offers_are_deterministic_and_fit_the_hold() {
        for port in 0..3 {
            let offer = offer_for(port);
            assert_eq!(offer.origin, port);
            assert_ne!(offer.origin, offer.destination);
            assert_eq!(offer.quantity, CONTRACT_QUANTITY);
            assert!(offer.quantity <= 30);
            assert!(offer.summary().contains("récompense totale"));
        }
        assert_eq!(offer_for(0), offer_for(0));
        assert_eq!(offer_for(0).destination, 1);
    }

    #[test]
    fn only_one_contract_is_active_and_accept_takes_nothing() {
        let mut book = ContractBook::default();
        assert!(book.accept(0));
        assert!(!book.accept(1));
        assert_eq!(book.active.unwrap().offer, offer_for(0));
        assert!(book.status_line().contains("Contrat en cours"));
    }

    #[test]
    fn wrong_port_and_missing_cargo_refuse_without_mutation() {
        let mut economy = Economy::default();
        let mut book = ContractBook::default();
        book.accept(0);
        let snapshot = economy.clone();
        assert_eq!(
            book.deliver(&mut economy, 0, 0),
            Err(DeliveryError::WrongPort)
        );
        assert_eq!(economy, snapshot);
        assert_eq!(
            book.deliver(&mut economy, 1, 0),
            Err(DeliveryError::NotEnoughCargo)
        );
        assert_eq!(economy, snapshot);
        assert!(book.active.is_some());
        buy_sugar(&mut economy, 7);
        let partial = economy.clone();
        assert_eq!(
            book.deliver(&mut economy, 1, 0),
            Err(DeliveryError::NotEnoughCargo)
        );
        assert_eq!(economy, partial);
        assert!(book.active.is_some());
    }

    #[test]
    fn delivery_pays_once_and_clears_the_active_contract() {
        let mut economy = Economy::default();
        let mut book = ContractBook::default();
        book.accept(0);
        buy_sugar(&mut economy, 8);
        let cash = economy.cash();
        let stock = economy.stock(1, 0).unwrap();
        assert_eq!(book.deliver(&mut economy, 1, 3), Ok((120, 8)));
        assert_eq!(economy.cash(), cash + 120);
        assert_eq!(economy.cargo(), [0, 0, 0]);
        assert_eq!(economy.stock(1, 0), Some(stock + 8));
        assert!(book.active.is_none());
        let snapshot = economy.clone();
        assert_eq!(
            book.deliver(&mut economy, 1, 3),
            Err(DeliveryError::NoContract)
        );
        assert_eq!(economy, snapshot);
        assert!(book.status_line().contains("Dernier contrat livré"));
    }

    #[test]
    fn a_full_destination_refuses_delivery_and_keeps_cargo() {
        let mut economy = Economy::default();
        let mut book = ContractBook::default();
        book.accept(0);
        buy_sugar(&mut economy, 8);
        economy.npc_unload(1, 0, 28).unwrap();
        assert_eq!(economy.stock(1, 0), Some(40));
        let snapshot = economy.clone();
        assert_eq!(
            book.deliver(&mut economy, 1, 0),
            Err(DeliveryError::PortFull)
        );
        assert_eq!(economy, snapshot);
        assert_eq!(economy.cargo(), [8, 0, 0]);
        assert!(book.active.is_some());
    }

    #[test]
    fn abandon_closes_the_active_contract_and_allows_a_new_offer() {
        let mut book = ContractBook::default();
        book.accept(1);
        assert!(book.abandon(2));
        assert!(book.active.is_none());
        assert_eq!(book.last.unwrap().phase, ContractPhase::Abandoned);
        assert!(book.accept(0));
        assert!(book.status_line().contains("Contrat en cours"));
    }
}
