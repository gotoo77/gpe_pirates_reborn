//! Tavern cast and deterministic, simulation-grounded dialogue.
use crate::{
    contract::ContractBook,
    economy::GOODS,
    navigation::PORTS,
    traffic::{Traffic, TrafficEvent},
};
use gotoo_pixel_engine::ImageRegion;

pub const CHARACTER_COUNT: usize = 4;
pub const BASILE: usize = 0;
pub const LOCAL: usize = 1;
pub const MARA: usize = 2;
pub const ELIAS: usize = 3;

/// Portraits atlas is 3 columns x 2 rows of 512 x 512 busts.
pub const PORTRAIT_SIZE: u32 = 512;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Speaker {
    pub name: &'static str,
    pub role: &'static str,
    pub portrait: usize,
}

pub fn portrait_cell(portrait: usize) -> ImageRegion {
    let column = (portrait % 3) as u32;
    let row = (portrait / 3) as u32;
    ImageRegion::new(
        column * PORTRAIT_SIZE,
        row * PORTRAIT_SIZE,
        PORTRAIT_SIZE,
        PORTRAIT_SIZE,
    )
}

pub fn speaker(port: usize, character: usize) -> Speaker {
    match character {
        BASILE => Speaker {
            name: "Basile",
            role: "Aubergiste",
            portrait: 3,
        },
        LOCAL => match port {
            0 => Speaker {
                name: "Aurélia",
                role: "Marchande de sucre",
                portrait: 0,
            },
            1 => Speaker {
                name: "Mathurin",
                role: "Charpentier",
                portrait: 1,
            },
            _ => Speaker {
                name: "Inès",
                role: "Maître de forge",
                portrait: 2,
            },
        },
        MARA => Speaker {
            name: "Mara",
            role: "Capitaine marchande",
            portrait: 4,
        },
        _ => Speaker {
            name: "Elias",
            role: "Marin cartographe",
            portrait: 5,
        },
    }
}

pub fn basile_line(port: usize, latest: Option<&TrafficEvent>) -> String {
    let opening = format!(
        "Bienvenue à la taverne de {}, capitaine. ",
        PORTS[port].name
    );
    match latest {
        Some(event) => format!(
            "{opening}Dernière nouvelle consignée au registre (jour {}) : {}",
            event.day, event.text
        ),
        None => format!("{opening}Le registre de veille est encore silencieux."),
    }
}

pub fn local_line(port: usize, stock: u8, buy: Option<u64>, sell: Option<u64>) -> String {
    let good = GOODS[port % GOODS.len()];
    let comment = if stock <= 8 {
        "La marchandise se raréfie."
    } else if stock >= 24 {
        "Le comptoir est bien approvisionné."
    } else {
        "Le stock tient bon."
    };
    format!(
        "Chez moi, le {good} est à {stock} unités : achat {} OR, vente {} OR l'unité. {comment}",
        buy.map_or_else(|| "--".to_owned(), |v| v.to_string()),
        sell.map_or_else(|| "--".to_owned(), |v| v.to_string())
    )
}

pub fn mara_line(contract: &ContractBook, port: usize, cargo: [u8; 3]) -> String {
    if let Some(active) = contract.active {
        let offer = active.offer;
        if offer.destination == port {
            let held = cargo[offer.good];
            if held >= offer.quantity {
                return format!(
                    "Vous avez {} {} à bord. Je vous remets la prime de {} OR contre la livraison à {}. C'est la récompense totale de la remise, en remplacement de la vente du lot.",
                    held, GOODS[offer.good], offer.reward, PORTS[port].name
                );
            }
            return format!(
                "Il vous manque {} {} pour honorer la livraison de {} à {}. Achetez-les au marché ou gardez-les pour plus tard.",
                offer.quantity - held,
                GOODS[offer.good],
                offer.quantity,
                PORTS[port].name
            );
        }
        return format!(
            "Votre contrat : livrer {} {} à {}. Prime fixe de {} OR. La marchandise reste dans votre cale jusqu'à la remise au port de destination.",
            offer.quantity, GOODS[offer.good], PORTS[offer.destination].name, offer.reward
        );
    }
    let offer = crate::contract::offer_for(port);
    let summary = offer.summary();
    let summary = summary.strip_suffix('.').unwrap_or(&summary);
    format!(
        "J'ai une commission pour un capitaine fiable : {summary}. Vous achetez le lot au marché ; l'acceptation ne coûte rien et ne crée aucune marchandise."
    )
}

