use gpe_pirates_reborn::{
    app::{App, Controls},
    contract::ContractPhase,
    interface::{
        CHART_BACK, CHART_BUTTON, INTRO_START, JOURNAL_BACK, JOURNAL_BUTTON, MARKET_BACK,
        MARKET_BUTTON, MARKET_CONFIRM, MARKET_MINUS, MARKET_PLUS, MARKET_PLUS5, MARKET_SELL_TAB,
        PORT_CLOSE, PORT_MARKET, PORT_PANEL, TAVERN_BACK, TAVERN_BUTTON, TAVERN_PRIMARY,
        TAVERN_SECONDARY, market_good_rect, tavern_speaker_rect,
    },
    navigation::{PORTS, SCALE},
    tavern::MARA,
};
use std::time::Duration;

fn center(rect: gotoo_pixel_engine::Rect) -> (i32, i32) {
    (
        rect.x + rect.width as i32 / 2,
        rect.y + rect.height as i32 / 2,
    )
}

fn down(position: (i32, i32), touch: bool) -> Controls {
    Controls {
        pointer: Some(position),
        pointer_down: true,
        pointer_held: true,
        pointer_touch: touch,
        ..Controls::default()
    }
}

fn held(position: (i32, i32), touch: bool) -> Controls {
    Controls {
        pointer: Some(position),
        pointer_held: true,
        pointer_touch: touch,
        ..Controls::default()
    }
}

fn up(position: (i32, i32), touch: bool) -> Controls {
    Controls {
        pointer: Some(position),
        pointer_up: true,
        pointer_touch: touch,
        ..Controls::default()
    }
}

fn click(app: &mut App, position: (i32, i32)) {
    click_with(app, position, false);
}

fn click_with(app: &mut App, position: (i32, i32), touch: bool) {
    app.step(Duration::ZERO, down(position, touch));
    app.step(Duration::ZERO, up(position, touch));
}

fn idle(app: &mut App, position: Option<(i32, i32)>) {
    app.step(
        Duration::ZERO,
        Controls {
            pointer: position,
            ..Controls::default()
        },
    );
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
                Duration::from_millis(20),
                Controls {
                    rudder: fields[1] as i8,
                    raise: repeat == 0 && fields[2] == 1,
                    lower: repeat == 0 && fields[3] == 1,
                    ..Controls::default()
                },
            );
        }
    }
}

#[test]
fn menu_briefing_and_pause_are_clickable() {
    let mut app = App::with_main_menu();
    assert!(app.menu.mode() == gpe_pirates_reborn::menu::MenuMode::Main);
    // Main menu JOUER (first GPE button).
    click(&mut app, (284, 368));
    assert!(!app.menu_active());
    assert!(app.intro);
    // Briefing button.
    click(&mut app, center(INTRO_START));
    assert!(!app.intro);
    // HUD pause opens the GPE pause menu; REPRENDRE resumes.
    click(
        &mut app,
        center(gpe_pirates_reborn::interface::PAUSE_BUTTON),
    );
    assert!(app.menu_active());
    assert_eq!(app.menu.mode(), gpe_pirates_reborn::menu::MenuMode::Pause);
    click(&mut app, (467, 226));
    assert!(!app.menu_active());
}

#[test]
fn hud_targets_are_active_at_quay_and_disabled_at_sea() {
    let mut app = App::with_living_world();
    // At sea: market/tavern disabled, chart still opens.
    app.sim.position = [600 * SCALE, 600 * SCALE];
    app.sim.ports_inside = [false; 3];
    app.sim.sails = true;
    click(&mut app, center(MARKET_BUTTON));
    assert!(app.market_port.is_none());
    click(&mut app, center(TAVERN_BUTTON));
    assert!(!app.tavern_open);
    assert_eq!(app.pointer_hovered, None);

    click(&mut app, center(CHART_BUTTON));
    assert!(app.chart_open);
    click(&mut app, center(CHART_BACK));
    assert!(!app.chart_open);
    click(&mut app, center(JOURNAL_BUTTON));
    assert!(app.journal_open);
    click(&mut app, center(JOURNAL_BACK));
    assert!(!app.journal_open);

    // At quay: market opens, back button closes.
    app.sim.position = [320 * SCALE, 280 * SCALE];
    app.sim.ports_inside = [true, false, false];
    app.sim.sails = false;
    click(&mut app, center(MARKET_BUTTON));
    assert_eq!(app.market_port, Some(0));
    click(&mut app, center(MARKET_BACK));
    assert!(app.market_port.is_none());
}

