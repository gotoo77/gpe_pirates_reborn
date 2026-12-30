//! Original, code-drawn maritime pixel art. No presentation value enters physics.
use crate::{
    app::{App, FirstVoyage, Lore, NOTICE_MS},
    controls::{
        CHART, INTERACT, JOURNAL, PAUSE, RESET, SAILS_LOWER, SAILS_RAISE, SOUND, STEER_LEFT,
        STEER_RIGHT, SWITCH_SIDE,
    },
    economy::{CAPACITY, GOODS, Side},
    navigation::{
        HEADING_NAMES, HEADINGS, HUD_HEIGHT, ISLANDS, PORTS, SCALE, SEA_SITES, SeaSiteKind, WORLD,
        camera_for, land_contains,
    },
    typography::{self, typefaces},
};
use gotoo_pixel_engine::{
    Framebuffer, Image, ImageFilter, ImageFit, Pixel, Rect, outline_text::OutlineFont,
};
use std::sync::OnceLock;

const SEA: Pixel = Pixel::rgb(12, 66, 89);
const INK: Pixel = Pixel::rgb(12, 30, 39);
const PANEL: Pixel = Pixel::rgb(20, 43, 51);
const PAPER: Pixel = Pixel::rgb(248, 235, 198);
const GOLD: Pixel = Pixel::rgb(206, 161, 83);
const MUTED: Pixel = Pixel::rgb(119, 162, 168);
const FOAM: Pixel = Pixel::rgb(156, 219, 205);
const RED: Pixel = Pixel::rgb(189, 66, 45);
const WOOD: Pixel = Pixel::rgb(93, 52, 35);
const PARCHMENT: Pixel = Pixel::rgb(236, 222, 188);
const PARCHMENT_DARK: Pixel = Pixel::rgb(214, 196, 156);
const SEPIA: Pixel = Pixel::rgb(88, 62, 40);
const SEPIA_LIGHT: Pixel = Pixel::rgb(138, 108, 74);
const LEATHER: Pixel = Pixel::rgb(52, 34, 26);
const LEATHER_LIGHT: Pixel = Pixel::rgb(84, 55, 39);
const INK_DARK: Pixel = Pixel::rgb(40, 33, 26);
const ACTIVE_GREEN: Pixel = Pixel::rgb(73, 132, 103);
const BORDEAUX: Pixel = Pixel::rgb(119, 60, 55);

fn label_outlined(
    font: &mut OutlineFont,
    fb: &mut Framebuffer,
    x: i32,
    y: i32,
    text: &str,
    px: f32,
    color: Pixel,
) {
    typography::draw_left(font, fb, text, x + 1, y + 1, px, INK);
    typography::draw_left(font, fb, text, x, y, px, color);
}

// A stable texture hash, not procedural geography or simulation randomness.
fn grain(x: i32, y: i32) -> u32 {
    let v = (x as u32).wrapping_mul(0x45d9f3b) ^ (y as u32).wrapping_mul(0x119de1f3);
    (v ^ (v >> 16)).wrapping_mul(0x45d9f3b)
}

fn label(fb: &mut Framebuffer, x: i32, y: i32, text: &str, color: Pixel) {
    fb.draw_text(x + 1, y + 1, text, INK);
    fb.draw_text(x, y, text, color);
}

fn local_ship(f: i32, s: i32, sails: bool) -> Option<Pixel> {
    let half = match f {
        -12 => 2,
        -11..=-9 => 4,
        -8..=4 => 5,
        5..=7 => 4,
        8..=10 => 3,
        11 => 2,
        12..=13 => 0,
        _ => -1,
    };
    let mut color = if s.abs() <= half {
        Some(if s.abs() == half || f == -12 {
            GOLD
        } else if s.abs() == half - 1 {
            WOOD
        } else if f < -7 {
            Pixel::rgb(119, 58, 39)
        } else if (f + s).rem_euclid(4) == 0 {
            Pixel::rgb(171, 113, 60)
        } else {
            Pixel::rgb(144, 88, 47)
        })
    } else {
        None
    };
    // Two transverse yards and curved ivory sails, read from every heading.
    for mast in [-5, 4] {
        if f == mast && s.abs() <= 7 {
            color = Some(WOOD);
        }
        if sails && s.abs() <= 6 && f > mast && f <= mast + 3 - (s.abs() / 3) {
            color = Some(if s < -3 || f == mast + 1 {
                Pixel::rgb(200, 185, 150)
            } else {
                PAPER
            });
        }
        if !sails && f == mast + 1 && s.abs() <= 3 {
            color = Some(PAPER);
        }
        if f == mast && s == 0 {
            color = Some(INK);
        }
    }
    if (-10..=-7).contains(&f) && s == -6 {
        color = Some(RED);
    }
    if f == 13 && s == 0 {
        color = Some(Pixel::WHITE);
    }
    color
}

/// 26-pixel hull, two masts, scarlet pennant. Physical hull remains ±6.
pub fn ship(fb: &mut Framebuffer, x: i32, y: i32, heading: u8, sails: bool) {
    let [hx, hy] = HEADINGS[usize::from(heading)];
    for dy in -16..=16 {
        for dx in -16..=16 {
            let round = |v: i64| {
                if v >= 0 {
                    (v + SCALE / 2) / SCALE
                } else {
                    (v - SCALE / 2) / SCALE
                }
            };
            let f = round(i64::from(dx) * hx + i64::from(dy) * hy) as i32;
            let s = round(-i64::from(dx) * hy + i64::from(dy) * hx) as i32;
            if let Some(color) = local_ship(f, s, sails) {
                fb.draw(x + dx, y + dy, color);
            }
        }
    }
}

fn palm(fb: &mut Framebuffer, x: i32, y: i32) {
    fb.fill_rect(x - 5, y + 8, 17, 4, Pixel::rgb(48, 99, 54));
    fb.draw_line(x + 2, y + 8, x, y - 4, WOOD);
    fb.draw_line(x + 3, y + 8, x + 1, y - 4, GOLD);
    for (dx, dy) in [
        (-10, -1),
        (-8, -6),
        (0, -9),
        (8, -6),
        (11, 0),
        (6, 4),
        (-6, 3),
    ] {
        fb.draw_line(x, y - 4, x + dx, y + dy, Pixel::rgb(29, 92, 57));
        fb.draw_line(x, y - 5, x + dx, y + dy - 2, Pixel::rgb(82, 145, 57));
        fb.draw_line(x, y - 6, x + dx / 2, y + dy - 3, Pixel::rgb(143, 173, 65));
    }
    fb.draw(x, y - 4, GOLD);
}

fn sugar_canes(fb: &mut Framebuffer, x: i32, y: i32) {
    fb.fill_rect(x - 10, y + 6, 21, 3, Pixel::rgb(48, 99, 54));
    for (index, dx) in (-10..=9).step_by(4).enumerate() {
        let height = 9 + (index % 3) as i32;
        fb.draw_line(
            x + dx,
            y + 6,
            x + dx + 1,
            y + 6 - height,
            Pixel::rgb(82, 145, 57),
        );
        fb.draw_line(x + dx + 1, y + 6 - height, x + dx + 2, y + 2 - height, GOLD);
    }
}

fn timber_stack(fb: &mut Framebuffer, x: i32, y: i32) {
    fb.fill_rect(x - 11, y + 5, 23, 3, Pixel::rgb(48, 99, 54));
    for row in 0..3 {
        let inset = row % 2;
        fb.fill_rect(
            x - 9 + inset,
            y + 2 - row * 3,
            16,
            3,
            if row % 2 == 0 {
                Pixel::rgb(144, 88, 47)
            } else {
                Pixel::rgb(121, 82, 54)
            },
        );
        fb.draw_line(
            x - 9 + inset,
            y + 2 - row * 3,
            x + 7 + inset,
            y + 2 - row * 3,
            WOOD,
        );
        fb.draw(x - 8 + inset, y + 3 - row * 3 - 1, PAPER);
    }
}

fn forge_mark(fb: &mut Framebuffer, x: i32, y: i32) {
    fb.fill_rect(x - 9, y + 4, 19, 4, Pixel::rgb(103, 101, 76));
    fb.fill_rect(x - 6, y - 1, 12, 6, Pixel::rgb(74, 86, 68));
    fb.fill_rect(x - 3, y - 4, 6, 4, Pixel::rgb(54, 62, 60));
    fb.draw_line(x - 4, y + 6, x + 4, y + 6, Pixel::rgb(189, 66, 45));
    fb.fill_rect(x + 8, y - 4, 3, 3, GOLD);
}

const TOWNS: [[(i32, i32, bool); 3]; 3] = [
    [(248, 240, false), (230, 260, true), (192, 300, false)],
    [(1141, 258, true), (1166, 273, false), (1146, 300, false)],
    [(713, 698, false), (741, 708, true), (765, 724, false)],
];

struct IslandArt {
    image: Image,
    origin: [i32; 2],
}
static ART: OnceLock<[IslandArt; 4]> = OnceLock::new();