pub fn elias_line(traffic: &Traffic, discovered_sites: usize, known_notions: usize) -> String {
    let mut line = match traffic.latest_event() {
        Some(event) => format!(
            "Au registre de veille (jour {}) : {}",
            event.day, event.text
        ),
        None => "Rien de neuf au registre de veille.".to_owned(),
    };
    if discovered_sites > 0 {
        line.push_str(&format!(
            " Vous avez consigné {discovered_sites} découverte(s) en mer."
        ));
    }
    line.push_str(&format!(" Votre journal compte {known_notions} notion(s)."));
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speakers_use_the_six_portrait_cells_in_a_three_by_two_grid() {
        let cells: Vec<_> = (0..6).map(portrait_cell).collect();
        assert_eq!(cells[0], ImageRegion::new(0, 0, 512, 512));
        assert_eq!(cells[2], ImageRegion::new(1024, 0, 512, 512));
        assert_eq!(cells[3], ImageRegion::new(0, 512, 512, 512));
        assert_eq!(cells[5], ImageRegion::new(1024, 512, 512, 512));
        assert_eq!(speaker(0, LOCAL).name, "Aurélia");
        assert_eq!(speaker(1, LOCAL).name, "Mathurin");
        assert_eq!(speaker(2, LOCAL).name, "Inès");
        assert_eq!(speaker(0, BASILE).portrait, 3);
        assert_eq!(speaker(0, MARA).portrait, 4);
        assert_eq!(speaker(0, ELIAS).portrait, 5);
    }

    #[test]
    fn basile_and_elias_report_only_recorded_events() {
        assert!(basile_line(0, None).contains("silencieux"));
        assert!(elias_line(&Traffic::default(), 0, 1).contains("Rien de neuf"));
        let event = TrafficEvent {
            day: 4,
            kind: crate::traffic::TrafficEventKind::Delivery,
            port: 3 % 3,
            good: 1,
            quantity: 4,
            ship: "Test",
            stock_after: 12,
            text: "Test livre 4 BOIS à PORT-BRISE (stock : 12).".to_owned(),
        };
        let line = basile_line(0, Some(&event));
        assert!(line.contains("jour 4"));
        assert!(line.contains("livre 4 BOIS"));
        let mut traffic = Traffic::default();
        traffic.events.push_back(event);
        let elias = elias_line(&traffic, 1, 3);
        assert!(elias.contains("jour 4"));
        assert!(elias.contains("1 découverte"));
        assert!(elias.contains("3 notion"));
    }

    #[test]
    fn local_and_mara_lines_follow_real_numbers_and_contract_state() {
        let line = local_line(0, 32, Some(6), Some(4));
        assert!(line.contains("32 unités"));
        assert!(line.contains("achat 6 OR"));
        assert!(line.contains("vente 4 OR"));
        assert!(local_line(0, 5, Some(20), Some(16)).contains("raréfie"));
        let mut book = ContractBook::default();
        assert!(mara_line(&book, 0, [0, 0, 0]).contains("commission"));
        book.accept(0);
        assert!(mara_line(&book, 0, [0, 0, 0]).contains("Votre contrat"));
        assert!(mara_line(&book, 1, [0, 0, 0]).contains("Il vous manque 8 SUCRE"));
        assert!(mara_line(&book, 1, [8, 0, 0]).contains("prime de 120 OR"));
        assert!(mara_line(&book, 1, [8, 0, 0]).contains("récompense totale"));
    }
}
