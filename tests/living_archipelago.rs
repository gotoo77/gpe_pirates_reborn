use gpe_pirates_reborn::{
    app::{App, Controls, FirstVoyage},
    contract::{ContractPhase, DeliveryError},
    tavern::MARA,
    traffic::{NpcState, SPECIALTY, TrafficEventKind},
};
use std::time::Duration;

fn ms(value: u64) -> Duration {
    Duration::from_millis(value)
}

fn open_market(app: &mut App) {
    app.advance(
        Duration::ZERO,
        Controls {
            market: true,
            ..Controls::default()
        },
    );
    assert!(app.market_port.is_some());
}

fn close_market(app: &mut App) {
    app.advance(
        Duration::ZERO,
        Controls {
            market_close: true,
            ..Controls::default()
        },
    );
    assert!(app.market_port.is_none());
    app.advance(ms(20), Controls::default());
}

fn select_mara(app: &mut App) {
    app.advance(
        Duration::ZERO,
        Controls {
            tavern: true,
            ..Controls::default()
        },
    );
    assert!(app.tavern_open);
    for _ in 0..MARA {
        app.advance(
            Duration::ZERO,
            Controls {
                tavern_turn: 1,
                ..Controls::default()
            },
        );
    }
    assert_eq!(app.tavern_character, MARA);
}

fn close_tavern(app: &mut App) {
    app.advance(
        Duration::ZERO,
        Controls {
            pause: true,
            ..Controls::default()
        },
    );
    assert!(!app.tavern_open);
    app.advance(ms(20), Controls::default());
}

#[test]
fn standard_new_game_is_alive_while_default_fixture_stays_quiet() {
    let quiet = App::default();
    assert!(!quiet.world_alive);
    assert!(quiet.traffic.ships.is_empty());
    assert_eq!(quiet.economy.stock(1, 1), Some(32));

    let new_game = App::new_game();
    assert!(new_game.world_alive);
    assert!(new_game.intro);
    assert_eq!(new_game.traffic.ships.len(), 3);
    assert_eq!(new_game.economy.stock(1, 1), Some(28));
    assert_eq!(new_game.economy.stock(2, 2), Some(28));

    let menu = App::with_main_menu();
    assert!(menu.world_alive);
    assert_eq!(menu.traffic.ships.len(), 3);
    assert!(menu.menu_active());
    for port in 0..3 {
        for good in 0..3 {
            let stock = new_game.economy.stock(port, good).unwrap();
            assert!(stock <= 40);
        }
    }
}

#[test]
fn traffic_moves_deterministically_and_suspends_in_every_modal() {
    let mut app = App::with_living_world();
    assert_eq!(app.traffic.ships.len(), 3);
    let before = app.traffic.ships[0].position;
    app.advance(ms(100), Controls::default());
    assert_ne!(app.traffic.ships[0].position, before);
    assert!(app.traffic.ships[0].sails);

    // Pause menu path.
    app.step(
        ms(20),
        Controls {
            pause: true,
            ..Controls::default()
        },
    );
    assert!(app.menu_active());
    let frozen = app.traffic.clone();
    let ticks = app.sim.ticks;
    app.step(ms(1000), Controls::default());
    assert_eq!(app.traffic, frozen);
    assert_eq!(app.sim.ticks, ticks);
    app.advance_menu(Controls {
        market: true,
        ..Controls::default()
    });
    app.step(ms(20), Controls::default());
    assert!(!app.menu_active());

    // Chart, journal, market and tavern all own input and freeze traffic.
    for control in [
        Controls {
            chart: true,
            ..Controls::default()
        },
        Controls {
            journal: true,
            ..Controls::default()
        },
        Controls {
            market: true,
            ..Controls::default()
        },
        Controls {
            tavern: true,
            ..Controls::default()
        },
    ] {
        app.advance(Duration::ZERO, control);
        let frozen = app.traffic.clone();
        let ticks = app.sim.ticks;
        app.advance(ms(1000), Controls::default());
        assert_eq!(app.traffic, frozen);
        assert_eq!(app.sim.ticks, ticks);
        app.advance(
            Duration::ZERO,
            Controls {
                market_close: true,
                ..Controls::default()
            },
        );
        app.advance(
            Duration::ZERO,
            Controls {
                pause: true,
                ..Controls::default()
            },
        );
        app.advance(
            Duration::ZERO,
            Controls {
                market_close: true,
                ..Controls::default()
            },
        );
        app.advance(ms(20), Controls::default());
    }
}

