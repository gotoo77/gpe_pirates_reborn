//! Embedded OFL typography for Pirates Reborn.
//!
//! The three faces come from the GPE P4 font catalogue (Cinzel, EB Garamond,
//! Lato) and are embedded in the game so native and Web builds never depend on
//! system or network fonts.
use gotoo_pixel_engine::{Framebuffer, Pixel, Rect, Size, outline_text::OutlineFont};
use std::sync::{Mutex, MutexGuard, OnceLock};

const CINZEL: &[u8] = include_bytes!("../assets/fonts/cinzel/font.ttf");
const EB_GARAMOND: &[u8] = include_bytes!("../assets/fonts/ebgaramond/font.ttf");
const LATO: &[u8] = include_bytes!("../assets/fonts/lato/font.ttf");

const MEASURE_WIDTH: u32 = 4096;
const MEASURE_HEIGHT: u32 = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Cinzel,
    Garamond,
    Lato,
}

impl Face {
    pub const fn bytes(self) -> &'static [u8] {
        match self {
            Self::Cinzel => CINZEL,
            Self::Garamond => EB_GARAMOND,
            Self::Lato => LATO,
        }
    }

    pub fn load(self) -> Result<OutlineFont, &'static str> {
        OutlineFont::from_bytes(self.bytes())
    }
}

pub struct Typefaces {
    pub title: OutlineFont,
    pub story: OutlineFont,
    pub data: OutlineFont,
}

impl Typefaces {
    pub fn load() -> Result<Self, &'static str> {
        Ok(Self {
            title: Face::Cinzel.load()?,
            story: Face::Garamond.load()?,
            data: Face::Lato.load()?,
        })
    }

    pub fn font(&mut self, face: Face) -> &mut OutlineFont {
        match face {
            Face::Cinzel => &mut self.title,
            Face::Garamond => &mut self.story,
            Face::Lato => &mut self.data,
        }
    }
}

static FACES: OnceLock<Mutex<Typefaces>> = OnceLock::new();

pub fn typefaces() -> MutexGuard<'static, Typefaces> {
    let faces = FACES
        .get_or_init(|| Mutex::new(Typefaces::load().expect("embedded OFL typography must load")));
    faces
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub fn draw_block(
    font: &mut OutlineFont,
    fb: &mut Framebuffer,
    text: &str,
    rect: Rect,
    px: f32,
    color: Pixel,
) -> Size {
    font.draw(fb, text, px, rect, color)
}

pub fn width(font: &mut OutlineFont, text: &str, px: f32) -> i32 {
    font.measure(
        text,
        px,
        Rect {
            x: 0,
            y: 0,
            width: MEASURE_WIDTH,
            height: MEASURE_HEIGHT,
        },
    )
    .width as i32
}

pub fn draw_left(
    font: &mut OutlineFont,
    fb: &mut Framebuffer,
    text: &str,
    x: i32,
    y: i32,
    px: f32,
    color: Pixel,
) -> Size {
    let available = fb.width().saturating_sub(x.max(0) as u32).max(1);
    font.draw(
        fb,
        text,
        px,
        Rect {
            x,
            y,
            width: available,
            height: MEASURE_HEIGHT,
        },
        color,
    )
}

pub fn draw_center(
    font: &mut OutlineFont,
    fb: &mut Framebuffer,
    text: &str,
    center_x: i32,
    y: i32,
    px: f32,
    color: Pixel,
) -> Size {
    let text_w = width(font, text, px);
    let x = center_x - text_w / 2;
    font.draw(
        fb,
        text,
        px,
        Rect {
            x,
            y,
            width: (text_w + 8).max(1) as u32,
            height: MEASURE_HEIGHT,
        },
        color,
    )
}

pub fn draw_right(
    font: &mut OutlineFont,
    fb: &mut Framebuffer,
    text: &str,
    right: i32,
    y: i32,
    px: f32,
    color: Pixel,
) -> Size {
    let text_w = width(font, text, px);
    let x = right - text_w;
    font.draw(
        fb,
        text,
        px,
        Rect {
            x,
            y,
            width: (text_w + 8).max(1) as u32,
            height: MEASURE_HEIGHT,
        },
        color,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_three_ofl_faces_load_and_cover_french_accents() {
        let mut faces = Typefaces::load().expect("embedded fonts");
        let sample = "Été à Port-Brise : marché, journal, cargaison — déjà vu";
        for face in [Face::Cinzel, Face::Garamond, Face::Lato] {
            let font = faces.font(face);
            assert!(font.supports_text(sample), "{face:?} must cover accents");
        }
    }

    #[test]
    fn accented_text_renders_pixels_for_every_face() {
        for face in [Face::Cinzel, Face::Garamond, Face::Lato] {
            let mut font = face.load().expect("font");
            let mut fb = Framebuffer::new(320, 48);
            fb.clear(Pixel::BLACK);
            draw_left(
                &mut font,
                &mut fb,
                "Été à Port-Brise",
                4,
                4,
                20.0,
                Pixel::WHITE,
            );
            assert!(fb.as_rgba8().as_chunks::<4>().0.iter().any(|p| p[0] != 0));
        }
    }

    #[test]
    fn outline_text_draws_pixels_and_measures_positive_width() {
        let mut font = Face::Garamond.load().expect("font");
        let mut fb = Framebuffer::new(320, 60);
        fb.clear(Pixel::BLACK);
        let size = draw_left(
            &mut font,
            &mut fb,
            "Journal de bord",
            8,
            8,
            20.0,
            Pixel::WHITE,
        );
        assert!(size.width > 40);
        assert!(size.height > 10);
        assert!(fb.as_rgba8().as_chunks::<4>().0.iter().any(|p| p[0] != 0));
        assert!(width(&mut font, "Journal de bord", 20.0) > 40);
    }
}