fn island_art() -> &'static [IslandArt; 4] {
    ART.get_or_init(|| {
        std::array::from_fn(|i| {
            let [x, y, w, h] = ISLANDS[i].rect;
            let (w, h) = ((w + 32) as usize, (h + 32) as usize);
            let origin = [x as i32 - 16, y as i32 - 16];
            let mut mask = vec![false; w * h];
            for yy in 0..h {
                for xx in 0..w {
                    mask[yy * w + xx] = land_contains([
                        i64::from(origin[0]) + xx as i64,
                        i64::from(origin[1]) + yy as i64,
                    ]);
                }
            }
            // Manhattan distance to the opposite material: beaches and shallows
            // stay on their own side of the exact polygon silhouette.
            let mut distance = vec![1000_i32; w * h];
            for yy in 1..h - 1 {
                for xx in 1..w - 1 {
                    let p = yy * w + xx;
                    if [p - 1, p + 1, p - w, p + w]
                        .iter()
                        .any(|&q| mask[p] != mask[q])
                    {
                        distance[p] = 0;
                    }
                }
            }
            for yy in 1..h {
                for xx in 1..w {
                    let p = yy * w + xx;
                    distance[p] = distance[p]
                        .min(distance[p - 1] + 1)
                        .min(distance[p - w] + 1);
                }
            }
            for yy in (0..h - 1).rev() {
                for xx in (0..w - 1).rev() {
                    let p = yy * w + xx;
                    distance[p] = distance[p]
                        .min(distance[p + 1] + 1)
                        .min(distance[p + w] + 1);
                }
            }
            let mut fb = Framebuffer::new(w as u32, h as u32);
            for yy in 0..h {
                for xx in 0..w {
                    let p = yy * w + xx;
                    let d = distance[p];
                    let wx = origin[0] + xx as i32;
                    let wy = origin[1] + yy as i32;
                    let g = grain(wx / 3, wy / 2);
                    let g2 = grain(wx / 9 + 31, wy / 7 + 17);
                    let color = if mask[p] {
                        if d < 2 {
                            Pixel::rgb(238, 222, 163)
                        } else if d < 6 + (g % 4) as i32 {
                            Pixel::rgb(211 + (g % 13) as u8, 191 + (g % 12) as u8, 124)
                        } else if (wx / 13 + wy / 19 + (g2 % 4) as i32).rem_euclid(7) == 0 {
                            Pixel::rgb(120, 157, 68)
                        } else if g2 % 11 < 2 {
                            Pixel::rgb(63, 108, 52)
                        } else if g % 7 < 2 {
                            Pixel::rgb(77, 124, 56)
                        } else {
                            Pixel::rgb(93, 139, 59)
                        }
                    } else if d == 0 {
                        FOAM
                    } else if d <= 2 + (g % 3) as i32 {
                        Pixel::rgb(35, 147, 143)
                    } else if d <= 6 + (g % 4) as i32 {
                        Pixel::rgb(22, 112, 126)
                    } else if d <= 10 + (g % 5) as i32 {
                        Pixel::rgb(16, 85, 109)
                    } else {
                        Pixel::rgba(0, 0, 0, 0)
                    };
                    fb.draw(xx as i32, yy as i32, color);
                }
            }
            // Inland rock outcrops. Every decorative footprint is checked against
            // land; no floating trees or visually solid rock outside collisions.
            for k in 0..45 {
                let g = grain(k, i as i32 + 11);
                let tx = 18 + (g % (w as u32 - 36)) as i32;
                let ty = 22 + ((g >> 12) % (h as u32 - 44)) as i32;
                let on_land = [[-14, -15], [14, -15], [-14, 14], [14, 14], [0, 0]]
                    .iter()
                    .all(|[dx, dy]| {
                        let xx = tx + dx;
                        let yy = ty + dy;
                        mask[yy as usize * w + xx as usize]
                            && distance[yy as usize * w + xx as usize] > 8
                    });
                if !on_land {
                    continue;
                }
                if k % 4 == 0 {
                    for row in 0..14 {
                        fb.draw_line(
                            tx - row / 2,
                            ty - row,
                            tx + row / 2 + 3,
                            ty - row,
                            Pixel::rgb(103, 101, 76),
                        );
                    }
                    fb.draw_line(tx, ty - 13, tx - 5, ty, Pixel::rgb(183, 164, 113));
                    fb.draw_line(tx + 1, ty - 11, tx + 5, ty - 1, Pixel::rgb(74, 86, 68));
                } else if k % 5 == 1 {
                    match i {
                        0 => sugar_canes(&mut fb, tx, ty),
                        1 => timber_stack(&mut fb, tx, ty),
                        _ => forge_mark(&mut fb, tx, ty),
                    }
                } else {
                    palm(&mut fb, tx, ty);
                }
            }
            if i < TOWNS.len() {
                for &(x, y, tower) in &TOWNS[i] {
                    building(&mut fb, x - origin[0], y - origin[1], tower);
                }
            }
            IslandArt {
                image: Image::from_rgba8(w as u32, h as u32, fb.as_rgba8().to_vec())
                    .expect("fixed island image"),
                origin,
            }
        })
    })
}

fn ocean(fb: &mut Framebuffer, cx: i32, cy: i32, sea_h: i32, ticks: u64) {
    fb.clear(SEA);
    let phase = (ticks / 8) as i32;
    // Jittered, world-anchored streaks, with independent phases and lengths.
    for gy in (cy - 40).div_euclid(31)..=(cy + sea_h + 40).div_euclid(31) {
        for gx in (cx - 50).div_euclid(43)..=(cx + fb.width() as i32 + 50).div_euclid(43) {
            let g = grain(gx, gy);
            let x = gx * 43 + (g % 29) as i32 - cx;
            let y = gy * 31 + ((g >> 8) % 23) as i32 - cy;
            let drift = (phase + (g >> 16) as i32).rem_euclid(12);
            for (offset, length, color) in [
                (0, 12, Pixel::rgb(14, 76, 99)),
                (13, 7, Pixel::rgb(17, 82, 104)),
                (25, 5, Pixel::rgb(18, 90, 109)),
            ] {
                fb.draw_line(
                    x + offset,
                    y + offset / 3,
                    x + offset + length,
                    y + offset / 3,
                    color,
                );
            }
            if g.is_multiple_of(5) && drift < 8 {
                let yy = y + 12 + drift / 4;
                fb.draw_line(
                    x + drift,
                    yy,
                    x + drift + 3 + (g % 6) as i32,
                    yy,
                    Pixel::rgb(44, 121, 137),
                );
                fb.draw(x + drift + 2, yy - 1, Pixel::rgb(29, 102, 121));
            }
            if g % 11 == 3 {
                let cycle = (phase + (g >> 20) as i32).rem_euclid(22);
                if cycle < 7 {
                    let xx = x + 4 + cycle;
                    let yy = y + 19;
                    fb.draw_line(xx, yy, xx + 4, yy, FOAM);
                    fb.draw(xx - 1, yy + 1, Pixel::rgb(44, 121, 137));
                }
            }
        }
    }
}

fn building(fb: &mut Framebuffer, x: i32, y: i32, tower: bool) {
    let h = if tower { 24 } else { 12 };
    fb.fill_rect(x + 3, y + 4, 17, h + 2, Pixel::rgb(53, 88, 57));
    fb.fill_rect(x, y, 16, h, Pixel::rgb(229, 211, 166));
    fb.fill_rect(x + 11, y, 5, h, Pixel::rgb(172, 152, 112));
    for row in 0..5 {
        fb.draw_line(
            x - 2 + row,
            y - 5 + row,
            x + 17 - row,
            y - 5 + row,
            if row % 2 == 0 {
                RED
            } else {
                Pixel::rgb(142, 53, 37)
            },
        );
    }
    fb.fill_rect(x + 6, y + h as i32 - 6, 4, 6, WOOD);
    fb.fill_rect(x + 2, y + 3, 3, 3, INK);
    fb.draw(x + 2, y + 3, GOLD);
    if tower {
        fb.fill_rect(x + 6, y + 3, 4, 6, INK);
        fb.draw_line(x + 8, y - 12, x + 8, y - 6, GOLD);
        fb.fill_rect(x + 9, y - 12, 6, 3, RED);
    }
}

fn ports(fb: &mut Framebuffer, cx: i32, cy: i32, sea_h: i32, ticks: u64) {
    // Original clusters placed on land; piers are navigation markers, as in P1.
    for (i, port) in PORTS.iter().enumerate() {
        let x = port.position[0] as i32 - cx;
        let y = port.position[1] as i32 - cy;
        if x < -120 || x > fb.width() as i32 + 120 || y < -100 || y > sea_h + 100 {
            continue;
        }
        match i {
            0 => {
                fb.fill_rect(x - 48, y - 4, 23, 8, WOOD);
                for dx in (-48..-25).step_by(4) {
                    fb.draw_line(x + dx, y - 3, x + dx, y + 2, GOLD);
                }
            }
            1 => {
                fb.fill_rect(x + 25, y - 4, 30, 8, WOOD);
                for dx in (25..55).step_by(4) {
                    fb.draw_line(x + dx, y - 3, x + dx, y + 2, GOLD);
                }
            }
            _ => {
                fb.fill_rect(x - 4, y + 26, 8, 31, WOOD);
                for dy in (26..57).step_by(4) {
                    fb.draw_line(x - 3, y + dy, x + 2, y + dy, GOLD);
                }
            }
        }
        // Slow hearth smoke above the town keeps the port alive without
        // touching any collision or navigation value.
        if i < TOWNS.len() {
            let (tx, ty, _) = TOWNS[i][0];
            for puff in 0..3 {
                let age = (ticks / 6 + puff * 5) % 15;
                let px = tx - cx + age as i32 / 4;
                let py = ty - cy - 12 - age as i32;
                if (0..fb.width() as i32).contains(&px) && (0..sea_h).contains(&py) {
                    fb.draw(
                        px,
                        py,
                        if age < 8 {
                            Pixel::rgb(190, 198, 190)
                        } else {
                            MUTED
                        },
                    );
                }
            }
        }
        // Broken approach ring and alternating harbour lights, on water.
        for h in (0..16).step_by(2) {
            let [vx, vy] = HEADINGS[h];
            let bx = x + (vx * 24 / SCALE) as i32;
            let by = y + (vy * 24 / SCALE) as i32;
            fb.fill_rect(
                bx,
                by,
                2,
                2,
                if (ticks / 30 + h as u64).is_multiple_of(3) {
                    PAPER
                } else {
                    MUTED
                },
            );
        }
        if (10..sea_h - 58).contains(&(y + 24)) {
            let mut faces = typefaces();
            let name_w = typography::width(&mut faces.title, port.name, 13.0);
            label_outlined(
                &mut faces.title,
                fb,
                (x - name_w / 2).clamp(4, fb.width() as i32 - name_w - 4),
                y + 25,
                port.name,
                13.0,
                PAPER,
            );
            let title_w = typography::width(&mut faces.data, port.title, 9.0);
            label_outlined(
                &mut faces.data,
                fb,
                (x - title_w / 2).clamp(4, fb.width() as i32 - title_w - 4),
                y + 43,
                port.title,
                9.0,
                GOLD,
            );
        }
    }
}

