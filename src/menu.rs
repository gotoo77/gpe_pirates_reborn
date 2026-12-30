//! Main menu, pause and options built on GPE's MenuStack, UiStateStore and
//! outline-font widgets. The game owns only its pages, labels and domain values.
use crate::{
    app::Controls,
    controls::{ACTION_SPECS, GAMEPAD_SLOT, GameControls, KEYBOARD_SLOT, action_label},
    sound::DEFAULT_AUDIO,
    typography::{self, Face, typefaces},
};
use gotoo_pixel_engine::{
    ConfigurationError, ControlBinding, Framebuffer, GamepadButton, Image, ImageFilter, ImageFit,
    Key, LocalStorage, Pixel, Rect, Size,
    outline_text::OutlineFont,
    ui::{
        UiComponentStyle, UiStyleOverride, UiStyleSheet, UiTheme,
        experimental::{
            UiBuilder, UiInput, UiNavInput, UiOutlineText, WidgetRef, run_headless_styled,
            run_with_input_styled_outline,
        },
        menu::{AudioSettings, MenuStack},
    },
};
use std::sync::OnceLock;

pub const PAPER: Pixel = Pixel::rgb(243, 230, 200);
pub const GOLD: Pixel = Pixel::rgb(206, 161, 83);
pub const INK: Pixel = Pixel::rgb(12, 30, 39);
pub const MUTED: Pixel = Pixel::rgb(166, 184, 176);
pub const WOOD: Pixel = Pixel::rgb(73, 50, 39);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuPage {
    Main,
    Pause,
    Options,
    Audio,
    Controls,
    Rebind(usize),
    Capture(usize, usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuMode {
    Main,
    Pause,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuOutcome {
    None,
    Navigated,
    Play,
    Resume,
    MainMenu,
    Quit,
    ControlsChanged,
}

pub struct MenuSystem {
    stack: MenuStack<MenuPage>,
    mode: MenuMode,
    active: bool,
    ui_font: OutlineFont,
    status: String,
}

impl MenuSystem {
    pub fn new() -> Self {
        Self {
            stack: MenuStack::new(MenuPage::Main),
            mode: MenuMode::Main,
            active: false,
            ui_font: Face::Lato.load().expect("embedded Lato font"),
            status: String::new(),
        }
    }

    pub fn open_main(&mut self) {
        self.mode = MenuMode::Main;
        self.active = true;
        self.stack = MenuStack::new(MenuPage::Main);
        self.status.clear();
    }

    pub fn open_pause(&mut self) {
        self.mode = MenuMode::Pause;
        self.active = true;
        self.stack = MenuStack::new(MenuPage::Pause);
        self.status.clear();
    }

    pub fn close(&mut self) {
        self.active = false;
        self.status.clear();
    }

    pub fn active(&self) -> bool {
        self.active
    }

    pub fn mode(&self) -> MenuMode {
        self.mode
    }

    pub fn page(&self) -> MenuPage {
        *self.stack.current()
    }

    pub fn depth(&self) -> usize {
        self.stack.depth()
    }

    pub fn capturing(&self) -> bool {
        matches!(self.page(), MenuPage::Capture(..))
    }

    pub fn status(&self) -> &str {
        &self.status
    }

    pub fn set_status(&mut self, text: impl Into<String>) {
        self.status = text.into();
    }

    fn page_title(&self) -> &'static str {
        match self.page() {
            MenuPage::Main => "PIRATES REBORN",
            MenuPage::Pause => "PAUSE",
            MenuPage::Options => "OPTIONS",
            MenuPage::Audio => "AUDIO",
            MenuPage::Controls => "COMMANDES",
            MenuPage::Rebind(_) => "RÉASSIGNER",
            MenuPage::Capture(..) => "NOUVELLE COMMANDE",
        }
    }

    fn surface_for(page: MenuPage) -> Size {
        match page {
            MenuPage::Main => Size {
                width: 440,
                height: 160,
            },
            MenuPage::Pause => Size {
                width: 520,
                height: 200,
            },
            MenuPage::Options => Size {
                width: 480,
                height: 160,
            },
            MenuPage::Audio => Size {
                width: 640,
                height: 284,
            },
            MenuPage::Controls => Size {
                width: 860,
                height: 420,
            },
            MenuPage::Rebind(_) => Size {
                width: 640,
                height: 160,
            },
            MenuPage::Capture(..) => Size {
                width: 640,
                height: 150,
            },
        }
    }

    fn theme_for(page: MenuPage) -> UiTheme {
        let compact = matches!(page, MenuPage::Controls);
        UiTheme {
            padding: if compact { 10 } else { 14 },
            row_height: if compact { 28 } else { 36 },
            row_spacing: if compact { 2 } else { 6 },
            text_scale: 1,
            text: PAPER,
            muted_text: MUTED,
            control_background: Pixel::rgba(16, 36, 44, 232),
            border: Pixel::rgb(119, 162, 168),
            accent: GOLD,
            ..UiTheme::default()
        }
    }

    fn stylesheet() -> UiStyleSheet {
        UiStyleSheet {
            button: UiComponentStyle {
                focused: UiStyleOverride {
                    background: Some(GOLD),
                    border: Some(PAPER),
                    text: Some(INK),
                    accent: Some(INK),
                    ..UiStyleOverride::default()
                },
                ..UiComponentStyle::default()
            },
            slider_f32: UiComponentStyle {
                focused: UiStyleOverride {
                    border: Some(GOLD),
                    text: Some(PAPER),
                    ..UiStyleOverride::default()
                },
                ..UiComponentStyle::default()
            },
            ..UiStyleSheet::default()
        }
    }

    pub fn handle_input(
        &mut self,
        controls: Controls,
        audio: &mut AudioSettings,
        game_controls: &mut GameControls,
    ) -> MenuOutcome {
        if !self.active {
            return MenuOutcome::None;
        }
        let nav = UiNavInput {
            up: controls.raise,
            down: controls.lower,
            left: controls.rudder < 0,
            right: controls.rudder > 0,
            confirm: controls.market,
            cancel: controls.pause || controls.market_close,
        };
        let page = self.page();
        if let MenuPage::Capture(action, slot) = page {
            if nav.cancel {
                self.stack.back();
                self.status.clear();
                return MenuOutcome::Navigated;
            }
            let Some(binding) = controls.captured_binding else {
                return MenuOutcome::None;
            };
            if matches!(binding, ControlBinding::Key(Key::Escape))
                || matches!(
                    binding,
                    ControlBinding::Gamepad(GamepadButton::Start | GamepadButton::East)
                )
            {
                self.stack.back();
                self.status.clear();
                return MenuOutcome::Navigated;
            }
            return match game_controls.replace(action, slot, binding) {
                Ok(()) => {
                    self.stack.back();
                    if matches!(self.page(), MenuPage::Rebind(_)) {
                        self.stack.back();
                    }
                    self.status = format!("COMMANDE MISE À JOUR : {}", ACTION_SPECS[action].label);
                    MenuOutcome::ControlsChanged
                }
                Err(error) => {
                    self.status = configuration_message(error);
                    MenuOutcome::None
                }
            };
        }

        let surface = Self::surface_for(page);
        let theme = Self::theme_for(page);
        let stylesheet = Self::stylesheet();
        let audio_snapshot = *audio;
        let status = self.status.clone();
        let (output, handles) = run_headless_styled(
            surface,
            self.stack.ui_state_mut(),
            nav,
            theme,
            stylesheet,
            |ui| build_page(ui, page, &audio_snapshot, game_controls, &status),
        );

        if nav.cancel || output.cancel_requested() {
            if self.page() == MenuPage::Pause && self.stack.depth() == 1 {
                return MenuOutcome::Resume;
            }
            if self.stack.depth() > 1 {
                self.stack.back();
                self.status.clear();
                return MenuOutcome::Navigated;
            }
            return MenuOutcome::None;
        }

        match page {
            MenuPage::Main => {
                if output.activated(handles.buttons[0]) {
                    return MenuOutcome::Play;
                }
                if output.activated(handles.buttons[1]) {
                    self.stack.push(MenuPage::Options);
                    return MenuOutcome::Navigated;
                }
                if output.activated(handles.buttons[2]) {
                    return MenuOutcome::Quit;
                }
            }
            MenuPage::Pause => {
                if output.activated(handles.buttons[0]) {
                    return MenuOutcome::Resume;
                }
                if output.activated(handles.buttons[1]) {
                    self.stack.push(MenuPage::Options);
                    return MenuOutcome::Navigated;
                }
                if output.activated(handles.buttons[2]) {
                    return MenuOutcome::MainMenu;
                }
                if output.activated(handles.buttons[3]) {
                    return MenuOutcome::Quit;
                }
            }
            MenuPage::Options => {
                if output.activated(handles.buttons[0]) {
                    self.stack.push(MenuPage::Audio);
                    return MenuOutcome::Navigated;
                }
                if output.activated(handles.buttons[1]) {
                    self.stack.push(MenuPage::Controls);
                    return MenuOutcome::Navigated;
                }
                if output.activated(handles.buttons[2]) {
                    self.stack.back();
                    return MenuOutcome::Navigated;
                }
            }
            MenuPage::Audio => {
                for (index, value) in handles.sliders.iter().enumerate() {
                    let Some(changed) = output.changed(*value) else {
                        continue;
                    };
                    match index {
                        0 => audio.master = changed,
                        1 => audio.music = changed,
                        2 => audio.sfx = changed,
                        _ => audio.ui = changed,
                    }
                }
                if output.activated(handles.buttons[0]) {
                    *audio = DEFAULT_AUDIO;
                }
                if output.activated(handles.buttons[1]) {
                    self.stack.back();
                    return MenuOutcome::Navigated;
                }
            }
            MenuPage::Controls => {
                for (index, handle) in handles.buttons.iter().take(ACTION_SPECS.len()).enumerate() {
                    if output.activated(*handle) {
                        self.stack.push(MenuPage::Rebind(index));
                        return MenuOutcome::Navigated;
                    }
                }
                if output.activated(handles.buttons[ACTION_SPECS.len()]) {
                    game_controls.restore_defaults();
                    self.status = "COMMANDES PAR DÉFAUT RESTAURÉES".to_owned();
                    return MenuOutcome::ControlsChanged;
                }
                if output.activated(handles.buttons[ACTION_SPECS.len() + 1]) {
                    self.stack.back();
                    return MenuOutcome::Navigated;
                }
            }
            MenuPage::Rebind(action) => {
                if output.activated(handles.buttons[0]) {
                    self.stack.push(MenuPage::Capture(action, KEYBOARD_SLOT));
                    return MenuOutcome::Navigated;
                }
                if output.activated(handles.buttons[1]) {
                    self.stack.push(MenuPage::Capture(action, GAMEPAD_SLOT));
                    return MenuOutcome::Navigated;
                }
                if output.activated(handles.buttons[2]) {
                    self.stack.back();
                    return MenuOutcome::Navigated;
                }
            }
            MenuPage::Capture(..) => {}
        }
        MenuOutcome::None
    }

    fn panel_geometry(page: MenuPage, width: i32, height: i32) -> (Rect, (i32, i32)) {
        let surface = Self::surface_for(page);
        if page == MenuPage::Main {
            let panel = Rect {
                x: 54,
                y: 326,
                width: surface.width + 20,
                height: surface.height + 20,
            };
            return (panel, (panel.x + 10, panel.y + 10));
        }
        let panel_w = surface.width + 48;
        let panel_h = surface.height + 108;
        let x = (width - panel_w as i32) / 2;
        let y = ((height - panel_h as i32) / 2).max(6);
        let panel = Rect {
            x,
            y,
            width: panel_w,
            height: panel_h,
        };
        (panel, (panel.x + 24, panel.y + 78))
    }

    pub fn draw(&mut self, fb: &mut Framebuffer, audio: &AudioSettings, controls: &GameControls) {
        let page = self.page();
        if self.mode == MenuMode::Main {
            draw_backdrop(fb);
            if page == MenuPage::Main {
                let mut faces = typefaces();
                fb.fill_rect(34, 26, 580, 166, INK);
                fb.draw_rect(34, 26, 580, 166, GOLD);
                fb.draw_rect(39, 31, 570, 156, WOOD);
                typography::draw_left(&mut faces.title, fb, "Pirates Reborn", 56, 44, 54.0, PAPER);
                typography::draw_left(
                    &mut faces.story,
                    fb,
                    "Archipel des Trois Vents",
                    58,
                    106,
                    24.0,
                    GOLD,
                );
                typography::draw_left(
                    &mut faces.story,
                    fb,
                    "Un navire, trois ports, une mer à apprendre.",
                    60,
                    134,
                    16.0,
                    PAPER,
                );
                fb.draw_line(58, 160, 590, 160, GOLD);
            }
        }
        let (width, height) = (fb.width() as i32, fb.height() as i32);
        let (panel, origin) = Self::panel_geometry(page, width, height);
        fb.fill_rect(
            panel.x + 5,
            panel.y + 5,
            panel.width,
            panel.height,
            Pixel::rgb(5, 15, 21),
        );
        fb.fill_rect(panel.x, panel.y, panel.width, panel.height, INK);
        fb.draw_rect(panel.x, panel.y, panel.width, panel.height, GOLD);
        fb.draw_rect(
            panel.x + 4,
            panel.y + 4,
            panel.width - 8,
            panel.height - 8,
            Pixel::rgb(57, 76, 73),
        );
        if page != MenuPage::Main {
            let title = self.page_title();
            let mut faces = typefaces();
            let title_px = match page {
                MenuPage::Controls => 27.0,
                MenuPage::Pause => 34.0,
                _ => 30.0,
            };
            typography::draw_center(
                &mut faces.title,
                fb,
                title,
                panel.x + panel.width as i32 / 2,
                panel.y + 20,
                title_px,
                GOLD,
            );
            let subtitle = match page {
                MenuPage::Pause => "Le voyage attend vos ordres.",
                MenuPage::Options => "Réglez le son, le clavier et la manette.",
                MenuPage::Audio => "Un seul jeu de volumes pour toute l'aventure.",
                MenuPage::Controls => "Choisissez une action à réassigner.",
                MenuPage::Rebind(action) => ACTION_SPECS[action].label,
                MenuPage::Capture(..) => "Appuyez sur la touche ou le bouton à associer.",
                MenuPage::Main => "",
            };
            if !subtitle.is_empty() {
                typography::draw_center(
                    &mut faces.story,
                    fb,
                    subtitle,
                    panel.x + panel.width as i32 / 2,
                    panel.y + 57,
                    16.0,
                    MUTED,
                );
            }
        }

        let surface = Self::surface_for(page);
        let mut scratch = Framebuffer::new(surface.width, surface.height);
        scratch.clear(Pixel::TRANSPARENT);
        let theme = Self::theme_for(page);
        let stylesheet = Self::stylesheet();
        let status = self.status.clone();
        let compact = matches!(page, MenuPage::Controls);
        let text_px = if compact { 14.0 } else { 17.0 };
        let font = &mut self.ui_font;
        let (_, _) = run_with_input_styled_outline(
            &mut scratch,
            self.stack.ui_state_mut(),
            UiInput {
                nav: UiNavInput::default(),
                ..UiInput::default()
            },
            theme,
            stylesheet,
            UiOutlineText {
                font,
                text_px,
                raster_scale: 2,
            },
            |ui| build_page(ui, page, audio, controls, &status),
        );
        if let Ok(image) =
            Image::from_rgba8(surface.width, surface.height, scratch.as_rgba8().to_vec())
        {
            fb.draw_image(origin.0, origin.1, &image);
        }
    }
}

impl Default for MenuSystem {
    fn default() -> Self {
        Self::new()
    }
}

struct PageHandles {
    buttons: Vec<WidgetRef<()>>,
    sliders: Vec<WidgetRef<f32>>,
}

fn build_page<'a>(
    ui: &mut UiBuilder<'a>,
    page: MenuPage,
    audio: &AudioSettings,
    controls: &GameControls,
    status: &str,
) -> PageHandles {
    let mut buttons = Vec::new();
    let mut sliders = Vec::new();
    match page {
        MenuPage::Main => {
            buttons.push(ui.keyed("main.play", |ui| ui.button("JOUER")));
            buttons.push(ui.keyed("main.options", |ui| ui.button("OPTIONS")));
            buttons.push(ui.keyed("main.quit", |ui| ui.button("QUITTER")));
        }
        MenuPage::Pause => {
            buttons.push(ui.keyed("pause.resume", |ui| ui.button("REPRENDRE")));
            buttons.push(ui.keyed("pause.options", |ui| ui.button("OPTIONS")));
            buttons.push(ui.keyed("pause.main", |ui| ui.button("MENU PRINCIPAL")));
            buttons.push(ui.keyed("pause.quit", |ui| ui.button("QUITTER")));
        }
        MenuPage::Options => {
            buttons.push(ui.keyed("options.audio", |ui| ui.button("AUDIO")));
            buttons.push(ui.keyed("options.controls", |ui| ui.button("COMMANDES")));
            buttons.push(ui.keyed("options.back", |ui| ui.button("RETOUR")));
        }
        MenuPage::Audio => {
            sliders.push(ui.keyed("audio.master", |ui| {
                ui.slider_f32("VOLUME GÉNÉRAL", audio.master, 0.0..=1.0, 0.05)
            }));
            sliders.push(ui.keyed("audio.music", |ui| {
                ui.slider_f32("MUSIQUE / AMBIANCES", audio.music, 0.0..=1.0, 0.05)
            }));
            sliders.push(ui.keyed("audio.sfx", |ui| {
                ui.slider_f32("EFFETS", audio.sfx, 0.0..=1.0, 0.05)
            }));
            sliders.push(ui.keyed("audio.ui", |ui| {
                ui.slider_f32("INTERFACE", audio.ui, 0.0..=1.0, 0.05)
            }));
            buttons.push(ui.keyed("audio.reset", |ui| ui.button("RÉINITIALISER L'AUDIO")));
            buttons.push(ui.keyed("audio.back", |ui| ui.button("RETOUR")));
        }
        MenuPage::Controls => {
            for (index, row) in controls.row_labels().iter().enumerate() {
                buttons.push(ui.keyed(&format!("controls.{index}"), |ui| ui.button(row.clone())));
            }
            buttons.push(ui.keyed("controls.defaults", |ui| {
                ui.button("RESTAURER LES COMMANDES PAR DÉFAUT")
            }));
            buttons.push(ui.keyed("controls.back", |ui| ui.button("RETOUR")));
        }
        MenuPage::Rebind(action) => {
            buttons.push(ui.keyed("rebind.keyboard", |ui| ui.button("CLAVIER")));
            buttons.push(ui.keyed("rebind.gamepad", |ui| ui.button("MANETTE")));
            buttons.push(ui.keyed("rebind.back", |ui| ui.button("RETOUR")));
            let _ = action;
        }
        MenuPage::Capture(action, slot) => {
            ui.text(format!(
                "{}  -  {}",
                ACTION_SPECS[action].label,
                if slot == KEYBOARD_SLOT {
                    "CLAVIER"
                } else {
                    "MANETTE"
                }
            ));
            ui.text("APPUYEZ SUR UNE TOUCHE OU UN BOUTON À ASSOCIER.");
            ui.text("ÉCHAP / START / EST : ANNULER");
            if !status.is_empty() {
                ui.text(status.to_owned());
            }
        }
    }
    PageHandles { buttons, sliders }
}

fn configuration_message(error: ConfigurationError) -> String {
    match error {
        ConfigurationError::Conflict(left, right, _, _) => format!(
            "CONFLIT : {} ET {} PARTAGENT DÉJÀ CETTE COMMANDE",
            action_label(left),
            action_label(right)
        ),
        ConfigurationError::Reserved(_) => "COMMANDE RÉSERVÉE PAR LE MENU".to_owned(),
        ConfigurationError::WrongSource(_, _) => {
            "SOURCE INVALIDE : CLAVIER OU MANETTE ATTENDU".to_owned()
        }
        ConfigurationError::UnknownAction(_)
        | ConfigurationError::UnknownSlot(_, _)
        | ConfigurationError::FixedSlot(_, _) => "COMMANDE NON MODIFIABLE".to_owned(),
        ConfigurationError::DuplicateAction(_) => "ACTION EN DOUBLE".to_owned(),
        ConfigurationError::InvalidExclusivity(_, _)
        | ConfigurationError::InvalidAxis(_)
        | ConfigurationError::AxisConflict(_, _, _, _) => "COMMANDE INCOMPATIBLE".to_owned(),
    }
}

fn draw_backdrop(fb: &mut Framebuffer) {
    if let Some(art) = title_backdrop() {
        fb.draw_image(0, 0, art);
    } else {
        fb.clear(INK);
    }
}

fn title_backdrop() -> Option<&'static Image> {
    static ART: OnceLock<Option<Image>> = OnceLock::new();
    ART.get_or_init(|| {
        let source = Image::decode_png(include_bytes!("../assets/art/port-brise.png")).ok()?;
        let mut fb = Framebuffer::new(960, 540);
        fb.clear(Pixel::TRANSPARENT);
        fb.draw_image_fit(
            &source,
            Rect {
                x: 0,
                y: 0,
                width: 960,
                height: 540,
            },
            ImageFit::Cover,
            ImageFilter::Linear,
        );
        Image::from_rgba8(960, 540, fb.as_rgba8().to_vec()).ok()
    })
    .as_ref()
}

/// Loads only the preferences persistence hooks; kept here so the menu owns its save path.
pub fn load_preferences(
    storage: &mut dyn LocalStorage,
    audio: &mut AudioSettings,
    controls: &mut GameControls,
) {
    if let Some(loaded) = crate::preferences::load_audio(storage) {
        *audio = loaded;
    }
    crate::preferences::load_controls(storage, controls);
}

pub fn save_preferences(
    storage: &mut dyn LocalStorage,
    audio: AudioSettings,
    controls: &GameControls,
) {
    let _ = crate::preferences::save_audio(storage, audio);
    let _ = crate::preferences::save_controls(storage, controls);
}
