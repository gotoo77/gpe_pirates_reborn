//! Frame input and fixed-step adapter; no renderer is needed to test it.
use crate::{
    contract::ContractBook,
    controls::{
        CHART, GameControls, INTERACT, JOURNAL, PAUSE, RESET, SAILS_LOWER, SAILS_RAISE, SOUND,
        STEER_LEFT, STEER_RIGHT, SWITCH_SIDE, TAVERN,
    },
    display::RenderResolution,
    economy::{CAPACITY, Economy, GOODS, Quote, Side, TradeError},
    interface::{
        CHART_BACK, CHART_BACK_ACTION, INTRO_START, INTRO_START_ACTION, JOURNAL_BACK,
        JOURNAL_BACK_ACTION, MARKET_BACK_ACTION, MARKET_BUY_ACTION, MARKET_CONFIRM_ACTION,
        MARKET_GOOD_ACTIONS, MARKET_MINUS_ACTION, MARKET_MINUS5_ACTION, MARKET_PLUS_ACTION,
        MARKET_PLUS5_ACTION, MARKET_SELL_ACTION, PORT_CLOSE_ACTION, PORT_MARKET_ACTION,
        PORT_TAVERN_ACTION, PointerSnapshot, TAVERN_BACK_ACTION, TAVERN_PRIMARY_ACTION,
        TAVERN_SECONDARY_ACTION, TAVERN_SPEAKER_ACTIONS, TOUCH_DOWN, TOUCH_LEFT, TOUCH_RIGHT,
        TOUCH_UP, TouchMode, UiTarget, WORLD_CHART, WORLD_JOURNAL, WORLD_MARKET, WORLD_PAUSE,
        WORLD_TAVERN, build_touch_controls, framebuffer_to_logical, market_targets, tavern_targets,
        touch_control_action_at, update_pointer, world_targets,
    },
    menu::{MenuMode, MenuOutcome, MenuSystem, load_preferences, save_preferences},
    navigation::{Command, DISCOVERY_RADIUS, PORTS, SCALE, SEA_SITES, Simulation},
    sound::{Ambience, Cue, DEFAULT_AUDIO, SoundDirector, SoundLevel},
    tavern::{CHARACTER_COUNT, MARA},
    traffic::Traffic,
};
use gotoo_pixel_engine::{
    ActionId, Audio, ControlBinding, Framebuffer, GamepadAxis, GamepadButton, GamepadId, Image,
    ImageFilter, ImageFit, Input, Key, LocalStorage, MouseButton, Pixel, Rect, TouchPhase,
    ui::{TouchControls, menu::AudioSettings, resolved::ResolvedState},
};
use std::collections::VecDeque;
use std::time::Duration;

#[derive(Clone, Copy, Debug, Default)]
pub struct Controls {
    pub rudder: i8,
    pub raise: bool,
    pub lower: bool,
    pub pause: bool,
    pub reset: bool,
    pub chart: bool,
    pub journal: bool,
    pub sound: bool,
    pub market: bool,
    pub market_close: bool,
    pub market_side: bool,
    pub market_row: i8,
    pub market_quantity: i8,
    /// Faster quantity steps in the market (Shift or a shoulder button).
    pub market_fast: bool,
    pub tavern: bool,
    /// Edge-triggered left/right for tavern speakers, so holding a key does not
    /// spin through every character on consecutive frames.
    pub tavern_turn: i8,
    /// Raw held nautical inputs, before opposite keys or input priorities cancel.
    pub nautical_held: bool,
    /// Pointer/touch position in logical 960 x 540 space, already converted
    /// from GPE framebuffer coordinates.
    pub pointer: Option<(i32, i32)>,
    pub pointer_down: bool,
    pub pointer_up: bool,
    pub pointer_held: bool,
    pub pointer_cancel: bool,
    /// True when the pointer event came from a real touch contact.
    pub pointer_touch: bool,
    /// True when the window lost focus; pointer captures are suspended.
    pub pointer_focus_lost: bool,
    /// Edge-triggered virtual helm commands from touch controls or the mouse.
    pub virtual_turn: i8,
    pub virtual_raise: bool,
    pub virtual_lower: bool,
    /// Newly pressed key or gamepad button while a menu capture is waiting.
    pub captured_binding: Option<ControlBinding>,
}

pub fn select_gamepad(current: Option<usize>, connected: &[usize]) -> Option<usize> {
    current
        .filter(|id| connected.contains(id))
        .or_else(|| connected.iter().copied().min())
}

pub fn steering(left: bool, right: bool, pad_left: bool, pad_right: bool, axis: f32) -> i8 {
    if left || right {
        i8::from(right) - i8::from(left)
    } else if pad_left || pad_right {
        i8::from(pad_right) - i8::from(pad_left)
    } else if axis >= 0.35 {
        1
    } else if axis <= -0.35 {
        -1
    } else {
        0
    }
}

/// Optional first-voyage objective; it observes successful trades and never
/// changes prices, cargo, navigation or the player's freedom.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FirstVoyage {
    #[default]
    Prepare,
    Carrying {
        origin: usize,
        good: usize,
        remaining: u8,
    },
    Complete {
        origin: usize,
        destination: usize,
        good: usize,
        sold: u8,
    },
}

impl FirstVoyage {
    fn record(&mut self, port: usize, good: usize, side: Side, quantity: u8) {
        match (*self, side) {
            (Self::Prepare, Side::Buy) => {
                *self = Self::Carrying {
                    origin: port,
                    good,
                    remaining: quantity,
                };
            }
            (
                Self::Carrying {
                    origin,
                    good: tracked,
                    remaining,
                },
                Side::Sell,
            ) if good == tracked => {
                // Count sales against the first purchased lot before later purchases.
                let sold = quantity.min(remaining);
                if port != origin {
                    *self = Self::Complete {
                        origin,
                        destination: port,
                        good,
                        sold,
                    };
                } else if sold == remaining {
                    *self = Self::Prepare;
                } else {
                    *self = Self::Carrying {
                        origin,
                        good,
                        remaining: remaining - sold,
                    };
                }
            }
            _ => {}
        }
    }
}

/// Notions discovered by playing, kept in the captain's log. There is no
/// completion score: each entry explains a word met in a concrete situation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lore {
    Cabotage,
    Fret,
    Exclusif,
    Amer,
    Flibustier,
    LettreDeMarque,
    ChassePartie,
}