fn sea_sites(fb: &mut Framebuffer, app: &App, cx: i32, cy: i32, sea_h: i32) {
    let ticks = app.sim.ticks;
    for (index, site) in SEA_SITES.iter().enumerate() {
        let x = site.position[0] as i32 - cx;
        let y = site.position[1] as i32 - cy;
        if x < -40 || x > fb.width() as i32 + 40 || y < -30 || y > sea_h + 30 {
            continue;
        }
        let discovered = app.site_discovered(index);
        match site.kind {
            SeaSiteKind::Barrel => {
                if discovered {
                    continue;
                }
                let bob = (ticks / 14 % 3) as i32 - 1;
                let by = y + bob;
                fb.draw_line(x - 12, by + 6, x + 10, by + 6, FOAM);
                fb.draw_line(x - 8, by + 8, x + 6, by + 8, Pixel::rgb(56, 145, 151));
                fb.fill_rect(x - 5, by - 5, 10, 10, WOOD);
                fb.fill_rect(x - 4, by - 5, 8, 10, Pixel::rgb(144, 88, 47));
                fb.draw_line(x - 5, by - 3, x + 4, by - 3, GOLD);
                fb.draw_line(x - 5, by + 2, x + 4, by + 2, GOLD);
                fb.draw_line(x - 1, by - 5, x - 1, by + 4, WOOD);
            }
            SeaSiteKind::Wreck => {
                fb.draw_line(x - 14, y + 6, x + 12, y + 6, FOAM);
                fb.draw_line(x - 9, y + 9, x + 5, y + 9, Pixel::rgb(56, 145, 151));
                fb.draw_line(x - 2, y + 5, x + 4, y - 15, WOOD);
                fb.draw_line(x - 1, y + 5, x + 5, y - 15, Pixel::rgb(144, 88, 47));
                fb.draw_line(x - 4, y - 6, x + 12, y - 12, Pixel::rgb(119, 58, 39));
                if !discovered {
                    fb.fill_rect(x + 2, y - 13, 7, 5, Pixel::rgb(200, 185, 150));
                    fb.fill_rect(x + 4, y - 11, 4, 3, PAPER);
                }
            }
        }
        let dx = site.position[0] * SCALE - app.sim.position[0];
        let dy = site.position[1] * SCALE - app.sim.position[1];
        let distance = (dx * dx + dy * dy).isqrt() / SCALE;
        if distance < 180 {
            let mut faces = typefaces();
            let site_w = typography::width(&mut faces.story, site.name, 14.0);
            label_outlined(
                &mut faces.story,
                fb,
                (x - site_w / 2).clamp(4, fb.width() as i32 - site_w - 4),
                y - 27,
                site.name,
                14.0,
                if discovered { MUTED } else { GOLD },
            );
        }
        if !discovered && (ticks / 10 + index as u64).is_multiple_of(4) {
            fb.draw(x + 14, y - 10, PAPER);
            fb.draw(x + 13, y - 9, GOLD);
            fb.draw(x + 15, y - 9, GOLD);
            fb.draw(x + 14, y - 8, GOLD);
        }
    }
}

fn port_edge_markers(fb: &mut Framebuffer, app: &App, cx: i32, cy: i32, sea_h: i32) {
    let w = fb.width() as i32;
    for port in PORTS {
        let sx = port.position[0] as i32 - cx;
        let sy = port.position[1] as i32 - cy;
        if (48..w - 48).contains(&sx) && (72..sea_h - 42).contains(&sy) {
            continue;
        }
        let dx = port.position[0] * SCALE - app.sim.position[0];
        let dy = port.position[1] * SCALE - app.sim.position[1];
        let distance = (dx * dx + dy * dy).isqrt() / SCALE;
        let text = format!("{}  {} u", port.name, distance);
        let mut faces = typefaces();
        let tw = typography::width(&mut faces.data, &text, 11.0);
        let bx = (sx - tw / 2 - 7).clamp(4, w - tw - 18);
        let by = (sy - 8).clamp(70, sea_h - 24);
        fb.fill_rect(bx, by, tw as u32 + 14, 17, INK);
        fb.draw_rect(bx, by, tw as u32 + 14, 17, GOLD);
        let dir_x = if sx < 0 {
            -1
        } else if sx > w {
            1
        } else {
            0
        };
        let dir_y = if sy < 70 {
            -1
        } else if sy > sea_h {
            1
        } else {
            0
        };
        if dir_x != 0 {
            fb.fill_rect(
                if dir_x < 0 { bx + 3 } else { bx + tw + 8 },
                by + 7,
                3,
                3,
                GOLD,
            );
        } else if dir_y != 0 {
            fb.fill_rect(
                bx + tw / 2 + 4,
                if dir_y < 0 { by + 3 } else { by + 11 },
                3,
                3,
                GOLD,
            );
        }
        typography::draw_left(&mut faces.data, fb, &text, bx + 7, by + 2, 11.0, PAPER);
    }
}

fn wake(fb: &mut Framebuffer, app: &App, cx: i32, cy: i32) {
    for &(p, tick, heading) in &app.wake {
        let age = app.sim.ticks - tick;
        let x = (p[0] / SCALE) as i32 - cx;
        let y = (p[1] / SCALE) as i32 - cy;
        let color = if age < 22 {
            FOAM
        } else if age < 50 {
            Pixel::rgb(56, 145, 151)
        } else {
            Pixel::rgb(26, 101, 119)
        };
        let radius = 2 + (age / 18) as i32;
        let [dx, dy] = HEADINGS[usize::from(heading)];
        for side in [-1, 1] {
            let px = x + (-dy * i64::from(radius) * side / SCALE) as i32;
            let py = y + (dx * i64::from(radius) * side / SCALE) as i32;
            fb.draw_line(
                px,
                py,
                px + (dx * 2 / SCALE) as i32,
                py + (dy * 2 / SCALE) as i32,
                color,
            );
        }
    }
}

fn compass(fb: &mut Framebuffer, x: i32, y: i32, heading: u8) {
    fb.fill_circle(x, y, 27, INK);
    fb.draw_circle(x, y, 26, GOLD);
    fb.draw_circle(x, y, 23, Pixel::rgb(71, 87, 78));
    for (i, &[dx, dy]) in HEADINGS.iter().enumerate() {
        let r = if i % 4 == 0 { 15 } else { 20 };
        fb.draw_line(
            x + (dx * r / SCALE) as i32,
            y + (dy * r / SCALE) as i32,
            x + (dx * 22 / SCALE) as i32,
            y + (dy * 22 / SCALE) as i32,
            GOLD,
        );
    }
    fb.draw_text(x - 2, y - 20, "N", PAPER);
    fb.draw_text(x - 2, y + 14, "S", MUTED);
    fb.draw_text(x + 15, y - 3, "E", MUTED);
    fb.draw_text(x - 20, y - 3, "O", MUTED);
    let [dx, dy] = HEADINGS[usize::from(heading)];
    let ex = x + (dx * 13 / SCALE) as i32;
    let ey = y + (dy * 13 / SCALE) as i32;
    fb.draw_line(
        x - (dx * 10 / SCALE) as i32,
        y - (dy * 10 / SCALE) as i32,
        ex,
        ey,
        PAPER,
    );
    for s in [-1, 1] {
        fb.draw_line(
            ex,
            ey,
            ex + ((-dx * 5 - dy * 3 * s) / SCALE) as i32,
            ey + ((-dy * 5 + dx * 3 * s) / SCALE) as i32,
            RED,
        );
    }
    fb.fill_circle(x, y, 2, GOLD);
}

fn voyage_hint(app: &App) -> String {
    match app.first_voyage() {
        FirstVoyage::Prepare => "Acheter une cargaison au marché".into(),
        FirstVoyage::Carrying { origin, good, .. } => {
            format!("Vendre {} hors de {}", GOODS[good], PORTS[origin].name)
        }
        FirstVoyage::Complete {
            destination,
            sold,
            good,
            ..
        } => {
            format!(
                "{} {} vendu(s) à {}",
                sold, GOODS[good], PORTS[destination].name
            )
        }
    }
}

fn voyage_step(app: &App) -> String {
    match app.first_voyage() {
        FirstVoyage::Prepare => "Au port : Entrée pour ouvrir le marché".into(),
        FirstVoyage::Carrying { .. } => format!(
            "En mer : {} pour hisser, {} / {} pour tourner",
            app.controls.primary_label(SAILS_RAISE),
            app.controls.primary_label(STEER_LEFT),
            app.controls.primary_label(STEER_RIGHT)
        ),
        FirstVoyage::Complete { .. } => "Libre : explorez, vendez, suivez les pistes".into(),
    }
}

fn voyage_panel(fb: &mut Framebuffer, app: &App) {
    let complete = matches!(app.first_voyage(), FirstVoyage::Complete { .. });
    let mut faces = typefaces();
    fb.fill_rect(12, 8, 420, 62, INK);
    fb.draw_rect(12, 8, 420, 62, GOLD);
    label_outlined(
        &mut faces.title,
        fb,
        22,
        12,
        if complete {
            "Premier Voyage accompli"
        } else {
            "Premier Voyage"
        },
        17.0,
        GOLD,
    );
    typography::draw_left(&mut faces.story, fb, &voyage_hint(app), 22, 32, 15.0, PAPER);
    typography::draw_left(&mut faces.data, fb, &voyage_step(app), 22, 50, 9.5, MUTED);
}

fn notice_banner(fb: &mut Framebuffer, app: &App) {
    let Some(notice) = &app.notice else {
        return;
    };
    // The voyage panel already carries this title; keep only the panel.
    if notice.title == "PREMIER VOYAGE ACCOMPLI" {
        return;
    }
    let width = 490;
    let x = fb.width() as i32 - width - 12;
    let y = 8;
    let mut faces = typefaces();
    fb.fill_rect(x, y, width as u32, 62, INK);
    fb.draw_rect(x, y, width as u32, 62, GOLD);
    fb.fill_rect(x + 1, y + 1, (width - 2) as u32, 2, Pixel::rgb(57, 76, 73));
    label_outlined(
        &mut faces.title,
        fb,
        x + 12,
        y + 9,
        notice.title,
        17.0,
        GOLD,
    );
    typography::draw_left(
        &mut faces.story,
        fb,
        &notice.text,
        x + 12,
        y + 30,
        15.0,
        PAPER,
    );
    typography::draw_left(
        &mut faces.data,
        fb,
        "H : journal de bord",
        x + 12,
        y + 48,
        9.5,
        MUTED,
    );
    let progress = (notice.remaining_ms.min(NOTICE_MS) * 90 / NOTICE_MS) as u32;
    fb.fill_rect(x + width - 102, y + 13, 90, 4, PANEL);
    fb.fill_rect(x + width - 102, y + 13, progress, 4, GOLD);
}

const PORT_ART_WIDTH: u32 = 192;
const PORT_ART_HEIGHT: u32 = 108;

fn port_brise_art() -> Option<&'static Image> {
    static ART: OnceLock<Option<Image>> = OnceLock::new();
    ART.get_or_init(|| {
        let source = Image::decode_png(include_bytes!("../assets/art/port-brise.png")).ok()?;
        if source.width() == PORT_ART_WIDTH && source.height() == PORT_ART_HEIGHT {
            return Some(source);
        }
        let mut scaled = Framebuffer::new(PORT_ART_WIDTH, PORT_ART_HEIGHT);
        scaled.clear(Pixel::TRANSPARENT);
        scaled.draw_image_fit(
            &source,
            Rect {
                x: 0,
                y: 0,
                width: PORT_ART_WIDTH,
                height: PORT_ART_HEIGHT,
            },
            ImageFit::Contain,
            ImageFilter::Linear,
        );
        Image::from_rgba8(PORT_ART_WIDTH, PORT_ART_HEIGHT, scaled.as_rgba8().to_vec()).ok()
    })
    .as_ref()
}