#[test]
fn npc_delivery_changes_stock_price_and_records_a_rumour() {
    let mut app = App::with_living_world();
    let initial_wood = app.economy.stock(0, 1).unwrap();
    let initial_tools = app.economy.stock(0, 2).unwrap();
    let initial_quote = app
        .economy
        .quote(0, 1, gpe_pirates_reborn::economy::Side::Buy, 4)
        .unwrap()
        .total();
    let cash = app.economy.cash();
    let cargo = app.economy.cargo();
    for _ in 0..100 {
        app.advance(ms(100), Controls::default());
    }
    assert!(app.economy.stock(0, 1).unwrap() > initial_wood);
    assert!(app.economy.stock(0, 2).unwrap() > initial_tools);
    let new_quote = app
        .economy
        .quote(0, 1, gpe_pirates_reborn::economy::Side::Buy, 4)
        .unwrap()
        .total();
    assert!(new_quote < initial_quote, "more wood lowers the buy price");
    assert_eq!(app.economy.cash(), cash);
    assert_eq!(app.economy.cargo(), cargo);
    let delivery = app
        .traffic
        .events
        .iter()
        .find(|event| {
            event.kind == TrafficEventKind::Delivery && event.port == 0 && event.good == 1
        })
        .expect("recorded wood delivery");
    assert_eq!(delivery.quantity, 4);
    assert!(delivery.text.contains("livre 4 BOIS à PORT-BRISE"));
    assert!(app.traffic.events.len() <= gpe_pirates_reborn::traffic::MAX_EVENTS);
    assert!(app
        .traffic
        .ships
        .iter()
        .all(|ship| ship.sails || matches!(ship.state, NpcState::Docked | NpcState::Delivering)));
}