impl Lore {
    pub const ALL: [Lore; 7] = [
        Self::Cabotage,
        Self::Fret,
        Self::Exclusif,
        Self::Amer,
        Self::Flibustier,
        Self::LettreDeMarque,
        Self::ChassePartie,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn title(self) -> &'static str {
        match self {
            Self::Cabotage => "CABOTAGE",
            Self::Fret => "FRET ET ARRIMAGE",
            Self::Exclusif => "EXCLUSIF COLONIAL",
            Self::Amer => "AMER",
            Self::Flibustier => "FLIBUSTIER",
            Self::LettreDeMarque => "LETTRE DE MARQUE",
            Self::ChassePartie => "CHASSE-PARTIE",
        }
    }

    pub const fn definition(self) -> &'static str {
        match self {
            Self::Cabotage => "Navigation commerciale de port en port, le long des côtes.",
            Self::Fret => "Marchandises transportées et réparties dans la cale du navire.",
            Self::Exclusif => {
                "Règles qui réservent le commerce colonial à certains ports et intermédiaires."
            }
            Self::Amer => "Repère visible de loin, qui aide le marin à se situer.",
            Self::Flibustier => {
                "Aventurier maritime des Antilles, entre course, commerce et alliances variables."
            }
            Self::LettreDeMarque => {
                "Mandat autorisant une capture contre des ennemis désignés, jamais une permission universelle."
            }
            Self::ChassePartie => {
                "Accord d'équipage fixant les parts, les frais et les devoirs de chacun."
            }
        }
    }

    pub const fn in_game(self) -> &'static str {
        match self {
            Self::Cabotage => "Naviguer entre les trois ports avec une cargaison.",
            Self::Fret => "La cale compte 30 places : chaque achat occupe le navire.",
            Self::Exclusif => "Chaque port a son stock et ses prix : comparez avant de partir.",
            Self::Amer => "Le phare de Port-Phare signale l'entrée du port.",
            Self::Flibustier => "Port-Anse achète et vend selon ses propres besoins.",
            Self::LettreDeMarque => "L'épave du Cormoran a conservé un mandat manuscrit.",
            Self::ChassePartie => "Le tonneau à la dérive contenait un accord d'équipage.",
        }
    }

    pub const fn source(self) -> &'static str {
        match self {
            Self::Cabotage => "À bord, à Port-Brise",
            Self::Fret => "Au marché, au premier achat",
            Self::Exclusif => "Au marché de Port-Brise",
            Self::Amer => "En approchant de Port-Phare",
            Self::Flibustier => "En approchant de Port-Anse",
            Self::LettreDeMarque => "Sur l'épave du Cormoran",
            Self::ChassePartie => "Sur le tonneau à la dérive",
        }
    }
}

const LORE_COUNT: usize = Lore::ALL.len();
pub const NOTICE_MS: u64 = 6000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub title: &'static str,
    pub text: String,
    pub remaining_ms: u64,
}

fn initial_lore() -> [bool; LORE_COUNT] {
    let mut known = [false; LORE_COUNT];
    known[Lore::Cabotage.index()] = true;
    known
}

pub struct App {
    pub sim: Simulation,
    pub paused: bool,
    pub chart_open: bool,
    pub intro: bool,
    pub journal_open: bool,
    pub economy: Economy,
    first_voyage: FirstVoyage,
    /// Total purchase cost of the goods currently in the hold, per good.
    /// Presentation/bookkeeping only: economic rules stay in `Economy`.
    cargo_cost: [u64; 3],
    known_lore: [bool; LORE_COUNT],
    pub sea_sites: [bool; SEA_SITES.len()],
    pub notice: Option<Notice>,
    pub sound: SoundDirector,
    pub menu: MenuSystem,
    pub audio: AudioSettings,
    pub display: RenderResolution,
    pub controls: GameControls,
    pub traffic: Traffic,
    pub world_alive: bool,
    pub contract: ContractBook,
    pub tavern_open: bool,
    pub tavern_character: usize,
    pub tavern_status: String,
    pub port_panel_hidden: bool,
    pub pointer_hovered: Option<ActionId>,
    pub pointer_active: Option<ActionId>,
    pub touch_mode: TouchMode,
    touch_controls: Option<TouchControls>,
    touch_surface: (u32, u32),
    touch_was_active: bool,
    primary_touch: Option<u64>,
    virtual_left_was: bool,
    virtual_right_was: bool,
    virtual_up_was: bool,
    virtual_down_was: bool,
    pending_turn: i8,
    host_size: (u32, u32),
    ui_world: ResolvedState,
    ui_market: ResolvedState,
    ui_tavern: ResolvedState,
    ui_chart: ResolvedState,
    ui_journal: ResolvedState,
    ui_intro: ResolvedState,
    abandon_armed: bool,
    hd_buffer: Option<Framebuffer>,
    sound_level: SoundLevel,
    started: bool,
    quit_requested: bool,
    preferences_dirty: bool,
    storage_loaded: bool,
    pending_cues: Vec<Cue>,
    pub market_port: Option<usize>,
    pub market_good: usize,
    pub market_side: Side,
    pub market_quantity: u8,
    pub market_feedback: String,
    /// Presentation only: accepted positions, never used by navigation.
    pub wake: VecDeque<([i64; 2], u64, u8)>,
    navigation_latched: bool,
    accumulator: Duration,
    pending_raise: bool,
    pending_lower: bool,
    gamepad: Option<usize>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            sim: Simulation::default(),
            paused: false,
            chart_open: false,
            intro: false,
            journal_open: false,
            economy: Economy::default(),
            first_voyage: FirstVoyage::default(),
            cargo_cost: [0; 3],
            known_lore: initial_lore(),
            sea_sites: [false; SEA_SITES.len()],
            notice: None,
            sound: SoundDirector::default(),
            menu: MenuSystem::new(),
            audio: DEFAULT_AUDIO,
            display: RenderResolution::Hd1080,
            controls: GameControls::new(),
            traffic: Traffic::default(),
            world_alive: false,
            contract: ContractBook::default(),
            tavern_open: false,
            tavern_character: 0,
            tavern_status: String::new(),
            port_panel_hidden: false,
            pointer_hovered: None,
            pointer_active: None,
            touch_mode: TouchMode::Auto,
            touch_controls: None,
            touch_surface: (0, 0),
            touch_was_active: false,
            primary_touch: None,
            virtual_left_was: false,
            virtual_right_was: false,
            virtual_up_was: false,
            virtual_down_was: false,
            pending_turn: 0,
            host_size: (1920, 1080),
            ui_world: ResolvedState::default(),
            ui_market: ResolvedState::default(),
            ui_tavern: ResolvedState::default(),
            ui_chart: ResolvedState::default(),
            ui_journal: ResolvedState::default(),
            ui_intro: ResolvedState::default(),
            abandon_armed: false,
            hd_buffer: None,
            sound_level: SoundLevel::Discreet,
            started: false,
            quit_requested: false,
            preferences_dirty: false,
            storage_loaded: false,
            pending_cues: Vec::new(),
            market_port: None,
            market_good: 0,
            market_side: Side::Buy,
            market_quantity: 0,
            market_feedback: String::new(),
            wake: VecDeque::new(),
            navigation_latched: false,
            accumulator: Duration::ZERO,
            pending_raise: false,
            pending_lower: false,
            gamepad: None,
        }
    }
}

