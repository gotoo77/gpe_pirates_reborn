//! Local CPU costs only; GPU presentation and human play are separate checks.
use gotoo_pixel_engine::Framebuffer;
use gpe_pirates_reborn::{
    app::{App, Controls},
    draw,
    economy::Economy,
    navigation::{Command, HEIGHT, Simulation, WIDTH},
    traffic::Traffic,
};
use std::{hint::black_box, time::Instant};

fn main() {
    let mut sim = Simulation::default();
    let started = Instant::now();
    for tick in 0..100_000 {
        sim.tick(black_box(Command {
            rudder: if tick % 127 < 60 { 1 } else { -1 },
            raise: tick % 200 == 0,
            lower: tick % 391 == 390,
        }));
    }
    println!(
        "tick CPU: {:.3} us (100000 ticks)",
        started.elapsed().as_secs_f64() * 1_000_000.0 / 100_000.0
    );
    black_box(sim);
    let mut app = App::default();
    for (width, height) in [(WIDTH, HEIGHT), (1280, 720), (1920, 1080), (2560, 1440)] {
        let mut fb = Framebuffer::new(width, height);
        let cold = Instant::now();
        draw::scene(&mut fb, &app);
        println!(
            "first draw CPU: {:.3} ms ({width}x{height}, includes lazy art on first size)",
            cold.elapsed().as_secs_f64() * 1000.0
        );
        let started = Instant::now();
        for frame in 0..1000 {
            app.sim.ticks = frame;
            draw::scene(black_box(&mut fb), black_box(&app));
        }
        println!(
            "draw CPU: {:.3} ms (1000 frames, {width}x{height})",
            started.elapsed().as_secs_f64() * 1000.0 / 1000.0
        );
    }

    let mut economy = Economy::default();
    let mut traffic = Traffic::new(&mut economy);
    let started = Instant::now();
    for _ in 0..100_000 {
        traffic.tick(black_box(&mut economy));
    }
    println!(
        "traffic + economy CPU: {:.3} us per tick (100000 ticks, 3 NPC ships)",
        started.elapsed().as_secs_f64() * 1_000_000.0 / 100_000.0
    );
    black_box((traffic, economy));

    let living = App::with_living_world();
    let mut hd = Framebuffer::new(1920, 1080);
    draw::scene(&mut hd, &living);
    let started = Instant::now();
    for _ in 0..200 {
        draw::scene(black_box(&mut hd), black_box(&living));
    }
    println!(
        "living world draw CPU: {:.3} ms (200 frames, 1920x1080, 3 NPC ships)",
        started.elapsed().as_secs_f64() * 1000.0 / 200.0
    );

    let mut tavern = App::with_living_world();
    tavern.advance(
        std::time::Duration::ZERO,
        Controls {
            tavern: true,
            ..Controls::default()
        },
    );
    assert!(tavern.tavern_open);
    draw::scene(&mut hd, &tavern);
    let started = Instant::now();
    for _ in 0..200 {
        draw::scene(black_box(&mut hd), black_box(&tavern));
    }
    println!(
        "tavern draw CPU: {:.3} ms (200 frames, 1920x1080)",
        started.elapsed().as_secs_f64() * 1000.0 / 200.0
    );
}