#[test]
fn market_pointer_selects_good_side_and_fast_quantity_and_trades_once() {
    let mut app = App::with_living_world();
    click(&mut app, center(MARKET_BUTTON));
    assert_eq!(app.market_port, Some(0));
    assert_eq!(app.market_good, 0);
    assert_eq!(app.market_quantity, 1);
    // Good selection by card.
    click(&mut app, center(market_good_rect(1)));
    assert_eq!(app.market_good, 1);
    assert_eq!(
        app.market_feedback, "",
        "selection changes do not execute a trade"
    );
    // Quantity: +5 then -1 gives 5, and does not trade yet.
    click(&mut app, center(MARKET_PLUS5));
    assert_eq!(app.market_quantity, 6);
    click(&mut app, center(MARKET_MINUS));
    assert_eq!(app.market_quantity, 5);
    click(&mut app, center(MARKET_PLUS));
    assert_eq!(app.market_quantity, 6);
    click(&mut app, center(MARKET_SELL_TAB));
    assert!(app.market_side == gpe_pirates_reborn::economy::Side::Sell);
    let cargo = app.economy.cargo();
    assert_eq!(cargo, [0, 0, 0]);
    // Selling empty cargo is refused, never mutating the economy.
    let snapshot = app.economy.clone();
    click(&mut app, center(MARKET_CONFIRM));
    assert_eq!(app.economy, snapshot);
    // Switch back to buying and buy 6 BOIS.
    click(
        &mut app,
        center(gpe_pirates_reborn::interface::MARKET_BUY_TAB),
    );
    let cash = app.economy.cash();
    click(&mut app, center(MARKET_CONFIRM));
    assert_eq!(app.economy.cargo(), [0, 6, 0]);
    assert!(app.economy.cash() < cash);
    let after = app.economy.clone();
    // Extra idle frames and held-down frames never repeat the transaction.
    idle(&mut app, Some(center(MARKET_CONFIRM)));
    app.step(Duration::ZERO, held(center(MARKET_CONFIRM), false));
    app.step(Duration::ZERO, held(center(MARKET_CONFIRM), false));
    assert_eq!(app.economy, after);
}

#[test]
fn pointer_release_outside_and_cancel_never_activate() {
    let mut app = App::with_living_world();
    click(&mut app, center(MARKET_BUTTON));
    let snapshot = app.economy.clone();
    let target = center(MARKET_CONFIRM);
    app.step(Duration::ZERO, down(target, false));
    app.step(Duration::ZERO, up((930, 500), false));
    assert_eq!(app.economy, snapshot);
    app.step(Duration::ZERO, down(target, false));
    app.step(
        Duration::ZERO,
        Controls {
            pointer: Some(target),
            pointer_cancel: true,
            pointer_up: true,
            ..Controls::default()
        },
    );
    app.step(Duration::ZERO, up(target, false));
    assert_eq!(app.economy, snapshot);
    assert_eq!(app.economy.cargo(), [0, 0, 0]);
}

#[test]
fn touch_tap_uses_the_same_controls_and_activation_as_mouse() {
    let mut app = App::with_living_world();
    // Touch tap opens the market through the HUD.
    click_with(&mut app, center(MARKET_BUTTON), true);
    assert_eq!(app.market_port, Some(0));
    let cash = app.economy.cash();
    // Touch tap on the sugar card selects it.
    click_with(&mut app, center(market_good_rect(0)), true);
    assert_eq!(app.market_good, 0);
    // Touch tap on confirm buys exactly one unit.
    click_with(&mut app, center(MARKET_CONFIRM), true);
    assert_eq!(app.economy.cargo(), [1, 0, 0]);
    assert!(app.economy.cash() < cash);
    let after = app.economy.clone();
    // A cancelled touch never buys.
    app.step(Duration::ZERO, down(center(MARKET_CONFIRM), true));
    app.step(
        Duration::ZERO,
        Controls {
            pointer: Some(center(MARKET_CONFIRM)),
            pointer_cancel: true,
            pointer_up: true,
            pointer_touch: true,
            ..Controls::default()
        },
    );
    assert_eq!(app.economy, after);
}