impl App {
    /// A fresh showcase game opens on a short captain's briefing. Tests and
    /// embedded simulations can keep using `App::default()` for a ready game.
    pub fn new_game() -> Self {
        let mut app = Self::with_living_world();
        app.intro = true;
        app
    }

    /// Standard game with the autonomous merchant traffic enabled. The
    /// historical `App::default()` stays a quiet fixture for older tests.
    pub fn with_living_world() -> Self {
        let mut app = Self::default();
        app.world_alive = true;
        app.economy = Economy::default();
        app.traffic = Traffic::new(&mut app.economy);
        app
    }

    /// Real launch state: the main menu is an invitation before the briefing.
    pub fn with_main_menu() -> Self {
        let mut app = Self::with_living_world();
        app.menu.open_main();
        app
    }

    pub fn menu_active(&self) -> bool {
        self.menu.active()
    }

    pub fn take_quit_request(&mut self) -> bool {
        std::mem::take(&mut self.quit_requested)
    }

    pub fn open_pause_menu(&mut self) {
        self.paused = true;
        self.menu.open_pause();
        self.navigation_latched = true;
        self.clear_pending();
    }

    pub fn open_main_menu(&mut self) {
        self.menu.open_main();
        self.paused = false;
    }

    pub fn abandon_armed(&self) -> bool {
        self.abandon_armed
    }

    pub fn open_tavern(&mut self) {
        if self.docked_port().is_none() {
            return;
        }
        self.tavern_open = true;
        self.tavern_character = 0;
        self.tavern_status.clear();
        self.abandon_armed = false;
        self.navigation_latched = true;
        self.clear_pending();
    }

    fn close_tavern(&mut self) {
        self.tavern_open = false;
        self.abandon_armed = false;
        self.navigation_latched = true;
        self.clear_pending();
    }

    fn tavern_primary_action(&mut self) {
        let Some(port) = self.docked_port() else {
            self.close_tavern();
            return;
        };
        if self.tavern_character != MARA {
            return;
        }
        if let Some(active) = self.contract.active {
            if active.offer.destination != port {
                self.tavern_status = format!(
                    "Livraison attendue à {}.",
                    PORTS[active.offer.destination].name
                );
                return;
            }
            let day = self.economy.day();
            match self.contract.deliver(&mut self.economy, port, day) {
                Ok((reward, quantity)) => {
                    let good = active.offer.good;
                    self.first_voyage.record(port, good, Side::Sell, quantity);
                    self.tavern_status = format!("Marchandise remise. Prime reçue : +{reward} OR.");
                    self.notice = Some(Notice {
                        title: "CONTRAT LIVRÉ",
                        text: format!(
                            "{} {} remis à {} - +{} OR",
                            quantity, GOODS[good], PORTS[port].name, reward
                        ),
                        remaining_ms: NOTICE_MS,
                    });
                    self.pending_cues.push(Cue::Trade);
                    self.pending_cues.push(Cue::Voyage);
                }
                Err(error) => {
                    self.tavern_status = error.message().to_owned();
                }
            }
            return;
        }
        if self.contract.accept(port) {
            let offer = crate::contract::offer_for(port);
            self.tavern_status = format!(
                "Contrat accepté : {} {}. Achetez le lot au marché.",
                offer.quantity, GOODS[offer.good]
            );
            self.notice = Some(Notice {
                title: "CONTRAT ACCEPTÉ",
                text: format!(
                    "Livrer {} {} à {} - {} OR",
                    offer.quantity, GOODS[offer.good], PORTS[offer.destination].name, offer.reward
                ),
                remaining_ms: NOTICE_MS,
            });
            self.pending_cues.push(Cue::UiConfirm);
        }
    }

    fn tavern_secondary_action(&mut self) {
        if self.tavern_character != MARA || self.contract.active.is_none() {
            return;
        }
        if !self.abandon_armed {
            self.abandon_armed = true;
            self.tavern_status =
                "Confirmez avec l'action achat/vente pour abandonner le contrat.".to_owned();
            return;
        }
        self.contract.abandon(self.economy.day());
        self.abandon_armed = false;
        self.tavern_status = "Contrat abandonné.".to_owned();
        self.pending_cues.push(Cue::UiConfirm);
    }

    fn advance_tavern(&mut self, controls: Controls) {
        if controls.pause || controls.market_close {
            self.close_tavern();
            return;
        }
        if controls.tavern_turn != 0 {
            self.tavern_character = (self.tavern_character as i8 + controls.tavern_turn.signum())
                .rem_euclid(CHARACTER_COUNT as i8) as usize;
            self.abandon_armed = false;
            self.tavern_status.clear();
            return;
        }
        if controls.market {
            self.tavern_primary_action();
        } else if controls.market_side {
            self.tavern_secondary_action();
        }
    }

    /// Reconciles the menu's abstract pages with the game session.
    pub fn advance_menu(&mut self, controls: Controls) {
        let audio_before = self.audio;
        let display_before = self.display;
        let outcome = self.menu.handle_input(
            controls,
            &mut self.audio,
            &mut self.display,
            &mut self.controls,
            &mut self.touch_mode,
        );
        if self.audio != audio_before {
            self.preferences_dirty = true;
        }
        if self.display != display_before {
            self.preferences_dirty = true;
        }
        self.sound_level = SoundLevel::from_settings(self.audio);
        match outcome {
            MenuOutcome::None => {}
            MenuOutcome::Navigated => {
                self.pending_cues.push(Cue::UiConfirm);
            }
            MenuOutcome::Play => {
                self.pending_cues.push(Cue::UiConfirm);
                self.menu.close();
                self.paused = false;
                if self.started {
                    self.navigation_latched = true;
                    self.clear_pending();
                } else {
                    self.intro = true;
                }
            }
            MenuOutcome::Resume => {
                self.pending_cues.push(Cue::UiConfirm);
                self.menu.close();
                self.paused = false;
                self.navigation_latched = true;
                self.clear_pending();
            }
            MenuOutcome::MainMenu => {
                self.pending_cues.push(Cue::UiConfirm);
                self.menu.open_main();
                self.paused = false;
            }
            MenuOutcome::Quit => {
                self.pending_cues.push(Cue::UiConfirm);
                if cfg!(target_arch = "wasm32") {
                    self.menu.set_status("FERMEZ L'ONGLET POUR QUITTER LE JEU");
                } else {
                    self.quit_requested = true;
                }
            }
            MenuOutcome::ControlsChanged => {
                self.pending_cues.push(Cue::UiConfirm);
                self.preferences_dirty = true;
            }
            MenuOutcome::TouchModeChanged => {
                self.pending_cues.push(Cue::UiConfirm);
                self.touch_controls = None;
                self.touch_surface = (0, 0);
            }
        }
    }

