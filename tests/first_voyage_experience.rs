use gpe_pirates_reborn::{
    app::{App, Controls, Lore},
    draw,
    navigation::{HEIGHT, PORTS, SCALE, SEA_SITES, WIDTH},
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

fn dock_at(app: &mut App, port: usize) {
    app.sim.position = [
        PORTS[port].position[0] * SCALE,
        PORTS[port].position[1] * SCALE,
    ];
    app.sim.ports_inside = [false; 3];
    app.sim.sails = true;
    app.advance(ms(20), Controls::default());
    assert!(app.docked_port() == Some(port) || app.sim.arrival == Some(port));
}

#[test]
fn intro_briefing_waits_for_confirmation_and_reset_skips_it() {
    let mut app = App::new_game();
    assert!(app.intro);
    app.advance(
        ms(100),
        Controls {
            rudder: 1,
            ..Controls::default()
        },
    );
    assert!(app.intro);
    assert_eq!(app.sim.ticks, 0);
    app.advance(
        Duration::ZERO,
        Controls {
            market: true,
            ..Controls::default()
        },
    );
    assert!(!app.intro);
    assert!(app.market_port.is_none());
    assert_eq!(app.sim.ticks, 0);
    app.advance(
        Duration::ZERO,
        Controls {
            reset: true,
            ..Controls::default()
        },
    );
    assert!(!app.intro);
    assert!(!App::default().intro);
}

#[test]
fn journal_collects_notions_from_real_actions_and_freezes_the_world() {
    let mut app = App::default();
    assert!(app.lore_known(Lore::Cabotage));
    assert!(!app.lore_known(Lore::Exclusif));
    assert!(!app.lore_known(Lore::Fret));

    open_market(&mut app);
    assert!(app.lore_known(Lore::Exclusif));
    assert_eq!(
        app.notice.as_ref().map(|n| n.text.as_str()),
        Some("EXCLUSIF COLONIAL")
    );
    app.advance(
        Duration::ZERO,
        Controls {
            market: true,
            ..Controls::default()
        },
    );
    assert!(app.lore_known(Lore::Fret));
    assert_eq!(
        app.notice.as_ref().map(|n| n.text.as_str()),
        Some("FRET ET ARRIMAGE")
    );
    close_market(&mut app);

    app.advance(
        Duration::ZERO,
        Controls {
            journal: true,
            ..Controls::default()
        },
    );
    assert!(app.journal_open);
    let sim_before = app.sim.clone();
    let notice_before = app.notice.clone();
    app.advance(ms(1000), Controls::default());
    assert_eq!(app.sim, sim_before);
    assert_eq!(app.notice, notice_before);

    app.advance(
        Duration::ZERO,
        Controls {
            journal: true,
            ..Controls::default()
        },
    );
    assert!(!app.journal_open);
    assert_eq!(
        app.known_lore(),
        vec![Lore::Cabotage, Lore::Fret, Lore::Exclusif]
    );

    dock_at(&mut app, 1);
    assert!(app.lore_known(Lore::Amer));
    dock_at(&mut app, 2);
    assert!(app.lore_known(Lore::Flibustier));

    app.sim.position = [
        SEA_SITES[0].position[0] * SCALE,
        SEA_SITES[0].position[1] * SCALE,
    ];
    app.sim.ports_inside = [false; 3];
    app.advance(ms(20), Controls::default());
    assert!(app.site_discovered(0));
    assert!(app.lore_known(Lore::ChassePartie));

    app.advance(
        Duration::ZERO,
        Controls {
            reset: true,
            ..Controls::default()
        },
    );
    assert_eq!(app.known_lore(), vec![Lore::Cabotage]);
    assert!(!app.site_discovered(0));
    assert!(!app.site_discovered(1));
    assert!(app.notice.is_none());
    assert!(!app.journal_open);
}

#[test]
fn fast_quantity_steps_by_five_and_clamps_to_cargo_capacity() {
    let mut app = App::default();
    open_market(&mut app);
    assert_eq!(app.market_quantity, 1);
    app.advance(
        Duration::ZERO,
        Controls {
            market_quantity: 1,
            market_fast: true,
            ..Controls::default()
        },
    );
    assert_eq!(app.market_quantity, 6);
    for _ in 0..10 {
        app.advance(
            Duration::ZERO,
            Controls {
                market_quantity: 1,
                market_fast: true,
                ..Controls::default()
            },
        );
    }
    assert_eq!(app.market_quantity, 30);
    app.advance(
        Duration::ZERO,
        Controls {
            market_quantity: -1,
            market_fast: true,
            ..Controls::default()
        },
    );
    assert_eq!(app.market_quantity, 25);
    for _ in 0..10 {
        app.advance(
            Duration::ZERO,
            Controls {
                market_quantity: -1,
                market_fast: true,
                ..Controls::default()
            },
        );
    }
    assert_eq!(app.market_quantity, 1);
}

#[test]
fn sea_discovery_is_read_only_for_economy_and_expires() {
    let mut app = App::default();
    let before = app.economy.clone();
    app.sim.position = [
        SEA_SITES[1].position[0] * SCALE,
        SEA_SITES[1].position[1] * SCALE,
    ];
    app.sim.ports_inside = [false; 3];
    app.advance(ms(20), Controls::default());
    assert!(app.site_discovered(1));
    assert!(app.lore_known(Lore::LettreDeMarque));
    assert_eq!(
        app.notice.as_ref().map(|n| n.title),
        Some("DECOUVERTE EN MER")
    );
    assert_eq!(app.economy.cash(), before.cash());
    assert_eq!(app.economy.cargo(), before.cargo());
    for port in 0..3 {
        for good in 0..3 {
            assert_eq!(app.economy.stock(port, good), before.stock(port, good));
        }
    }
    app.advance(ms(6000), Controls::default());
    assert!(app.notice.is_none());
    app.advance(ms(20), Controls::default());
    assert!(app.notice.is_none());
}

#[test]
fn completed_voyage_announces_itself_and_stays_free() {
    let mut app = App::default();
    open_market(&mut app);
    app.advance(
        Duration::ZERO,
        Controls {
            market: true,
            ..Controls::default()
        },
    );
    close_market(&mut app);
    dock_at(&mut app, 1);
    open_market(&mut app);
    app.advance(
        Duration::ZERO,
        Controls {
            market_side: true,
            ..Controls::default()
        },
    );
    app.advance(
        Duration::ZERO,
        Controls {
            market: true,
            ..Controls::default()
        },
    );
    assert!(matches!(
        app.first_voyage(),
        gpe_pirates_reborn::app::FirstVoyage::Complete {
            origin: 0,
            destination: 1,
            good: 0,
            sold: 1,
        }
    ));
    assert_eq!(
        app.notice.as_ref().map(|n| n.title),
        Some("PREMIER VOYAGE ACCOMPLI")
    );
    close_market(&mut app);
    assert!(!app.paused);
    assert!(!app.intro);
}

#[test]
fn first_voyage_completes_through_the_real_brise_phare_route() {
    let mut app = App::default();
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
    close_market(&mut app);
    for line in include_str!("fixtures/brise-phare.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
    {
        let fields: Vec<i32> = line
            .split_whitespace()
            .map(|v| v.parse().unwrap())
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
    assert_eq!(app.docked_port(), Some(1));
    assert!(app.lore_known(Lore::Amer));
    assert!(app.lore_known(Lore::Fret));
    assert!(app.lore_known(Lore::Exclusif));
    open_market(&mut app);
    app.advance(
        Duration::ZERO,
        Controls {
            market_side: true,
            ..Controls::default()
        },
    );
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
    assert!(matches!(
        app.first_voyage(),
        gpe_pirates_reborn::app::FirstVoyage::Complete {
            origin: 0,
            destination: 1,
            good: 0,
            sold: 8,
        }
    ));
    close_market(&mut app);
    assert_eq!(
        app.notice.as_ref().map(|n| n.title),
        Some("PREMIER VOYAGE ACCOMPLI")
    );
}

#[test]
fn market_shows_the_realised_gain_and_resets_cost_basis() {
    let mut app = App::default();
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
    let buy_total = app.market_quote().unwrap().total();
    app.advance(
        Duration::ZERO,
        Controls {
            market: true,
            ..Controls::default()
        },
    );
    close_market(&mut app);
    dock_at(&mut app, 1);
    open_market(&mut app);
    app.advance(
        Duration::ZERO,
        Controls {
            market_side: true,
            ..Controls::default()
        },
    );
    for _ in 0..7 {
        app.advance(
            Duration::ZERO,
            Controls {
                market_quantity: 1,
                ..Controls::default()
            },
        );
    }
    let sell_total = app.market_quote().unwrap().total();
    let gain = sell_total as i64 - buy_total as i64;
    assert!(gain > 0);
    assert_eq!(app.market_gain(), Some(gain));
    app.advance(
        Duration::ZERO,
        Controls {
            market: true,
            ..Controls::default()
        },
    );
    assert_eq!(
        app.market_feedback,
        format!("VENTE 8 SUCRE : {sell_total} OR (+{gain} OR)")
    );
    assert_eq!(app.market_gain(), None);
    assert_eq!(app.economy.cargo(), [0, 0, 0]);
}

#[test]
fn intro_journal_notice_and_market_render_distinct_read_only_views() {
    use gotoo_pixel_engine::Framebuffer;

    let mut fb = Framebuffer::new(WIDTH, HEIGHT);
    let mut app = App::new_game();
    let sim = app.sim.clone();
    draw::scene(&mut fb, &app);
    assert_eq!(app.sim, sim);
    let intro = fb.clone();

    app.advance(
        Duration::ZERO,
        Controls {
            market: true,
            ..Controls::default()
        },
    );
    draw::scene(&mut fb, &app);
    let docked = fb.clone();
    assert!(docked != intro);

    app.advance(
        Duration::ZERO,
        Controls {
            journal: true,
            ..Controls::default()
        },
    );
    draw::scene(&mut fb, &app);
    let journal = fb.clone();
    assert!(journal != docked);
    app.advance(
        Duration::ZERO,
        Controls {
            journal: true,
            ..Controls::default()
        },
    );
    app.advance(ms(20), Controls::default());
    open_market(&mut app);
    draw::scene(&mut fb, &app);
    let market = fb.clone();
    assert!(market != journal);
    assert!(market != docked);
}