fn port_welcome(fb: &mut Framebuffer, app: &App) {
    if app.docked_port() != Some(0) {
        return;
    }
    let Some(image) = port_brise_art() else {
        return;
    };
    let width = image.width() as i32;
    let height = image.height() as i32;
    let x = (fb.width() as i32 - width) / 2 + 12;
    let y = 170;
    let mut faces = typefaces();
    fb.fill_rect(x - 4, y - 4, (width + 8) as u32, (height + 24) as u32, INK);
    fb.draw_rect(x - 4, y - 4, (width + 8) as u32, (height + 24) as u32, GOLD);
    fb.draw_image(x, y, image);
    typography::draw_center(
        &mut faces.title,
        fb,
        "Port-Brise - Accueil à quai",
        x + width / 2,
        y + height + 4,
        12.0,
        PAPER,
    );
}

fn hud(fb: &mut Framebuffer, app: &App) {
    let w = fb.width() as i32;
    let y = fb.height() as i32 - HUD_HEIGHT as i32;
    let sim = &app.sim;
    let mut faces = typefaces();
    fb.fill_rect(0, y, fb.width(), HUD_HEIGHT, INK);
    fb.draw_line(0, y, w - 1, y, GOLD);
    fb.draw_line(0, y + 2, w - 1, y + 2, WOOD);
    let sections = [14, 145, 295, 470, 650];
    for x in sections.iter().skip(1) {
        fb.draw_line(*x - 14, y + 11, *x - 14, y + 49, Pixel::rgb(57, 76, 73));
    }
    typography::draw_left(&mut faces.data, fb, "CAP", 14, y + 8, 10.0, MUTED);
    typography::draw_left(
        &mut faces.data,
        fb,
        HEADING_NAMES[usize::from(sim.heading)],
        14,
        y + 22,
        25.0,
        PAPER,
    );
    typography::draw_left(
        &mut faces.data,
        fb,
        "VITESSE / u/s",
        145,
        y + 8,
        10.0,
        MUTED,
    );
    typography::draw_left(
        &mut faces.data,
        fb,
        &format!("{:.1}", sim.effective_speed as f32 / 100.0),
        145,
        y + 22,
        25.0,
        PAPER,
    );
    typography::draw_left(&mut faces.data, fb, "VOILURE", 295, y + 8, 10.0, MUTED);
    typography::draw_left(
        &mut faces.data,
        fb,
        if sim.sails { "Hissée" } else { "Baissée" },
        295,
        y + 23,
        21.0,
        PAPER,
    );
    typography::draw_left(&mut faces.data, fb, "VENT VERS", 470, y + 8, 10.0, MUTED);
    typography::draw_left(
        &mut faces.data,
        fb,
        &format!(
            "{}  F{}",
            HEADING_NAMES[usize::from(sim.wind.heading)],
            sim.wind.force
        ),
        470,
        y + 23,
        21.0,
        PAPER,
    );
    for i in 0..3 {
        fb.fill_rect(
            561 + i * 10,
            y + 11,
            6,
            5,
            if i < i32::from(sim.wind.force) {
                GOLD
            } else {
                PANEL
            },
        );
    }
    let (nearest, dist) = PORTS
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let dx = p.position[0] * SCALE - sim.position[0];
            let dy = p.position[1] * SCALE - sim.position[1];
            (i, (dx * dx + dy * dy) as u64)
        })
        .min_by_key(|(_, d)| *d)
        .expect("three ports");
    let delta = [
        PORTS[nearest].position[0] * SCALE - sim.position[0],
        PORTS[nearest].position[1] * SCALE - sim.position[1],
    ];
    let bearing = HEADINGS
        .iter()
        .enumerate()
        .max_by_key(|(_, h)| h[0] * delta[0] + h[1] * delta[1])
        .map_or(0, |(i, _)| i);
    typography::draw_left(&mut faces.data, fb, "PORT PROCHE", 650, y + 8, 10.0, MUTED);
    typography::draw_left(
        &mut faces.title,
        fb,
        PORTS[nearest].name,
        650,
        y + 20,
        15.0,
        PAPER,
    );
    typography::draw_left(
        &mut faces.data,
        fb,
        &format!(
            "{}  {} u",
            if dist == 0 {
                "ICI"
            } else {
                HEADING_NAMES[bearing]
            },
            dist.isqrt() / SCALE as u64
        ),
        650,
        y + 38,
        12.0,
        GOLD,
    );
    compass(fb, w - 43, y + 31, sim.wind.heading);
    let status = if app.chart_open {
        "Carte - navigation suspendue".to_owned()
    } else if app.paused {
        format!(
            "Pause - {} pour reprendre",
            app.controls.primary_label(PAUSE)
        )
    } else if app.awaiting_neutral() {
        "Relâcher barre / voiles pour commander".to_owned()
    } else if sim.blocked {
        "Terre - tourner pour repartir".to_owned()
    } else if let Some(i) = app.docked_port() {
        if sim.arrival == Some(i) {
            format!("Arrivée à {} - marché à quai", PORTS[i].name)
        } else {
            format!("{} - marché à quai", PORTS[i].name)
        }
    } else {
        format!("Dernier port : {}", PORTS[sim.last_port].name)
    };
    if !app.paused
        && !app.chart_open
        && !app.awaiting_neutral()
        && !sim.blocked
        && app.docked_port().is_some()
    {
        fb.fill_rect(10, y + 50, 618, 23, GOLD);
        typography::draw_left(
            &mut faces.data,
            fb,
            &format!(
                "{} : ouvrir le marché",
                app.controls.action_short_label(INTERACT)
            ),
            18,
            y + 54,
            14.0,
            INK,
        );
    } else {
        typography::draw_left(&mut faces.data, fb, &status, 14, y + 54, 14.0, GOLD);
    }
    typography::draw_left(
        &mut faces.data,
        fb,
        &format!(
            "OR {}   CALE {}/{}   JOUR {}",
            app.economy.cash(),
            app.economy.used(),
            CAPACITY,
            app.economy.day()
        ),
        650,
        y + 54,
        14.0,
        GOLD,
    );
    let command_line = format!(
        "{} / {} barre  |  {} / {} voiles  |  {} marché  |  {} pause  |  {} carte  |  {} journal  |  {} son",
        app.controls.primary_label(STEER_LEFT),
        app.controls.primary_label(STEER_RIGHT),
        app.controls.primary_label(SAILS_LOWER),
        app.controls.primary_label(SAILS_RAISE),
        app.controls.primary_label(INTERACT),
        app.controls.primary_label(PAUSE),
        app.controls.primary_label(CHART),
        app.controls.primary_label(JOURNAL),
        app.controls.primary_label(SOUND)
    );
    typography::draw_left(&mut faces.data, fb, &command_line, 14, y + 73, 10.5, PAPER);
    typography::draw_left(
        &mut faces.data,
        fb,
        &format!(
            "Manette : {} {} barre  {} {} voiles  {} pause",
            app.controls.binding_text(0, 1),
            app.controls.binding_text(1, 1),
            app.controls.binding_text(3, 1),
            app.controls.binding_text(2, 1),
            app.controls.binding_text(8, 1)
        ),
        650,
        y + 73,
        10.0,
        MUTED,
    );
}

const CHART_W: u32 = 633;
const CHART_H: u32 = 396;

fn chart_land_at(x: u32, y: u32) -> bool {
    let wx = i64::from(x) * WORLD[0] / i64::from(CHART_W);
    let wy = i64::from(y) * WORLD[1] / i64::from(CHART_H);
    land_contains([wx, wy])
}

fn compass_rose(fb: &mut Framebuffer, x: i32, y: i32, radius: u32) {
    fb.draw_circle(x, y, radius, SEPIA);
    fb.draw_circle(x, y, radius / 2, SEPIA_LIGHT);
    for index in 0..16 {
        let angle = std::f32::consts::TAU * index as f32 / 16.0;
        let length = if index % 4 == 0 {
            radius
        } else if index % 2 == 0 {
            radius * 2 / 3
        } else {
            radius / 2
        };
        let ex = x + (angle.cos() * length as f32) as i32;
        let ey = y + (angle.sin() * length as f32) as i32;
        fb.draw_line(x, y, ex, ey, if index % 4 == 0 { GOLD } else { SEPIA });
        if index % 4 == 0 {
            let left =
                x + (angle.cos() * (length as f32 - 6.0)) as i32 - (angle.sin() * 3.0) as i32;
            let top = y + (angle.sin() * (length as f32 - 6.0)) as i32 + (angle.cos() * 3.0) as i32;
            let right =
                x + (angle.cos() * (length as f32 - 6.0)) as i32 + (angle.sin() * 3.0) as i32;
            let bottom =
                y + (angle.sin() * (length as f32 - 6.0)) as i32 - (angle.cos() * 3.0) as i32;
            fb.draw_line(ex, ey, left, top, GOLD);
            fb.draw_line(ex, ey, right, bottom, GOLD);
        }
    }
    fb.fill_circle(x, y, 3, GOLD);
}

