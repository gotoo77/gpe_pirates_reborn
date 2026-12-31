//! Reproducible CPU framebuffer captures; PPM avoids a new dependency.
use gotoo_pixel_engine::{Framebuffer, Input, Pixel};
use gpe_pirates_reborn::{
    app::{App, Controls},
    draw,
    interface::TouchMode,
    menu::MenuPage,
    navigation::{HEIGHT, PORTS, SCALE, SEA_SITES, WIDTH},
};
use std::{
    fs,
    io::{self, Write},
    path::Path,
    time::Duration,
};

fn save(dir: &Path, name: &str, fb: &Framebuffer) -> io::Result<()> {
    let mut file = fs::File::create(dir.join(format!("{name}.ppm")))?;
    write!(file, "P6\n{} {}\n255\n", fb.width(), fb.height())?;
    let rgb: Vec<_> = fb
        .as_rgba8()
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| p[..3].iter().copied())
        .collect();
    file.write_all(&rgb)
}
fn main() -> io::Result<()> {
    let output = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/captures".into());
    let dir = Path::new(&output);
    fs::create_dir_all(dir)?;
    let mut app = App::default();
    let mut fb = Framebuffer::new(WIDTH, HEIGHT);
    draw::scene(&mut fb, &app);
    save(dir, "p11-start-960", &fb)?;
    app.advance(
        Duration::from_millis(20),
        Controls {
            raise: true,
            ..Controls::default()
        },
    );
    for _ in 0..70 {
        app.advance(Duration::from_millis(20), Controls::default());
    }
    draw::scene(&mut fb, &app);
    save(dir, "p11-sailing-960", &fb)?;
    app.chart_open = true;
    draw::scene(&mut fb, &app);
    save(dir, "p11-chart-960", &fb)?;
    app.chart_open = false;
    let mut wide = Framebuffer::new(1280, 720);
    draw::scene(&mut wide, &app);
    save(dir, "p11-sailing-1280", &wide)?;
    app.sim.position = [1593 * SCALE, 993 * SCALE];
    app.sim.heading = 15;
    draw::scene(&mut fb, &app);
    save(dir, "p11-edge-960", &fb)?;
    let mut atlas = Framebuffer::new(512, 100);
    atlas.clear(Pixel::rgb(12, 66, 89));
    for heading in 0..16 {
        draw::ship(&mut atlas, 16 + i32::from(heading) * 32, 26, heading, true);
        draw::ship(&mut atlas, 16 + i32::from(heading) * 32, 74, heading, false);
    }
    save(dir, "p11-ship-16-headings", &atlas)?;
    let mut market = App::default();
    let confirm = Controls {
        market: true,
        ..Controls::default()
    };
    market.advance(Duration::ZERO, confirm);
    draw::scene(&mut fb, &market);
    save(dir, "p2x2-market-empty", &fb)?;
    for _ in 0..7 {
        market.advance(
            Duration::ZERO,
            Controls {
                market_quantity: 1,
                ..Controls::default()
            },
        );
    }
    market.advance(Duration::ZERO, confirm);
    draw::scene(&mut fb, &market);
    save(dir, "p2x2-market-cargo", &fb)?;
    market.advance(
        Duration::ZERO,
        Controls {
            market_side: true,
            ..Controls::default()
        },
    );
    draw::scene(&mut fb, &market);
    save(dir, "p2x2-market-sell", &fb)?;

    // New first-voyage experience captures.
    let intro = App::new_game();
    draw::scene(&mut fb, &intro);
    save(dir, "p3-intro", &fb)?;

    let mut voyage = App::default();
    voyage.advance(Duration::ZERO, confirm);
    for _ in 0..7 {
        voyage.advance(
            Duration::ZERO,
            Controls {
                market_quantity: 1,
                ..Controls::default()
            },
        );
    }
    voyage.advance(Duration::ZERO, confirm);
    voyage.advance(
        Duration::ZERO,
        Controls {
            market_close: true,
            ..Controls::default()
        },
    );
    voyage.advance(Duration::from_millis(20), Controls::default());
    draw::scene(&mut fb, &voyage);
    save(dir, "p3-notice-fret", &fb)?;

    // Discover the drifting barrel on the way out of Port-Brise.
    voyage.sim.position = [
        SEA_SITES[0].position[0] * SCALE,
        SEA_SITES[0].position[1] * SCALE,
    ];
    voyage.sim.ports_inside = [false; 3];
    voyage.sim.sails = true;
    voyage.sim.ticks = 40;
    voyage.advance(Duration::from_millis(20), Controls::default());
    draw::scene(&mut fb, &voyage);
    save(dir, "p3-discovery-barrel", &fb)?;

    // Complete a real sale in Port-Phare, then capture the arrival and market.
    voyage.sim.position = [PORTS[1].position[0] * SCALE, PORTS[1].position[1] * SCALE];
    voyage.sim.ports_inside = [false; 3];
    voyage.sim.sails = true;
    voyage.advance(Duration::from_millis(20), Controls::default());
    assert_eq!(voyage.docked_port(), Some(1));
    voyage.advance(Duration::ZERO, confirm);
    voyage.advance(
        Duration::ZERO,
        Controls {
            market_side: true,
            ..Controls::default()
        },
    );
    for _ in 0..7 {
        voyage.advance(
            Duration::ZERO,
            Controls {
                market_quantity: 1,
                ..Controls::default()
            },
        );
    }
    draw::scene(&mut fb, &voyage);
    save(dir, "p3-market-phare-sell", &fb)?;
    voyage.advance(Duration::ZERO, confirm);
    voyage.advance(
        Duration::ZERO,
        Controls {
            market_close: true,
            ..Controls::default()
        },
    );
    voyage.advance(Duration::from_millis(20), Controls::default());
    draw::scene(&mut fb, &voyage);
    save(dir, "p3-voyage-complete", &fb)?;

    // Discover the wreck and display the captain's log.
    voyage.sim.position = [
        SEA_SITES[1].position[0] * SCALE,
        SEA_SITES[1].position[1] * SCALE,
    ];
    voyage.sim.ports_inside = [false; 3];
    voyage.sim.sails = true;
    voyage.advance(Duration::from_millis(20), Controls::default());
    voyage.journal_open = true;
    draw::scene(&mut fb, &voyage);
    save(dir, "p3-journal", &fb)?;
    voyage.journal_open = false;

    voyage.sim.position = [PORTS[2].position[0] * SCALE, PORTS[2].position[1] * SCALE];
    voyage.sim.ports_inside = [false; 3];
    voyage.advance(Duration::from_millis(20), Controls::default());
    voyage.journal_open = true;
    draw::scene(&mut fb, &voyage);
    save(dir, "p3-journal-complete", &fb)?;
    voyage.journal_open = false;

    voyage.chart_open = true;
    draw::scene(&mut fb, &voyage);
    save(dir, "p3-chart-discovered", &fb)?;
    voyage.chart_open = false;

    voyage.paused = true;
    draw::scene(&mut fb, &voyage);
    save(dir, "p3-pause", &fb)?;

    // GPE menus: main, options, audio, controls, rebinding and pause.
    let mut menu = App::with_main_menu();
    menu.render(&mut fb);
    save(dir, "go3-main-menu", &fb)?;

    menu.advance_menu(Controls::default());
    menu.advance_menu(Controls {
        lower: true,
        ..Controls::default()
    });
    menu.advance_menu(Controls {
        market: true,
        ..Controls::default()
    });
    assert_eq!(menu.menu.page(), MenuPage::Options);
    menu.render(&mut fb);
    save(dir, "go3-options", &fb)?;

    menu.advance_menu(Controls::default());
    menu.advance_menu(Controls {
        market: true,
        ..Controls::default()
    });
    assert_eq!(menu.menu.page(), MenuPage::Audio);
    menu.render(&mut fb);
    save(dir, "go3-audio", &fb)?;

    menu.advance_menu(Controls {
        pause: true,
        ..Controls::default()
    });
    menu.advance_menu(Controls::default());
    menu.advance_menu(Controls {
        lower: true,
        ..Controls::default()
    });
    menu.advance_menu(Controls {
        lower: true,
        ..Controls::default()
    });
    menu.advance_menu(Controls {
        market: true,
        ..Controls::default()
    });
    assert_eq!(menu.menu.page(), MenuPage::Controls);
    menu.render(&mut fb);
    save(dir, "go3-controls", &fb)?;

    menu.advance_menu(Controls::default());
    menu.advance_menu(Controls {
        market: true,
        ..Controls::default()
    });
    assert_eq!(menu.menu.page(), MenuPage::Rebind(0));
    menu.render(&mut fb);
    save(dir, "go3-rebind", &fb)?;

    menu.advance_menu(Controls::default());
    menu.advance_menu(Controls {
        market: true,
        ..Controls::default()
    });
    assert_eq!(menu.menu.page(), MenuPage::Capture(0, 0));
    menu.render(&mut fb);
    save(dir, "go3-capture", &fb)?;

    menu.advance_menu(Controls {
        captured_binding: Some(gotoo_pixel_engine::ControlBinding::Key(
            gotoo_pixel_engine::Key::Right,
        )),
        ..Controls::default()
    });
    assert_eq!(
        menu.menu.status(),
        "CONFLIT : BARRE À GAUCHE ET BARRE À DROITE PARTAGENT DÉJÀ CETTE COMMANDE"
    );
    menu.render(&mut fb);
    save(dir, "go3-capture-conflict", &fb)?;

    let mut paused = App::default();
    paused.open_pause_menu();
    paused.render(&mut fb);
    save(dir, "go3-pause-menu", &fb)?;

    let mut display_menu = App::with_main_menu();
    display_menu.advance_menu(Controls::default());
    display_menu.advance_menu(Controls {
        lower: true,
        ..Controls::default()
    });
    display_menu.advance_menu(Controls {
        market: true,
        ..Controls::default()
    });
    display_menu.advance_menu(Controls::default());
    display_menu.advance_menu(Controls {
        lower: true,
        ..Controls::default()
    });
    display_menu.advance_menu(Controls {
        market: true,
        ..Controls::default()
    });
    assert_eq!(display_menu.menu.page(), MenuPage::Display);
    display_menu.render(&mut fb);
    save(dir, "go3-display", &fb)?;
    let mut hd_pause = App::default();
    hd_pause.open_pause_menu();
    let mut hd_pause_fb = Framebuffer::new(1920, 1080);
    hd_pause.render(&mut hd_pause_fb);
    save(dir, "hd-pause-menu-1080", &hd_pause_fb)?;

    // HD captures: the same logical 960 x 540 layout drawn at native
    // 720p, 1080p and 1440p framebuffer sizes.
    let mut hd_app = App::default();
    for (label, width, height) in [
        ("hd-sea-720", 1280, 720),
        ("hd-sea-1080", 1920, 1080),
        ("hd-sea-1440", 2560, 1440),
    ] {
        let mut hd = Framebuffer::new(width, height);
        draw::scene(&mut hd, &hd_app);
        save(dir, label, &hd)?;
    }
    let mut hd = Framebuffer::new(1920, 1080);
    let hd_intro = App::new_game();
    draw::scene(&mut hd, &hd_intro);
    save(dir, "hd-briefing-1080", &hd)?;
    let mut hd_menu = App::with_main_menu();
    hd_menu.render(&mut hd);
    save(dir, "hd-main-menu-1080", &hd)?;
    draw::scene(&mut hd, &market);
    save(dir, "hd-market-1080", &hd)?;
    voyage.journal_open = true;
    draw::scene(&mut hd, &voyage);
    save(dir, "hd-journal-1080", &hd)?;
    voyage.journal_open = false;
    voyage.chart_open = true;
    draw::scene(&mut hd, &voyage);
    save(dir, "hd-chart-1080", &hd)?;
    hd_app.sim.sails = true;
    hd_app.sim.position = [600 * SCALE, 600 * SCALE];
    hd_app.sim.ports_inside = [false; 3];
    hd_app.sim.ticks = 40;
    draw::scene(&mut hd, &hd_app);
    save(dir, "hd-sailing-1080", &hd)?;
    for (name, port) in [("hd-port-phare-1080", 1), ("hd-port-anse-1080", 2)] {
        let mut app = App::default();
        app.sim.position = [
            PORTS[port].position[0] * SCALE,
            PORTS[port].position[1] * SCALE,
        ];
        app.sim.ports_inside = [false; 3];
        app.sim.ports_inside[port] = true;
        app.sim.sails = false;
        draw::scene(&mut hd, &app);
        save(dir, name, &hd)?;
    }
    // Living archipelago: traffic, tavern characters, contract and delivery.
    let mut living = App::with_living_world();
    living.render(&mut hd);
    save(dir, "go4-living-port-brise-1080", &hd)?;
    for _ in 0..100 {
        living.advance(Duration::from_millis(100), Controls::default());
    }
    living.sim.position = [600 * SCALE, 620 * SCALE];
    living.sim.ports_inside = [false; 3];
    living.sim.sails = true;
    living.render(&mut hd);
    save(dir, "go4-traffic-sea-1080", &hd)?;

    living.advance(
        Duration::ZERO,
        Controls {
            reset: true,
            ..Controls::default()
        },
    );
    for _ in 0..100 {
        living.advance(Duration::from_millis(100), Controls::default());
    }
    living.advance(
        Duration::ZERO,
        Controls {
            tavern: true,
            ..Controls::default()
        },
    );
    assert!(living.tavern_open);
    living.render(&mut hd);
    save(dir, "go4-tavern-basile-1080", &hd)?;
    living.advance(
        Duration::ZERO,
        Controls {
            tavern_turn: 1,
            ..Controls::default()
        },
    );
    living.render(&mut hd);
    save(dir, "go4-tavern-local-1080", &hd)?;
    living.advance(
        Duration::ZERO,
        Controls {
            tavern_turn: 1,
            ..Controls::default()
        },
    );
    living.render(&mut hd);
    save(dir, "go4-tavern-mara-offer-1080", &hd)?;
    living.advance(
        Duration::ZERO,
        Controls {
            market: true,
            ..Controls::default()
        },
    );
    living.render(&mut hd);
    save(dir, "go4-tavern-mara-active-1080", &hd)?;
    living.advance(
        Duration::ZERO,
        Controls {
            pause: true,
            ..Controls::default()
        },
    );
    living.advance(
        Duration::ZERO,
        Controls {
            market: true,
            ..Controls::default()
        },
    );
    for _ in 0..7 {
        living.advance(
            Duration::ZERO,
            Controls {
                market_quantity: 1,
                ..Controls::default()
            },
        );
    }
    living.advance(
        Duration::ZERO,
        Controls {
            market: true,
            ..Controls::default()
        },
    );
    living.advance(
        Duration::ZERO,
        Controls {
            market_close: true,
            ..Controls::default()
        },
    );
    living.advance(Duration::from_millis(20), Controls::default());
    for line in include_str!("../tests/fixtures/brise-phare.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
    {
        let fields: Vec<i32> = line
            .split_whitespace()
            .map(|value| value.parse().unwrap())
            .collect();
        for repeat in 0..fields[0] {
            living.advance(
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
    assert_eq!(living.docked_port(), Some(1));
    living.advance(
        Duration::ZERO,
        Controls {
            tavern: true,
            ..Controls::default()
        },
    );
    living.advance(
        Duration::ZERO,
        Controls {
            tavern_turn: 1,
            ..Controls::default()
        },
    );
    living.advance(
        Duration::ZERO,
        Controls {
            tavern_turn: 1,
            ..Controls::default()
        },
    );
    living.render(&mut hd);
    save(dir, "go4-tavern-delivery-1080", &hd)?;
    living.advance(
        Duration::ZERO,
        Controls {
            market: true,
            ..Controls::default()
        },
    );
    living.render(&mut hd);
    save(dir, "go4-tavern-delivered-1080", &hd)?;
    living.advance(
        Duration::ZERO,
        Controls {
            pause: true,
            ..Controls::default()
        },
    );
    living.render(&mut hd);
    save(dir, "go4-contract-delivered-1080", &hd)?;
    living.journal_open = true;
    living.render(&mut hd);
    save(dir, "go4-journal-contract-1080", &hd)?;
    // Pointer/touch helm overlay in landscape (GPE TouchControls visible).
    let mut touch = App::with_living_world();
    touch.touch_mode = TouchMode::Visible;
    let _ = touch.read_controls_for_size(&Input::default(), (1920, 1080));
    let mut touch_fb = Framebuffer::new(1920, 1080);
    touch.render(&mut touch_fb);
    save(dir, "hd-touch-1080", &touch_fb)?;
    println!("CPU captures: {}", dir.display());
    Ok(())
}