    pub fn render(&mut self, framebuffer: &mut Framebuffer) {
        self.host_size = (framebuffer.width(), framebuffer.height());
        let (target_w, target_h) = self.display.size();
        if framebuffer.width() == target_w && framebuffer.height() == target_h {
            self.draw_logical(framebuffer);
            self.draw_touch_overlay(framebuffer);
            return;
        }
        let needs_new = !matches!(
            &self.hd_buffer,
            Some(buffer) if buffer.width() == target_w && buffer.height() == target_h
        );
        let mut buffer = if needs_new {
            Framebuffer::new(target_w, target_h)
        } else {
            self.hd_buffer.take().expect("checked above")
        };
        self.draw_logical(&mut buffer);
        if let Ok(image) = Image::from_rgba8(target_w, target_h, buffer.as_rgba8().to_vec()) {
            framebuffer.clear(Pixel::rgb(5, 15, 21));
            framebuffer.draw_image_fit(
                &image,
                Rect {
                    x: 0,
                    y: 0,
                    width: framebuffer.width(),
                    height: framebuffer.height(),
                },
                ImageFit::Stretch,
                ImageFilter::Linear,
            );
        }
        self.hd_buffer = Some(buffer);
        self.draw_touch_overlay(framebuffer);
    }

    fn draw_touch_overlay(&self, framebuffer: &mut Framebuffer) {
        if !self.touch_controls_active() {
            return;
        }
        if let Some(touch) = self.touch_controls.as_ref()
            && touch.is_visible()
        {
            touch.draw(framebuffer);
        }
    }

    fn draw_logical(&mut self, framebuffer: &mut Framebuffer) {
        if self.menu.active() {
            match self.menu.mode() {
                MenuMode::Main => {
                    self.menu.draw(
                        framebuffer,
                        &self.audio,
                        self.display,
                        &self.controls,
                        self.touch_mode,
                    );
                }
                MenuMode::Pause => {
                    crate::draw::scene(framebuffer, self);
                    self.menu.draw(
                        framebuffer,
                        &self.audio,
                        self.display,
                        &self.controls,
                        self.touch_mode,
                    );
                }
            }
        } else {
            crate::draw::scene(framebuffer, self);
        }
    }

    /// Full in-game frame path: menus own input exclusively while open.
    pub fn step(&mut self, delta: Duration, controls: Controls) {
        if self.menu.active() {
            self.advance_menu(controls);
        } else if controls.pause
            && !self.intro
            && self.market_port.is_none()
            && !self.chart_open
            && !self.journal_open
            && !self.tavern_open
        {
            self.open_pause_menu();
        } else {
            self.advance(delta, controls);
        }
    }

    pub fn sync_storage(&mut self, storage: &mut dyn LocalStorage) {
        if !self.storage_loaded {
            self.storage_loaded = true;
            let mut audio = self.audio;
            let mut display = self.display;
            let mut controls = self.controls.clone();
            load_preferences(storage, &mut audio, &mut display, &mut controls);
            self.audio = audio;
            self.display = display;
            self.controls = controls;
            self.sound_level = SoundLevel::from_settings(self.audio);
        }
        if self.preferences_dirty {
            self.preferences_dirty = false;
            save_preferences(storage, self.audio, self.display, &self.controls);
        }
    }

    pub fn first_voyage(&self) -> FirstVoyage {
        self.first_voyage
    }

    pub fn lore_known(&self, lore: Lore) -> bool {
        self.known_lore[lore.index()]
    }

    pub fn known_lore(&self) -> Vec<Lore> {
        Lore::ALL
            .into_iter()
            .filter(|lore| self.lore_known(*lore))
            .collect()
    }

    pub fn site_discovered(&self, index: usize) -> bool {
        self.sea_sites.get(index).copied().unwrap_or(false)
    }

    pub fn awaiting_neutral(&self) -> bool {
        self.navigation_latched
    }
    pub fn docked_port(&self) -> Option<usize> {
        if self.sim.sails {
            return None;
        }
        self.sim.ports_inside.iter().position(|inside| *inside)
    }

    pub fn market_quote(&self) -> Result<Quote, TradeError> {
        let port = self.market_port.ok_or(TradeError::Invalid)?;
        if self.docked_port() != Some(port) {
            return Err(TradeError::Invalid);
        }
        self.economy.quote(
            port,
            self.market_good,
            self.market_side,
            self.market_quantity,
        )
    }

    fn cost_of_sale(&self, good: usize, quantity: u8) -> u64 {
        let units = u64::from(self.economy.cargo()[good]);
        if units == 0 {
            return 0;
        }
        (self.cargo_cost[good] * u64::from(quantity) + units / 2) / units
    }

    /// Estimated profit of the currently quoted sale, based on the average
    /// purchase cost of the hold. Presentation only; never used by `Economy`.
    pub fn market_gain(&self) -> Option<i64> {
        if self.market_side != Side::Sell {
            return None;
        }
        let quote = self.market_quote().ok()?;
        let cost = self.cost_of_sale(self.market_good, self.market_quantity);
        Some(quote.total() as i64 - cost as i64)
    }

    fn close_market(&mut self) {
        self.market_port = None;
        self.navigation_latched = true;
        self.clear_pending();
    }