fn chart_art() -> &'static Image {
    static ART: OnceLock<Image> = OnceLock::new();
    ART.get_or_init(|| {
        let mut fb = Framebuffer::new(CHART_W, CHART_H);
        fb.clear(Pixel::rgb(232, 216, 176));
        for yy in 0..CHART_H as i32 {
            for xx in 0..CHART_W as i32 {
                let g = grain(xx / 5, yy / 4);
                if g.is_multiple_of(37) {
                    fb.draw(xx, yy, Pixel::rgb(223, 205, 162));
                } else if g.is_multiple_of(53) {
                    fb.draw(xx, yy, Pixel::rgb(238, 224, 186));
                }
            }
        }
        for step in 0..16 {
            let angle = std::f32::consts::TAU * step as f32 / 16.0;
            let cx = CHART_W as i32 / 2;
            let cy = CHART_H as i32 / 2;
            fb.draw_line(
                cx,
                cy,
                cx + (angle.cos() * 900.0) as i32,
                cy + (angle.sin() * 900.0) as i32,
                Pixel::rgb(199, 177, 132),
            );
        }
        for x in (0..CHART_W as i32).step_by(64) {
            fb.draw_line(x, 0, x, CHART_H as i32 - 1, Pixel::rgb(204, 184, 142));
        }
        for y in (0..CHART_H as i32).step_by(40) {
            fb.draw_line(0, y, CHART_W as i32 - 1, y, Pixel::rgb(204, 184, 142));
        }
        for yy in 0..CHART_H {
            for xx in 0..CHART_W {
                if chart_land_at(xx, yy) {
                    let g = grain((xx / 3) as i32, (yy / 3) as i32);
                    let color = if g % 11 < 2 {
                        Pixel::rgb(190, 169, 116)
                    } else if g % 7 < 2 {
                        Pixel::rgb(214, 195, 147)
                    } else {
                        Pixel::rgb(205, 185, 134)
                    };
                    fb.draw(xx as i32, yy as i32, color);
                }
            }
        }
        for yy in 1..CHART_H - 1 {
            for xx in 1..CHART_W - 1 {
                let here = chart_land_at(xx, yy);
                let edge = [(xx - 1, yy), (xx + 1, yy), (xx, yy - 1), (xx, yy + 1)]
                    .iter()
                    .any(|&(nx, ny)| chart_land_at(nx, ny) != here);
                if edge {
                    fb.draw(xx as i32, yy as i32, SEPIA);
                }
            }
        }
        compass_rose(&mut fb, 168, CHART_H as i32 - 92, 34);
        fb.fill_circle(CHART_W as i32 / 2, CHART_H as i32 / 2, 3, SEPIA);
        fb.draw_circle(CHART_W as i32 / 2, CHART_H as i32 / 2, 8, SEPIA_LIGHT);
        Image::from_rgba8(CHART_W, CHART_H, fb.as_rgba8().to_vec()).expect("fixed chart image")
    })
}

fn chart(fb: &mut Framebuffer, app: &App) {
    let available_h = fb.height() as i32 - HUD_HEIGHT as i32 - 56;
    let map_h = available_h.min(560);
    let map_w = map_h * 8 / 5;
    let ox = (fb.width() as i32 - map_w) / 2;
    let oy = 38;
    let project = |p: [i64; 2]| {
        [
            ox + (p[0] * i64::from(map_w) / WORLD[0]) as i32,
            oy + (p[1] * i64::from(map_h) / WORLD[1]) as i32,
        ]
    };
    let mut faces = typefaces();
    fb.clear(LEATHER);
    if map_w as u32 == CHART_W && map_h as u32 == CHART_H {
        fb.draw_image(ox, oy, chart_art());
    } else {
        fb.draw_image_fit(
            chart_art(),
            Rect {
                x: ox,
                y: oy,
                width: map_w as u32,
                height: map_h as u32,
            },
            ImageFit::Stretch,
            ImageFilter::Nearest,
        );
    }
    fb.draw_rect(ox - 2, oy - 2, map_w as u32 + 4, map_h as u32 + 4, GOLD);
    fb.draw_rect(ox - 1, oy - 1, map_w as u32 + 2, map_h as u32 + 2, SEPIA);
    typography::draw_left(
        &mut faces.title,
        fb,
        "Archipel des Trois Vents",
        ox,
        10,
        18.0,
        GOLD,
    );
    let right = "Carte / Pause";
    let rw = typography::width(&mut faces.data, right, 12.0);
    typography::draw_left(&mut faces.data, fb, right, ox + map_w - rw, 13, 12.0, MUTED);
    typography::draw_left(
        &mut faces.story,
        fb,
        "Mer des Trois Vents",
        ox + 396,
        oy + 292,
        23.0,
        Pixel::rgb(164, 137, 99),
    );

    for (index, site) in SEA_SITES.iter().enumerate() {
        let [x, y] = project(site.position);
        if app.site_discovered(index) {
            fb.fill_circle(x, y, 2, SEPIA);
            fb.draw_circle(x, y, 4, GOLD);
            typography::draw_left(&mut faces.story, fb, site.name, x + 8, y - 6, 12.0, SEPIA);
        } else {
            fb.draw_circle(x, y, 6, SEPIA);
            typography::draw_left(&mut faces.data, fb, "?", x - 3, y - 5, 10.0, SEPIA);
        }
    }
    for port in PORTS {
        let [x, y] = project(port.position);
        fb.fill_circle(x, y, 4, GOLD);
        fb.fill_circle(x, y, 2, BORDEAUX);
        let name_w = typography::width(&mut faces.title, port.name, 12.0);
        typography::draw_left(
            &mut faces.title,
            fb,
            port.name,
            x - name_w / 2,
            y + 8,
            12.0,
            INK_DARK,
        );
        let title_w = typography::width(&mut faces.data, port.title, 8.0);
        typography::draw_left(
            &mut faces.data,
            fb,
            port.title,
            x - title_w / 2,
            y + 22,
            8.0,
            SEPIA,
        );
    }
    let p = project(app.sim.position.map(|v| v / SCALE));
    fb.draw_circle(p[0], p[1], 17, GOLD);
    ship(fb, p[0], p[1], app.sim.heading, app.sim.sails);
    typography::draw_left(
        &mut faces.story,
        fb,
        &voyage_hint(app),
        14,
        oy + map_h + 3,
        12.5,
        GOLD,
    );
}

// Market artwork and layout are presentation-only. Icons share the existing
// maritime palette; no texture files, fonts or dependencies are required.
const GOODS_COLOR: [Pixel; 3] = [
    Pixel::rgb(234, 207, 153),
    Pixel::rgb(185, 116, 61),
    Pixel::rgb(138, 187, 206),
];
const MARKET_SHADOW: Pixel = Pixel::rgb(35, 25, 20);

fn coin(fb: &mut Framebuffer, x: i32, y: i32) {
    fb.fill_circle(x + 2, y + 3, 10, MARKET_SHADOW);
    fb.fill_circle(x, y, 10, WOOD);
    fb.fill_circle(x, y - 1, 8, GOLD);
    fb.fill_circle(x, y - 2, 5, Pixel::rgb(250, 211, 108));
    fb.draw_line(x - 1, y - 6, x - 1, y + 3, GOLD);
}

// Original 16 x 16 pixel sprites, drawn with integer nearest-neighbour blocks.
fn good_icon(fb: &mut Framebuffer, x: i32, y: i32, good: usize, scale: u32) {
    const SUGAR: [&str; 16] = [
        "................",
        ".....dddddd.....",
        "......dhhd......",
        "......dhhd......",
        ".....dddddd.....",
        "....dhhhhhhd....",
        "...dhhhhhhhhd...",
        "..dhhhhhhhhhhd..",
        "..dhhwwwhhhhhd..",
        "..dhhwwwhhhhhd..",
        "..dhhhhwwhhhhd..",
        "..dhhhhhhhhhhd..",
        "...dhhhhhhhhd...",
        "....dddddddd....",
        ".....ssssss.....",
        "................",
    ];
    const LOGS: [&str; 16] = [
        "................",
        "................",
        "....ddddddd.....",
        "...dhhhhhhhdd...",
        "..dhhhhhhhhwwd..",
        "..dhhhhhhhwddwd.",
        "..dhhhhhhhwdhwd.",
        "...ddddddddwwd..",
        "..ddddddddddd...",
        ".dhhhhhhhhhhdd..",
        ".dhhhhhhhhhhwwd.",
        ".dhhhhhhhhhwddwd",
        ".dhhhhhhhhhwdhwd",
        "..ddddddddddwwd.",
        "....sssssssss...",
        "................",
    ];
    const TOOLS: [&str; 16] = [
        "................",
        "..dddddd........",
        ".dwwwwwwd...d.d.",
        ".dwhhhhhhd.dwdw.",
        "..ddddddd..dwwd.",
        "....dhd...dwwd..",
        "....dhd..dwwd...",
        "....dhd.dwwd....",
        "....dhd.dwd.....",
        "....dhddwd......",
        "....dhdwd.......",
        "....dhwd........",
        "...dwwd.........",
        "..dwwd..........",
        "..dddssss.......",
        "................",
    ];
    let sprite = match good {
        0 => SUGAR,
        1 => LOGS,
        _ => TOOLS,
    };
    for (row, line) in sprite.iter().enumerate() {
        for (col, ch) in line.bytes().enumerate() {
            let color = match ch {
                b'd' => WOOD,
                b'h' => GOODS_COLOR[good],
                b'w' => PAPER,
                b's' => MARKET_SHADOW,
                _ => continue,
            };
            fb.fill_rect(
                x + col as i32 * scale as i32,
                y + row as i32 * scale as i32,
                scale,
                scale,
                color,
            );
        }
    }
}

fn price(value: Option<u64>) -> String {
    value.map_or_else(|| "--".to_owned(), |v| v.to_string())
}

fn market_card(fb: &mut Framebuffer, app: &App, port: usize, good: usize) {
    let e = &app.economy;
    let y = 86 + good as i32 * 94;
    let selected = app.market_good == good;
    let mut faces = typefaces();
    fb.fill_rect(26, y + 5, 360, 88, MARKET_SHADOW);
    fb.fill_rect(
        20,
        y,
        360,
        88,
        if selected { PARCHMENT } else { PARCHMENT_DARK },
    );
    fb.draw_rect(20, y, 360, 88, if selected { GOLD } else { SEPIA });
    if selected {
        fb.draw_rect(21, y + 1, 358, 86, GOLD);
    }
    fb.fill_rect(20, y, 5, 88, GOODS_COLOR[good]);
    good_icon(fb, 36, y + 12, good, 4);
    typography::draw_left(
        &mut faces.title,
        fb,
        GOODS[good],
        112,
        y + 7,
        21.0,
        INK_DARK,
    );
    typography::draw_left(
        &mut faces.data,
        fb,
        &format!(
            "Stock {}  -  Cale {}",
            e.stock(port, good).unwrap_or_default(),
            e.cargo()[good]
        ),
        112,
        y + 32,
        13.0,
        SEPIA,
    );
    typography::draw_left(&mut faces.data, fb, "ACHAT", 112, y + 53, 9.0, SEPIA_LIGHT);
    typography::draw_left(&mut faces.data, fb, "VENTE", 254, y + 53, 9.0, SEPIA_LIGHT);
    typography::draw_left(
        &mut faces.data,
        fb,
        &price(e.marginal(port, good, Side::Buy)),
        112,
        y + 62,
        21.0,
        BORDEAUX,
    );
    typography::draw_left(
        &mut faces.data,
        fb,
        &price(e.marginal(port, good, Side::Sell)),
        254,
        y + 62,
        21.0,
        ACTIVE_GREEN,
    );
    if selected {
        fb.fill_circle(342, y + 15, 4, RED);
        typography::draw_left(&mut faces.data, fb, "choisi", 312, y + 20, 9.0, RED);
    }
}