fn sail_brise_to_phare(app: &mut App) {
    for line in include_str!("fixtures/brise-phare.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
    {
        let fields: Vec<i32> = line
            .split_whitespace()
            .map(|value| value.parse().unwrap())
            .collect();
        for repeat in 0..fields[0] {
            app.advance(
                ms(20),
                Controls {
                    rudder: fields[1] as i8,
                    raise: repeat == 0 && fields[2] == 1,
                    lower: repeat == 0 && fields[3] == 1,
                    ..Controls::default()
                },
            );
            assert!(!app.sim.blocked);
        }
    }
}

#[test]
fn full_contract_loop_accept_buy_travel_deliver_and_get_paid() {
    let mut app = App::with_living_world();
    assert_eq!(app.docked_port(), Some(0));
    select_mara(&mut app);
    let cash_before = app.economy.cash();
    let cargo_before = app.economy.cargo();
    app.advance(
        Duration::ZERO,
        Controls {
            market: true,
            ..Controls::default()
        },
    );
    let active = app.contract.active.expect("accepted contract");
    assert_eq!(active.offer.destination, 1);
    assert_eq!(active.offer.good, 0);
    assert_eq!(active.offer.quantity, 8);
    assert_eq!(active.offer.reward, 120);
    assert_eq!(app.economy.cash(), cash_before, "accept costs nothing");
    assert_eq!(app.economy.cargo(), cargo_before, "accept creates nothing");
    close_tavern(&mut app);

    assert!(app.contract.deliver(&mut app.economy, 0, 0) == Err(DeliveryError::WrongPort));
    open_market(&mut app);
    for _ in 0..7 {
        app.advance(
            Duration::ZERO,
            Controls {
                market_quantity: 1,
                ..Controls::default()
            },
        );
    }
    app.advance(
        Duration::ZERO,
        Controls {
            market: true,
            ..Controls::default()
        },
    );
    assert_eq!(app.economy.cargo(), [8, 0, 0]);
    assert!(matches!(app.first_voyage(), FirstVoyage::Carrying { .. }));
    close_market(&mut app);
    let traffic_before = app.traffic.ships[1].position;

    sail_brise_to_phare(&mut app);
    assert_eq!(app.docked_port(), Some(1));
    assert_ne!(
        app.traffic.ships[1].position, traffic_before,
        "NPCs move autonomously while the player travels"
    );
    assert_eq!(app.economy.cargo(), [8, 0, 0]);

    let phare_sugar = app.economy.stock(1, 0).unwrap();
    let cash_before_delivery = app.economy.cash();
    select_mara(&mut app);
    let mara_before = app.tavern_status.clone();
    assert!(mara_before.is_empty());
    app.advance(
        Duration::ZERO,
        Controls {
            market: true,
            ..Controls::default()
        },
    );
    assert_eq!(app.economy.cash(), cash_before_delivery + 120);
    assert_eq!(app.economy.cargo(), [0, 0, 0]);
    assert_eq!(app.economy.stock(1, 0), Some(phare_sugar + 8));
    assert!(app.contract.active.is_none());
    assert_eq!(app.contract.last.unwrap().phase, ContractPhase::Delivered);
    assert_eq!(
        app.notice.as_ref().map(|notice| notice.title),
        Some("CONTRAT LIVRÉ")
    );
    assert!(app.tavern_status.contains("+120 OR"));

    let cash_after = app.economy.cash();
    // A second confirm cannot pay the delivered contract twice.
    app.advance(
        Duration::ZERO,
        Controls {
            market: true,
            ..Controls::default()
        },
    );
    assert!(
        app.contract.active.is_some(),
        "a fresh offer may be accepted"
    );
    assert_eq!(app.economy.cash(), cash_after);
    assert_eq!(app.economy.cargo(), [0, 0, 0]);
    close_tavern(&mut app);
    assert!(app.docked_port() == Some(1));
}

#[test]
fn contract_abandon_is_explicit_and_reset_restores_the_living_world() {
    let mut app = App::with_living_world();
    select_mara(&mut app);
    app.advance(
        Duration::ZERO,
        Controls {
            market: true,
            ..Controls::default()
        },
    );
    assert!(app.contract.active.is_some());
    app.advance(
        Duration::ZERO,
        Controls {
            market_side: true,
            ..Controls::default()
        },
    );
    assert!(app.contract.active.is_some(), "first tab only arms abandon");
    assert!(app.tavern_status.contains("Confirmez"));
    app.advance(
        Duration::ZERO,
        Controls {
            market_side: true,
            ..Controls::default()
        },
    );
    assert!(app.contract.active.is_none());
    assert_eq!(app.contract.last.unwrap().phase, ContractPhase::Abandoned);

    app.advance(
        Duration::ZERO,
        Controls {
            reset: true,
            ..Controls::default()
        },
    );
    assert!(!app.tavern_open);
    assert!(app.contract.active.is_none());
    assert!(app.contract.last.is_none());
    assert_eq!(app.economy.stock(1, 1), Some(28));
    assert_eq!(app.economy.stock(2, 2), Some(28));
    assert_eq!(app.economy.stock(0, 1), Some(8));
    assert_eq!(app.traffic.ships.len(), 3);
    assert_eq!(app.traffic.ships[0].good, SPECIALTY[1]);
}

#[test]
fn tavern_only_opens_at_a_quay_and_blocks_helm_inputs() {
    let mut app = App::with_living_world();
    app.sim.position = [600 * 1024, 600 * 1024];
    app.sim.ports_inside = [false; 3];
    app.sim.sails = true;
    app.advance(
        Duration::ZERO,
        Controls {
            tavern: true,
            ..Controls::default()
        },
    );
    assert!(!app.tavern_open);

    app.sim.position = [320 * 1024, 280 * 1024];
    app.sim.ports_inside = [true, false, false];
    app.sim.sails = false;
    app.advance(
        Duration::ZERO,
        Controls {
            tavern: true,
            ..Controls::default()
        },
    );
    assert!(app.tavern_open);
    let sim = app.sim.clone();
    app.advance(
        ms(100),
        Controls {
            raise: true,
            rudder: 0,
            ..Controls::default()
        },
    );
    assert_eq!(app.sim, sim);
    assert!(!app.sim.sails);
}