#[test]
fn tavern_pointer_cycles_speakers_and_requires_confirmation_for_abandon() {
    let mut app = App::with_living_world();
    click(&mut app, center(TAVERN_BUTTON));
    assert!(app.tavern_open);
    // Click each speaker tab.
    for index in 0..4 {
        click(&mut app, center(tavern_speaker_rect(index)));
        assert_eq!(app.tavern_character, index);
    }
    click(&mut app, center(tavern_speaker_rect(MARA)));
    assert_eq!(app.tavern_character, MARA);
    // Accept the contract; cash and hold stay untouched.
    let cash = app.economy.cash();
    let cargo = app.economy.cargo();
    click(&mut app, center(TAVERN_PRIMARY));
    assert!(app.contract.active.is_some());
    assert_eq!(app.economy.cash(), cash);
    assert_eq!(app.economy.cargo(), cargo);
    // Clicking primary again does not deliver anything (no cargo).
    let snapshot = app.economy.clone();
    click(&mut app, center(TAVERN_PRIMARY));
    assert_eq!(app.economy, snapshot);
    // Abandon is armed by the first click and confirmed by the second.
    assert!(app.contract.active.is_some());
    click(&mut app, center(TAVERN_SECONDARY));
    assert!(app.contract.active.is_some());
    assert!(app.abandon_armed());
    click(&mut app, center(TAVERN_SECONDARY));
    assert!(app.contract.active.is_none());
    assert_eq!(app.contract.last.unwrap().phase, ContractPhase::Abandoned);
    // Close with the visible button.
    click(&mut app, center(TAVERN_BACK));
    assert!(!app.tavern_open);
}

#[test]
fn contract_delivery_by_pointer_is_paid_at_most_once() {
    let mut app = App::with_living_world();
    click(&mut app, center(TAVERN_BUTTON));
    click(&mut app, center(tavern_speaker_rect(MARA)));
    click(&mut app, center(TAVERN_PRIMARY));
    assert!(app.contract.active.is_some());
    click(&mut app, center(TAVERN_BACK));
    assert!(!app.tavern_open);

    click(&mut app, center(MARKET_BUTTON));
    for _ in 0..7 {
        click(&mut app, center(MARKET_PLUS));
    }
    assert_eq!(app.market_quantity, 8);
    click(&mut app, center(MARKET_CONFIRM));
    assert_eq!(app.economy.cargo(), [8, 0, 0]);
    click(&mut app, center(MARKET_BACK));
    assert!(app.market_port.is_none());
    idle(&mut app, None);

    sail_brise_to_phare(&mut app);
    assert_eq!(app.docked_port(), Some(1));
    click(&mut app, center(TAVERN_BUTTON));
    assert!(app.tavern_open);
    click(&mut app, center(tavern_speaker_rect(MARA)));
    let cash = app.economy.cash();
    let stock = app.economy.stock(1, 0).unwrap();
    click(&mut app, center(TAVERN_PRIMARY));
    assert_eq!(app.economy.cash(), cash + 120);
    assert_eq!(app.economy.cargo(), [0, 0, 0]);
    assert_eq!(app.economy.stock(1, 0), Some(stock + 8));
    assert!(app.contract.active.is_none());
    assert_eq!(app.contract.last.unwrap().phase, ContractPhase::Delivered);
    let after = app.economy.clone();
    idle(&mut app, Some(center(TAVERN_PRIMARY)));
    app.step(Duration::ZERO, held(center(TAVERN_PRIMARY), false));
    assert_eq!(app.economy, after, "no double reward");
    assert_eq!(app.docked_port(), Some(1));
}

#[test]
fn port_panel_is_anchored_closable_and_restored_after_leaving_port() {
    let mut app = App::with_living_world();
    assert_eq!(app.docked_port(), Some(0));
    assert!(!app.port_panel_hidden);
    // Panel actions are clickable.
    click(&mut app, center(PORT_MARKET));
    assert_eq!(app.market_port, Some(0));
    click(&mut app, center(MARKET_BACK));
    click(&mut app, center(PORT_CLOSE));
    assert!(app.port_panel_hidden);
    // Closing the panel does not close the HUD market action.
    click(&mut app, center(MARKET_BUTTON));
    assert_eq!(app.market_port, Some(0));
    click(&mut app, center(MARKET_BACK));
    // Leaving the port restores the panel for the next arrival.
    app.sim.sails = true;
    idle(&mut app, None);
    assert!(!app.port_panel_hidden);
    assert!(PORT_PANEL.x + PORT_PANEL.width as i32 <= 320);
    assert_eq!(PORTS[0].position, [320, 280]);
}