    fn advance_market(&mut self, controls: Controls) {
        if self.market_port != self.docked_port() || controls.pause || controls.market_close {
            self.close_market();
            return;
        }
        if controls.chart {
            return;
        }
        if controls.market_row != 0 || controls.market_quantity != 0 || controls.market_side {
            self.market_good = (self.market_good as i8 + controls.market_row.signum())
                .rem_euclid(GOODS.len() as i8) as usize;
            let step = if controls.market_fast { 5 } else { 1 };
            self.market_quantity = (i16::from(self.market_quantity)
                + i16::from(controls.market_quantity.signum()) * step)
                .clamp(1, i16::from(CAPACITY)) as u8;
            if controls.market_side {
                self.market_side = match self.market_side {
                    Side::Buy => Side::Sell,
                    Side::Sell => Side::Buy,
                };
            }
            self.market_feedback.clear();
            // A changed selection must be drawn before any confirmation.
            return;
        }
        if controls.market {
            let side = self.market_side;
            let good = self.market_good;
            let quantity = self.market_quantity;
            let sale_cost = self.cost_of_sale(good, quantity);
            self.market_feedback = match self.market_quote() {
                Ok(quote) => match self.economy.execute(quote) {
                    Ok(()) => {
                        self.pending_cues.push(Cue::Trade);
                        match side {
                            Side::Buy => {
                                self.cargo_cost[good] =
                                    self.cargo_cost[good].saturating_add(quote.total());
                            }
                            Side::Sell => {
                                self.cargo_cost[good] =
                                    self.cargo_cost[good].saturating_sub(sale_cost);
                            }
                        }
                        // market_quote checked that the ship is docked at this port.
                        if let Some(port) = self.market_port {
                            let before = self.first_voyage;
                            self.first_voyage.record(port, good, side, quantity);
                            if matches!(self.first_voyage, FirstVoyage::Complete { .. })
                                && !matches!(before, FirstVoyage::Complete { .. })
                            {
                                self.pending_cues.push(Cue::Voyage);
                                if let FirstVoyage::Complete {
                                    destination, sold, ..
                                } = self.first_voyage
                                {
                                    self.notice = Some(Notice {
                                        title: "PREMIER VOYAGE ACCOMPLI",
                                        text: format!(
                                            "{} {} VENDUS A {}",
                                            sold, GOODS[good], PORTS[destination].name
                                        ),
                                        remaining_ms: NOTICE_MS,
                                    });
                                }
                            } else if side == Side::Buy {
                                self.unlock_lore(Lore::Fret, "NOUVELLE NOTION");
                            }
                        }
                        match side {
                            Side::Buy => {
                                format!("ACHAT {quantity} {} : {} OR", GOODS[good], quote.total())
                            }
                            Side::Sell => {
                                let gain = quote.total() as i64 - sale_cost as i64;
                                format!(
                                    "VENTE {quantity} {} : {} OR ({gain:+} OR)",
                                    GOODS[good],
                                    quote.total()
                                )
                            }
                        }
                    }
                    Err(error) => error.message().to_owned(),
                },
                Err(error) => error.message().to_owned(),
            };
        }
    }

    fn unlock_lore(&mut self, lore: Lore, title: &'static str) {
        let index = lore.index();
        if self.known_lore[index] {
            return;
        }
        self.known_lore[index] = true;
        self.notice = Some(Notice {
            title,
            text: lore.title().to_owned(),
            remaining_ms: NOTICE_MS,
        });
    }

    fn discover_site(&mut self, index: usize) {
        if self.sea_sites[index] {
            return;
        }
        self.sea_sites[index] = true;
        let site = SEA_SITES[index];
        let lore = match site.kind {
            crate::navigation::SeaSiteKind::Barrel => Lore::ChassePartie,
            crate::navigation::SeaSiteKind::Wreck => Lore::LettreDeMarque,
        };
        let was_known = self.known_lore[lore.index()];
        self.known_lore[lore.index()] = true;
        if !was_known {
            self.pending_cues.push(Cue::Discovery);
            self.notice = Some(Notice {
                title: "DECOUVERTE EN MER",
                text: site.name.to_owned(),
                remaining_ms: NOTICE_MS,
            });
        }
    }

    /// Reconciles sound with the current world state and queued events.
    pub fn sync_audio(&mut self, audio: &mut dyn Audio) {
        let cues = std::mem::take(&mut self.pending_cues);
        let target = if self.menu.active() {
            match self.menu.mode() {
                MenuMode::Main => Some(Ambience::Port),
                MenuMode::Pause => None,
            }
        } else if self.paused {
            None
        } else if self.intro || self.market_port.is_some() || self.docked_port().is_some() {
            Some(Ambience::Port)
        } else {
            Some(Ambience::Sea)
        };
        self.sound.sync(audio, target, &cues, self.audio);
    }

    pub fn sound_level(&self) -> SoundLevel {
        self.sound_level
    }

    fn touch_controls_active(&self) -> bool {
        !self.menu.active()
            && !self.intro
            && self.market_port.is_none()
            && !self.chart_open
            && !self.journal_open
            && !self.tavern_open
            && !self.paused
    }

    fn ensure_touch_controls(&mut self, surface: (u32, u32)) {
        if self.touch_controls.is_none() || self.touch_surface != surface {
            self.touch_controls = build_touch_controls(self.touch_mode, surface).ok();
            self.touch_surface = surface;
        }
    }

    pub fn cycle_touch_mode(&mut self) {
        self.touch_mode = self.touch_mode.next();
        self.touch_controls = None;
        self.touch_surface = (0, 0);
    }

    fn suspend_pointer_surfaces(&mut self) {
        self.ui_world.suspend();
        self.ui_market.suspend();
        self.ui_tavern.suspend();
        self.ui_chart.suspend();
        self.ui_journal.suspend();
        self.ui_intro.suspend();
        self.pointer_hovered = None;
        self.pointer_active = None;
    }

