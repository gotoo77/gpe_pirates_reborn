use gotoo_pixel_engine::{Framebuffer, Pixel};
use gpe_pirates_reborn::{
    app::{App, Controls},
    draw::{scene, ship, ship_sprite_image},
    navigation::{HEIGHT, SCALE, SEA_HEIGHT, WIDTH, camera},
};
use std::time::Duration;

#[test]
fn oriented_ship_is_detailed_larger_than_physics_and_sails_change_silhouette() {
    let mut variants = Vec::new();
    for heading in 0..16 {
        let mut raised = Framebuffer::new(40, 40);
        raised.clear(Pixel::BLACK);
        let mut lowered = raised.clone();
        ship(&mut raised, 20, 20, heading, true);
        ship(&mut lowered, 20, 20, heading, false);
        assert!(raised != lowered);
        let mut count = 0;
        let mut beyond_physics = false;
        for y in 0..40 {
            for x in 0..40 {
                if raised.pixel(x, y) != Some(Pixel::BLACK) {
                    count += 1;
                    assert!((x - 20).abs() <= 16 && (y - 20).abs() <= 16);
                    beyond_physics |= (x - 20).abs() > 6 || (y - 20).abs() > 6;
                }
            }
        }
        assert!(count > 120 && beyond_physics);
        variants.push(raised);
    }
    for i in 0..16 {
        for j in 0..i {
            assert!(variants[i] != variants[j]);
        }
    }
}

#[test]
fn hud_stays_in_screen_space_and_pause_is_visible() {
    let mut app = App::default();
    let mut fb = Framebuffer::new(WIDTH, HEIGHT);
    scene(&mut fb, &app);
    let initial = fb.clone();
    app.advance(
        Duration::ZERO,
        Controls {
            pause: true,
            ..Controls::default()
        },
    );
    scene(&mut fb, &app);
    assert!(fb != initial);
    assert_eq!(fb.pixel(0, HEIGHT as i32 - 1), Some(Pixel::rgb(12, 30, 39)));
}

#[test]
fn whole_ship_remains_visible_at_every_world_corner_and_beneath_overlays() {
    let mut app = App::default();
    let mut fb = Framebuffer::new(WIDTH, HEIGHT);
    for pos in [[7, 7], [1593, 7], [7, 993], [1593, 993], [1500, 50]] {
        app.sim.position = pos.map(|v| v * SCALE);
        let cam = camera(app.sim.position);
        let x = ((app.sim.position[0] - cam[0] + SCALE / 2) / SCALE) as i32;
        let y = ((app.sim.position[1] - cam[1] + SCALE / 2) / SCALE) as i32;
        for heading in 0..16 {
            app.sim.heading = heading;
            scene(&mut fb, &app);
            let sprite = ship_sprite_image(heading, false, 36).expect("atlas ship sprite");
            let sw = sprite.width() as i32;
            let sh = sprite.height() as i32;
            let rgba = sprite.as_rgba8();
            let mut opaque = 0;
            for sy in 0..sh {
                for sx in 0..sw {
                    let index = ((sy * sw + sx) * 4) as usize;
                    let color = &rgba[index..index + 4];
                    if color[3] == 255 {
                        opaque += 1;
                        let px = x + sx - sw / 2;
                        let py = y + sy - sh / 2;
                        assert!((0..WIDTH as i32).contains(&px));
                        assert!((0..SEA_HEIGHT as i32).contains(&py));
                        assert_eq!(
                            fb.pixel(px, py),
                            Some(Pixel::rgb(color[0], color[1], color[2]))
                        );
                    }
                }
            }
            assert!(opaque > 100);
        }
    }
}

#[test]
fn atlas_ship_sprites_are_rotated_distinct_transparent_and_sails_change() {
    let mut seen = Vec::new();
    for heading in 0..16 {
        let high = ship_sprite_image(heading, true, 36).expect("high sails");
        let low = ship_sprite_image(heading, false, 36).expect("low sails");
        assert_ne!(high, low);
        assert_eq!(high.width(), high.height());
        assert_eq!(low.width(), low.height());
        assert_eq!(high.as_rgba8()[3], 0);
        let opaque = high
            .as_rgba8()
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] > 200)
            .count();
        assert!(opaque > 100);
        seen.push(high.clone());
    }
    for i in 0..16 {
        for j in 0..i {
            assert_ne!(seen[i], seen[j]);
        }
    }
}

#[test]
fn visual_animation_and_chart_never_mutate_simulation() {
    let mut app = App::default();
    let before = app.sim.clone();
    let mut fb = Framebuffer::new(WIDTH, HEIGHT);
    scene(&mut fb, &app);
    assert_eq!(before, app.sim);
    let initial = fb.clone();
    app.sim.ticks = 20;
    scene(&mut fb, &app);
    assert!(fb != initial);
    app.chart_open = true;
    let state = app.sim.clone();
    scene(&mut fb, &app);
    assert_eq!(app.sim, state);
}

#[test]
fn chart_ship_is_not_hidden_by_return_help_at_world_edges() {
    let mut app = App::default();
    app.chart_open = true;
    let mut fb = Framebuffer::new(WIDTH, HEIGHT);
    let map_h = (HEIGHT - gpe_pirates_reborn::navigation::HUD_HEIGHT - 56).min(560) as i32;
    let map_w = map_h * 8 / 5;
    let ox = (WIDTH as i32 - map_w) / 2;
    for [wx, wy] in [[7, 7], [1593, 993], [100, 975]] {
        app.sim.position = [wx * SCALE, wy * SCALE];
        let x = ox + (wx * i64::from(map_w) / 1600) as i32;
        let y = 38 + (wy * i64::from(map_h) / 1000) as i32;
        for heading in 0..16 {
            app.sim.heading = heading;
            scene(&mut fb, &app);
            let sprite = ship_sprite_image(heading, false, 24).expect("atlas ship sprite");
            let sw = sprite.width() as i32;
            let sh = sprite.height() as i32;
            let rgba = sprite.as_rgba8();
            let mut opaque = 0;
            for sy in 0..sh {
                for sx in 0..sw {
                    let index = ((sy * sw + sx) * 4) as usize;
                    let color = &rgba[index..index + 4];
                    if color[3] == 255 {
                        opaque += 1;
                        assert_eq!(
                            fb.pixel(x + sx - sw / 2, y + sy - sh / 2),
                            Some(Pixel::rgb(color[0], color[1], color[2]))
                        );
                    }
                }
            }
            assert!(opaque > 30);
        }
    }
}