fn market_cargo(fb: &mut Framebuffer, app: &App) {
    let e = &app.economy;
    let mut faces = typefaces();
    fb.fill_rect(25, 383, 360, 112, MARKET_SHADOW);
    fb.fill_rect(20, 378, 360, 112, INK);
    fb.draw_rect(20, 378, 360, 112, GOLD);
    typography::draw_left(&mut faces.title, fb, "Ma cale", 34, 384, 22.0, PAPER);
    typography::draw_right(
        &mut faces.data,
        fb,
        &format!("{}/{}", e.used(), CAPACITY),
        366,
        391,
        18.0,
        GOLD,
    );
    let [sugar, wood, _] = e.cargo();
    for cell in 0..CAPACITY {
        let x = 34 + i32::from(cell % 15) * 21;
        let y = 415 + i32::from(cell / 15) * 22;
        fb.fill_rect(x, y, 18, 18, INK);
        fb.draw_rect(x, y, 18, 18, MUTED);
        if cell < e.used() {
            let good = if cell < sugar {
                0
            } else if cell < sugar + wood {
                1
            } else {
                2
            };
            fb.fill_rect(x + 2, y + 2, 14, 14, GOODS_COLOR[good]);
            fb.draw_line(x + 3, y + 3, x + 14, y + 14, WOOD);
            fb.draw_line(x + 14, y + 3, x + 3, y + 14, WOOD);
        }
    }
    typography::draw_left(
        &mut faces.data,
        fb,
        &format!("{} places libres", CAPACITY - e.used()),
        34,
        468,
        10.0,
        PAPER,
    );
    for (i, color) in GOODS_COLOR.iter().enumerate() {
        fb.fill_rect(250 + i as i32 * 32, 466, 14, 10, *color);
        typography::draw_left(
            &mut faces.data,
            fb,
            &e.cargo()[i].to_string(),
            266 + i as i32 * 32,
            467,
            10.0,
            PAPER,
        );
    }
}

fn market_order(fb: &mut Framebuffer, app: &App) {
    let e = &app.economy;
    let buying = app.market_side == Side::Buy;
    let mut faces = typefaces();
    fb.fill_rect(398, 87, 548, 244, MARKET_SHADOW);
    fb.fill_rect(392, 82, 548, 244, PARCHMENT);
    fb.draw_rect(392, 82, 548, 244, SEPIA);
    fb.draw_rect(393, 83, 546, 242, PARCHMENT_DARK);
    typography::draw_left(
        &mut faces.title,
        fb,
        GOODS[app.market_good],
        408,
        92,
        22.0,
        INK_DARK,
    );
    typography::draw_right(
        &mut faces.data,
        fb,
        "Tab : achat / vente",
        926,
        100,
        10.0,
        SEPIA_LIGHT,
    );
    for (x, name, active) in [(408, "Acheter", buying), (672, "Vendre", !buying)] {
        let color = if active { ACTIVE_GREEN } else { PARCHMENT_DARK };
        fb.fill_rect(x, 120, 250, 34, color);
        fb.draw_rect(x, 120, 250, 34, SEPIA);
        typography::draw_center(
            &mut faces.data,
            fb,
            name,
            x + 125,
            128,
            17.0,
            if active { PAPER } else { SEPIA },
        );
    }
    typography::draw_left(
        &mut faces.data,
        fb,
        "Quantité (gauche/droite, Maj x5)",
        408,
        164,
        10.0,
        SEPIA_LIGHT,
    );
    typography::draw_left(
        &mut faces.data,
        fb,
        if buying { "À payer" } else { "À recevoir" },
        684,
        164,
        10.0,
        SEPIA_LIGHT,
    );
    fb.fill_rect(408, 180, 46, 34, PARCHMENT_DARK);
    fb.fill_rect(565, 180, 46, 34, PARCHMENT_DARK);
    fb.draw_rect(408, 180, 46, 34, SEPIA);
    fb.draw_rect(565, 180, 46, 34, SEPIA);
    typography::draw_center(&mut faces.data, fb, "-", 431, 183, 25.0, INK_DARK);
    typography::draw_center(&mut faces.data, fb, "+", 588, 183, 25.0, INK_DARK);
    typography::draw_center(
        &mut faces.data,
        fb,
        &app.market_quantity.to_string(),
        510,
        184,
        25.0,
        INK_DARK,
    );
    let quote = app.market_quote();
    match quote {
        Ok(q) => {
            let after = if buying {
                e.cash() - q.total()
            } else {
                e.cash() + q.total()
            };
            coin(fb, 682, 196);
            typography::draw_left(
                &mut faces.data,
                fb,
                &q.total().to_string(),
                704,
                184,
                25.0,
                BORDEAUX,
            );
            let gain = app
                .market_gain()
                .map_or_else(String::new, |gain| format!("   Gain : {gain:+} OR"));
            typography::draw_left(
                &mut faces.data,
                fb,
                &format!("Or après : {after}{gain}"),
                408,
                226,
                16.0,
                INK_DARK,
            );
        }
        Err(error) => {
            typography::draw_left(&mut faces.data, fb, "--", 704, 184, 25.0, SEPIA_LIGHT);
            typography::draw_left(
                &mut faces.story,
                fb,
                error.message(),
                408,
                224,
                14.0,
                BORDEAUX,
            );
        }
    }
    let ready = quote.is_ok();
    fb.fill_rect(
        408,
        252,
        516,
        34,
        if ready { ACTIVE_GREEN } else { PARCHMENT_DARK },
    );
    fb.draw_rect(
        408,
        252,
        516,
        34,
        if ready { ACTIVE_GREEN } else { SEPIA_LIGHT },
    );
    let action = if !ready {
        "Transaction indisponible".to_owned()
    } else if buying {
        format!("{} : acheter", app.controls.action_short_label(INTERACT))
    } else {
        format!("{} : vendre", app.controls.action_short_label(INTERACT))
    };
    typography::draw_center(
        &mut faces.data,
        fb,
        &action,
        666,
        262,
        15.0,
        if ready { PAPER } else { SEPIA_LIGHT },
    );
    if !app.market_feedback.is_empty() {
        typography::draw_left(
            &mut faces.story,
            fb,
            &app.market_feedback,
            408,
            300,
            14.0,
            BORDEAUX,
        );
    } else {
        typography::draw_left(
            &mut faces.story,
            fb,
            "Le total tient compte de tout le lot.",
            408,
            300,
            14.0,
            SEPIA_LIGHT,
        );
    }
}

fn market_logbook(fb: &mut Framebuffer, app: &App, port: usize) {
    let e = &app.economy;
    let good = app.market_good;
    let mut faces = typefaces();
    fb.fill_rect(398, 341, 548, 154, MARKET_SHADOW);
    fb.fill_rect(392, 336, 548, 154, INK);
    fb.draw_rect(392, 336, 548, 154, GOLD);
    typography::draw_left(
        &mut faces.title,
        fb,
        &format!("Carnet de course - {}", GOODS[good]),
        408,
        343,
        18.0,
        GOLD,
    );
    typography::draw_left(
        &mut faces.data,
        fb,
        "Prix observés - non garantis à l'arrivée",
        408,
        368,
        9.0,
        MUTED,
    );
    for (row, (i, p)) in PORTS
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != port)
        .enumerate()
    {
        let y = 386 + row as i32 * 47;
        fb.fill_rect(408, y, 516, 42, PANEL);
        fb.draw_rect(408, y, 516, 42, Pixel::rgb(57, 76, 73));
        typography::draw_left(&mut faces.title, fb, p.name, 418, y + 2, 14.0, PAPER);
        if let Some(o) = e.observation(i) {
            let age = e.day() - o.day;
            typography::draw_right(
                &mut faces.data,
                fb,
                &format!("vu il y a {age} j"),
                914,
                y + 6,
                8.5,
                MUTED,
            );
            typography::draw_left(
                &mut faces.data,
                fb,
                &format!("Achat {}", price(o.buy[good])),
                418,
                y + 22,
                14.0,
                GOLD,
            );
            let interesting = matches!(
                (e.marginal(port, good, Side::Buy), o.sell[good]),
                (Some(buy), Some(sell)) if sell > buy
            );
            typography::draw_left(
                &mut faces.data,
                fb,
                &format!("Vente {}", price(o.sell[good])),
                548,
                y + 22,
                14.0,
                if interesting { ACTIVE_GREEN } else { PAPER },
            );
            if interesting {
                typography::draw_left(
                    &mut faces.data,
                    fb,
                    "piste !",
                    846,
                    y + 25,
                    8.5,
                    ACTIVE_GREEN,
                );
            }
        } else {
            typography::draw_left(
                &mut faces.story,
                fb,
                "À explorer - prix inconnus",
                418,
                y + 18,
                13.0,
                MUTED,
            );
        }
    }
}

fn market(fb: &mut Framebuffer, app: &App, port: usize) {
    let e = &app.economy;
    fb.clear(INK);
    fb.fill_rect(0, 0, 960, 76, LEATHER);
    for y in (4..76).step_by(9) {
        fb.draw_line(0, y, 959, y, Pixel::rgb(62, 40, 29));
    }
    fb.fill_rect(0, 68, 960, 8, LEATHER_LIGHT);
    fb.draw_line(0, 75, 959, 75, GOLD);
    {
        let mut faces = typefaces();
        typography::draw_left(&mut faces.title, fb, "Marché", 22, 8, 34.0, PAPER);
        typography::draw_left(&mut faces.title, fb, PORTS[port].name, 24, 46, 20.0, GOLD);
        let name_w = typography::width(&mut faces.title, PORTS[port].name, 20.0);
        typography::draw_left(
            &mut faces.data,
            fb,
            PORTS[port].title,
            24 + name_w + 12,
            53,
            10.0,
            MUTED,
        );
        let title_w = typography::width(&mut faces.data, PORTS[port].title, 10.0);
        typography::draw_left(
            &mut faces.story,
            fb,
            PORTS[port].motto,
            24 + name_w + 12 + title_w + 14,
            50,
            13.5,
            PAPER,
        );
        coin(fb, 600, 24);
        typography::draw_left(
            &mut faces.data,
            fb,
            &format!("{} OR", e.cash()),
            622,
            10,
            22.0,
            GOLD,
        );
        typography::draw_left(
            &mut faces.data,
            fb,
            &format!("Jour {}", e.day()),
            622,
            44,
            11.0,
            PAPER,
        );
    }
    for good in 0..GOODS.len() {
        market_card(fb, app, port, good);
    }
    market_cargo(fb, app);
    market_order(fb, app);
    market_logbook(fb, app, port);
    {
        let mut faces = typefaces();
        let line1 = format!(
            "{} / {} : choisir   |   {} / {} : quantité (Maj x5)   |   {} : achat / vente",
            app.controls.primary_label(SAILS_RAISE),
            app.controls.primary_label(SAILS_LOWER),
            app.controls.primary_label(STEER_LEFT),
            app.controls.primary_label(STEER_RIGHT),
            app.controls.primary_label(SWITCH_SIDE),
        );
        typography::draw_left(&mut faces.data, fb, &line1, 20, 493, 11.0, PAPER);
        let line2 = format!(
            "{} : confirmer   |   {} : quitter le marché   |   {} : nouvelle partie",
            app.controls.primary_label(INTERACT),
            app.controls.primary_label(PAUSE),
            app.controls.primary_label(RESET),
        );
        typography::draw_left(&mut faces.data, fb, &line2, 20, 507, 10.0, MUTED);
        typography::draw_left(&mut faces.story, fb, &voyage_hint(app), 20, 519, 13.5, GOLD);
        typography::draw_right(
            &mut faces.data,
            fb,
            app.sound_level().label(),
            940,
            523,
            9.0,
            MUTED,
        );
    }
}

