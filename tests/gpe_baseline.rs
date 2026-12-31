use gotoo_pixel_engine::{
    Audio, ControlBinding, Framebuffer, Key, LocalStorage, NoopAudio, StorageError,
};
use gpe_pirates_reborn::{
    app::{App, Controls},
    controls::{ACTION_SPECS, GAMEPAD_SLOT, KEYBOARD_SLOT, STEER_LEFT},
    display::RenderResolution,
    menu::{MenuMode, MenuPage},
    preferences::{AUDIO_KEY, CONTROLS_KEY, DISPLAY_KEY},
    sound::{DEFAULT_AUDIO, SoundLevel},
};
use std::collections::HashMap;
use std::time::Duration;

#[derive(Default)]
struct MemoryStorage(HashMap<String, String>);

impl LocalStorage for MemoryStorage {
    fn get(&mut self, key: &str) -> Result<Option<String>, StorageError> {
        Ok(self.0.get(key).cloned())
    }

    fn set(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
        self.0.insert(key.to_owned(), value.to_owned());
        Ok(())
    }
}

fn confirm() -> Controls {
    Controls {
        market: true,
        ..Controls::default()
    }
}

fn down() -> Controls {
    Controls {
        lower: true,
        ..Controls::default()
    }
}

fn cancel() -> Controls {
    Controls {
        pause: true,
        ..Controls::default()
    }
}

fn step_menu(app: &mut App, controls: Controls) {
    app.advance_menu(controls);
}

fn open_main_options(app: &mut App) {
    step_menu(app, Controls::default());
    step_menu(app, down());
    step_menu(app, confirm());
    assert_eq!(app.menu.page(), MenuPage::Options);
}

fn open_audio(app: &mut App) {
    open_main_options(app);
    step_menu(app, Controls::default());
    step_menu(app, confirm());
    assert_eq!(app.menu.page(), MenuPage::Audio);
}

fn open_display(app: &mut App) {
    open_main_options(app);
    step_menu(app, Controls::default());
    step_menu(app, down());
    step_menu(app, confirm());
    assert_eq!(app.menu.page(), MenuPage::Display);
}

fn open_controls(app: &mut App) {
    open_main_options(app);
    step_menu(app, Controls::default());
    step_menu(app, down());
    step_menu(app, down());
    step_menu(app, confirm());
    assert_eq!(app.menu.page(), MenuPage::Controls);
}

fn open_rebind(app: &mut App, action: usize) {
    open_controls(app);
    step_menu(app, Controls::default());
    for _ in 0..action {
        step_menu(app, down());
    }
    step_menu(app, confirm());
    assert_eq!(app.menu.page(), MenuPage::Rebind(action));
}

#[test]
fn main_menu_leads_to_briefing_then_pause_and_resume() {
    let mut app = App::with_main_menu();
    assert!(app.menu_active());
    assert_eq!(app.menu.mode(), MenuMode::Main);
    assert_eq!(app.menu.page(), MenuPage::Main);

    step_menu(&mut app, Controls::default());
    step_menu(&mut app, confirm());
    assert!(!app.menu_active());
    assert!(app.intro);
    assert_eq!(app.sim.ticks, 0);

    app.advance(Duration::ZERO, confirm());
    assert!(!app.intro);
    app.advance(Duration::ZERO, Controls::default());

    let mut fb = Framebuffer::new(960, 540);
    app.render(&mut fb);

    app.step(
        Duration::from_millis(20),
        Controls {
            pause: true,
            ..Controls::default()
        },
    );
    assert!(app.menu_active());
    assert_eq!(app.menu.mode(), MenuMode::Pause);
    assert!(app.paused);
    let snapshot = app.sim.clone();
    app.step(Duration::from_secs(1), Controls::default());
    assert_eq!(app.sim, snapshot);

    step_menu(&mut app, Controls::default());
    step_menu(&mut app, confirm());
    assert!(!app.menu_active());
    assert!(!app.paused);
    app.step(Duration::from_millis(20), Controls::default());
    assert_eq!(app.sim.ticks, snapshot.ticks + 1);
}