    fn apply_pointer(&mut self, controls: &mut Controls) {
        if self.docked_port().is_none() {
            self.port_panel_hidden = false;
        }
        if controls.pointer_focus_lost {
            self.suspend_pointer_surfaces();
            return;
        }
        let snapshot = PointerSnapshot::from_controls(controls);
        let interaction = if self.intro {
            let targets = [UiTarget::new(INTRO_START_ACTION, INTRO_START)];
            update_pointer(&mut self.ui_intro, snapshot, &targets)
        } else if self.tavern_open {
            let character = self.tavern_character;
            let active = self.contract.active.is_some();
            let targets = tavern_targets(character, active);
            update_pointer(&mut self.ui_tavern, snapshot, &targets)
        } else if self.market_port.is_some() {
            let targets = market_targets();
            update_pointer(&mut self.ui_market, snapshot, &targets)
        } else if self.journal_open {
            let targets = [UiTarget::new(JOURNAL_BACK_ACTION, JOURNAL_BACK)];
            update_pointer(&mut self.ui_journal, snapshot, &targets)
        } else if self.chart_open {
            let targets = [UiTarget::new(CHART_BACK_ACTION, CHART_BACK)];
            update_pointer(&mut self.ui_chart, snapshot, &targets)
        } else if self.paused {
            self.pointer_hovered = None;
            self.pointer_active = None;
            return;
        } else {
            let docked = self.docked_port().is_some();
            let hidden = self.port_panel_hidden;
            let targets = world_targets(docked, hidden);
            update_pointer(&mut self.ui_world, snapshot, &targets)
        };
        self.pointer_hovered = interaction.hovered;
        self.pointer_active = interaction.active;
        let Some(action) = interaction.activation else {
            return;
        };
        match action {
            WORLD_MARKET | PORT_MARKET_ACTION => {
                if self.docked_port().is_some() {
                    controls.market = true;
                }
            }
            WORLD_TAVERN | PORT_TAVERN_ACTION => {
                if self.docked_port().is_some() {
                    controls.tavern = true;
                }
            }
            WORLD_CHART => controls.chart = true,
            WORLD_JOURNAL => controls.journal = true,
            WORLD_PAUSE => {
                self.open_pause_menu();
            }
            PORT_CLOSE_ACTION => self.port_panel_hidden = true,
            INTRO_START_ACTION => controls.market = true,
            MARKET_BUY_ACTION => {
                self.market_side = Side::Buy;
                self.market_feedback.clear();
            }
            MARKET_SELL_ACTION => {
                self.market_side = Side::Sell;
                self.market_feedback.clear();
            }
            MARKET_MINUS_ACTION => {
                controls.market_quantity = -1;
                controls.market_fast = false;
            }
            MARKET_PLUS_ACTION => {
                controls.market_quantity = 1;
                controls.market_fast = false;
            }
            MARKET_MINUS5_ACTION => {
                controls.market_quantity = -1;
                controls.market_fast = true;
            }
            MARKET_PLUS5_ACTION => {
                controls.market_quantity = 1;
                controls.market_fast = true;
            }
            MARKET_CONFIRM_ACTION => controls.market = true,
            MARKET_BACK_ACTION => controls.market_close = true,
            TAVERN_PRIMARY_ACTION => controls.market = true,
            TAVERN_SECONDARY_ACTION => controls.market_side = true,
            TAVERN_BACK_ACTION => controls.pause = true,
            JOURNAL_BACK_ACTION => controls.journal = true,
            CHART_BACK_ACTION => controls.chart = true,
            other => {
                if let Some(index) = MARKET_GOOD_ACTIONS.iter().position(|id| *id == other)
                    && self.market_good != index
                {
                    self.market_good = index;
                    self.market_feedback.clear();
                } else if let Some(index) =
                    TAVERN_SPEAKER_ACTIONS.iter().position(|id| *id == other)
                    && self.tavern_character != index
                {
                    self.tavern_character = index;
                    self.abandon_armed = false;
                    self.tavern_status.clear();
                }
            }
        }
    }

    fn reset(&mut self) {
        self.sim = Simulation::default();
        self.economy = Economy::default();
        if self.world_alive {
            self.traffic = Traffic::new(&mut self.economy);
        } else {
            self.traffic = Traffic::default();
        }
        self.contract = ContractBook::default();
        self.tavern_open = false;
        self.tavern_character = 0;
        self.tavern_status.clear();
        self.port_panel_hidden = false;
        self.pointer_hovered = None;
        self.pointer_active = None;
        self.primary_touch = None;
        self.touch_was_active = false;
        self.touch_controls = None;
        self.touch_surface = (0, 0);
        self.virtual_left_was = false;
        self.virtual_right_was = false;
        self.virtual_up_was = false;
        self.virtual_down_was = false;
        self.pending_turn = 0;
        self.suspend_pointer_surfaces();
        self.abandon_armed = false;
        self.first_voyage = FirstVoyage::default();
        self.cargo_cost = [0; 3];
        self.intro = false;
        self.journal_open = false;
        self.known_lore = initial_lore();
        self.sea_sites = [false; SEA_SITES.len()];
        self.notice = None;
        self.pending_cues.clear();
        self.market_port = None;
        self.market_good = 0;
        self.market_side = Side::Buy;
        self.market_quantity = 0;
        self.market_feedback.clear();
        self.paused = false;
        self.chart_open = false;
        self.navigation_latched = false;
        self.wake.clear();
        self.started = true;
        self.quit_requested = false;
        self.clear_pending();
    }

    pub fn read_controls_for_size(&mut self, input: &Input, host_size: (u32, u32)) -> Controls {
        self.host_size = host_size;
        self.read_controls(input)
    }