fn journal(fb: &mut Framebuffer, app: &App) {
    let mut faces = typefaces();
    fb.clear(LEATHER);
    for y in (0..540).step_by(7) {
        fb.draw_line(0, y, 959, y, Pixel::rgb(62, 40, 29));
    }
    fb.fill_rect(50, 25, 880, 504, Pixel::rgb(30, 20, 17));
    fb.fill_rect(44, 18, 876, 504, PARCHMENT);
    fb.draw_rect(44, 18, 876, 504, SEPIA);
    fb.draw_rect(49, 23, 866, 494, SEPIA_LIGHT);
    fb.fill_rect(44, 18, 22, 504, WOOD);
    for y in (26..518).step_by(16) {
        fb.draw_line(52, y, 58, y + 4, GOLD);
    }
    typography::draw_left(
        &mut faces.title,
        fb,
        "Journal de bord",
        88,
        28,
        40.0,
        INK_DARK,
    );
    typography::draw_left(
        &mut faces.story,
        fb,
        "Archipel des Trois Vents - carnet du capitaine",
        90,
        76,
        17.0,
        SEPIA,
    );
    typography::draw_right(
        &mut faces.data,
        fb,
        "H / North / Échap : fermer",
        902,
        36,
        10.5,
        SEPIA_LIGHT,
    );
    fb.draw_line(88, 102, 902, 102, SEPIA_LIGHT);

    let known = app.known_lore();
    for (row, lore) in known.iter().enumerate() {
        let y = 108 + row as i32 * 51;
        if y + 50 > fb.height() as i32 - 44 {
            break;
        }
        lore_emblem(fb, 92, y + 13, *lore);
        typography::draw_left(
            &mut faces.title,
            fb,
            lore.title(),
            122,
            y + 3,
            19.0,
            INK_DARK,
        );
        typography::draw_right(
            &mut faces.data,
            fb,
            lore.source(),
            900,
            y + 8,
            9.5,
            SEPIA_LIGHT,
        );
        typography::draw_left(
            &mut faces.story,
            fb,
            lore.definition(),
            122,
            y + 23,
            15.5,
            INK_DARK,
        );
        typography::draw_left(
            &mut faces.story,
            fb,
            &format!("Dans le jeu : {}", lore.in_game()),
            122,
            y + 40,
            13.0,
            SEPIA,
        );
        for x in (122..898).step_by(9) {
            fb.draw(x, y + 50, SEPIA_LIGHT);
        }
    }
    if known.len() <= 4 {
        compass_rose(fb, 840, 390, 38);
        typography::draw_left(
            &mut faces.story,
            fb,
            "Le monde est un livre.",
            690,
            438,
            17.0,
            SEPIA_LIGHT,
        );
    }
    typography::draw_left(
        &mut faces.story,
        fb,
        &voyage_hint(app),
        88,
        481,
        15.0,
        Pixel::rgb(146, 102, 44),
    );
    typography::draw_right(
        &mut faces.data,
        fb,
        &format!("Échap / H : retour   -   {}", app.sound_level().label()),
        900,
        484,
        9.5,
        SEPIA_LIGHT,
    );
    typography::draw_left(
        &mut faces.data,
        fb,
        "Chaque notion s'ajoute ici quand vous la rencontrez en jouant.",
        88,
        499,
        9.5,
        SEPIA_LIGHT,
    );
}

fn lore_emblem(fb: &mut Framebuffer, x: i32, y: i32, lore: Lore) {
    let brass = Pixel::rgb(170, 128, 50);
    match lore {
        Lore::Cabotage => {
            fb.fill_rect(x + 1, y + 11, 15, 4, SEPIA);
            fb.draw_line(x + 8, y + 11, x + 8, y + 1, SEPIA);
            fb.fill_rect(x + 9, y + 2, 5, 7, PARCHMENT_DARK);
            fb.fill_rect(x + 2, y + 3, 4, 6, PARCHMENT_DARK);
        }
        Lore::Fret => {
            fb.fill_rect(x + 2, y + 2, 13, 14, SEPIA);
            fb.fill_rect(x + 3, y + 3, 11, 12, PARCHMENT_DARK);
            fb.draw_line(x + 2, y + 6, x + 14, y + 6, brass);
            fb.draw_line(x + 2, y + 11, x + 14, y + 11, brass);
        }
        Lore::Exclusif => {
            fb.fill_circle(x + 8, y + 9, 8, SEPIA);
            fb.fill_circle(x + 8, y + 8, 6, brass);
            fb.fill_circle(x + 8, y + 7, 3, PARCHMENT);
        }
        Lore::Amer => {
            fb.fill_rect(x + 5, y + 5, 7, 11, PARCHMENT_DARK);
            fb.fill_rect(x + 4, y + 4, 9, 2, BORDEAUX);
            fb.fill_rect(x + 6, y + 1, 5, 3, brass);
            fb.draw_line(x, y + 8, x + 4, y + 8, brass);
            fb.draw_line(x + 12, y + 8, x + 16, y + 8, brass);
        }
        Lore::Flibustier => {
            fb.draw_line(x + 4, y + 15, x + 4, y + 1, SEPIA);
            fb.fill_rect(x + 5, y + 2, 9, 5, BORDEAUX);
            fb.draw_line(x + 1, y + 12, x + 8, y + 5, SEPIA);
            fb.draw_line(x + 14, y + 12, x + 7, y + 5, SEPIA);
        }
        Lore::LettreDeMarque => {
            fb.fill_rect(x + 2, y + 2, 13, 13, PARCHMENT_DARK);
            fb.draw_rect(x + 2, y + 2, 13, 13, SEPIA);
            fb.fill_rect(x + 4, y + 5, 9, 2, SEPIA);
            fb.fill_rect(x + 4, y + 9, 9, 2, SEPIA);
            fb.fill_circle(x + 12, y + 12, 3, BORDEAUX);
        }
        Lore::ChassePartie => {
            fb.draw_line(x + 8, y + 1, x + 8, y + 16, brass);
            fb.draw_line(x + 1, y + 8, x + 16, y + 8, brass);
            fb.draw_line(x + 3, y + 3, x + 13, y + 13, SEPIA);
            fb.draw_line(x + 13, y + 3, x + 3, y + 13, SEPIA);
            fb.fill_circle(x + 8, y + 8, 3, PARCHMENT);
        }
    }
}

fn intro(fb: &mut Framebuffer, app: &App) {
    let x = 96;
    let y = 48;
    let w = 768;
    let h = 342;
    let mut faces = typefaces();
    fb.fill_rect(x + 6, y + 6, w as u32, h as u32, Pixel::rgb(20, 13, 10));
    fb.fill_rect(x, y, w as u32, h as u32, LEATHER);
    fb.fill_rect(x + 8, y + 8, (w - 16) as u32, (h - 16) as u32, PARCHMENT);
    fb.draw_rect(x + 8, y + 8, (w - 16) as u32, (h - 16) as u32, SEPIA);
    fb.draw_rect(
        x + 12,
        y + 12,
        (w - 24) as u32,
        (h - 24) as u32,
        SEPIA_LIGHT,
    );
    typography::draw_left(
        &mut faces.title,
        fb,
        "Pirates Reborn",
        x + 36,
        y + 24,
        40.0,
        INK_DARK,
    );
    typography::draw_left(
        &mut faces.story,
        fb,
        "Premier Voyage - Archipel des Trois Vents",
        x + 38,
        y + 68,
        19.0,
        SEPIA,
    );
    fb.draw_line(x + 36, y + 94, x + w - 37, y + 94, SEPIA_LIGHT);
    typography::draw_left(
        &mut faces.story,
        fb,
        "Vous êtes capitaine d'un navire marchand.",
        x + 38,
        y + 104,
        20.0,
        INK_DARK,
    );
    let steps = [
        "1. Au port : ouvrez le marché (Entrée) et achetez une cargaison.",
        "2. En mer : hissez les voiles (Haut), tournez (Gauche / Droite).",
        "3. Ailleurs : vendez-la dans un autre port pour gagner de l'or.",
    ];
    for (index, step) in steps.iter().enumerate() {
        fb.fill_rect(x + 38, y + 139 + index as i32 * 22, 5, 5, GOLD);
        typography::draw_left(
            &mut faces.story,
            fb,
            step,
            x + 52,
            y + 134 + index as i32 * 22,
            16.0,
            SEPIA,
        );
    }
    typography::draw_left(
        &mut faces.data,
        fb,
        "Le vent pousse vers l'est. Le HUD indique cap, vitesse, vent et port proche.",
        x + 38,
        y + 204,
        11.0,
        SEPIA_LIGHT,
    );
    typography::draw_left(
        &mut faces.data,
        fb,
        "H : journal | M : carte | S : son | Échap : pause | R : nouvelle partie",
        x + 38,
        y + 220,
        11.0,
        SEPIA_LIGHT,
    );
    fb.fill_rect(x + 36, y + 246, w as u32 - 72, 38, GOLD);
    fb.draw_rect(x + 36, y + 246, w as u32 - 72, 38, SEPIA);
    typography::draw_center(
        &mut faces.data,
        fb,
        "Entrée / South : prendre la barre",
        x + w / 2,
        y + 254,
        18.0,
        INK_DARK,
    );
    if let Some(port) = app.docked_port() {
        typography::draw_left(
            &mut faces.story,
            fb,
            PORTS[port].motto,
            x + 38,
            y + 296,
            15.0,
            SEPIA,
        );
    }
    let hud_y = fb.height() as i32 - HUD_HEIGHT as i32;
    fb.fill_rect(0, hud_y, fb.width(), HUD_HEIGHT, INK);
    fb.draw_line(0, hud_y, fb.width() as i32 - 1, hud_y, GOLD);
    fb.draw_line(0, hud_y + 2, fb.width() as i32 - 1, hud_y + 2, WOOD);
    typography::draw_left(
        &mut faces.title,
        fb,
        "Pirates Reborn",
        20,
        hud_y + 16,
        25.0,
        GOLD,
    );
    typography::draw_left(
        &mut faces.story,
        fb,
        "Un jeu de cabotage, de commerce et de découvertes dans les Caraïbes.",
        20,
        hud_y + 48,
        15.0,
        PAPER,
    );
    typography::draw_left(
        &mut faces.data,
        fb,
        "Clavier : flèches, Entrée, Tab, H, M, S, Échap, R - Manette : D-pad, Sud, Nord, Ouest, Start.",
        20,
        hud_y + 68,
        10.0,
        MUTED,
    );
}

