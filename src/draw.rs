//! Original, code-drawn maritime pixel art. No presentation value enters physics.
use crate::{
    app::{App, FirstVoyage, Lore, NOTICE_MS},
    controls::{
        CHART, INTERACT, JOURNAL, PAUSE, RESET, SAILS_LOWER, SAILS_RAISE, SOUND, STEER_LEFT,
        STEER_RIGHT, SWITCH_SIDE, TAVERN,
    },
    economy::{CAPACITY, GOODS, Side},
    interface::{
        CHART_BACK, CHART_BUTTON, INTRO_START, JOURNAL_BACK, JOURNAL_BUTTON, MARKET_BACK,
        MARKET_BUTTON, MARKET_BUY_TAB, MARKET_CONFIRM, MARKET_MINUS, MARKET_MINUS5, MARKET_PLUS,
        MARKET_PLUS5, MARKET_QTY, MARKET_SELL_TAB, PAUSE_BUTTON, PORT_ART, PORT_CLOSE, PORT_MARKET,
        PORT_PANEL, PORT_TAVERN, TAVERN_BACK, TAVERN_BUTTON, TAVERN_PRIMARY, TAVERN_SECONDARY,
        tavern_speaker_rect,
    },
    navigation::{
        HEADING_NAMES, HEADINGS, HUD_HEIGHT, ISLANDS, PORTS, SCALE, SEA_SITES, SeaSiteKind, WORLD,
        camera_for, land_contains,
    },
    tavern::{self, CHARACTER_COUNT, MARA},
    typography::{self, typefaces},
};
use gotoo_pixel_engine::{
    Framebuffer, Image, ImageFilter, ImageFit, ImageRegion, Pixel, Rect, outline_text::OutlineFont,
};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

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

/// A logical 960 x 540 pen over a framebuffer of any 16:9 resolution.
/// Coordinates, line thickness, sprites and outline text are all drawn at the
/// physical resolution of the framebuffer instead of magnifying a 960 x 540 image.
type ShipSpriteCache = Mutex<HashMap<(u32, u8, bool, u8), &'static Image>>;
type PortArtCache = Mutex<HashMap<(usize, u32, u32), Image>>;

struct View<'a> {
    fb: &'a mut Framebuffer,
    scale: f32,
    brush: i32,
    offset: [i32; 2],
}

impl<'a> View<'a> {
    fn new(fb: &'a mut Framebuffer) -> Self {
        let scale = (fb.width() as f32 / 960.0).max(0.25);
        Self {
            fb,
            scale,
            brush: (scale.round() as i32).max(1),
            offset: [0, 0],
        }
    }

    fn nested(fb: &'a mut Framebuffer, scale: f32, offset: [i32; 2]) -> Self {
        Self {
            fb,
            scale,
            brush: (scale.round() as i32).max(1),
            offset,
        }
    }

    fn width(&self) -> i32 {
        (self.fb.width() as f32 / self.scale).round() as i32
    }

    fn height(&self) -> i32 {
        (self.fb.height() as f32 / self.scale).round() as i32
    }

    fn scale(&self) -> f32 {
        self.scale
    }

    fn x(&self, value: i32) -> i32 {
        ((value - self.offset[0]) as f32 * self.scale).round() as i32
    }

    fn y(&self, value: i32) -> i32 {
        ((value - self.offset[1]) as f32 * self.scale).round() as i32
    }

    fn len(&self, value: i32) -> u32 {
        ((value as f32 * self.scale).round().max(0.0)) as u32
    }

    fn clear(&mut self, color: Pixel) {
        self.fb.clear(color);
    }

    fn draw(&mut self, x: i32, y: i32, color: Pixel) {
        let (px, py) = (self.x(x), self.y(y));
        let size = self.brush.max(1) as u32;
        self.fb.fill_rect(px, py, size, size, color);
    }

    fn fill_rect(&mut self, x: i32, y: i32, width: i32, height: i32, color: Pixel) {
        self.fb.fill_rect(
            self.x(x),
            self.y(y),
            self.len(width),
            self.len(height),
            color,
        );
    }

    fn draw_rect(&mut self, x: i32, y: i32, width: i32, height: i32, color: Pixel) {
        let (px, py, pw, ph) = (self.x(x), self.y(y), self.len(width), self.len(height));
        let thickness = self.brush.max(1) as u32;
        if pw == 0 || ph == 0 {
            return;
        }
        let t = thickness.min(pw).min(ph);
        self.fb.fill_rect(px, py, pw, t, color);
        self.fb
            .fill_rect(px, py + ph.saturating_sub(t) as i32, pw, t, color);
        self.fb.fill_rect(px, py, t, ph, color);
        self.fb
            .fill_rect(px + pw.saturating_sub(t) as i32, py, t, ph, color);
    }

    fn draw_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: Pixel) {
        let (px0, py0, px1, py1) = (self.x(x0), self.y(y0), self.x(x1), self.y(y1));
        for offset in 0..self.brush.max(1) {
            self.fb
                .draw_line(px0 + offset, py0, px1 + offset, py1, color);
            self.fb
                .draw_line(px0, py0 + offset, px1, py1 + offset, color);
        }
    }

    fn draw_circle(&mut self, x: i32, y: i32, radius: i32, color: Pixel) {
        self.fb
            .draw_circle(self.x(x), self.y(y), self.len(radius), color);
    }

    fn fill_circle(&mut self, x: i32, y: i32, radius: i32, color: Pixel) {
        self.fb
            .fill_circle(self.x(x), self.y(y), self.len(radius), color);
    }

    fn draw_image_logical(&mut self, x: i32, y: i32, image: &Image) {
        self.fb.draw_image(self.x(x), self.y(y), image);
    }

    fn draw_image_centered(&mut self, x: i32, y: i32, image: &Image) {
        let px = self.x(x) - image.width() as i32 / 2;
        let py = self.y(y) - image.height() as i32 / 2;
        self.fb.draw_image(px, py, image);
    }

    fn draw_image_region_fit_logical(
        &mut self,
        image: &Image,
        region: ImageRegion,
        rect: Rect,
        fit: ImageFit,
        filter: ImageFilter,
    ) {
        self.fb.draw_image_region_fit(
            image,
            region,
            Rect {
                x: self.x(rect.x),
                y: self.y(rect.y),
                width: self.len(rect.width as i32),
                height: self.len(rect.height as i32),
            },
            fit,
            filter,
        );
    }

    fn draw_text_left(
        &mut self,
        font: &mut OutlineFont,
        text: &str,
        x: i32,
        y: i32,
        px: f32,
        color: Pixel,
    ) {
        typography::draw_left(
            font,
            self.fb,
            text,
            self.x(x),
            self.y(y),
            px * self.scale,
            color,
        );
    }

    fn draw_text_center(
        &mut self,
        font: &mut OutlineFont,
        text: &str,
        center_x: i32,
        y: i32,
        px: f32,
        color: Pixel,
    ) {
        typography::draw_center(
            font,
            self.fb,
            text,
            self.x(center_x),
            self.y(y),
            px * self.scale,
            color,
        );
    }

    fn draw_text_right(
        &mut self,
        font: &mut OutlineFont,
        text: &str,
        right: i32,
        y: i32,
        px: f32,
        color: Pixel,
    ) {
        typography::draw_right(
            font,
            self.fb,
            text,
            self.x(right),
            self.y(y),
            px * self.scale,
            color,
        );
    }

    fn raw_fb(&mut self) -> &mut Framebuffer {
        self.fb
    }
}

fn label_outlined(
    font: &mut OutlineFont,
    fb: &mut View,
    x: i32,
    y: i32,
    text: &str,
    px: f32,
    color: Pixel,
) {
    fb.draw_text_left(font, text, x + 1, y + 1, px, INK);
    fb.draw_text_left(font, text, x, y, px, color);
}

#[derive(Clone, Copy, Debug)]
struct ButtonState {
    hovered: bool,
    active: bool,
    enabled: bool,
}

impl ButtonState {
    const fn new(hovered: bool, active: bool) -> Self {
        Self {
            hovered,
            active,
            enabled: true,
        }
    }
}

fn ui_button_colors(state: ButtonState) -> (Pixel, Pixel, Pixel) {
    let ButtonState {
        hovered,
        active,
        enabled,
    } = state;
    if !enabled {
        (INK, Pixel::rgb(48, 68, 72), MUTED)
    } else if active {
        (GOLD, PAPER, INK)
    } else if hovered {
        (Pixel::rgb(28, 66, 74), PAPER, PAPER)
    } else {
        (PANEL, Pixel::rgb(120, 110, 78), PAPER)
    }
}

fn draw_ui_button(
    fb: &mut View,
    font: &mut OutlineFont,
    rect: Rect,
    label: &str,
    state: ButtonState,
    font_px: f32,
) {
    let (background, border, color) = ui_button_colors(state);
    fb.fill_rect(
        rect.x,
        rect.y,
        rect.width as i32,
        rect.height as i32,
        background,
    );
    fb.draw_rect(
        rect.x,
        rect.y,
        rect.width as i32,
        rect.height as i32,
        border,
    );
    if state.hovered && state.enabled && !state.active {
        fb.draw_rect(
            rect.x + 2,
            rect.y + 2,
            rect.width as i32 - 4,
            rect.height as i32 - 4,
            Pixel::rgb(248, 235, 198),
        );
    }
    let ty = rect.y + ((rect.height as i32 - font_px.round() as i32) / 2).max(0);
    fb.draw_text_center(
        font,
        label,
        rect.x + rect.width as i32 / 2,
        ty,
        font_px,
        color,
    );
}

fn ui_state(app: &App, action: gotoo_pixel_engine::ActionId) -> (bool, bool) {
    (
        app.pointer_hovered == Some(action),
        app.pointer_active == Some(action),
    )
}

// A stable texture hash, not procedural geography or simulation randomness.
fn grain(x: i32, y: i32) -> u32 {
    let v = (x as u32).wrapping_mul(0x45d9f3b) ^ (y as u32).wrapping_mul(0x119de1f3);
    (v ^ (v >> 16)).wrapping_mul(0x45d9f3b)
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

const GOODS_ATLAS_BYTES: &[u8] = include_bytes!("../assets/art/goods-atlas.png");
const GOODS_CELLS: [ImageRegion; 3] = [
    ImageRegion::new(0, 115, 395, 490),
    ImageRegion::new(395, 155, 459, 450),
    ImageRegion::new(854, 115, 400, 515),
];
const WORLD_ATLAS_BYTES: &[u8] = include_bytes!("../assets/art/world-atlas.png");
const WORLD_CELLS: [ImageRegion; 6] = [
    ImageRegion::new(20, 10, 472, 461),
    ImageRegion::new(532, 10, 470, 461),
    ImageRegion::new(1041, 29, 472, 442),
    ImageRegion::new(20, 507, 472, 501),
    ImageRegion::new(532, 507, 475, 501),
    ImageRegion::new(1123, 527, 355, 454),
];
const SHIP_ATLAS_BYTES: &[u8] = include_bytes!("../assets/art/ships-atlas.png");
const SLOOP_HIGH: ImageRegion = ImageRegion::new(210, 8, 290, 542);
const SLOOP_LOW: ImageRegion = ImageRegion::new(770, 8, 260, 542);
const BRIG_HIGH: ImageRegion = ImageRegion::new(185, 550, 340, 704);
const BRIG_LOW: ImageRegion = ImageRegion::new(744, 550, 316, 704);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShipKind {
    Sloop,
    Brig,
}

impl ShipKind {
    const fn index(self) -> u8 {
        match self {
            Self::Sloop => 0,
            Self::Brig => 1,
        }
    }

    const fn cell(self, sails: bool) -> ImageRegion {
        match (self, sails) {
            (Self::Sloop, true) => SLOOP_HIGH,
            (Self::Sloop, false) => SLOOP_LOW,
            (Self::Brig, true) => BRIG_HIGH,
            (Self::Brig, false) => BRIG_LOW,
        }
    }
}

fn goods_atlas() -> Option<&'static Image> {
    static ATLAS: OnceLock<Option<Image>> = OnceLock::new();
    ATLAS
        .get_or_init(|| Image::decode_png(GOODS_ATLAS_BYTES).ok())
        .as_ref()
}

fn world_atlas() -> Option<&'static Image> {
    static ATLAS: OnceLock<Option<Image>> = OnceLock::new();
    ATLAS
        .get_or_init(|| Image::decode_png(WORLD_ATLAS_BYTES).ok())
        .as_ref()
}

fn ship_atlas() -> Option<&'static Image> {
    static ATLAS: OnceLock<Option<Image>> = OnceLock::new();
    ATLAS
        .get_or_init(|| Image::decode_png(SHIP_ATLAS_BYTES).ok())
        .as_ref()
}