    pub fn read_controls(&mut self, input: &Input) -> Controls {
        let connected: Vec<_> = input.gamepad_ids().map(GamepadId::as_usize).collect();
        self.gamepad = select_gamepad(self.gamepad, &connected);
        let host = self.host_size;

        // Pointer/touch positions arrive from GPE in framebuffer coordinates
        // (viewport/letterbox already applied). Convert once to logical space.
        let mut p_pos = input
            .mouse_position()
            .and_then(|position| framebuffer_to_logical(position, host));
        let mouse_left = input.mouse_button(MouseButton::Left);
        let mut p_down = mouse_left.pressed();
        let mut p_up = mouse_left.released();
        let mut p_held = mouse_left.held();
        let mut p_cancel = false;
        let mut p_touch = false;
        for touch in input.touches() {
            match touch.phase {
                TouchPhase::Started => {
                    if self.primary_touch.is_none() {
                        self.primary_touch = Some(touch.id);
                        p_pos = touch
                            .position
                            .and_then(|position| framebuffer_to_logical(position, host));
                        p_down = true;
                        p_held = true;
                        p_touch = true;
                    }
                }
                TouchPhase::Moved => {
                    if self.primary_touch == Some(touch.id) {
                        p_pos = touch
                            .position
                            .and_then(|position| framebuffer_to_logical(position, host));
                        p_touch = true;
                    }
                }
                TouchPhase::Ended => {
                    if self.primary_touch == Some(touch.id) {
                        p_pos = touch
                            .position
                            .and_then(|position| framebuffer_to_logical(position, host));
                        p_up = true;
                        p_held = false;
                        p_touch = true;
                        self.primary_touch = None;
                    }
                }
                TouchPhase::Cancelled => {
                    if self.primary_touch == Some(touch.id) {
                        p_cancel = true;
                        p_up = true;
                        p_held = false;
                        p_touch = true;
                        self.primary_touch = None;
                    }
                }
            }
        }
        let pointer_focus_lost = !input.window_focused();

        // GPE touch controls only own gameplay frames, never a menu or modal.
        let gameplay_active = self.touch_controls_active();
        if gameplay_active && !self.touch_was_active {
            self.ensure_touch_controls(host);
            if let Some(touch) = self.touch_controls.as_mut() {
                self.controls.reset_touch(touch);
            }
        } else if !gameplay_active
            && self.touch_was_active
            && let Some(touch) = self.touch_controls.as_mut()
        {
            self.controls.reset_touch(touch);
        }
        self.touch_was_active = gameplay_active;
        if gameplay_active {
            self.ensure_touch_controls(host);
        }

        let mouse_action =
            if gameplay_active && self.touch_mode == TouchMode::Visible && p_held && !p_touch {
                input.mouse_position().and_then(|position| {
                    self.touch_controls
                        .as_ref()
                        .and_then(|touch| touch_control_action_at(touch, position))
                })
            } else {
                None
            };
        let virtual_held = if gameplay_active {
            let touch = if self.touch_mode == TouchMode::Hidden {
                None
            } else {
                self.touch_controls.as_mut()
            };
            self.controls
                .update_with_virtual(input, touch, mouse_action)
        } else {
            self.controls.update_with_virtual(input, None, None)
        };
        let virtual_left = virtual_held.contains(&TOUCH_LEFT);
        let virtual_right = virtual_held.contains(&TOUCH_RIGHT);
        let virtual_up = virtual_held.contains(&TOUCH_UP);
        let virtual_down = virtual_held.contains(&TOUCH_DOWN);
        let virtual_turn = i8::from(virtual_right && !self.virtual_right_was)
            - i8::from(virtual_left && !self.virtual_left_was);
        let virtual_raise = virtual_up && !self.virtual_up_was;
        let virtual_lower = virtual_down && !self.virtual_down_was;
        self.virtual_left_was = virtual_left;
        self.virtual_right_was = virtual_right;
        self.virtual_up_was = virtual_up;
        self.virtual_down_was = virtual_down;

        let axis = self.gamepad.map_or(0.0, |id| {
            input.gamepad_axis(GamepadId::new(id), GamepadAxis::LeftStickX)
        });
        let pointer_fields = (
            p_pos,
            p_down,
            p_up,
            p_held,
            p_cancel,
            p_touch,
            pointer_focus_lost,
        );
        if self.menu.active() {
            let action = |id| self.controls.menu_action(id).pressed();
            return Controls {
                rudder: i8::from(action(crate::controls::MENU_RIGHT))
                    - i8::from(action(crate::controls::MENU_LEFT)),
                raise: action(crate::controls::MENU_UP),
                lower: action(crate::controls::MENU_DOWN),
                market: action(crate::controls::MENU_CONFIRM),
                pause: action(crate::controls::MENU_CANCEL),
                market_close: action(crate::controls::MENU_CANCEL),
                captured_binding: if self.menu.capturing() {
                    crate::controls::pressed_binding(input)
                } else {
                    None
                },
                pointer: pointer_fields.0,
                pointer_down: pointer_fields.1,
                pointer_up: pointer_fields.2,
                pointer_held: pointer_fields.3,
                pointer_cancel: pointer_fields.4,
                pointer_touch: pointer_fields.5,
                pointer_focus_lost: pointer_fields.6,
                ..Controls::default()
            };
        }
        let action = |id| self.controls.action(id);
        let left = action(STEER_LEFT);
        let right = action(STEER_RIGHT);
        let raise = action(SAILS_RAISE);
        let lower = action(SAILS_LOWER);
        Controls {
            rudder: steering(left.held(), right.held(), false, false, axis),
            raise: raise.pressed(),
            lower: lower.pressed(),
            pause: action(PAUSE).pressed(),
            reset: action(RESET).pressed(),
            chart: action(CHART).pressed(),
            journal: action(JOURNAL).pressed(),
            sound: action(SOUND).pressed(),
            market: action(INTERACT).pressed(),
            market_close: input.gamepad_button_any(GamepadButton::East).pressed(),
            tavern: action(TAVERN).pressed(),
            tavern_turn: i8::from(right.pressed()) - i8::from(left.pressed()),
            market_side: action(SWITCH_SIDE).pressed(),
            market_row: i8::from(lower.pressed()) - i8::from(raise.pressed()),
            market_quantity: i8::from(right.pressed()) - i8::from(left.pressed()),
            market_fast: input.key(Key::LeftShift).held()
                || input.key(Key::RightShift).held()
                || input.gamepad_button_any(GamepadButton::LeftShoulder).held()
                || input
                    .gamepad_button_any(GamepadButton::RightShoulder)
                    .held(),
            nautical_held: left.held()
                || right.held()
                || raise.held()
                || lower.held()
                || axis.abs() >= 0.35,
            pointer: pointer_fields.0,
            pointer_down: pointer_fields.1,
            pointer_up: pointer_fields.2,
            pointer_held: pointer_fields.3,
            pointer_cancel: pointer_fields.4,
            pointer_touch: pointer_fields.5,
            pointer_focus_lost: pointer_fields.6,
            virtual_turn,
            virtual_raise,
            virtual_lower,
            captured_binding: None,
        }
    }