fn pause_panel(fb: &mut Framebuffer, app: &App) {
    let x = fb.width() as i32 / 2 - 250;
    let y = 100;
    let w = 500;
    let h = 200;
    let mut faces = typefaces();
    fb.fill_rect(x + 5, y + 5, w as u32, h as u32, Pixel::rgb(5, 15, 21));
    fb.fill_rect(x, y, w as u32, h as u32, INK);
    fb.draw_rect(x, y, w as u32, h as u32, GOLD);
    fb.draw_rect(
        x + 4,
        y + 4,
        (w - 8) as u32,
        (h - 8) as u32,
        Pixel::rgb(57, 76, 73),
    );
    typography::draw_center(&mut faces.title, fb, "PAUSE", x + w / 2, y + 14, 32.0, GOLD);
    fb.draw_line(x + 24, y + 54, x + w - 25, y + 54, Pixel::rgb(57, 76, 73));
    typography::draw_left(
        &mut faces.data,
        fb,
        &format!(
            "{} / {} : barre   |   {} / {} : voiles   |   {} : marché",
            app.controls.primary_label(STEER_LEFT),
            app.controls.primary_label(STEER_RIGHT),
            app.controls.primary_label(SAILS_LOWER),
            app.controls.primary_label(SAILS_RAISE),
            app.controls.primary_label(INTERACT)
        ),
        x + 24,
        y + 66,
        12.0,
        PAPER,
    );
    typography::draw_left(
        &mut faces.data,
        fb,
        &format!(
            "{} : journal   |   {} : carte   |   {} : reprendre",
            app.controls.primary_label(JOURNAL),
            app.controls.primary_label(CHART),
            app.controls.primary_label(PAUSE)
        ),
        x + 24,
        y + 84,
        12.0,
        PAPER,
    );
    typography::draw_left(
        &mut faces.data,
        fb,
        &format!(
            "{} : nouvelle partie   |   {} : {}",
            app.controls.primary_label(RESET),
            app.controls.primary_label(SOUND),
            app.sound_level().label()
        ),
        x + 24,
        y + 102,
        12.0,
        PAPER,
    );
    if let Some(port) = app.docked_port() {
        typography::draw_left(
            &mut faces.story,
            fb,
            PORTS[port].motto,
            x + 24,
            y + 132,
            15.0,
            GOLD,
        );
    } else {
        typography::draw_left(
            &mut faces.story,
            fb,
            &voyage_hint(app),
            x + 24,
            y + 132,
            15.0,
            GOLD,
        );
    }
    typography::draw_left(
        &mut faces.story,
        fb,
        "Options, audio et commandes depuis le menu de pause.",
        x + 24,
        y + 162,
        13.0,
        MUTED,
    );
}

fn world_view(fb: &mut Framebuffer, app: &App) {
    let sea_h = fb.height() - HUD_HEIGHT;
    let origin = camera_for(app.sim.position, fb.width(), sea_h);
    let cx = ((origin[0] + SCALE / 2).div_euclid(SCALE)) as i32;
    let cy = ((origin[1] + SCALE / 2).div_euclid(SCALE)) as i32;
    ocean(fb, cx, cy, sea_h as i32, app.sim.ticks);
    fb.draw_rect(
        -cx,
        -cy,
        WORLD[0] as u32,
        WORLD[1] as u32,
        Pixel::rgb(28, 95, 111),
    );
    for art in island_art() {
        fb.draw_image(art.origin[0] - cx, art.origin[1] - cy, &art.image);
    }
    sea_sites(fb, app, cx, cy, sea_h as i32);
    ports(fb, cx, cy, sea_h as i32, app.sim.ticks);
    wake(fb, app, cx, cy);
    for island in ISLANDS {
        let x = island.rect[0] as i32 + 20 - cx;
        let y = island.rect[1] as i32 - 25 - cy;
        if (4..fb.width() as i32 - 150).contains(&x) && (10..sea_h as i32 - 15).contains(&y) {
            label(fb, x, y, island.name, MUTED);
        }
    }
}

fn ship_at(fb: &mut Framebuffer, app: &App, cx: i32, cy: i32) {
    let x = ((app.sim.position[0] + SCALE / 2) / SCALE) as i32 - cx;
    let y = ((app.sim.position[1] + SCALE / 2) / SCALE) as i32 - cy;
    fb.draw_line(x - 12, y + 5, x + 10, y + 5, Pixel::rgb(8, 52, 68));
    fb.draw_line(x - 8, y + 8, x + 7, y + 8, Pixel::rgb(8, 52, 68));
    if app.sim.sails {
        let [dx, dy] = HEADINGS[usize::from(app.sim.heading)];
        for side in [-1_i64, 1_i64] {
            let sx = x - (dx * 7 / SCALE) as i32 - (dy * 5 * side / SCALE) as i32;
            let sy = y - (dy * 7 / SCALE) as i32 + (dx * 5 * side / SCALE) as i32;
            fb.draw_line(sx, sy, sx - 3, sy + 1, FOAM);
        }
    }
    ship(fb, x, y, app.sim.heading, app.sim.sails);
}

pub fn scene(fb: &mut Framebuffer, app: &App) {
    if let Some(port) = app.market_port {
        market(fb, app, port);
        return;
    }
    if app.journal_open {
        journal(fb, app);
        return;
    }
    if app.chart_open {
        chart(fb, app);
        hud(fb, app);
        return;
    }
    let sea_h = fb.height() - HUD_HEIGHT;
    let origin = camera_for(app.sim.position, fb.width(), sea_h);
    let cx = ((origin[0] + SCALE / 2).div_euclid(SCALE)) as i32;
    let cy = ((origin[1] + SCALE / 2).div_euclid(SCALE)) as i32;
    if app.intro {
        world_view(fb, app);
        intro(fb, app);
        return;
    }
    world_view(fb, app);
    port_edge_markers(fb, app, cx, cy, sea_h as i32);
    voyage_panel(fb, app);
    notice_banner(fb, app);
    port_welcome(fb, app);
    // Draw after every world overlay; camera margins keep it above the HUD.
    ship_at(fb, app, cx, cy);
    if app.paused && !app.menu.active() {
        pause_panel(fb, app);
    }
    hud(fb, app);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn market_icons_are_distinct_and_drawn_inside_their_tiles() {
        let mut sprites = Vec::new();
        for good in 0..GOODS.len() {
            let mut fb = Framebuffer::new(72, 72);
            fb.clear(INK);
            good_icon(&mut fb, 4, 4, good, 4);
            let mut colored = 0;
            for y in 0..72 {
                for x in 0..72 {
                    if fb.pixel(x, y) != Some(INK) {
                        assert!((4..68).contains(&x) && (4..68).contains(&y));
                        colored += 1;
                    }
                }
            }
            assert!(colored > 500);
            assert!(sprites.iter().all(|sprite| sprite != &fb));
            sprites.push(fb);
        }
    }

    #[test]
    fn market_cargo_and_disabled_action_reflect_real_quotes() {
        use crate::{
            app::Controls,
            navigation::{HEIGHT, WIDTH},
        };
        use std::time::Duration;

        let mut app = App::default();
        let mut fb = Framebuffer::new(WIDTH, HEIGHT);
        let confirm = Controls {
            market: true,
            ..Controls::default()
        };
        app.advance(Duration::ZERO, confirm);
        scene(&mut fb, &app);
        assert_eq!(fb.pixel(36, 417), Some(INK));
        assert_eq!(fb.pixel(370, 92), Some(PARCHMENT));
        assert_eq!(fb.pixel(910, 254), Some(ACTIVE_GREEN));
        app.advance(Duration::ZERO, confirm);
        scene(&mut fb, &app);
        assert_eq!(app.economy.cargo(), [1, 0, 0]);
        assert_eq!(fb.pixel(36, 417), Some(GOODS_COLOR[0]));
        assert_eq!(fb.pixel(57, 417), Some(INK));

        app.advance(
            Duration::ZERO,
            Controls {
                market_row: 1,
                market_side: true,
                ..Controls::default()
            },
        );
        assert!(app.market_quote().is_err());
        let before = app.economy.clone();
        scene(&mut fb, &app);
        assert_eq!(fb.pixel(370, 188), Some(PARCHMENT));
        assert_eq!(fb.pixel(370, 92), Some(PARCHMENT_DARK));
        assert_eq!(fb.pixel(910, 254), Some(PARCHMENT_DARK));
        app.advance(Duration::ZERO, confirm);
        assert_eq!(app.economy, before);
    }

    #[test]
    fn cached_terrain_and_town_footprints_match_solid_geometry() {
        for town in TOWNS {
            for (x, y, tower) in town {
                for yy in y - 12..=y + if tower { 30 } else { 18 } {
                    for xx in x - 2..=x + 20 {
                        assert!(
                            land_contains([i64::from(xx), i64::from(yy)]),
                            "building at {x},{y}, outside at {xx},{yy}"
                        );
                    }
                }
            }
        }
        for art in island_art() {
            for y in 0..art.image.height() {
                for x in 0..art.image.width() {
                    let p = [
                        i64::from(art.origin[0]) + i64::from(x),
                        i64::from(art.origin[1]) + i64::from(y),
                    ];
                    if !land_contains(p) {
                        let offset = ((y * art.image.width() + x) * 4) as usize;
                        let c = &art.image.as_rgba8()[offset..offset + 4];
                        assert!(
                            c[3] == 0
                                || [
                                    [156, 219, 205, 255],
                                    [35, 147, 143, 255],
                                    [22, 112, 126, 255],
                                    [16, 85, 109, 255]
                                ]
                                .iter()
                                .any(|water| c == water),
                            "solid decoration outside coastline: {p:?}"
                        );
                    }
                }
            }
        }
    }
}