/// Rotated, down-sampled sloop cell from `ships-atlas.png`. The pivot is the
/// hull centre; bow points to the game heading (0 = East, 4 = South).
pub fn ship_sprite_image(heading: u8, sails: bool, height_px: u32) -> Option<&'static Image> {
    ship_sprite_for(ShipKind::Sloop, heading, sails, height_px)
}

/// Same rotation/pivot pipeline for any isolated ship cell of the atlas.
pub fn ship_sprite_for(
    kind: ShipKind,
    heading: u8,
    sails: bool,
    height_px: u32,
) -> Option<&'static Image> {
    static CACHE: OnceLock<ShipSpriteCache> = OnceLock::new();
    let atlas = ship_atlas()?;
    let height = height_px.max(12);
    let heading = heading % 16;
    let key = (height, heading, sails, kind.index());
    let mut cache = CACHE
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(image) = cache.get(&key) {
        return Some(*image);
    }
    let cell = kind.cell(sails);
    let scale = height as f32 / cell.height as f32;
    let width_px = cell.width as f32 * scale;
    let size = ((width_px * width_px + (height as f32) * (height as f32))
        .sqrt()
        .ceil() as u32)
        .max(height);
    let source = atlas.as_rgba8();
    let src_w = atlas.width() as i32;
    let pivot_x = cell.x as f32 + cell.width as f32 * 0.5;
    let pivot_y = cell.y as f32 + cell.height as f32 * 0.70;
    let theta = std::f32::consts::FRAC_PI_2 + (heading as f32) * std::f32::consts::PI / 8.0;
    let (sin, cos) = theta.sin_cos();
    let half = size as f32 / 2.0;
    let mut out = vec![0_u8; (size * size * 4) as usize];
    for py in 0..size {
        for px in 0..size {
            let dx = px as f32 - half + 0.5;
            let dy = py as f32 - half + 0.5;
            let sx = pivot_x + (dx * cos + dy * sin) / scale;
            let sy = pivot_y + (-dx * sin + dy * cos) / scale;
            let cell_left = cell.x as f32;
            let cell_top = cell.y as f32;
            let cell_right = (cell.x + cell.width) as f32;
            let cell_bottom = (cell.y + cell.height) as f32;
            if sx < cell_left || sy < cell_top || sx >= cell_right || sy >= cell_bottom {
                continue;
            }
            let x0 = sx.floor() as i32;
            let y0 = sy.floor() as i32;
            let fx = sx - x0 as f32;
            let fy = sy - y0 as f32;
            let mut weight_sum = 0.0_f32;
            let mut alpha_sum = 0.0_f32;
            let mut color_weight = 0.0_f32;
            let mut color = [0.0_f32; 3];
            for (ox, oy, weight) in [
                (0, 0, (1.0 - fx) * (1.0 - fy)),
                (1, 0, fx * (1.0 - fy)),
                (0, 1, (1.0 - fx) * fy),
                (1, 1, fx * fy),
            ] {
                let xx = x0 + ox;
                let yy = y0 + oy;
                if weight <= 0.0
                    || (xx as f32) < cell_left
                    || (yy as f32) < cell_top
                    || (xx as f32) >= cell_right
                    || (yy as f32) >= cell_bottom
                {
                    continue;
                }
                let index = ((yy as u32 * src_w as u32 + xx as u32) * 4) as usize;
                let sample = &source[index..index + 4];
                let alpha = f32::from(sample[3]);
                weight_sum += weight;
                alpha_sum += alpha * weight;
                let weighted = alpha * weight;
                color_weight += weighted;
                for channel in 0..3 {
                    color[channel] += f32::from(sample[channel]) * weighted;
                }
            }
            if weight_sum <= 0.0 || color_weight <= 0.5 {
                continue;
            }
            let index = ((py * size + px) * 4) as usize;
            let alpha = (alpha_sum / weight_sum).round().clamp(0.0, 255.0);
            let alpha = if alpha >= 250.0 {
                255.0
            } else if alpha < 8.0 {
                0.0
            } else {
                alpha
            };
            out[index] = (color[0] / color_weight).round().clamp(0.0, 255.0) as u8;
            out[index + 1] = (color[1] / color_weight).round().clamp(0.0, 255.0) as u8;
            out[index + 2] = (color[2] / color_weight).round().clamp(0.0, 255.0) as u8;
            out[index + 3] = alpha as u8;
        }
    }
    let image: &'static Image = Box::leak(Box::new(Image::from_rgba8(size, size, out).ok()?));
    cache.insert(key, image);
    Some(image)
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