    pub fn advance(&mut self, delta: Duration, mut controls: Controls) {
        if controls.reset {
            self.reset();
            return;
        }
        if controls.sound {
            self.sound_level = self.sound_level.cycle();
            self.audio = self.sound_level.preset();
            self.preferences_dirty = true;
        }
        self.apply_pointer(&mut controls);
        if controls.virtual_turn != 0 {
            self.pending_turn = controls.virtual_turn.signum();
        }
        if controls.virtual_raise {
            controls.raise = true;
        }
        if controls.virtual_lower {
            controls.lower = true;
        }
        if self.intro {
            if controls.market
                || controls.pause
                || controls.chart
                || controls.journal
                || controls.raise
            {
                self.intro = false;
                self.started = true;
                self.navigation_latched = true;
                self.clear_pending();
            }
            return;
        }
        if self.tavern_open {
            self.advance_tavern(controls);
            return;
        }
        if self.market_port.is_some() {
            self.advance_market(controls);
            return;
        }
        if self.journal_open {
            if controls.journal || controls.pause {
                self.journal_open = false;
                self.navigation_latched = true;
                self.clear_pending();
            }
            return;
        }
        if controls.journal && !self.chart_open {
            self.journal_open = true;
            self.navigation_latched = true;
            self.clear_pending();
            return;
        }
        if controls.chart || (self.chart_open && controls.pause) {
            self.chart_open = !self.chart_open;
            self.navigation_latched = true;
            self.clear_pending();
            return;
        }
        if self.chart_open {
            return;
        }
        if controls.pause {
            self.paused = !self.paused;
            self.clear_pending();
            return;
        }
        if self.paused {
            return;
        }
        if controls.tavern && self.docked_port().is_some() {
            self.open_tavern();
            return;
        }
        if controls.market
            && !controls.market_close
            && let Some(port) = self.docked_port()
        {
            self.economy.observe(port);
            self.market_port = Some(port);
            self.market_good = 0;
            self.market_side = Side::Buy;
            self.market_quantity = 1;
            self.market_feedback.clear();
            if port == 0 {
                self.unlock_lore(Lore::Exclusif, "NOUVELLE NOTION");
            }
            self.clear_pending();
            return;
        }
        if let Some(notice) = self.notice.as_mut() {
            let elapsed = delta.as_millis().min(u128::from(u64::MAX)) as u64;
            notice.remaining_ms = notice.remaining_ms.saturating_sub(elapsed);
        }
        if self
            .notice
            .as_ref()
            .is_some_and(|notice| notice.remaining_ms == 0)
        {
            self.notice = None;
        }
        if self.navigation_latched {
            if !controls.nautical_held && controls.rudder == 0 && !controls.raise && !controls.lower
            {
                self.navigation_latched = false;
            }
            controls.rudder = 0;
            controls.raise = false;
            controls.lower = false;
        }
        self.pending_raise |= controls.raise;
        self.pending_lower |= controls.lower;
        self.accumulator += delta.min(Duration::from_millis(100));
        let step = Duration::from_millis(20);
        while self.accumulator >= step {
            self.accumulator -= step;
            let previous = self.sim.position;
            let before_ports = self.sim.ports_inside;
            let rudder = if self.pending_turn != 0 {
                std::mem::take(&mut self.pending_turn)
            } else {
                controls.rudder
            };
            self.sim.tick(Command {
                rudder,
                raise: std::mem::take(&mut self.pending_raise),
                lower: std::mem::take(&mut self.pending_lower),
            });
            let after_ports = self.sim.ports_inside;
            if !before_ports.iter().any(|inside| *inside)
                || !after_ports.iter().any(|inside| *inside)
            {
                self.economy.sea_tick();
            }
            for (port, (&before, &after)) in before_ports.iter().zip(&after_ports).enumerate() {
                if !before && after {
                    self.economy.observe(port);
                    self.pending_cues.push(Cue::Arrival);
                    match port {
                        1 => self.unlock_lore(Lore::Amer, "NOUVELLE NOTION"),
                        2 => self.unlock_lore(Lore::Flibustier, "NOUVELLE NOTION"),
                        _ => {}
                    }
                }
            }
            for (index, site) in SEA_SITES.iter().enumerate() {
                if self.sea_sites[index] {
                    continue;
                }
                let dx = self.sim.position[0] - site.position[0] * SCALE;
                let dy = self.sim.position[1] - site.position[1] * SCALE;
                let radius = DISCOVERY_RADIUS * SCALE;
                if dx * dx + dy * dy <= radius * radius {
                    self.discover_site(index);
                }
            }
            if self.world_alive {
                self.traffic.tick(&mut self.economy);
            }
            if self.sim.position != previous && self.sim.ticks.is_multiple_of(3) {
                self.wake
                    .push_back((previous, self.sim.ticks, self.sim.heading));
            }
            while self
                .wake
                .front()
                .is_some_and(|(_, tick, _)| self.sim.ticks - tick > 90)
            {
                self.wake.pop_front();
            }
        }
    }

    fn clear_pending(&mut self) {
        self.accumulator = Duration::ZERO;
        self.pending_raise = false;
        self.pending_lower = false;
        self.pending_turn = 0;
    }
}

#[cfg(test)]
mod first_voyage_tests {
    use super::*;
    use crate::navigation::{PORTS, SCALE};

    #[test]
    fn only_a_sale_of_the_tracked_cargo_in_another_port_completes_the_voyage() {
        let mut voyage = FirstVoyage::default();
        voyage.record(0, 0, Side::Buy, 3);
        voyage.record(1, 1, Side::Sell, 1);
        voyage.record(0, 0, Side::Sell, 1);
        assert_eq!(
            voyage,
            FirstVoyage::Carrying {
                origin: 0,
                good: 0,
                remaining: 2,
            }
        );
        voyage.record(1, 0, Side::Buy, 4);
        voyage.record(1, 0, Side::Sell, 4);
        assert_eq!(
            voyage,
            FirstVoyage::Complete {
                origin: 0,
                destination: 1,
                good: 0,
                sold: 2,
            }
        );
        let complete = voyage;
        voyage.record(2, 1, Side::Buy, 2);
        assert_eq!(voyage, complete);
    }

    #[test]
    fn selling_all_tracked_cargo_at_origin_allows_a_fresh_voyage() {
        let mut voyage = FirstVoyage::default();
        voyage.record(0, 0, Side::Buy, 1);
        voyage.record(0, 0, Side::Sell, 1);
        assert_eq!(voyage, FirstVoyage::Prepare);
        voyage.record(2, 2, Side::Buy, 1);
        assert!(matches!(voyage, FirstVoyage::Carrying { origin: 2, .. }));
    }

    #[test]
    fn real_market_transactions_drive_the_objective_and_reset_clears_it() {
        let mut app = App::default();
        let confirm = Controls {
            market: true,
            ..Controls::default()
        };
        app.advance(Duration::ZERO, confirm);
        app.advance(Duration::ZERO, confirm);
        assert_eq!(app.economy.cargo(), [1, 0, 0]);
        assert!(matches!(
            app.first_voyage(),
            FirstVoyage::Carrying { origin: 0, .. }
        ));
        app.advance(
            Duration::ZERO,
            Controls {
                market_close: true,
                ..Controls::default()
            },
        );
        // Arrange the destination berth; navigation has its own integration tests.
        app.sim.position = PORTS[1].position.map(|v| v * SCALE);
        app.sim.ports_inside = [false, true, false];
        app.advance(Duration::ZERO, confirm);
        app.advance(
            Duration::ZERO,
            Controls {
                market_side: true,
                ..Controls::default()
            },
        );
        app.advance(Duration::ZERO, confirm);
        assert_eq!(app.economy.cargo(), [0, 0, 0]);
        assert_eq!(
            app.first_voyage(),
            FirstVoyage::Complete {
                origin: 0,
                destination: 1,
                good: 0,
                sold: 1,
            }
        );
        app.advance(
            Duration::ZERO,
            Controls {
                reset: true,
                ..Controls::default()
            },
        );
        assert_eq!(app.first_voyage(), FirstVoyage::Prepare);
    }

    #[test]
    fn rejected_trade_cannot_start_a_voyage() {
        let mut app = App::default();
        app.advance(
            Duration::ZERO,
            Controls {
                market: true,
                ..Controls::default()
            },
        );
        app.advance(
            Duration::ZERO,
            Controls {
                market_side: true,
                ..Controls::default()
            },
        );
        let before = app.economy.clone();
        app.advance(
            Duration::ZERO,
            Controls {
                market: true,
                ..Controls::default()
            },
        );
        assert_eq!(app.economy, before);
        assert_eq!(app.first_voyage(), FirstVoyage::Prepare);
    }
}
