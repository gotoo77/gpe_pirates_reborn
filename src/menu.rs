//! Main menu, pause and options built on GPE's MenuStack, UiStateStore and
//! outline-font widgets. The game owns only its pages, labels and domain values.
use crate::{
    app::Controls,
    controls::{ACTION_SPECS, GAMEPAD_SLOT, GameControls, KEYBOARD_SLOT, action_label},
    display::RenderResolution,
    interface::{LOGICAL_HEIGHT, LOGICAL_WIDTH, TouchMode},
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
            UiBuilder, UiInput, UiNavInput, UiOutlineText, UiPointerInput, WidgetRef,
            run_headless_with_input_styled, run_with_input_styled_outline,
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
    Display,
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
    TouchModeChanged,
}

pub struct MenuSystem {
    stack: MenuStack<MenuPage>,
    mode: MenuMode,
    active: bool,
    ui_font: OutlineFont,
    status: String,
    hover_rect: Option<Rect>,
    active_rects: Vec<Rect>,
}

impl MenuSystem {
    pub fn new() -> Self {
        Self {
            stack: MenuStack::new(MenuPage::Main),
            mode: MenuMode::Main,
            active: false,
            ui_font: Face::Lato.load().expect("embedded Lato font"),
            status: String::new(),
            hover_rect: None,
            active_rects: Vec::new(),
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
            MenuPage::Display => "AFFICHAGE",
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
                height: 200,
            },
            MenuPage::Audio => Size {
                width: 640,
                height: 284,
            },
            MenuPage::Display => Size {
                width: 700,
                height: 220,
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
        Self::theme_for_scale(page, 1.0)
    }

    fn theme_for_scale(page: MenuPage, scale: f32) -> UiTheme {
        let compact = matches!(page, MenuPage::Controls);
        UiTheme {
            padding: (((if compact { 10.0 } else { 14.0 }) * scale).round() as u32).max(1),
            row_height: (((if compact { 28.0 } else { 36.0 }) * scale).round() as u32).max(1),
            row_spacing: (((if compact { 2.0 } else { 6.0 }) * scale).round() as u32).max(1),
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
        display: &mut RenderResolution,
        game_controls: &mut GameControls,
        touch_mode: &mut TouchMode,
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
        let pointer = Self::local_pointer(page, controls);
        let input = UiInput {
            nav,
            pointer,
            touches: &[],
        };
        let (output, handles) = run_headless_with_input_styled(
            surface,
            self.stack.ui_state_mut(),
            input,
            theme,
            stylesheet,
            |ui| {
                build_page(
                    ui,
                    page,
                    &audio_snapshot,
                    *display,
                    game_controls,
                    &status,
                    *touch_mode,
                )
            },
        );
        self.hover_rect = None;
        self.active_rects.clear();
        for handle in &handles.buttons {
            if output.hovered_id() == Some(handle.id()) {
                self.hover_rect = output.rect(*handle);
            }
        }
        for handle in &handles.sliders {
            if output.hovered_id() == Some(handle.id()) {
                self.hover_rect = output.rect(*handle);
            }
        }
        if controls.pointer_held
            && let Some(rect) = self.hover_rect
        {
            self.active_rects.push(rect);
        }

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
                    self.stack.push(MenuPage::Display);
                    return MenuOutcome::Navigated;
                }
                if output.activated(handles.buttons[2]) {
                    self.stack.push(MenuPage::Controls);
                    return MenuOutcome::Navigated;
                }
                if output.activated(handles.buttons[3]) {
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
            MenuPage::Display => {
                if output.activated(handles.buttons[0]) {
                    *display = RenderResolution::Hd720;
                }
                if output.activated(handles.buttons[1]) {
                    *display = RenderResolution::Hd1080;
                }
                if output.activated(handles.buttons[2]) {
                    *display = RenderResolution::Hd1440;
                }
                if output.activated(handles.buttons[3]) {
                    *touch_mode = touch_mode.next();
                    self.status = format!("COMMANDES À L'ÉCRAN : {}", touch_mode.short_label());
                    return MenuOutcome::TouchModeChanged;
                }
                if output.activated(handles.buttons[4]) {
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

    fn local_pointer(page: MenuPage, controls: Controls) -> UiPointerInput {
        let (_, origin) = Self::panel_geometry(page, LOGICAL_WIDTH, LOGICAL_HEIGHT, 1.0);
        if controls.pointer_cancel {
            return UiPointerInput {
                position: None,
                pressed: false,
                released: true,
            };
        }
        UiPointerInput {
            position: controls.pointer.map(|(x, y)| (x - origin.0, y - origin.1)),
            pressed: controls.pointer_down,
            released: controls.pointer_up,
        }
    }

    fn panel_geometry(page: MenuPage, width: i32, height: i32, scale: f32) -> (Rect, (i32, i32)) {
        let surface = Self::surface_for(page);
        let surface_w = ((surface.width as f32) * scale).round() as u32;
        let surface_h = ((surface.height as f32) * scale).round() as u32;
        if page == MenuPage::Main {
            let panel = Rect {
                x: sc(54, scale),
                y: sc(326, scale),
                width: surface_w + sc(20, scale) as u32,
                height: surface_h + sc(20, scale) as u32,
            };
            let inset = sc(10, scale);
            return (panel, (panel.x + inset, panel.y + inset));
        }
        let panel_w = surface_w + sc(48, scale) as u32;
        let panel_h = surface_h + sc(108, scale) as u32;
        let x = (width - panel_w as i32) / 2;
        let y = ((height - panel_h as i32) / 2).max(sc(6, scale));
        let panel = Rect {
            x,
            y,
            width: panel_w,
            height: panel_h,
        };
        (panel, (panel.x + sc(24, scale), panel.y + sc(78, scale)))
    }

    pub fn draw(
        &mut self,
        fb: &mut Framebuffer,
        audio: &AudioSettings,
        display: RenderResolution,
        controls: &GameControls,
        touch_mode: TouchMode,
    ) {
        let page = self.page();
        let scale = (fb.width() as f32 / 960.0).max(0.5);
        let border = (scale.round() as u32).max(1);
        if self.mode == MenuMode::Main {
            draw_backdrop(fb);
            if page == MenuPage::Main {
                let mut faces = typefaces();
                let plaque = Rect {
                    x: sc(34, scale),
                    y: sc(26, scale),
                    width: scu(580, scale),
                    height: scu(166, scale),
                };
                fb.fill_rect(plaque.x, plaque.y, plaque.width, plaque.height, INK);
                draw_border(fb, plaque, GOLD, border);
                let inset = sc(5, scale);
                draw_border(
                    fb,
                    Rect {
                        x: plaque.x + inset,
                        y: plaque.y + inset,
                        width: plaque.width.saturating_sub((inset * 2) as u32),
                        height: plaque.height.saturating_sub((inset * 2) as u32),
                    },
                    WOOD,
                    border,
                );
                typography::draw_left(
                    &mut faces.title,
                    fb,
                    "Pirates Reborn",
                    sc(56, scale),
                    sc(44, scale),
                    54.0 * scale,
                    PAPER,
                );
                typography::draw_left(
                    &mut faces.story,
                    fb,
                    "Archipel des Trois Vents",
                    sc(58, scale),
                    sc(106, scale),
                    24.0 * scale,
                    GOLD,
                );
                typography::draw_left(
                    &mut faces.story,
                    fb,
                    "Un navire, trois ports, une mer à apprendre.",
                    sc(60, scale),
                    sc(134, scale),
                    16.0 * scale,
                    PAPER,
                );
                fb.draw_line(
                    sc(58, scale),
                    sc(160, scale),
                    sc(590, scale),
                    sc(160, scale),
                    GOLD,
                );
            }
        }
        let (width, height) = (fb.width() as i32, fb.height() as i32);
        let (panel, origin) = Self::panel_geometry(page, width, height, scale);
        fb.fill_rect(
            panel.x + sc(5, scale),
            panel.y + sc(5, scale),
            panel.width,
            panel.height,
            Pixel::rgb(5, 15, 21),
        );
        fb.fill_rect(panel.x, panel.y, panel.width, panel.height, INK);
        draw_border(fb, panel, GOLD, border);
        let inset = sc(4, scale);
        draw_border(
            fb,
            Rect {
                x: panel.x + inset,
                y: panel.y + inset,
                width: panel.width.saturating_sub((inset * 2) as u32),
                height: panel.height.saturating_sub((inset * 2) as u32),
            },
            Pixel::rgb(57, 76, 73),
            border,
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
                panel.y + sc(20, scale),
                title_px * scale,
                GOLD,
            );
            let subtitle = match page {
                MenuPage::Pause => "Le voyage attend vos ordres.",
                MenuPage::Options => "Réglez le son, l'affichage, le clavier et la manette.",
                MenuPage::Audio => "Un seul jeu de volumes pour toute l'aventure.",
                MenuPage::Display => {
                    if cfg!(target_arch = "wasm32") {
                        "Résolution logique de rendu ; plein écran via le navigateur, fenêtre redimensionnable."
                    } else {
                        "Résolution logique de rendu ; F11 ou Alt+Entrée : plein écran natif, fenêtre redimensionnable."
                    }
                }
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
                    panel.y + sc(57, scale),
                    16.0 * scale,
                    MUTED,
                );
            }
        }

        let logical = Self::surface_for(page);
        let surface = Size {
            width: scu(logical.width, scale),
            height: scu(logical.height, scale),
        };
        let mut scratch = Framebuffer::new(surface.width, surface.height);
        scratch.clear(Pixel::TRANSPARENT);
        let theme = Self::theme_for_scale(page, scale);
        let stylesheet = Self::stylesheet();
        let status = self.status.clone();
        let compact = matches!(page, MenuPage::Controls);
        let text_px = (if compact { 14.0 } else { 17.0 }) * scale;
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
            |ui| build_page(ui, page, audio, display, controls, &status, touch_mode),
        );
        if let Ok(image) =
            Image::from_rgba8(surface.width, surface.height, scratch.as_rgba8().to_vec())
        {
            fb.draw_image(origin.0, origin.1, &image);
        }
        let to_physical = |rect: Rect| Rect {
            x: origin.0 + sc(rect.x, scale),
            y: origin.1 + sc(rect.y, scale),
            width: scu(rect.width, scale),
            height: scu(rect.height, scale),
        };
        if let Some(rect) = self.hover_rect {
            draw_border(
                fb,
                to_physical(rect),
                PAPER,
                (scale * 2.0).round().max(1.0) as u32,
            );
        }
        for rect in &self.active_rects {
            draw_border(
                fb,
                to_physical(*rect),
                GOLD,
                (scale * 2.0).round().max(1.0) as u32,
            );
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
    display: RenderResolution,
    controls: &GameControls,
    status: &str,
    touch_mode: TouchMode,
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
            buttons.push(ui.keyed("options.display", |ui| ui.button("AFFICHAGE")));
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
        MenuPage::Display => {
            for (index, resolution) in RenderResolution::ALL.iter().enumerate() {
                let label = format!(
                    "{}  -  {}{}",
                    resolution.label(),
                    resolution.detail(),
                    if *resolution == display {
                        "  (actuel)"
                    } else {
                        ""
                    }
                );
                buttons.push(ui.keyed(&format!("display.{index}"), |ui| ui.button(label)));
            }
            buttons.push(ui.keyed("display.touch", |ui| {
                ui.button(format!(
                    "COMMANDES À L'ÉCRAN : {}",
                    touch_mode.short_label()
                ))
            }));
            buttons.push(ui.keyed("display.back", |ui| ui.button("RETOUR")));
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

fn sc(value: i32, scale: f32) -> i32 {
    (value as f32 * scale).round() as i32
}

fn scu(value: u32, scale: f32) -> u32 {
    (value as f32 * scale).round().max(1.0) as u32
}

fn draw_border(fb: &mut Framebuffer, rect: Rect, color: Pixel, thickness: u32) {
    let t = thickness.max(1).min(rect.width).min(rect.height);
    if t == 0 {
        return;
    }
    fb.fill_rect(rect.x, rect.y, rect.width, t, color);
    fb.fill_rect(
        rect.x,
        rect.y + rect.height as i32 - t as i32,
        rect.width,
        t,
        color,
    );
    fb.fill_rect(rect.x, rect.y, t, rect.height, color);
    fb.fill_rect(
        rect.x + rect.width as i32 - t as i32,
        rect.y,
        t,
        rect.height,
        color,
    );
}

fn draw_backdrop(fb: &mut Framebuffer) {
    if let Some(art) = title_backdrop(fb.width(), fb.height()) {
        fb.draw_image(0, 0, art);
    } else {
        fb.clear(INK);
    }
}

fn title_backdrop(width: u32, height: u32) -> Option<&'static Image> {
    static SOURCE: OnceLock<Option<Image>> = OnceLock::new();
    static CACHE: OnceLock<
        std::sync::Mutex<std::collections::HashMap<(u32, u32), &'static Image>>,
    > = OnceLock::new();
    let source = SOURCE
        .get_or_init(|| Image::decode_png(include_bytes!("../assets/art/port-brise.png")).ok())
        .as_ref()?;
    let mut cache = CACHE
        .get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(image) = cache.get(&(width, height)) {
        return Some(*image);
    }
    let mut fb = Framebuffer::new(width, height);
    fb.clear(Pixel::TRANSPARENT);
    fb.draw_image_fit(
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
    let leaked: &'static Image = Box::leak(Box::new(
        Image::from_rgba8(width, height, fb.as_rgba8().to_vec()).ok()?,
    ));
    cache.insert((width, height), leaked);
    Some(leaked)
}

/// Loads only the preferences persistence hooks; kept here so the menu owns its save path.
pub fn load_preferences(
    storage: &mut dyn LocalStorage,
    audio: &mut AudioSettings,
    display: &mut RenderResolution,
    controls: &mut GameControls,
) {
    if let Some(loaded) = crate::preferences::load_audio(storage) {
        *audio = loaded;
    }
    if let Some(loaded) = crate::preferences::load_display(storage) {
        *display = loaded;
    }
    crate::preferences::load_controls(storage, controls);
}

pub fn save_preferences(
    storage: &mut dyn LocalStorage,
    audio: AudioSettings,
    display: RenderResolution,
    controls: &GameControls,
) {
    let _ = crate::preferences::save_audio(storage, audio);
    let _ = crate::preferences::save_display(storage, display);
    let _ = crate::preferences::save_controls(storage, controls);
}