fn sugar_canes(fb: &mut View, x: i32, y: i32) {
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

fn timber_stack(fb: &mut View, x: i32, y: i32) {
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

fn forge_mark(fb: &mut View, x: i32, y: i32) {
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
    ART.get_or_init(|| build_island_art(1.0))
}

fn with_island_art<R>(scale: f32, draw: impl FnOnce(&[IslandArt; 4]) -> R) -> R {
    if (scale - 1.0).abs() < 0.001 {
        return draw(island_art());
    }
    static CACHE: OnceLock<Mutex<HashMap<u32, [IslandArt; 4]>>> = OnceLock::new();
    let key = (scale * 1000.0).round() as u32;
    let mut cache = CACHE
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let entry = cache.entry(key).or_insert_with(|| build_island_art(scale));
    draw(entry)
}

fn build_island_art(scale: f32) -> [IslandArt; 4] {
    std::array::from_fn(|i| {
        let [x, y, w, h] = ISLANDS[i].rect;
        let logical_w = (w + 32) as usize;
        let logical_h = (h + 32) as usize;
        let origin = [x as i32 - 16, y as i32 - 16];
        let mut mask = vec![false; logical_w * logical_h];
        for yy in 0..logical_h {
            for xx in 0..logical_w {
                mask[yy * logical_w + xx] = land_contains([
                    i64::from(origin[0]) + xx as i64,
                    i64::from(origin[1]) + yy as i64,
                ]);
            }
        }
        // Manhattan distance to the opposite material: beaches and shallows
        // stay on their own side of the exact polygon silhouette.
        let mut distance = vec![1000_i32; logical_w * logical_h];
        for yy in 1..logical_h - 1 {
            for xx in 1..logical_w - 1 {
                let p = yy * logical_w + xx;
                if [p - 1, p + 1, p - logical_w, p + logical_w]
                    .iter()
                    .any(|&q| mask[p] != mask[q])
                {
                    distance[p] = 0;
                }
            }
        }
        for yy in 1..logical_h {
            for xx in 1..logical_w {
                let p = yy * logical_w + xx;
                distance[p] = distance[p]
                    .min(distance[p - 1] + 1)
                    .min(distance[p - logical_w] + 1);
            }
        }
        for yy in (0..logical_h - 1).rev() {
            for xx in (0..logical_w - 1).rev() {
                let p = yy * logical_w + xx;
                distance[p] = distance[p]
                    .min(distance[p + 1] + 1)
                    .min(distance[p + logical_w] + 1);
            }
        }

        let phys_w = ((w as f32 + 32.0) * scale).ceil().max(1.0) as u32;
        let phys_h = ((h as f32 + 32.0) * scale).ceil().max(1.0) as u32;
        let mut framebuffer = Framebuffer::new(phys_w, phys_h);
        // Each island has its own vegetation register: sugar plain, shipyard
        // woods, rocky forge island and the wild Dorsale ridge.
        let (sand, sand_light, grass_light, grass_mid, grass_dark, forest_dark) = match i {
            0 => (
                Pixel::rgb(238, 222, 163),
                Pixel::rgb(219, 201, 136),
                Pixel::rgb(120, 154, 72),
                Pixel::rgb(96, 137, 62),
                Pixel::rgb(76, 118, 55),
                Pixel::rgb(53, 95, 51),
            ),
            1 => (
                Pixel::rgb(236, 220, 162),
                Pixel::rgb(214, 195, 129),
                Pixel::rgb(108, 143, 66),
                Pixel::rgb(84, 124, 57),
                Pixel::rgb(64, 103, 50),
                Pixel::rgb(43, 82, 46),
            ),
            2 => (
                Pixel::rgb(239, 222, 158),
                Pixel::rgb(216, 196, 126),
                Pixel::rgb(126, 153, 78),
                Pixel::rgb(101, 131, 66),
                Pixel::rgb(80, 111, 58),
                Pixel::rgb(57, 88, 52),
            ),
            _ => (
                Pixel::rgb(236, 221, 164),
                Pixel::rgb(212, 193, 130),
                Pixel::rgb(100, 141, 64),
                Pixel::rgb(76, 120, 55),
                Pixel::rgb(57, 98, 49),
                Pixel::rgb(36, 75, 45),
            ),
        };
        for yy in 0..phys_h {
            for xx in 0..phys_w {
                let lx = ((xx as f32 / scale).floor() as usize).min(logical_w - 1);
                let ly = ((yy as f32 / scale).floor() as usize).min(logical_h - 1);
                let p = ly * logical_w + lx;
                let d = distance[p];
                let wx = origin[0] + lx as i32;
                let wy = origin[1] + ly as i32;
                let phys_x = ((origin[0] as f32 * scale).round() as i32) + xx as i32;
                let phys_y = ((origin[1] as f32 * scale).round() as i32) + yy as i32;
                let g = grain(phys_x / 3, phys_y / 2);
                let color = if mask[p] {
                    if d < 2 {
                        sand
                    } else if d < 5 + (g % 3) as i32 {
                        sand_light
                    } else {
                        // Layered organic vegetation noise (no repeating checker):
                        // big groves, mid clearings and fine dither, darker inland.
                        let big = grain(wx / 17 + i as i32 * 31, wy / 13 + 5) % 100;
                        let mid = grain(wx / 7 + 11, wy / 6 + i as i32 * 17) % 100;
                        let fine = grain(wx / 3 + 3, wy / 3 + 23) % 100;
                        let deep = d.min(26) as u32;
                        let value = big / 2 + mid / 3 + fine / 5 + deep * 2;
                        if value < 58 {
                            forest_dark
                        } else if value < 84 {
                            grass_dark
                        } else if value < 116 {
                            grass_mid
                        } else {
                            grass_light
                        }
                    }
                } else if d == 0 {
                    FOAM
                } else if d <= 2 + (g % 3) as i32 {
                    Pixel::rgb(35, 147, 143)
                } else if d <= 7 + (g % 4) as i32 {
                    Pixel::rgb(22, 112, 126)
                } else if d <= 12 + (g % 5) as i32 {
                    Pixel::rgb(16, 85, 109)
                } else {
                    Pixel::rgba(0, 0, 0, 0)
                };
                framebuffer.draw(xx as i32, yy as i32, color);
            }
        }
        {
            let mut view = View::nested(&mut framebuffer, scale, origin);
            let can_place = |lx: i32, ly: i32, half: i32| -> bool {
                if lx - half < 0
                    || ly - half < 0
                    || lx + half >= logical_w as i32
                    || ly + half >= logical_h as i32
                {
                    return false;
                }
                (-half..=half).all(|dy| {
                    (-half..=half).all(|dx| {
                        let xx = lx + dx;
                        let yy = ly + dy;
                        let p = yy as usize * logical_w + xx as usize;
                        mask[p] && distance[p] > 6
                    })
                })
            };
            let place_atlas = |view: &mut View, cell: usize, tx: i32, ty: i32, size: i32| -> bool {
                let lx = tx - origin[0];
                let ly = ty - origin[1];
                if !can_place(lx, ly, size / 2) {
                    return false;
                }
                let Some(atlas) = world_atlas() else {
                    return false;
                };
                view.draw_image_region_fit_logical(
                    atlas,
                    WORLD_CELLS[cell],
                    Rect {
                        x: tx - size / 2,
                        y: ty - size / 2,
                        width: size as u32,
                        height: size as u32,
                    },
                    ImageFit::Contain,
                    ImageFilter::Linear,
                );
                true
            };
            let center_x = origin[0] + (logical_w as i32) / 2;
            let center_y = origin[1] + (logical_h as i32) / 2;

            // Dense forest massifs first, then palm groves and rock outcrops.
            for (cell, dx, dy, size) in [
                (1, -72, -58, 36),
                (1, 0, -78, 40),
                (1, 72, -54, 34),
                (1, -58, 22, 38),
                (1, 54, 26, 36),
                (1, -10, 68, 34),
            ] {
                let _ = place_atlas(&mut view, cell, center_x + dx, center_y + dy, size);
            }
            for (cell, dx, dy, size) in [
                (0, -92, 8, 19),
                (0, 90, 2, 19),
                (0, -42, -92, 18),
                (0, 48, -90, 18),
                (0, -82, 72, 18),
                (0, 78, 70, 18),
                (0, 8, 12, 17),
            ] {
                let _ = place_atlas(&mut view, cell, center_x + dx, center_y + dy, size);
            }
            for (dx, dy, size) in [(-46, -20, 13), (36, 4, 15), (12, 50, 12), (-22, 48, 12)] {
                let _ = place_atlas(&mut view, 2, center_x + dx, center_y + dy, size);
            }

            // Themed production just outside each port town: sugar canes,
            // charpentier timber and forge marks. All stay strictly on land.
            if i < 3 {
                let (tx, ty, _) = TOWNS[i][0];
                for (ox, oy) in [(-38, 18), (34, 26), (-6, 42)] {
                    let px = tx + ox;
                    let py = ty + oy;
                    let lx = px - origin[0];
                    let ly = py - origin[1];
                    if !can_place(lx, ly, 8) {
                        continue;
                    }
                    match i {
                        0 => sugar_canes(&mut view, px, py),
                        1 => timber_stack(&mut view, px, py),
                        _ => forge_mark(&mut view, px, py),
                    }
                }
            }
            if i == 3 {
                // Grande Dorsale: wild interior, no town.
                for (ox, oy) in [(-40, 10), (42, -8), (6, 42), (-18, -44)] {
                    let px = center_x + ox;
                    let py = center_y + oy;
                    if can_place(px - origin[0], py - origin[1], 8) {
                        let _ = place_atlas(&mut view, 2, px, py, 13);
                    }
                }
            }
            if i == 1
                && can_place(1132 - origin[0], 232 - origin[1], 8)
                && let Some(atlas) = world_atlas()
            {
                view.draw_image_region_fit_logical(
                    atlas,
                    WORLD_CELLS[5],
                    Rect {
                        x: 1132 - 8,
                        y: 232 - 10,
                        width: 16,
                        height: 20,
                    },
                    ImageFit::Contain,
                    ImageFilter::Linear,
                );
            }
            if i < TOWNS.len() {
                let center_x = (TOWNS[i][0].0 + TOWNS[i][1].0 + TOWNS[i][2].0) / 3;
                let center_y = (TOWNS[i][0].1 + TOWNS[i][1].1 + TOWNS[i][2].1) / 3;
                let local_cx = center_x - origin[0];
                let local_cy = center_y - origin[1];
                if can_place(local_cx, local_cy, 15)
                    && let Some(atlas) = world_atlas()
                {
                    view.draw_image_region_fit_logical(
                        atlas,
                        WORLD_CELLS[3],
                        Rect {
                            x: center_x - 17,
                            y: center_y - 19,
                            width: 34,
                            height: 36,
                        },
                        ImageFit::Contain,
                        ImageFilter::Linear,
                    );
                } else {
                    for &(x, y, tower) in &TOWNS[i] {
                        building(&mut view, x, y, tower);
                    }
                }
            }
        }
        IslandArt {
            image: Image::from_rgba8(phys_w, phys_h, framebuffer.as_rgba8().to_vec())
                .expect("fixed island image"),
            origin,
        }
    })
}

fn ocean(fb: &mut View, cx: i32, cy: i32, sea_h: i32, ticks: u64) {
    fb.clear(SEA);
    let phase = (ticks / 8) as i32;
    // Broad, slow swell bands, anchored in the world and drifting with the clock.
    for gy in (cy - 80).div_euclid(74)..=(cy + sea_h + 80).div_euclid(74) {
        for gx in (cx - 160).div_euclid(148)..=(cx + fb.width() + 160).div_euclid(148) {
            let g = grain(gx * 5 + 13, gy * 5 + 29);
            let x = gx * 148 + (g % 78) as i32 - cx;
            let y = gy * 74 + ((g >> 8) % 46) as i32 - cy;
            let drift = (phase + (g >> 16) as i32).rem_euclid(26) - 13;
            let length = 28 + (g % 26) as i32;
            fb.draw_line(x + drift, y, x + drift + length, y, Pixel::rgb(15, 77, 100));
            fb.draw_line(
                x + drift + 12,
                y + 3,
                x + drift + length - 4,
                y + 3,
                Pixel::rgb(13, 70, 93),
            );
            if g.is_multiple_of(3) {
                fb.draw_line(
                    x + drift + 6,
                    y - 2,
                    x + drift + length / 2,
                    y - 2,
                    Pixel::rgb(38, 112, 130),
                );
            }
        }
    }
    // Fine jittered streaks, with independent phases and lengths.
    for gy in (cy - 40).div_euclid(31)..=(cy + sea_h + 40).div_euclid(31) {
        for gx in (cx - 50).div_euclid(43)..=(cx + fb.width() + 50).div_euclid(43) {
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

fn building(fb: &mut View, x: i32, y: i32, tower: bool) {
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
    fb.fill_rect(x + 6, y + h - 6, 4, 6, WOOD);
    fb.fill_rect(x + 2, y + 3, 3, 3, INK);
    fb.draw(x + 2, y + 3, GOLD);
    if tower {
        fb.fill_rect(x + 6, y + 3, 4, 6, INK);
        fb.draw_line(x + 8, y - 12, x + 8, y - 6, GOLD);
        fb.fill_rect(x + 9, y - 12, 6, 3, RED);
    }
}

fn ports(fb: &mut View, cx: i32, cy: i32, sea_h: i32, ticks: u64) {
    // Original clusters placed on land; piers are navigation markers, as in P1.
    for (i, port) in PORTS.iter().enumerate() {
        let x = port.position[0] as i32 - cx;
        let y = port.position[1] as i32 - cy;
        if x < -120 || x > fb.width() + 120 || y < -100 || y > sea_h + 100 {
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
                if (0..fb.width()).contains(&px) && (0..sea_h).contains(&py) {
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
                (x - name_w / 2).clamp(4, fb.width() - name_w - 4),
                y + 25,
                port.name,
                13.0,
                PAPER,
            );
            let title_w = typography::width(&mut faces.data, port.title, 9.0);
            label_outlined(
                &mut faces.data,
                fb,
                (x - title_w / 2).clamp(4, fb.width() - title_w - 4),
                y + 43,
                port.title,
                9.0,
                GOLD,
            );
        }
    }
}

fn sea_sites(fb: &mut View, app: &App, cx: i32, cy: i32, sea_h: i32) {
    let ticks = app.sim.ticks;
    for (index, site) in SEA_SITES.iter().enumerate() {
        let x = site.position[0] as i32 - cx;
        let y = site.position[1] as i32 - cy;
        if x < -40 || x > fb.width() + 40 || y < -30 || y > sea_h + 30 {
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
                (x - site_w / 2).clamp(4, fb.width() - site_w - 4),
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

fn port_edge_markers(fb: &mut View, app: &App, cx: i32, cy: i32, sea_h: i32) {
    let w = fb.width();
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
        fb.fill_rect(bx, by, tw + 14, 17, INK);
        fb.draw_rect(bx, by, tw + 14, 17, GOLD);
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
        fb.draw_text_left(&mut faces.data, &text, bx + 7, by + 2, 11.0, PAPER);
    }
}

fn wake(fb: &mut View, app: &App, cx: i32, cy: i32) {
    let speed = app.sim.effective_speed;
    let length = i64::from((4 + speed / 1200).clamp(4, 11));
    for &(p, tick, heading) in &app.wake {
        let age = app.sim.ticks - tick;
        let x = (p[0] / SCALE) as i32 - cx;
        let y = (p[1] / SCALE) as i32 - cy;
        let color = if age < 20 {
            FOAM
        } else if age < 46 {
            Pixel::rgb(56, 145, 151)
        } else {
            Pixel::rgb(26, 101, 119)
        };
        let radius = 2 + (age / 18) as i32;
        let [dx, dy] = HEADINGS[usize::from(heading)];
        for side in [-1_i64, 1_i64] {
            let px = x + (-dy * i64::from(radius) * side / SCALE) as i32;
            let py = y + (dx * i64::from(radius) * side / SCALE) as i32;
            fb.draw_line(
                px,
                py,
                px - (dx * length / SCALE) as i32,
                py - (dy * length / SCALE) as i32,
                color,
            );
        }
    }
}

fn compass(fb: &mut View, font: &mut OutlineFont, x: i32, y: i32, heading: u8) {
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
    fb.draw_text_center(font, "N", x, y - 25, 8.0, PAPER);
    fb.draw_text_center(font, "S", x, y + 14, 8.0, MUTED);
    fb.draw_text_center(font, "E", x + 19, y - 4, 8.0, MUTED);
    fb.draw_text_center(font, "O", x - 19, y - 4, 8.0, MUTED);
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

fn voyage_panel(fb: &mut View, app: &App) {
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
    fb.draw_text_left(&mut faces.story, &voyage_hint(app), 22, 32, 15.0, PAPER);
    fb.draw_text_left(&mut faces.data, &voyage_step(app), 22, 50, 9.5, MUTED);
}

fn notice_banner(fb: &mut View, app: &App) {
    let Some(notice) = &app.notice else {
        return;
    };
    // The voyage panel already carries this title; keep only the panel.
    if notice.title == "PREMIER VOYAGE ACCOMPLI" {
        return;
    }
    let width = 490;
    let x = fb.width() - width - 12;
    let y = 8;
    let mut faces = typefaces();
    fb.fill_rect(x, y, width, 62, INK);
    fb.draw_rect(x, y, width, 62, GOLD);
    fb.fill_rect(x + 1, y + 1, width - 2, 2, Pixel::rgb(57, 76, 73));
    label_outlined(
        &mut faces.title,
        fb,
        x + 12,
        y + 9,
        notice.title,
        17.0,
        GOLD,
    );
    fb.draw_text_left(&mut faces.story, &notice.text, x + 12, y + 30, 15.0, PAPER);
    fb.draw_text_left(
        &mut faces.data,
        "H : journal de bord",
        x + 12,
        y + 48,
        9.5,
        MUTED,
    );
    let progress = (notice.remaining_ms.min(NOTICE_MS) * 90 / NOTICE_MS) as i32;
    fb.fill_rect(x + width - 102, y + 13, 90, 4, PANEL);
    fb.fill_rect(x + width - 102, y + 13, progress, 4, GOLD);
}

fn port_source(port: usize) -> Option<&'static Image> {
    static BRISE: OnceLock<Option<Image>> = OnceLock::new();
    static PHARE: OnceLock<Option<Image>> = OnceLock::new();
    static ANSE: OnceLock<Option<Image>> = OnceLock::new();
    let slot = match port {
        0 => &BRISE,
        1 => &PHARE,
        _ => &ANSE,
    };
    slot.get_or_init(|| {
        let bytes: &[u8] = match port {
            0 => include_bytes!("../assets/art/port-brise.png"),
            1 => include_bytes!("../assets/art/port-phare.png"),
            _ => include_bytes!("../assets/art/port-anse.png"),
        };
        Image::decode_png(bytes).ok()
    })
    .as_ref()
}

fn with_port_art<R>(
    port: usize,
    width: u32,
    height: u32,
    draw: impl FnOnce(&Image) -> R,
) -> Option<R> {
    static CACHE: OnceLock<PortArtCache> = OnceLock::new();
    let source = port_source(port)?;
    let mut cache = CACHE
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let image = cache.entry((port, width, height)).or_insert_with(|| {
        let mut scaled = Framebuffer::new(width, height);
        scaled.clear(Pixel::TRANSPARENT);
        scaled.draw_image_fit(
            source,
            Rect {
                x: 0,
                y: 0,
                width,
                height,
            },
            ImageFit::Contain,
            ImageFilter::Linear,
        );
        Image::from_rgba8(width, height, scaled.as_rgba8().to_vec()).expect("scaled port art")
    });
    Some(draw(image))
}

fn port_welcome(fb: &mut View, app: &App) {
    let Some(port) = app.docked_port() else {
        return;
    };
    if app.port_panel_hidden {
        return;
    }
    let panel = PORT_PANEL;
    fb.fill_rect(
        panel.x + 5,
        panel.y + 5,
        panel.width as i32,
        panel.height as i32,
        Pixel::rgb(5, 15, 21),
    );
    fb.fill_rect(
        panel.x,
        panel.y,
        panel.width as i32,
        panel.height as i32,
        INK,
    );
    fb.draw_rect(
        panel.x,
        panel.y,
        panel.width as i32,
        panel.height as i32,
        GOLD,
    );
    fb.draw_rect(
        panel.x + 4,
        panel.y + 4,
        panel.width as i32 - 8,
        panel.height as i32 - 8,
        Pixel::rgb(57, 76, 73),
    );
    let phys_w = fb.len(PORT_ART.width as i32);
    let phys_h = fb.len(PORT_ART.height as i32);
    let _ = with_port_art(port, phys_w, phys_h, |image| {
        fb.draw_image_logical(PORT_ART.x, PORT_ART.y, image);
    });
    let mut faces = typefaces();
    fb.draw_text_center(
        &mut faces.title,
        PORTS[port].name,
        panel.x + panel.width as i32 / 2,
        206,
        15.0,
        PAPER,
    );
    fb.draw_text_center(
        &mut faces.data,
        "ACCUEIL À QUAI",
        panel.x + panel.width as i32 / 2,
        222,
        8.5,
        MUTED,
    );
    let (hover_market, active_market) = ui_state(app, crate::interface::PORT_MARKET_ACTION);
    draw_ui_button(
        fb,
        &mut faces.data,
        PORT_MARKET,
        &format!("{} · MARCHÉ", app.controls.primary_label(INTERACT)),
        ButtonState::new(hover_market, active_market),
        10.0,
    );
    let (hover_tavern, active_tavern) = ui_state(app, crate::interface::PORT_TAVERN_ACTION);
    draw_ui_button(
        fb,
        &mut faces.data,
        PORT_TAVERN,
        &format!("{} · TAVERNE", app.controls.primary_label(TAVERN)),
        ButtonState::new(hover_tavern, active_tavern),
        10.0,
    );
    let (hover_close, active_close) = ui_state(app, crate::interface::PORT_CLOSE_ACTION);
    draw_ui_button(
        fb,
        &mut faces.data,
        PORT_CLOSE,
        "MASQUER",
        ButtonState::new(hover_close, active_close),
        8.0,
    );
}

const TAVERN_BYTES: &[u8] = include_bytes!("../assets/art/tavern.png");
const PORTRAITS_BYTES: &[u8] = include_bytes!("../assets/art/portraits-atlas.png");
type TavernCache = Mutex<HashMap<(u32, u32), Image>>;
static PORTRAITS_CACHE: OnceLock<PortraitCache> = OnceLock::new();

fn with_tavern_backdrop<R>(width: u32, height: u32, draw: impl FnOnce(&Image) -> R) -> Option<R> {
    static SOURCE: OnceLock<Option<Image>> = OnceLock::new();
    static CACHE: OnceLock<TavernCache> = OnceLock::new();
    let source = SOURCE
        .get_or_init(|| Image::decode_png(TAVERN_BYTES).ok())
        .as_ref()?;
    let mut cache = CACHE
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let image = cache.entry((width, height)).or_insert_with(|| {
        let mut scaled = Framebuffer::new(width, height);
        scaled.clear(Pixel::TRANSPARENT);
        scaled.draw_image_fit(
            source,
            Rect {
                x: 0,
                y: 0,
                width,
                height,
            },
            ImageFit::Cover,
            ImageFilter::Linear,
        );
        Image::from_rgba8(width, height, scaled.as_rgba8().to_vec()).expect("tavern backdrop")
    });
    Some(draw(image))
}

fn portraits_atlas() -> Option<&'static Image> {
    static ATLAS: OnceLock<Option<Image>> = OnceLock::new();
    ATLAS
        .get_or_init(|| Image::decode_png(PORTRAITS_BYTES).ok())
        .as_ref()
}

type PortraitCache = Mutex<HashMap<(usize, u32, u32), Image>>;

/// Crops a single 512 x 512 bust from the atlas and scales it once per size.
fn with_portrait<R>(
    portrait: usize,
    width: u32,
    height: u32,
    draw: impl FnOnce(&Image) -> R,
) -> Option<R> {
    let atlas = portraits_atlas()?;
    let cache = PORTRAITS_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut cache = cache
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let image = cache.entry((portrait, width, height)).or_insert_with(|| {
        let mut scaled = Framebuffer::new(width, height);
        scaled.clear(Pixel::TRANSPARENT);
        scaled.draw_image_region_fit(
            atlas,
            tavern::portrait_cell(portrait),
            Rect {
                x: 0,
                y: 0,
                width,
                height,
            },
            ImageFit::Contain,
            ImageFilter::Linear,
        );
        Image::from_rgba8(width, height, scaled.as_rgba8().to_vec()).expect("portrait")
    });
    Some(draw(image))
}

fn tavern_primary_label(app: &App, port: usize) -> Option<String> {
    if app.tavern_character != MARA {
        return None;
    }
    if let Some(active) = app.contract.active {
        let offer = active.offer;
        if offer.destination != port {
            Some(format!(
                "{} : LIVRAISON ATTENDUE À {}",
                app.controls.action_short_label(INTERACT),
                PORTS[offer.destination].name
            ))
        } else if app.economy.cargo()[offer.good] >= offer.quantity {
            Some(format!(
                "{} : REMETTRE {} {} (+{} OR)",
                app.controls.action_short_label(INTERACT),
                offer.quantity,
                GOODS[offer.good],
                offer.reward
            ))
        } else {
            Some(format!(
                "{} : REMETTRE ({} {} REQUIS)",
                app.controls.action_short_label(INTERACT),
                offer.quantity,
                GOODS[offer.good]
            ))
        }
    } else {
        Some(format!(
            "{} : ACCEPTER LE CONTRAT",
            app.controls.action_short_label(INTERACT)
        ))
    }
}

fn tavern(fb: &mut View, app: &App) {
    let Some(port) = app.docked_port() else {
        return;
    };
    let phys_w = (fb.width() as f32 * fb.scale()).round() as u32;
    let phys_h = (fb.height() as f32 * fb.scale()).round() as u32;
    let _ = with_tavern_backdrop(phys_w, phys_h, |image| {
        fb.draw_image_logical(0, 0, image);
    });
    let speaker = tavern::speaker(port, app.tavern_character);
    let mut faces = typefaces();

    // Speaker strip: each name is a real pointer/touch target.
    fb.fill_rect(20, 246, 920, 34, Pixel::rgb(12, 30, 39));
    for index in 0..CHARACTER_COUNT {
        let rect = tavern_speaker_rect(index);
        let selected = index == app.tavern_character;
        let action = crate::interface::TAVERN_SPEAKER_ACTIONS[index];
        let (hovered, active) = ui_state(app, action);
        let background = if active {
            GOLD
        } else if selected {
            PANEL
        } else if hovered {
            Pixel::rgb(28, 66, 74)
        } else {
            Pixel::rgb(12, 30, 39)
        };
        fb.fill_rect(
            rect.x,
            rect.y,
            rect.width as i32,
            rect.height as i32,
            background,
        );
        if selected || hovered || active {
            fb.draw_rect(
                rect.x,
                rect.y,
                rect.width as i32,
                rect.height as i32,
                if active { PAPER } else { GOLD },
            );
        }
        fb.draw_text_left(
            &mut faces.data,
            tavern::speaker(port, index).name,
            rect.x + 14,
            rect.y + 8,
            12.0,
            if active {
                INK
            } else if selected {
                GOLD
            } else {
                PAPER
            },
        );
    }

    fb.fill_rect(20, 280, 920, 248, INK);
    fb.draw_rect(20, 280, 920, 248, GOLD);
    fb.draw_rect(24, 284, 912, 240, Pixel::rgb(57, 76, 73));

    fb.fill_rect(34, 314, 184, 184, Pixel::rgb(5, 15, 21));
    fb.draw_rect(34, 314, 184, 184, GOLD);
    let portrait_w = fb.len(180);
    let portrait_h = fb.len(180);
    let _ = with_portrait(speaker.portrait, portrait_w, portrait_h, |image| {
        fb.draw_image_logical(36, 316, image);
    });

    let title = format!("Taverne de {}", PORTS[port].name);
    fb.draw_text_left(&mut faces.title, &title, 238, 288, 21.0, PAPER);
    fb.draw_text_left(&mut faces.title, speaker.name, 238, 314, 28.0, GOLD);
    fb.draw_text_left(&mut faces.data, speaker.role, 240, 342, 12.0, MUTED);
    fb.draw_line(238, 360, 912, 360, Pixel::rgb(57, 76, 73));

    let dialogue = match app.tavern_character {
        tavern::BASILE => tavern::basile_line(port, app.traffic.latest_event()),
        tavern::LOCAL => {
            let good = port % GOODS.len();
            let stock = app.economy.stock(port, good).unwrap_or_default();
            let buy = app.economy.marginal(port, good, Side::Buy);
            let sell = app.economy.marginal(port, good, Side::Sell);
            tavern::local_line(port, stock, buy, sell)
        }
        MARA => tavern::mara_line(&app.contract, port, app.economy.cargo()),
        _ => tavern::elias_line(
            &app.traffic,
            app.sea_sites.iter().filter(|site| **site).count(),
            app.known_lore().len(),
        ),
    };
    let dialogue_x = fb.x(238);
    let dialogue_y = fb.y(366);
    let dialogue_w = fb.len(672);
    let dialogue_h = fb.len(82);
    let dialogue_px = fb.scale() * 15.5;
    typography::draw_block(
        &mut faces.story,
        fb.raw_fb(),
        &dialogue,
        Rect {
            x: dialogue_x,
            y: dialogue_y,
            width: dialogue_w,
            height: dialogue_h,
        },
        dialogue_px,
        PAPER,
    );
    if !app.tavern_status.is_empty() {
        fb.draw_text_left(&mut faces.story, &app.tavern_status, 238, 450, 13.0, GOLD);
    }

    let (back_hovered, back_active) = ui_state(app, crate::interface::TAVERN_BACK_ACTION);
    draw_ui_button(
        fb,
        &mut faces.data,
        TAVERN_BACK,
        "FERMER",
        ButtonState::new(back_hovered, back_active),
        10.0,
    );

    if let Some(label) = tavern_primary_label(app, port) {
        let (hovered, active) = ui_state(app, crate::interface::TAVERN_PRIMARY_ACTION);
        let (background, border, color) = if active {
            (GOLD, PAPER, INK)
        } else if hovered {
            (Pixel::rgb(28, 66, 74), PAPER, PAPER)
        } else {
            (PANEL, GOLD, PAPER)
        };
        fb.fill_rect(
            TAVERN_PRIMARY.x,
            TAVERN_PRIMARY.y,
            TAVERN_PRIMARY.width as i32,
            TAVERN_PRIMARY.height as i32,
            background,
        );
        fb.draw_rect(
            TAVERN_PRIMARY.x,
            TAVERN_PRIMARY.y,
            TAVERN_PRIMARY.width as i32,
            TAVERN_PRIMARY.height as i32,
            border,
        );
        fb.draw_text_center(
            &mut faces.data,
            &label,
            TAVERN_PRIMARY.x + TAVERN_PRIMARY.width as i32 / 2,
            TAVERN_PRIMARY.y + 6,
            10.0,
            color,
        );
        if app.contract.active.is_some() {
            let (hovered, active) = ui_state(app, crate::interface::TAVERN_SECONDARY_ACTION);
            let label = if app.abandon_armed() {
                format!(
                    "{} : CONFIRMER L'ABANDON",
                    app.controls.primary_label(SWITCH_SIDE)
                )
            } else {
                format!("{} : ABANDONNER", app.controls.primary_label(SWITCH_SIDE))
            };
            let (background, border, color) = if active {
                (GOLD, PAPER, INK)
            } else if hovered {
                (Pixel::rgb(62, 42, 38), PAPER, PAPER)
            } else {
                (Pixel::rgb(42, 28, 26), BORDEAUX, PAPER)
            };
            fb.fill_rect(
                TAVERN_SECONDARY.x,
                TAVERN_SECONDARY.y,
                TAVERN_SECONDARY.width as i32,
                TAVERN_SECONDARY.height as i32,
                background,
            );
            fb.draw_rect(
                TAVERN_SECONDARY.x,
                TAVERN_SECONDARY.y,
                TAVERN_SECONDARY.width as i32,
                TAVERN_SECONDARY.height as i32,
                border,
            );
            fb.draw_text_center(
                &mut faces.data,
                &label,
                TAVERN_SECONDARY.x + TAVERN_SECONDARY.width as i32 / 2,
                TAVERN_SECONDARY.y + 6,
                10.0,
                color,
            );
        }
    }
    fb.draw_text_left(
        &mut faces.data,
        "Gauche/Droite ou cliquez un nom : interlocuteur   |   Échap ou FERMER : sortir",
        238,
        506,
        9.5,
        MUTED,
    );
}

fn overlap_any(rect: Rect, occupied: &[Rect]) -> bool {
    occupied.iter().any(|other| rect.intersects(*other))
}

fn traffic_ships(fb: &mut View, app: &App, cx: i32, cy: i32, occupied: &mut Vec<Rect>) {
    let mut visible: Vec<(i32, i32, usize)> = Vec::new();
    for (index, ship) in app.traffic.ships.iter().enumerate() {
        let x = ((ship.position[0] + SCALE / 2) / SCALE) as i32 - cx;
        let y = ((ship.position[1] + SCALE / 2) / SCALE) as i32 - cy;
        if x < -80 || x > fb.width() + 80 || y < -80 || y > fb.height() + 80 {
            continue;
        }
        // Wake aligned with heading, behind the hull, only when under sail.
        if ship.sails && ship.cargo > 0 {
            let [dx, dy] = HEADINGS[usize::from(ship.heading)];
            for side in [-1_i64, 1_i64] {
                let sx = x - (dx * 12 / SCALE) as i32 + (-dy * 5 * side / SCALE) as i32;
                let sy = y - (dy * 12 / SCALE) as i32 + (dx * 5 * side / SCALE) as i32;
                let ex = x - (dx * 26 / SCALE) as i32 + (-dy * 10 * side / SCALE) as i32;
                let ey = y - (dy * 26 / SCALE) as i32 + (dx * 10 * side / SCALE) as i32;
                fb.draw_line(sx, sy, ex, ey, Pixel::rgb(56, 145, 151));
                fb.draw_line(
                    (sx + ex) / 2,
                    (sy + ey) / 2,
                    ex,
                    ey,
                    Pixel::rgb(26, 101, 119),
                );
            }
        }
        let height_px = ((44.0 * fb.scale()).round() as u32).max(12);
        if let Some(sprite) = ship_sprite_for(ShipKind::Brig, ship.heading, ship.sails, height_px) {
            fb.draw_image_centered(x, y, sprite);
        } else {
            // Fallback silhouette keeps the NPC readable if the atlas is unavailable.
            fb.fill_rect(x - 10, y - 4, 20, 8, WOOD);
            fb.fill_rect(x - 6, y - 9, 12, 6, PAPER);
        }
        occupied.push(Rect {
            x: x - 24,
            y: y - 24,
            width: 48,
            height: 48,
        });
        visible.push((x, y, index));
    }

    let mut faces = typefaces();
    for (x, y, index) in visible {
        let ship = &app.traffic.ships[index];
        let name = ship.name;
        let cargo = ship.cargo_label();
        let name_w = typography::width(&mut faces.data, name, 9.5);
        let cargo_w = typography::width(&mut faces.data, &cargo, 8.0);
        let block_w = name_w.max(cargo_w) + 6;
        let candidates = [
            (
                true,
                Rect {
                    x: x - block_w / 2,
                    y: y - 47,
                    width: block_w as u32,
                    height: 24,
                },
            ),
            (
                true,
                Rect {
                    x: x - block_w / 2,
                    y: y + 24,
                    width: block_w as u32,
                    height: 24,
                },
            ),
        ];
        let mut chosen: Option<(bool, Rect)> = None;
        for (both, rect) in candidates {
            if rect.x < 2
                || rect.y < 2
                || rect.x + rect.width as i32 > fb.width() - 2
                || rect.y + rect.height as i32 > fb.height() - 2
            {
                continue;
            }
            if !overlap_any(rect, occupied) {
                chosen = Some((both, rect));
                break;
            }
        }
        if chosen.is_none() {
            let name_rect = Rect {
                x: x - name_w / 2 - 3,
                y: y - 36,
                width: (name_w + 6) as u32,
                height: 12,
            };
            if name_rect.y >= 2
                && name_rect.x >= 2
                && name_rect.x + name_rect.width as i32 <= fb.width() - 2
                && !overlap_any(name_rect, occupied)
            {
                chosen = Some((false, name_rect));
            }
        }
        let Some((both, rect)) = chosen else {
            continue;
        };
        occupied.push(rect);
        if both {
            let above = rect.y < y;
            let name_y = if above { y - 46 } else { y + 24 };
            label_outlined(
                &mut faces.data,
                fb,
                x - name_w / 2,
                name_y,
                name,
                9.5,
                PAPER,
            );
            label_outlined(
                &mut faces.data,
                fb,
                x - cargo_w / 2,
                name_y + 11,
                &cargo,
                8.0,
                GOLD,
            );
        } else {
            label_outlined(
                &mut faces.data,
                fb,
                x - name_w / 2,
                rect.y,
                name,
                9.5,
                PAPER,
            );
        }
    }
}

fn hud(fb: &mut View, app: &App) {
    let w = fb.width();
    let y = fb.height() - HUD_HEIGHT as i32;
    let sim = &app.sim;
    let mut faces = typefaces();
    fb.fill_rect(0, y, fb.width(), HUD_HEIGHT as i32, INK);
    fb.draw_line(0, y, w - 1, y, GOLD);
    fb.draw_line(0, y + 2, w - 1, y + 2, WOOD);
    for x in [120, 236, 352, 476, 640] {
        fb.draw_line(x, y + 8, x, y + 38, Pixel::rgb(57, 76, 73));
    }
    fb.draw_text_left(&mut faces.data, "CAP", 14, y + 5, 9.0, MUTED);
    fb.draw_text_left(
        &mut faces.data,
        HEADING_NAMES[usize::from(sim.heading)],
        14,
        y + 15,
        21.0,
        PAPER,
    );
    fb.draw_text_left(&mut faces.data, "VITESSE / u/s", 130, y + 5, 9.0, MUTED);
    fb.draw_text_left(
        &mut faces.data,
        &format!("{:.1}", sim.effective_speed as f32 / 100.0),
        130,
        y + 15,
        21.0,
        PAPER,
    );
    fb.draw_text_left(&mut faces.data, "VOILURE", 246, y + 5, 9.0, MUTED);
    fb.draw_text_left(
        &mut faces.data,
        if sim.sails { "Hissée" } else { "Baissée" },
        246,
        y + 16,
        18.0,
        PAPER,
    );
    fb.draw_text_left(&mut faces.data, "VENT VERS", 362, y + 5, 9.0, MUTED);
    fb.draw_text_left(
        &mut faces.data,
        &format!(
            "{}  F{}",
            HEADING_NAMES[usize::from(sim.wind.heading)],
            sim.wind.force
        ),
        362,
        y + 16,
        18.0,
        PAPER,
    );
    for i in 0..3 {
        fb.fill_rect(
            420 + i * 9,
            y + 8,
            5,
            4,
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
    fb.draw_text_left(&mut faces.data, "PORT PROCHE", 486, y + 4, 8.5, MUTED);
    fb.draw_text_left(
        &mut faces.title,
        PORTS[nearest].name,
        486,
        y + 14,
        13.0,
        PAPER,
    );
    fb.draw_text_left(
        &mut faces.data,
        &format!(
            "{}  {} u",
            if dist == 0 {
                "ICI"
            } else {
                HEADING_NAMES[bearing]
            },
            dist.isqrt() / SCALE as u64
        ),
        486,
        y + 29,
        9.5,
        GOLD,
    );
    compass(fb, &mut faces.data, w - 43, y + 27, sim.wind.heading);

    // Action buttons: every visible HUD control is also a pointer/touch target.
    let docked = app.docked_port().is_some();
    let buttons: [(Rect, gotoo_pixel_engine::ActionId, String, bool); 5] = [
        (
            MARKET_BUTTON,
            crate::interface::WORLD_MARKET,
            if docked {
                format!("{} · MARCHÉ", app.controls.primary_label(INTERACT))
            } else {
                "MARCHÉ · À QUAI".to_owned()
            },
            docked,
        ),
        (
            TAVERN_BUTTON,
            crate::interface::WORLD_TAVERN,
            if docked {
                format!("{} · TAVERNE", app.controls.primary_label(TAVERN))
            } else {
                "TAVERNE · À QUAI".to_owned()
            },
            docked,
        ),
        (
            CHART_BUTTON,
            crate::interface::WORLD_CHART,
            format!("{} · CARTE", app.controls.primary_label(CHART)),
            true,
        ),
        (
            JOURNAL_BUTTON,
            crate::interface::WORLD_JOURNAL,
            format!("{} · JOURNAL", app.controls.primary_label(JOURNAL)),
            true,
        ),
        (
            PAUSE_BUTTON,
            crate::interface::WORLD_PAUSE,
            format!("{} · PAUSE", app.controls.primary_label(PAUSE)),
            true,
        ),
    ];
    for (rect, action, label, enabled) in &buttons {
        let (hovered, active) = ui_state(app, *action);
        draw_ui_button(
            fb,
            &mut faces.data,
            *rect,
            label,
            ButtonState {
                hovered,
                active,
                enabled: *enabled,
            },
            9.5,
        );
    }

    let status = if app.chart_open {
        Some("Carte - navigation suspendue".to_owned())
    } else if app.paused {
        Some(format!(
            "Pause - {} pour reprendre",
            app.controls.primary_label(PAUSE)
        ))
    } else if app.awaiting_neutral() {
        Some("Relâcher barre / voiles pour commander".to_owned())
    } else if sim.blocked {
        Some("Terre - tourner pour repartir".to_owned())
    } else {
        None
    };
    if let Some(status) = status {
        fb.draw_text_left(&mut faces.data, &status, 600, y + 39, 8.0, GOLD);
    }
    fb.draw_text_left(
        &mut faces.data,
        &format!(
            "OR {}  CALE {}/{}  JOUR {}",
            app.economy.cash(),
            app.economy.used(),
            CAPACITY,
            app.economy.day()
        ),
        600,
        y + 52,
        12.5,
        GOLD,
    );
    let command_line = format!(
        "{} / {} barre  {} / {} voiles  {} marché  {} taverne  {} pause  {} carte  {} journal  {} son  {} nouvelle partie",
        app.controls.primary_label(STEER_LEFT),
        app.controls.primary_label(STEER_RIGHT),
        app.controls.primary_label(SAILS_LOWER),
        app.controls.primary_label(SAILS_RAISE),
        app.controls.primary_label(INTERACT),
        app.controls.primary_label(TAVERN),
        app.controls.primary_label(PAUSE),
        app.controls.primary_label(CHART),
        app.controls.primary_label(JOURNAL),
        app.controls.primary_label(SOUND),
        app.controls.primary_label(RESET)
    );
    fb.draw_text_left(&mut faces.data, &command_line, 12, y + 75, 8.5, PAPER);
    fb.draw_text_right(
        &mut faces.data,
        "Souris / tactile : boutons à l'écran",
        w - 12,
        y + 75,
        8.0,
        MUTED,
    );
}

const CHART_W: u32 = 633;
const CHART_H: u32 = 396;

fn chart_land_at(x: u32, y: u32, width: u32, height: u32) -> bool {
    let wx = i64::from(x) * WORLD[0] / i64::from(width);
    let wy = i64::from(y) * WORLD[1] / i64::from(height);
    land_contains([wx, wy])
}

fn compass_rose(fb: &mut View, x: i32, y: i32, radius: u32) {
    fb.draw_circle(x, y, radius as i32, SEPIA);
    fb.draw_circle(x, y, (radius / 2) as i32, SEPIA_LIGHT);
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

fn build_chart_art(width: u32, height: u32) -> Image {
    let mut fb = Framebuffer::new(width, height);
    fb.clear(Pixel::rgb(232, 216, 176));
    for yy in 0..height as i32 {
        for xx in 0..width as i32 {
            let g = grain(xx / 5, yy / 4);
            if g.is_multiple_of(37) {
                fb.draw(xx, yy, Pixel::rgb(223, 205, 162));
            } else if g.is_multiple_of(53) {
                fb.draw(xx, yy, Pixel::rgb(238, 224, 186));
            }
        }
    }
    let cx = width as i32 / 2;
    let cy = height as i32 / 2;
    for step in 0..16 {
        let angle = std::f32::consts::TAU * step as f32 / 16.0;
        fb.draw_line(
            cx,
            cy,
            cx + (angle.cos() * width as f32 * 1.5) as i32,
            cy + (angle.sin() * height as f32 * 1.5) as i32,
            Pixel::rgb(199, 177, 132),
        );
    }
    let grid_x = (64 * width / CHART_W).max(1) as i32;
    let grid_y = (40 * height / CHART_H).max(1) as i32;
    for x in (0..width as i32).step_by(grid_x as usize) {
        fb.draw_line(x, 0, x, height as i32 - 1, Pixel::rgb(204, 184, 142));
    }
    for y in (0..height as i32).step_by(grid_y as usize) {
        fb.draw_line(0, y, width as i32 - 1, y, Pixel::rgb(204, 184, 142));
    }
    let scale_x = (width / CHART_W).max(1) as i32;
    let scale_y = (height / CHART_H).max(1) as i32;
    let mut land = vec![false; (width * height) as usize];
    for yy in 0..height {
        for xx in 0..width {
            land[(yy * width + xx) as usize] = chart_land_at(xx, yy, width, height);
        }
    }
    let land_at = |xx: i32, yy: i32| -> bool {
        xx >= 0
            && yy >= 0
            && xx < width as i32
            && yy < height as i32
            && land[(yy as u32 * width + xx as u32) as usize]
    };
    for yy in 0..height as i32 {
        for xx in 0..width as i32 {
            if land_at(xx, yy) {
                let g = grain(xx / scale_x, yy / scale_y);
                let color = if (xx + yy) % 11 == 0 {
                    Pixel::rgb(188, 166, 112)
                } else if g % 13 < 2 {
                    Pixel::rgb(190, 169, 116)
                } else if g % 7 < 2 {
                    Pixel::rgb(214, 195, 147)
                } else {
                    Pixel::rgb(207, 188, 138)
                };
                fb.draw(xx, yy, color);
            }
        }
    }
    // Shallow-water stipple and a clear double coastline contour.
    for yy in 0..height as i32 {
        for xx in 0..width as i32 {
            if land_at(xx, yy) {
                continue;
            }
            let near = land_at(xx - 3 * scale_x, yy)
                || land_at(xx + 3 * scale_x, yy)
                || land_at(xx, yy - 3 * scale_y)
                || land_at(xx, yy + 3 * scale_y)
                || land_at(xx - 2 * scale_x, yy - 2 * scale_y)
                || land_at(xx + 2 * scale_x, yy + 2 * scale_y);
            if !near {
                continue;
            }
            let very_near = land_at(xx - scale_x, yy)
                || land_at(xx + scale_x, yy)
                || land_at(xx, yy - scale_y)
                || land_at(xx, yy + scale_y);
            let g = grain(xx / 3, yy / 3);
            if very_near {
                fb.draw(xx, yy, Pixel::rgb(196, 208, 186));
            } else if g % 5 < 3 {
                fb.draw(xx, yy, Pixel::rgb(210, 211, 182));
            }
        }
    }
    for yy in 1..height as i32 - 1 {
        for xx in 1..width as i32 - 1 {
            let here = land_at(xx, yy);
            let edge = land_at(xx - 1, yy) != here
                || land_at(xx + 1, yy) != here
                || land_at(xx, yy - 1) != here
                || land_at(xx, yy + 1) != here;
            if edge {
                fb.draw(xx, yy, SEPIA);
            }
        }
    }
    {
        let mut view = View::nested(&mut fb, width as f32 / CHART_W as f32, [0, 0]);
        let rose_x = 168;
        let rose_y = CHART_H as i32 - 92;
        compass_rose(&mut view, rose_x, rose_y, 34);
        view.fill_circle(cx, cy, 3, SEPIA);
        view.draw_circle(cx, cy, 8, SEPIA_LIGHT);
        // Scale of leagues, kept outside the island silhouettes.
        let bar_y = CHART_H as i32 - 26;
        view.draw_line(40, bar_y, 140, bar_y, SEPIA);
        for (index, x) in [40, 65, 90, 115, 140].iter().enumerate() {
            view.draw_line(
                *x,
                bar_y - if index % 2 == 0 { 5 } else { 3 },
                *x,
                bar_y,
                SEPIA,
            );
        }
    }
    Image::from_rgba8(width, height, fb.as_rgba8().to_vec()).expect("fixed chart image")
}

fn with_chart_art<R>(width: u32, height: u32, draw: impl FnOnce(&Image) -> R) -> R {
    static CACHE: OnceLock<Mutex<HashMap<(u32, u32), Image>>> = OnceLock::new();
    let mut cache = CACHE
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let image = cache
        .entry((width, height))
        .or_insert_with(|| build_chart_art(width, height));
    draw(image)
}

fn chart(fb: &mut View, app: &App) {
    let available_h = fb.height() - HUD_HEIGHT as i32 - 56;
    let map_h = available_h.min(560);
    let map_w = map_h * 8 / 5;
    let ox = (fb.width() - map_w) / 2;
    let oy = 38;
    let project = |p: [i64; 2]| {
        [
            ox + (p[0] * i64::from(map_w) / WORLD[0]) as i32,
            oy + (p[1] * i64::from(map_h) / WORLD[1]) as i32,
        ]
    };
    let mut faces = typefaces();
    fb.clear(LEATHER);
    let phys_w = ((map_w as f32 * fb.scale()).round() as u32).max(1);
    let phys_h = ((map_h as f32 * fb.scale()).round() as u32).max(1);
    with_chart_art(phys_w, phys_h, |image| {
        fb.draw_image_logical(ox, oy, image);
    });
    fb.draw_text_left(
        &mut faces.data,
        "0                 200 u",
        ox + 40,
        oy + (396 - 26 - 12),
        8.0,
        SEPIA,
    );
    for (x, y, label) in [
        (500, 70, "12"),
        (560, 250, "18"),
        (70, 160, "9"),
        (430, 350, "22"),
    ] {
        fb.draw_text_left(
            &mut faces.data,
            label,
            ox + x * map_w / 633,
            oy + y * map_h / 396,
            8.0,
            SEPIA_LIGHT,
        );
    }
    fb.draw_rect(ox - 2, oy - 2, map_w + 4, map_h + 4, GOLD);
    fb.draw_rect(ox - 1, oy - 1, map_w + 2, map_h + 2, SEPIA);
    fb.draw_text_left(
        &mut faces.title,
        "Archipel des Trois Vents",
        ox,
        10,
        18.0,
        GOLD,
    );
    let (chart_hovered, chart_active) = ui_state(app, crate::interface::CHART_BACK_ACTION);
    draw_ui_button(
        fb,
        &mut faces.data,
        CHART_BACK,
        "FERMER",
        ButtonState::new(chart_hovered, chart_active),
        11.0,
    );
    fb.draw_text_left(
        &mut faces.story,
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
            fb.draw_text_left(&mut faces.story, site.name, x + 8, y - 6, 12.0, SEPIA);
        } else {
            fb.draw_circle(x, y, 6, SEPIA);
            fb.draw_text_left(&mut faces.data, "?", x - 3, y - 5, 10.0, SEPIA);
        }
    }
    for port in PORTS {
        let [x, y] = project(port.position);
        fb.fill_circle(x, y, 4, GOLD);
        fb.fill_circle(x, y, 2, BORDEAUX);
        let name_w = typography::width(&mut faces.title, port.name, 12.0);
        fb.draw_text_left(
            &mut faces.title,
            port.name,
            x - name_w / 2,
            y + 8,
            12.0,
            INK_DARK,
        );
        let title_w = typography::width(&mut faces.data, port.title, 8.0);
        fb.draw_text_left(
            &mut faces.data,
            port.title,
            x - title_w / 2,
            y + 22,
            8.0,
            SEPIA,
        );
    }
    let p = project(app.sim.position.map(|v| v / SCALE));
    fb.draw_circle(p[0], p[1], 17, GOLD);
    ship_view(fb, p[0], p[1], app.sim.heading, app.sim.sails, 24.0);
    fb.draw_text_left(
        &mut faces.story,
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

fn coin(fb: &mut View, x: i32, y: i32) {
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

fn market_card(fb: &mut View, app: &App, port: usize, good: usize) {
    let e = &app.economy;
    let y = 86 + good as i32 * 94;
    let selected = app.market_good == good;
    let hovered = app.pointer_hovered == Some(crate::interface::MARKET_GOOD_ACTIONS[good]);
    let active = app.pointer_active == Some(crate::interface::MARKET_GOOD_ACTIONS[good]);
    let mut faces = typefaces();
    fb.fill_rect(26, y + 5, 360, 88, MARKET_SHADOW);
    fb.fill_rect(
        20,
        y,
        360,
        88,
        if selected || hovered || active {
            PARCHMENT
        } else {
            PARCHMENT_DARK
        },
    );
    fb.draw_rect(
        20,
        y,
        360,
        88,
        if active {
            PAPER
        } else if selected || hovered {
            GOLD
        } else {
            SEPIA
        },
    );
    if selected || active {
        fb.draw_rect(21, y + 1, 358, 86, if active { PAPER } else { GOLD });
    }
    fb.fill_rect(20, y, 5, 88, GOODS_COLOR[good]);
    if let Some(atlas) = goods_atlas() {
        fb.draw_image_region_fit_logical(
            atlas,
            GOODS_CELLS[good],
            Rect {
                x: 32,
                y: y + 4,
                width: 78,
                height: 80,
            },
            ImageFit::Contain,
            ImageFilter::Linear,
        );
    } else {
        let icon_scale = (4.0 * fb.scale()).round().max(1.0) as u32;
        let (icon_x, icon_y) = (fb.x(36), fb.y(y + 12));
        good_icon(fb.raw_fb(), icon_x, icon_y, good, icon_scale);
    }
    fb.draw_text_left(&mut faces.title, GOODS[good], 112, y + 7, 21.0, INK_DARK);
    fb.draw_text_left(
        &mut faces.data,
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
    fb.draw_text_left(&mut faces.data, "ACHAT", 112, y + 53, 9.0, SEPIA_LIGHT);
    fb.draw_text_left(&mut faces.data, "VENTE", 254, y + 53, 9.0, SEPIA_LIGHT);
    fb.draw_text_left(
        &mut faces.data,
        &price(e.marginal(port, good, Side::Buy)),
        112,
        y + 62,
        21.0,
        BORDEAUX,
    );
    fb.draw_text_left(
        &mut faces.data,
        &price(e.marginal(port, good, Side::Sell)),
        254,
        y + 62,
        21.0,
        ACTIVE_GREEN,
    );
    if selected {
        fb.fill_circle(342, y + 15, 4, RED);
        fb.draw_text_left(&mut faces.data, "choisi", 312, y + 20, 9.0, RED);
    }
}

fn market_cargo(fb: &mut View, app: &App) {
    let e = &app.economy;
    let mut faces = typefaces();
    fb.fill_rect(25, 383, 360, 112, MARKET_SHADOW);
    fb.fill_rect(20, 378, 360, 112, INK);
    fb.draw_rect(20, 378, 360, 112, GOLD);
    fb.draw_text_left(&mut faces.title, "Ma cale", 34, 384, 22.0, PAPER);
    fb.draw_text_right(
        &mut faces.data,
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
    fb.draw_text_left(
        &mut faces.data,
        &format!("{} places libres", CAPACITY - e.used()),
        34,
        468,
        10.0,
        PAPER,
    );
    for (i, color) in GOODS_COLOR.iter().enumerate() {
        fb.fill_rect(250 + i as i32 * 32, 466, 14, 10, *color);
        fb.draw_text_left(
            &mut faces.data,
            &e.cargo()[i].to_string(),
            266 + i as i32 * 32,
            467,
            10.0,
            PAPER,
        );
    }
}

fn draw_market_small_button(
    fb: &mut View,
    font: &mut OutlineFont,
    rect: Rect,
    label: &str,
    hovered: bool,
    active: bool,
) {
    let (background, border, color) = if active {
        (GOLD, PAPER, INK_DARK)
    } else if hovered {
        (PAPER, GOLD, INK_DARK)
    } else {
        (PARCHMENT_DARK, SEPIA, INK_DARK)
    };
    fb.fill_rect(
        rect.x,
        rect.y,
        rect.width as i32,
        rect.height as i32,
        background,
    );
    fb.draw_rect(
        rect.x,
        rect.y,
        rect.width as i32,
        rect.height as i32,
        border,
    );
    fb.draw_text_center(
        font,
        label,
        rect.x + rect.width as i32 / 2,
        rect.y + 4,
        17.0,
        color,
    );
}

fn market_order(fb: &mut View, app: &App) {
    let e = &app.economy;
    let buying = app.market_side == Side::Buy;
    let mut faces = typefaces();
    fb.fill_rect(398, 87, 548, 244, MARKET_SHADOW);
    fb.fill_rect(392, 82, 548, 244, PARCHMENT);
    fb.draw_rect(392, 82, 548, 244, SEPIA);
    fb.draw_rect(393, 83, 546, 242, PARCHMENT_DARK);
    fb.draw_text_left(
        &mut faces.title,
        GOODS[app.market_good],
        408,
        92,
        22.0,
        INK_DARK,
    );
    fb.draw_text_right(
        &mut faces.data,
        "Tab : achat / vente",
        926,
        100,
        10.0,
        SEPIA_LIGHT,
    );
    for (rect, name, is_buy, action) in [
        (
            MARKET_BUY_TAB,
            "Acheter",
            true,
            crate::interface::MARKET_BUY_ACTION,
        ),
        (
            MARKET_SELL_TAB,
            "Vendre",
            false,
            crate::interface::MARKET_SELL_ACTION,
        ),
    ] {
        let selected = buying == is_buy;
        let hovered = app.pointer_hovered == Some(action);
        let active = app.pointer_active == Some(action);
        let background = if active && selected {
            GOLD
        } else if selected {
            ACTIVE_GREEN
        } else if hovered || active {
            PAPER
        } else {
            PARCHMENT_DARK
        };
        let border = if hovered || active { GOLD } else { SEPIA };
        let text_color = if selected {
            if active { INK_DARK } else { PAPER }
        } else {
            SEPIA
        };
        fb.fill_rect(
            rect.x,
            rect.y,
            rect.width as i32,
            rect.height as i32,
            background,
        );
        fb.draw_rect(
            rect.x,
            rect.y,
            rect.width as i32,
            rect.height as i32,
            border,
        );
        fb.draw_text_center(
            &mut faces.data,
            name,
            rect.x + rect.width as i32 / 2,
            rect.y + 8,
            17.0,
            text_color,
        );
    }
    fb.draw_text_left(
        &mut faces.data,
        "Quantité (boutons, flèches ou Maj x5)",
        408,
        164,
        10.0,
        SEPIA_LIGHT,
    );
    fb.draw_text_left(
        &mut faces.data,
        if buying { "À payer" } else { "À recevoir" },
        684,
        164,
        10.0,
        SEPIA_LIGHT,
    );
    let small_buttons = [
        (MARKET_MINUS5, "-5", crate::interface::MARKET_MINUS5_ACTION),
        (MARKET_MINUS, "-", crate::interface::MARKET_MINUS_ACTION),
        (MARKET_PLUS, "+", crate::interface::MARKET_PLUS_ACTION),
        (MARKET_PLUS5, "+5", crate::interface::MARKET_PLUS5_ACTION),
    ];
    for (rect, label, action) in small_buttons {
        let hovered = app.pointer_hovered == Some(action);
        let active = app.pointer_active == Some(action);
        draw_market_small_button(fb, &mut faces.data, rect, label, hovered, active);
    }
    fb.fill_rect(
        MARKET_QTY.x,
        MARKET_QTY.y,
        MARKET_QTY.width as i32,
        MARKET_QTY.height as i32,
        PARCHMENT,
    );
    fb.draw_rect(
        MARKET_QTY.x,
        MARKET_QTY.y,
        MARKET_QTY.width as i32,
        MARKET_QTY.height as i32,
        SEPIA,
    );
    fb.draw_text_center(
        &mut faces.data,
        &app.market_quantity.to_string(),
        MARKET_QTY.x + MARKET_QTY.width as i32 / 2,
        MARKET_QTY.y + 4,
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
            fb.draw_text_left(
                &mut faces.data,
                &q.total().to_string(),
                704,
                184,
                25.0,
                BORDEAUX,
            );
            let gain = app
                .market_gain()
                .map_or_else(String::new, |gain| format!("   Gain : {gain:+} OR"));
            fb.draw_text_left(
                &mut faces.data,
                &format!("Or après : {after}{gain}"),
                408,
                226,
                16.0,
                INK_DARK,
            );
        }
        Err(error) => {
            fb.draw_text_left(&mut faces.data, "--", 704, 184, 25.0, SEPIA_LIGHT);
            fb.draw_text_left(&mut faces.story, error.message(), 408, 224, 14.0, BORDEAUX);
        }
    }
    let ready = quote.is_ok();
    let hovered = app.pointer_hovered == Some(crate::interface::MARKET_CONFIRM_ACTION);
    let active = app.pointer_active == Some(crate::interface::MARKET_CONFIRM_ACTION);
    fb.fill_rect(
        MARKET_CONFIRM.x,
        MARKET_CONFIRM.y,
        MARKET_CONFIRM.width as i32,
        MARKET_CONFIRM.height as i32,
        if !ready {
            PARCHMENT_DARK
        } else if active {
            GOLD
        } else if hovered {
            Pixel::rgb(88, 156, 122)
        } else {
            ACTIVE_GREEN
        },
    );
    fb.draw_rect(
        MARKET_CONFIRM.x,
        MARKET_CONFIRM.y,
        MARKET_CONFIRM.width as i32,
        MARKET_CONFIRM.height as i32,
        if ready {
            if hovered || active {
                PAPER
            } else {
                ACTIVE_GREEN
            }
        } else {
            SEPIA_LIGHT
        },
    );
    let action = if !ready {
        "Transaction indisponible".to_owned()
    } else if buying {
        format!("{} : acheter", app.controls.action_short_label(INTERACT))
    } else {
        format!("{} : vendre", app.controls.action_short_label(INTERACT))
    };
    fb.draw_text_center(
        &mut faces.data,
        &action,
        MARKET_CONFIRM.x + MARKET_CONFIRM.width as i32 / 2,
        MARKET_CONFIRM.y + 10,
        15.0,
        if !ready {
            SEPIA_LIGHT
        } else if active {
            INK_DARK
        } else {
            PAPER
        },
    );
    if !app.market_feedback.is_empty() {
        fb.draw_text_left(
            &mut faces.story,
            &app.market_feedback,
            408,
            300,
            14.0,
            BORDEAUX,
        );
    } else {
        fb.draw_text_left(
            &mut faces.story,
            "Le total tient compte de tout le lot.",
            408,
            300,
            14.0,
            SEPIA_LIGHT,
        );
    }
}

fn market_logbook(fb: &mut View, app: &App, port: usize) {
    let e = &app.economy;
    let good = app.market_good;
    let mut faces = typefaces();
    fb.fill_rect(398, 341, 548, 154, MARKET_SHADOW);
    fb.fill_rect(392, 336, 548, 154, INK);
    fb.draw_rect(392, 336, 548, 154, GOLD);
    fb.draw_text_left(
        &mut faces.title,
        &format!("Carnet de course - {}", GOODS[good]),
        408,
        343,
        18.0,
        GOLD,
    );
    fb.draw_text_left(
        &mut faces.data,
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
        fb.draw_text_left(&mut faces.title, p.name, 418, y + 2, 14.0, PAPER);
        if let Some(o) = e.observation(i) {
            let age = e.day() - o.day;
            fb.draw_text_right(
                &mut faces.data,
                &format!("vu il y a {age} j"),
                914,
                y + 6,
                8.5,
                MUTED,
            );
            fb.draw_text_left(
                &mut faces.data,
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
            fb.draw_text_left(
                &mut faces.data,
                &format!("Vente {}", price(o.sell[good])),
                548,
                y + 22,
                14.0,
                if interesting { ACTIVE_GREEN } else { PAPER },
            );
            if interesting {
                fb.draw_text_left(&mut faces.data, "piste !", 846, y + 25, 8.5, ACTIVE_GREEN);
            }
        } else {
            fb.draw_text_left(
                &mut faces.story,
                "À explorer - prix inconnus",
                418,
                y + 18,
                13.0,
                MUTED,
            );
        }
    }
}

fn market(fb: &mut View, app: &App, port: usize) {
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
        fb.draw_text_left(&mut faces.title, "Marché", 22, 8, 34.0, PAPER);
        fb.draw_text_left(&mut faces.title, PORTS[port].name, 24, 46, 20.0, GOLD);
        let name_w = typography::width(&mut faces.title, PORTS[port].name, 20.0);
        fb.draw_text_left(
            &mut faces.data,
            PORTS[port].title,
            24 + name_w + 12,
            53,
            10.0,
            MUTED,
        );
        let title_w = typography::width(&mut faces.data, PORTS[port].title, 10.0);
        fb.draw_text_left(
            &mut faces.story,
            PORTS[port].motto,
            24 + name_w + 12 + title_w + 14,
            50,
            13.5,
            PAPER,
        );
        coin(fb, 600, 24);
        fb.draw_text_left(
            &mut faces.data,
            &format!("{} OR", e.cash()),
            622,
            10,
            22.0,
            GOLD,
        );
        fb.draw_text_left(
            &mut faces.data,
            &format!("Jour {}", e.day()),
            622,
            44,
            11.0,
            PAPER,
        );
        let hovered = app.pointer_hovered == Some(crate::interface::MARKET_BACK_ACTION);
        let active = app.pointer_active == Some(crate::interface::MARKET_BACK_ACTION);
        draw_ui_button(
            fb,
            &mut faces.data,
            MARKET_BACK,
            "FERMER",
            ButtonState::new(hovered, active),
            11.0,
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
            "{} / {} : choisir   |   {} / {} : quantité (Maj x5)   |   {} : achat / vente   |   Souris / tactile : cartes et boutons",
            app.controls.primary_label(SAILS_RAISE),
            app.controls.primary_label(SAILS_LOWER),
            app.controls.primary_label(STEER_LEFT),
            app.controls.primary_label(STEER_RIGHT),
            app.controls.primary_label(SWITCH_SIDE),
        );
        fb.draw_text_left(&mut faces.data, &line1, 20, 493, 10.0, PAPER);
        let line2 = format!(
            "{} : confirmer   |   {} : quitter le marché   |   {} : nouvelle partie",
            app.controls.primary_label(INTERACT),
            app.controls.primary_label(PAUSE),
            app.controls.primary_label(RESET),
        );
        fb.draw_text_left(&mut faces.data, &line2, 20, 507, 10.0, MUTED);
        fb.draw_text_left(&mut faces.story, &voyage_hint(app), 20, 519, 13.5, GOLD);
        fb.draw_text_right(
            &mut faces.data,
            app.sound_level().label(),
            940,
            523,
            9.0,
            MUTED,
        );
    }
}

fn journal(fb: &mut View, app: &App) {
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
    fb.draw_text_left(&mut faces.title, "Journal de bord", 88, 28, 40.0, INK_DARK);
    fb.draw_text_left(
        &mut faces.story,
        "Archipel des Trois Vents - carnet du capitaine",
        90,
        76,
        17.0,
        SEPIA,
    );
    let (journal_hovered, journal_active) = ui_state(app, crate::interface::JOURNAL_BACK_ACTION);
    let (journal_bg, journal_border, journal_text) = if journal_active {
        (LEATHER, GOLD, PAPER)
    } else if journal_hovered {
        (Pixel::rgb(108, 72, 48), PAPER, PAPER)
    } else {
        (WOOD, GOLD, PAPER)
    };
    fb.fill_rect(
        JOURNAL_BACK.x,
        JOURNAL_BACK.y,
        JOURNAL_BACK.width as i32,
        JOURNAL_BACK.height as i32,
        journal_bg,
    );
    fb.draw_rect(
        JOURNAL_BACK.x,
        JOURNAL_BACK.y,
        JOURNAL_BACK.width as i32,
        JOURNAL_BACK.height as i32,
        journal_border,
    );
    fb.draw_text_center(
        &mut faces.data,
        "FERMER",
        JOURNAL_BACK.x + JOURNAL_BACK.width as i32 / 2,
        JOURNAL_BACK.y + 10,
        11.0,
        journal_text,
    );
    fb.draw_line(88, 102, 902, 102, SEPIA_LIGHT);

    let known = app.known_lore();
    for (row, lore) in known.iter().enumerate() {
        let y = 108 + row as i32 * 51;
        if y + 50 > fb.height() - 44 {
            break;
        }
        lore_emblem(fb, 92, y + 13, *lore);
        fb.draw_text_left(&mut faces.title, lore.title(), 122, y + 3, 19.0, INK_DARK);
        fb.draw_text_right(&mut faces.data, lore.source(), 900, y + 8, 9.5, SEPIA_LIGHT);
        fb.draw_text_left(
            &mut faces.story,
            lore.definition(),
            122,
            y + 23,
            15.5,
            INK_DARK,
        );
        fb.draw_text_left(
            &mut faces.story,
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
        fb.draw_text_left(
            &mut faces.story,
            "Le monde est un livre.",
            690,
            438,
            17.0,
            SEPIA_LIGHT,
        );
    }
    fb.draw_text_left(
        &mut faces.story,
        &voyage_hint(app),
        88,
        481,
        15.0,
        Pixel::rgb(146, 102, 44),
    );
    fb.draw_text_right(
        &mut faces.data,
        &format!("Échap / H : retour   -   {}", app.sound_level().label()),
        900,
        484,
        9.5,
        SEPIA_LIGHT,
    );
    fb.draw_text_left(
        &mut faces.story,
        &app.contract.status_line(),
        88,
        498,
        12.0,
        SEPIA,
    );
}

fn lore_emblem(fb: &mut View, x: i32, y: i32, lore: Lore) {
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

fn intro(fb: &mut View, app: &App) {
    let x = 96;
    let y = 48;
    let w = 768;
    let h = 342;
    let mut faces = typefaces();
    fb.fill_rect(x + 6, y + 6, w, h, Pixel::rgb(20, 13, 10));
    fb.fill_rect(x, y, w, h, LEATHER);
    fb.fill_rect(x + 8, y + 8, w - 16, h - 16, PARCHMENT);
    fb.draw_rect(x + 8, y + 8, w - 16, h - 16, SEPIA);
    fb.draw_rect(x + 12, y + 12, w - 24, h - 24, SEPIA_LIGHT);
    fb.draw_text_left(
        &mut faces.title,
        "Pirates Reborn",
        x + 36,
        y + 24,
        40.0,
        INK_DARK,
    );
    fb.draw_text_left(
        &mut faces.story,
        "Premier Voyage - Archipel des Trois Vents",
        x + 38,
        y + 68,
        19.0,
        SEPIA,
    );
    fb.draw_line(x + 36, y + 94, x + w - 37, y + 94, SEPIA_LIGHT);
    fb.draw_text_left(
        &mut faces.story,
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
        fb.draw_text_left(
            &mut faces.story,
            step,
            x + 52,
            y + 134 + index as i32 * 22,
            16.0,
            SEPIA,
        );
    }
    fb.draw_text_left(
        &mut faces.data,
        "Le vent pousse vers l'est. Le HUD indique cap, vitesse, vent et port proche.",
        x + 38,
        y + 204,
        11.0,
        SEPIA_LIGHT,
    );
    fb.draw_text_left(
        &mut faces.data,
        "H : journal | M : carte | S : son | Échap : pause | R : nouvelle partie",
        x + 38,
        y + 220,
        11.0,
        SEPIA_LIGHT,
    );
    let (intro_hovered, intro_active) = ui_state(app, crate::interface::INTRO_START_ACTION);
    let (intro_bg, intro_border, intro_text) = if intro_active {
        (Pixel::rgb(248, 235, 198), INK_DARK, INK_DARK)
    } else if intro_hovered {
        (Pixel::rgb(231, 194, 118), SEPIA, INK_DARK)
    } else {
        (GOLD, SEPIA, INK_DARK)
    };
    fb.fill_rect(
        INTRO_START.x,
        INTRO_START.y,
        INTRO_START.width as i32,
        INTRO_START.height as i32,
        intro_bg,
    );
    fb.draw_rect(
        INTRO_START.x,
        INTRO_START.y,
        INTRO_START.width as i32,
        INTRO_START.height as i32,
        intro_border,
    );
    fb.draw_text_center(
        &mut faces.data,
        "Entrée / Sud / clic : prendre la barre",
        INTRO_START.x + INTRO_START.width as i32 / 2,
        INTRO_START.y + 8,
        17.0,
        intro_text,
    );
    if let Some(port) = app.docked_port() {
        fb.draw_text_left(
            &mut faces.story,
            PORTS[port].motto,
            x + 38,
            y + 296,
            15.0,
            SEPIA,
        );
    }
    let hud_y = fb.height() - HUD_HEIGHT as i32;
    fb.fill_rect(0, hud_y, fb.width(), HUD_HEIGHT as i32, INK);
    fb.draw_line(0, hud_y, fb.width() - 1, hud_y, GOLD);
    fb.draw_line(0, hud_y + 2, fb.width() - 1, hud_y + 2, WOOD);
    fb.draw_text_left(
        &mut faces.title,
        "Pirates Reborn",
        20,
        hud_y + 16,
        25.0,
        GOLD,
    );
    fb.draw_text_left(
        &mut faces.story,
        "Un jeu de cabotage, de commerce et de découvertes dans les Caraïbes.",
        20,
        hud_y + 48,
        15.0,
        PAPER,
    );
    fb.draw_text_left(&mut faces.data,
        "Clavier : flèches, Entrée, E, Tab, H, M, S, Échap, R - Manette : D-pad, Sud, Start - Souris / tactile : boutons à l'écran.",
        20,
        hud_y + 68,
        9.5,
        MUTED,
    );
}

fn pause_panel(fb: &mut View, app: &App) {
    let x = fb.width() / 2 - 250;
    let y = 100;
    let w = 500;
    let h = 200;
    let mut faces = typefaces();
    fb.fill_rect(x + 5, y + 5, w, h, Pixel::rgb(5, 15, 21));
    fb.fill_rect(x, y, w, h, INK);
    fb.draw_rect(x, y, w, h, GOLD);
    fb.draw_rect(x + 4, y + 4, w - 8, h - 8, Pixel::rgb(57, 76, 73));
    fb.draw_text_center(&mut faces.title, "PAUSE", x + w / 2, y + 14, 32.0, GOLD);
    fb.draw_line(x + 24, y + 54, x + w - 25, y + 54, Pixel::rgb(57, 76, 73));
    fb.draw_text_left(
        &mut faces.data,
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
    fb.draw_text_left(
        &mut faces.data,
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
    fb.draw_text_left(
        &mut faces.data,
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
        fb.draw_text_left(
            &mut faces.story,
            PORTS[port].motto,
            x + 24,
            y + 132,
            15.0,
            GOLD,
        );
    } else {
        fb.draw_text_left(
            &mut faces.story,
            &voyage_hint(app),
            x + 24,
            y + 132,
            15.0,
            GOLD,
        );
    }
    fb.draw_text_left(
        &mut faces.story,
        "Options, audio et commandes depuis le menu de pause.",
        x + 24,
        y + 162,
        13.0,
        MUTED,
    );
}

fn world_view(fb: &mut View, app: &App) {
    let sea_h = fb.height() - HUD_HEIGHT as i32;
    let origin = camera_for(app.sim.position, fb.width() as u32, sea_h as u32);
    let cx = ((origin[0] + SCALE / 2).div_euclid(SCALE)) as i32;
    let cy = ((origin[1] + SCALE / 2).div_euclid(SCALE)) as i32;
    ocean(fb, cx, cy, sea_h, app.sim.ticks);
    fb.draw_rect(
        -cx,
        -cy,
        WORLD[0] as i32,
        WORLD[1] as i32,
        Pixel::rgb(28, 95, 111),
    );
    let scale = fb.scale();
    with_island_art(scale, |arts| {
        for art in arts {
            fb.draw_image_logical(art.origin[0] - cx, art.origin[1] - cy, &art.image);
        }
    });
    sea_sites(fb, app, cx, cy, sea_h);
    ports(fb, cx, cy, sea_h, app.sim.ticks);
    wake(fb, app, cx, cy);
    let player_x = ((app.sim.position[0] + SCALE / 2) / SCALE) as i32 - cx;
    let player_y = ((app.sim.position[1] + SCALE / 2) / SCALE) as i32 - cy;
    let you_y = if player_y < 38 {
        player_y + 24
    } else {
        player_y - 34
    };
    let you_rect = Rect {
        x: player_x - 24,
        y: you_y,
        width: 48,
        height: 14,
    };
    let mut occupied: Vec<Rect> = vec![you_rect];
    if app.docked_port().is_some() && !app.port_panel_hidden {
        occupied.push(PORT_PANEL);
    }
    occupied.push(Rect {
        x: 12,
        y: 8,
        width: 420,
        height: 62,
    });
    if app.notice.is_some() {
        occupied.push(Rect {
            x: fb.width() - 502,
            y: 8,
            width: 490,
            height: 62,
        });
    }
    for port in PORTS {
        let px = port.position[0] as i32 - cx;
        let py = port.position[1] as i32 - cy;
        occupied.push(Rect {
            x: px - 92,
            y: py + 16,
            width: 184,
            height: 42,
        });
    }
    traffic_ships(fb, app, cx, cy, &mut occupied);
    {
        let mut faces = typefaces();
        fb.fill_rect(
            you_rect.x,
            you_rect.y,
            you_rect.width as i32,
            you_rect.height as i32,
            INK,
        );
        fb.draw_rect(
            you_rect.x,
            you_rect.y,
            you_rect.width as i32,
            you_rect.height as i32,
            GOLD,
        );
        fb.draw_text_center(&mut faces.data, "VOUS", player_x, you_y + 1, 8.0, GOLD);
    }
    {
        let mut faces = typefaces();
        let card_visible = app.docked_port().is_some();
        for island in ISLANDS {
            let x = island.rect[0] as i32 + 20 - cx;
            let y = island.rect[1] as i32 - 25 - cy;
            let overlaps_card = card_visible && x < 594 && x + 100 > 396 && y < 293 && y + 16 > 170;
            if !overlaps_card && (4..fb.width() - 150).contains(&x) && (10..sea_h - 15).contains(&y)
            {
                fb.draw_text_left(&mut faces.story, island.name, x, y, 14.0, MUTED);
            }
        }
    }
}

fn ship_view(fb: &mut View, x: i32, y: i32, heading: u8, sails: bool, height: f32) {
    let height_px = ((height * fb.scale()).round() as u32).max(12);
    if let Some(sprite) = ship_sprite_image(heading, sails, height_px) {
        fb.draw_image_centered(x, y, sprite);
        return;
    }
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

fn ship_at(fb: &mut View, app: &App, cx: i32, cy: i32) {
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
    ship_view(fb, x, y, app.sim.heading, app.sim.sails, 36.0);
}

pub fn scene(fb: &mut Framebuffer, app: &App) {
    let mut view = View::new(fb);
    scene_view(&mut view, app);
}

fn scene_view(fb: &mut View, app: &App) {
    if let Some(port) = app.market_port {
        market(fb, app, port);
        return;
    }
    if app.tavern_open {
        tavern(fb, app);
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
    let sea_h = fb.height() - HUD_HEIGHT as i32;
    let origin = camera_for(app.sim.position, fb.width() as u32, sea_h as u32);
    let cx = ((origin[0] + SCALE / 2).div_euclid(SCALE)) as i32;
    let cy = ((origin[1] + SCALE / 2).div_euclid(SCALE)) as i32;
    if app.intro {
        world_view(fb, app);
        intro(fb, app);
        return;
    }
    world_view(fb, app);
    port_edge_markers(fb, app, cx, cy, sea_h);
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
    fn atlas_cells_are_bounded_transparent_and_distinct() {
        let goods = goods_atlas().expect("goods atlas");
        assert_eq!((goods.width(), goods.height()), (1254, 1254));
        let mut goods_digests = Vec::new();
        for cell in GOODS_CELLS {
            assert!(cell.x + cell.width <= goods.width());
            assert!(cell.y + cell.height <= goods.height());
            let mut transparent = 0;
            let mut opaque = 0;
            let mut digest = 0_u64;
            for y in (cell.y..cell.y + cell.height).step_by(2) {
                for x in (cell.x..cell.x + cell.width).step_by(2) {
                    let index = ((y * goods.width() + x) * 4) as usize;
                    let sample = &goods.as_rgba8()[index..index + 4];
                    if sample[3] == 0 {
                        transparent += 1;
                    }
                    if sample[3] > 200 {
                        opaque += 1;
                    }
                    digest = digest
                        .wrapping_mul(131)
                        .wrapping_add(u64::from(sample[3]) + u64::from(sample[0]));
                }
            }
            assert!(transparent > 200, "cell must keep transparent margins");
            assert!(opaque > 1000, "cell must contain the illustrated good");
            assert!(!goods_digests.contains(&digest));
            goods_digests.push(digest);
        }
        let world = world_atlas().expect("world atlas");
        assert_eq!((world.width(), world.height()), (1536, 1024));
        let mut world_digests = Vec::new();
        for cell in WORLD_CELLS {
            assert!(cell.x + cell.width <= world.width());
            assert!(cell.y + cell.height <= world.height());
            let mut transparent = 0;
            let mut opaque = 0;
            let mut digest = 0_u64;
            for y in (cell.y..cell.y + cell.height).step_by(3) {
                for x in (cell.x..cell.x + cell.width).step_by(3) {
                    let index = ((y * world.width() + x) * 4) as usize;
                    let sample = &world.as_rgba8()[index..index + 4];
                    if sample[3] == 0 {
                        transparent += 1;
                    }
                    if sample[3] > 200 {
                        opaque += 1;
                    }
                    digest = digest
                        .wrapping_mul(131)
                        .wrapping_add(u64::from(sample[3]) + u64::from(sample[1]));
                }
            }
            assert!(transparent > 200);
            assert!(opaque > 1000);
            assert!(!world_digests.contains(&digest));
            world_digests.push(digest);
        }
        let ships = ship_atlas().expect("ship atlas");
        assert_eq!((ships.width(), ships.height()), (1254, 1254));
        for cell in [SLOOP_HIGH, SLOOP_LOW] {
            assert!(cell.x + cell.width <= ships.width());
            assert!(cell.y + cell.height <= ships.height());
            let mut transparent = 0;
            let mut opaque = 0;
            for y in (cell.y..cell.y + cell.height).step_by(2) {
                for x in (cell.x..cell.x + cell.width).step_by(2) {
                    let index = ((y * ships.width() + x) * 4) as usize;
                    let alpha = ships.as_rgba8()[index + 3];
                    if alpha == 0 {
                        transparent += 1;
                    }
                    if alpha > 200 {
                        opaque += 1;
                    }
                }
            }
            assert!(transparent > 1000);
            assert!(opaque > 1000);
        }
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