#[test]
fn audio_page_edits_the_single_audio_settings_used_by_sync_audio() {
    let mut app = App::with_main_menu();
    assert_eq!(app.audio, DEFAULT_AUDIO);
    open_audio(&mut app);
    step_menu(&mut app, Controls::default());
    step_menu(
        &mut app,
        Controls {
            rudder: -1,
            ..Controls::default()
        },
    );
    assert!((app.audio.master - 0.75).abs() < 0.0001);
    assert_eq!(app.audio.music, DEFAULT_AUDIO.music);
    assert_eq!(app.sound_level(), SoundLevel::Custom);

    let mut audio = NoopAudio::default();
    app.sync_audio(&mut audio);
    assert!((audio.master_volume() - 0.75).abs() < 0.0001);
    assert!(
        (audio.bus_volume(gotoo_pixel_engine::AudioBus::Music) - app.audio.music).abs() < 0.0001
    );
    assert!((audio.bus_volume(gotoo_pixel_engine::AudioBus::Sfx) - app.audio.sfx).abs() < 0.0001);
    assert!((audio.bus_volume(gotoo_pixel_engine::AudioBus::Ui) - app.audio.ui).abs() < 0.0001);
}

#[test]
fn controls_can_be_reassigned_conflicts_are_reported_and_defaults_restored() {
    let mut app = App::with_main_menu();
    open_rebind(&mut app, 0);
    step_menu(&mut app, Controls::default());
    step_menu(&mut app, confirm());
    assert_eq!(app.menu.page(), MenuPage::Capture(0, KEYBOARD_SLOT));

    step_menu(
        &mut app,
        Controls {
            captured_binding: Some(ControlBinding::Key(Key::A)),
            ..Controls::default()
        },
    );
    assert_eq!(app.menu.page(), MenuPage::Controls);
    assert_eq!(
        app.controls.binding(0, KEYBOARD_SLOT),
        Some(ControlBinding::Key(Key::A))
    );
    assert_eq!(app.controls.primary_label(STEER_LEFT), "A");
    assert!(app.menu.status().contains("COMMANDE MISE À JOUR"));

    step_menu(&mut app, Controls::default());
    step_menu(&mut app, down());
    step_menu(&mut app, confirm());
    assert_eq!(app.menu.page(), MenuPage::Rebind(1));
    step_menu(&mut app, Controls::default());
    step_menu(&mut app, confirm());
    assert_eq!(app.menu.page(), MenuPage::Capture(1, KEYBOARD_SLOT));
    step_menu(
        &mut app,
        Controls {
            captured_binding: Some(ControlBinding::Key(Key::A)),
            ..Controls::default()
        },
    );
    assert_eq!(app.menu.page(), MenuPage::Capture(1, KEYBOARD_SLOT));
    assert!(app.menu.status().contains("CONFLIT"));
    assert_eq!(
        app.controls.binding(1, KEYBOARD_SLOT),
        Some(ControlBinding::Key(Key::Right))
    );
    step_menu(&mut app, cancel());
    assert_eq!(app.menu.page(), MenuPage::Rebind(1));
    step_menu(&mut app, cancel());
    assert_eq!(app.menu.page(), MenuPage::Controls);

    for _ in 0..10 {
        step_menu(&mut app, down());
    }
    step_menu(&mut app, confirm());
    assert_eq!(app.menu.status(), "COMMANDES PAR DÉFAUT RESTAURÉES");
    assert_eq!(
        app.controls.binding(0, KEYBOARD_SLOT),
        Some(ControlBinding::Key(Key::Left))
    );
    let mut audio = NoopAudio::default();
    app.sync_audio(&mut audio);
}

#[test]
fn gamepad_binding_capture_accepts_gamepad_only() {
    let mut app = App::with_main_menu();
    open_rebind(&mut app, 0);
    step_menu(&mut app, Controls::default());
    step_menu(&mut app, down());
    step_menu(&mut app, confirm());
    assert_eq!(app.menu.page(), MenuPage::Capture(0, GAMEPAD_SLOT));
    step_menu(
        &mut app,
        Controls {
            captured_binding: Some(ControlBinding::Key(Key::A)),
            ..Controls::default()
        },
    );
    assert_eq!(app.menu.page(), MenuPage::Capture(0, GAMEPAD_SLOT));
    assert!(app.menu.status().contains("SOURCE INVALIDE"));
    step_menu(
        &mut app,
        Controls {
            captured_binding: Some(ControlBinding::Gamepad(
                gotoo_pixel_engine::GamepadButton::RightTrigger,
            )),
            ..Controls::default()
        },
    );
    assert_eq!(app.menu.page(), MenuPage::Controls);
    assert_eq!(
        app.controls.binding(0, GAMEPAD_SLOT),
        Some(ControlBinding::Gamepad(
            gotoo_pixel_engine::GamepadButton::RightTrigger
        ))
    );
}