#[test]
fn tavern_and_modals_freeze_world_and_ignore_world_targets() {
    let mut app = App::with_living_world();
    click(&mut app, center(TAVERN_BUTTON));
    assert!(app.tavern_open);
    let traffic = app.traffic.clone();
    let sim = app.sim.clone();
    // Clicking where the HUD pause/market targets were must not leak through.
    click(
        &mut app,
        center(gpe_pirates_reborn::interface::PAUSE_BUTTON),
    );
    click(&mut app, center(MARKET_BUTTON));
    app.step(Duration::from_millis(500), Controls::default());
    assert!(app.tavern_open);
    assert!(!app.menu_active());
    assert!(app.market_port.is_none());
    assert_eq!(app.traffic, traffic);
    assert_eq!(app.sim, sim);
}

#[test]
fn menu_options_display_sliders_and_control_remapping_are_pointer_driven() {
    use gotoo_pixel_engine::{ControlBinding, Key};
    use gpe_pirates_reborn::{
        controls::{KEYBOARD_SLOT, STEER_LEFT},
        display::RenderResolution,
        interface::TouchMode,
        menu::MenuPage,
    };

    let mut app = App::with_main_menu();
    // Main -> Options -> Display.
    click(&mut app, (284, 410));
    assert_eq!(app.menu.page(), MenuPage::Options);
    click(&mut app, (480, 268));
    assert_eq!(app.menu.page(), MenuPage::Display);
    // Select 1440p with the pointer.
    click(&mut app, (480, 300));
    assert_eq!(app.display, RenderResolution::Hd1440);
    // Cycle the on-screen controls option with the pointer.
    assert_eq!(app.touch_mode, TouchMode::Auto);
    click(&mut app, (480, 342));
    assert_eq!(app.touch_mode, TouchMode::Visible);
    click(&mut app, (480, 342));
    assert_eq!(app.touch_mode, TouchMode::Hidden);
    click(&mut app, (480, 342));
    assert_eq!(app.touch_mode, TouchMode::Auto);
    // Back to Options, then Audio.
    click(&mut app, (480, 384));
    assert_eq!(app.menu.page(), MenuPage::Options);
    click(&mut app, (480, 226));
    assert_eq!(app.menu.page(), MenuPage::Audio);
    let before = app.audio.master;
    // Drag the first slider (master volume) right, then left, then release.
    app.step(Duration::ZERO, down((760, 184), false));
    let right = app.audio.master;
    assert!(
        right > before,
        "slider press changed master from {before} to {right}"
    );
    app.step(Duration::ZERO, held((560, 184), false));
    let left = app.audio.master;
    assert!(
        left < right,
        "slider drag changed master from {right} to {left}"
    );
    app.step(Duration::ZERO, up((560, 184), false));
    assert!(left < before);
    // Back to Options -> Controls.
    click(&mut app, (480, 394));
    assert_eq!(app.menu.page(), MenuPage::Options);
    click(&mut app, (480, 310));
    assert_eq!(app.menu.page(), MenuPage::Controls);
    // Open the first action (STEER_LEFT), choose keyboard, then send a real key.
    click(&mut app, (480, 108));
    assert_eq!(app.menu.page(), MenuPage::Rebind(0));
    click(&mut app, (480, 246));
    assert_eq!(app.menu.page(), MenuPage::Capture(0, KEYBOARD_SLOT));
    app.advance_menu(Controls {
        captured_binding: Some(ControlBinding::Key(Key::W)),
        ..Controls::default()
    });
    assert_eq!(
        app.controls.binding(0, KEYBOARD_SLOT),
        Some(ControlBinding::Key(Key::W))
    );
    assert_ne!(STEER_LEFT.as_str(), "");
}

#[test]
fn virtual_helm_turns_once_per_press_and_never_stays_held() {
    let mut app = App::with_living_world();
    let start = app.sim.heading;
    app.advance(
        Duration::from_millis(20),
        Controls {
            virtual_turn: 1,
            ..Controls::default()
        },
    );
    assert_eq!(app.sim.heading, (start + 1) % 16);
    let after_press = app.sim.heading;
    for _ in 0..12 {
        app.advance(Duration::from_millis(20), Controls::default());
    }
    assert_eq!(
        app.sim.heading, after_press,
        "a virtual press must not keep turning"
    );
    app.advance(
        Duration::from_millis(20),
        Controls {
            virtual_turn: -1,
            ..Controls::default()
        },
    );
    assert_eq!(app.sim.heading, start);
    assert!(!app.sim.sails);
    app.advance(
        Duration::from_millis(20),
        Controls {
            virtual_raise: true,
            ..Controls::default()
        },
    );
    assert!(app.sim.sails);
    app.advance(
        Duration::from_millis(20),
        Controls {
            virtual_lower: true,
            ..Controls::default()
        },
    );
    assert!(!app.sim.sails);
}