#[test]
fn audio_and_controls_persist_through_gpe_local_storage() {
    let mut storage = MemoryStorage::default();
    let mut app = App::with_main_menu();
    open_audio(&mut app);
    step_menu(&mut app, Controls::default());
    step_menu(
        &mut app,
        Controls {
            rudder: -1,
            ..Controls::default()
        },
    );
    app.sync_storage(&mut storage);
    assert!(storage.0.contains_key(AUDIO_KEY));
    assert!(storage.0.contains_key(CONTROLS_KEY));

    let mut reloaded = App::with_main_menu();
    reloaded.sync_storage(&mut storage);
    assert!((reloaded.audio.master - 0.75).abs() < 0.0001);
    assert_eq!(reloaded.sound_level(), SoundLevel::Custom);
    assert_eq!(
        reloaded.controls.binding(0, KEYBOARD_SLOT),
        Some(ControlBinding::Key(Key::Left))
    );
}

#[test]
fn display_menu_selects_logical_resolution_and_persists() {
    let mut app = App::with_main_menu();
    assert_eq!(app.display, RenderResolution::Hd1080);
    open_display(&mut app);
    step_menu(&mut app, Controls::default());
    step_menu(&mut app, down());
    step_menu(&mut app, down());
    step_menu(&mut app, confirm());
    assert_eq!(app.display, RenderResolution::Hd1440);
    let mut storage = MemoryStorage::default();
    app.sync_storage(&mut storage);
    assert!(storage.0.contains_key(DISPLAY_KEY));
    let mut reloaded = App::with_main_menu();
    reloaded.sync_storage(&mut storage);
    assert_eq!(reloaded.display, RenderResolution::Hd1440);
}

#[test]
fn hd_render_is_read_only_for_simulation_and_economy() {
    let mut app = App::default();
    let sim = app.sim.clone();
    let economy = app.economy.clone();
    let mut fb = Framebuffer::new(1920, 1080);
    app.display = RenderResolution::Hd1080;
    app.render(&mut fb);
    let at_1080 = fb.clone();
    assert_ne!(at_1080.pixel(0, 0), None);
    app.display = RenderResolution::Hd1440;
    app.render(&mut fb);
    app.display = RenderResolution::Hd720;
    app.render(&mut fb);
    assert_eq!(app.sim, sim);
    assert_eq!(app.economy, economy);
}

#[test]
fn quit_from_main_menu_requests_exit_on_native() {
    let mut app = App::with_main_menu();
    step_menu(&mut app, Controls::default());
    step_menu(&mut app, down());
    step_menu(&mut app, down());
    step_menu(&mut app, confirm());
    assert!(app.take_quit_request());
    assert!(!app.take_quit_request());
}

#[test]
fn menu_views_render_distinct_read_only_frames() {
    let mut app = App::with_main_menu();
    let mut fb = Framebuffer::new(960, 540);
    let audio = app.audio;
    let sim = app.sim.clone();
    app.render(&mut fb);
    let main = fb.clone();
    assert_eq!(app.audio, audio);
    assert_eq!(app.sim, sim);

    open_main_options(&mut app);
    app.render(&mut fb);
    let options = fb.clone();
    assert!(options != main);

    step_menu(&mut app, Controls::default());
    step_menu(&mut app, confirm());
    assert_eq!(app.menu.page(), MenuPage::Audio);
    app.render(&mut fb);
    let audio_view = fb.clone();
    assert!(audio_view != options);

    step_menu(&mut app, cancel());
    step_menu(&mut app, Controls::default());
    step_menu(&mut app, down());
    step_menu(&mut app, down());
    step_menu(&mut app, confirm());
    assert_eq!(app.menu.page(), MenuPage::Controls);
    app.render(&mut fb);
    assert!(fb != options);
    assert!(fb != audio_view);
    assert_eq!(app.audio, audio);
    assert_eq!(app.sim, sim);
    assert_eq!(ACTION_SPECS.len(), 11);
    assert_eq!(
        app.controls.binding(0, GAMEPAD_SLOT),
        Some(ControlBinding::Gamepad(
            gotoo_pixel_engine::GamepadButton::DPadLeft
        ))
    );
}

#[test]
fn reset_keeps_preferences_and_closes_transient_states() {
    let mut app = App::default();
    app.advance(
        Duration::ZERO,
        Controls {
            sound: true,
            ..Controls::default()
        },
    );
    assert_eq!(app.sound_level(), SoundLevel::Off);
    app.advance(
        Duration::ZERO,
        Controls {
            reset: true,
            ..Controls::default()
        },
    );
    assert_eq!(app.sound_level(), SoundLevel::Off);
    assert_eq!(app.audio.music, 0.0);
    assert!(!app.menu_active());
}
