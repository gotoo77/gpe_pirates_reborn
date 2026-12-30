use gotoo_pixel_engine::{Audio, AudioBus, AudioError, PlaybackId, SoundId};
use gpe_pirates_reborn::{
    app::{App, Controls},
    navigation::{PORTS, SCALE, SEA_SITES},
    sound::{ARRIVAL_ID, Ambience, DISCOVERY_ID, PORT_ID, SEA_ID, SoundLevel, TRADE_ID, VOYAGE_ID},
};
use std::collections::HashMap;
use std::time::Duration;

#[derive(Default)]
struct RecordingAudio {
    registered: Vec<SoundId>,
    events: Vec<String>,
    loops: HashMap<PlaybackId, SoundId>,
    next: u64,
    fail_register: bool,
}

impl RecordingAudio {
    fn count(&self, prefix: &str) -> usize {
        self.events
            .iter()
            .filter(|event| event.starts_with(prefix))
            .count()
    }
}

impl Audio for RecordingAudio {
    fn register_wav(&mut self, id: SoundId, bytes: &[u8]) -> Result<(), AudioError> {
        if self.fail_register {
            return Err(AudioError::new("no audio device"));
        }
        assert!(!bytes.is_empty());
        assert!(!self.registered.contains(&id), "duplicate registration");
        self.registered.push(id);
        self.events.push(format!("register:{}", id.as_str()));
        Ok(())
    }

    fn play(&mut self, id: SoundId) -> Result<(), AudioError> {
        self.play_on_bus(id, AudioBus::Sfx)
    }

    fn play_on_bus(&mut self, id: SoundId, bus: AudioBus) -> Result<(), AudioError> {
        self.events.push(format!("play:{}:{bus:?}", id.as_str()));
        Ok(())
    }

    fn start_loop(&mut self, id: SoundId) -> Result<PlaybackId, AudioError> {
        self.start_loop_on_bus(id, AudioBus::Sfx)
    }

    fn start_loop_on_bus(&mut self, id: SoundId, bus: AudioBus) -> Result<PlaybackId, AudioError> {
        self.next += 1;
        let playback = PlaybackId::new(self.next);
        self.loops.insert(playback, id);
        self.events
            .push(format!("loop_start:{}:{bus:?}", id.as_str()));
        Ok(playback)
    }

    fn stop_loop(&mut self, playback: PlaybackId) -> Result<(), AudioError> {
        let id = self
            .loops
            .remove(&playback)
            .ok_or_else(|| AudioError::new("loop not active"))?;
        self.events.push(format!("loop_stop:{}", id.as_str()));
        Ok(())
    }

    fn set_bus_volume(&mut self, bus: AudioBus, volume: f32) -> Result<(), AudioError> {
        self.events.push(format!("bus:{bus:?}:{volume:.2}"));
        Ok(())
    }
}

fn ms(value: u64) -> Duration {
    Duration::from_millis(value)
}

fn sail_to_open_water(app: &mut App) {
    app.sim.position = [600 * SCALE, 600 * SCALE];
    app.sim.ports_inside = [false; 3];
    app.sim.sails = true;
    app.advance(ms(20), Controls::default());
}

#[test]
fn ambience_follows_real_sea_and_port_states_without_duplicates() {
    let mut app = App::default();
    let mut audio = RecordingAudio::default();
    app.sync_audio(&mut audio);
    assert_eq!(audio.count("register:"), 7);
    assert_eq!(app.sound.current(), Some(Ambience::Port));
    assert_eq!(audio.count("loop_start:pirates.ambience.port"), 1);
    assert_eq!(audio.count("loop_start:pirates.ambience.sea"), 0);
    assert_eq!(audio.count("bus:"), 3);

    // Repeating frames in the same ambience must not register or restart anything.
    let before = audio.events.len();
    app.sync_audio(&mut audio);
    app.sync_audio(&mut audio);
    assert_eq!(audio.events.len(), before);

    // Opening the market, the chart or the journal at the quay keeps one port loop.
    app.advance(
        Duration::ZERO,
        Controls {
            market: true,
            ..Controls::default()
        },
    );
    app.sync_audio(&mut audio);
    assert_eq!(audio.count("loop_start:pirates.ambience.port"), 1);
    app.advance(
        Duration::ZERO,
        Controls {
            market_close: true,
            ..Controls::default()
        },
    );
    app.advance(
        Duration::ZERO,
        Controls {
            chart: true,
            ..Controls::default()
        },
    );
    app.sync_audio(&mut audio);
    assert_eq!(audio.count("loop_start:pirates.ambience.port"), 1);
    app.advance(
        Duration::ZERO,
        Controls {
            chart: true,
            ..Controls::default()
        },
    );
    app.advance(
        Duration::ZERO,
        Controls {
            journal: true,
            ..Controls::default()
        },
    );
    app.sync_audio(&mut audio);
    assert_eq!(audio.count("loop_start:pirates.ambience.port"), 1);
    assert!(app.journal_open);
    app.advance(
        Duration::ZERO,
        Controls {
            journal: true,
            ..Controls::default()
        },
    );
    assert!(!app.journal_open);

    // Leaving the quay stops the port loop and starts the sea loop exactly once.
    sail_to_open_water(&mut app);
    app.sync_audio(&mut audio);
    assert_eq!(app.sound.current(), Some(Ambience::Sea));
    assert_eq!(audio.count("loop_stop:pirates.ambience.port"), 1);
    assert_eq!(audio.count("loop_start:pirates.ambience.sea"), 1);
    let before = audio.events.len();
    app.sync_audio(&mut audio);
    assert_eq!(audio.events.len(), before);

    // Pause stops the loop, resume restarts the same ambience.
    app.advance(
        Duration::ZERO,
        Controls {
            pause: true,
            ..Controls::default()
        },
    );
    app.sync_audio(&mut audio);
    assert_eq!(app.sound.current(), None);
    assert_eq!(audio.count("loop_stop:pirates.ambience.sea"), 1);
    app.advance(
        Duration::ZERO,
        Controls {
            pause: true,
            ..Controls::default()
        },
    );
    app.sync_audio(&mut audio);
    assert_eq!(app.sound.current(), Some(Ambience::Sea));
    assert_eq!(audio.count("loop_start:pirates.ambience.sea"), 2);

    // Reset from the sea returns to Port-Brise and switches to the port bed.
    app.advance(
        Duration::ZERO,
        Controls {
            reset: true,
            ..Controls::default()
        },
    );
    app.sync_audio(&mut audio);
    assert_eq!(app.sound.current(), Some(Ambience::Port));
    assert_eq!(audio.count("loop_stop:pirates.ambience.sea"), 2);
    assert_eq!(audio.count("loop_start:pirates.ambience.port"), 2);
    assert_eq!(audio.count("register:"), 7);
}

#[test]
fn sound_level_cycle_mutes_and_restarts_cleanly() {
    let mut app = App::default();
    let mut audio = RecordingAudio::default();
    app.sync_audio(&mut audio);
    assert_eq!(app.sound_level(), SoundLevel::Discreet);
    assert!(audio.events.contains(&"bus:Music:0.30".to_owned()));
    assert!(audio.events.contains(&"bus:Sfx:0.45".to_owned()));
    assert!(audio.events.contains(&"bus:Ui:0.45".to_owned()));

    app.advance(
        Duration::ZERO,
        Controls {
            sound: true,
            ..Controls::default()
        },
    );
    assert_eq!(app.sound_level(), SoundLevel::Off);
    app.sync_audio(&mut audio);
    assert_eq!(app.sound.current(), None);
    assert_eq!(audio.count("loop_stop:pirates.ambience.port"), 1);
    assert!(audio.events.contains(&"bus:Music:0.00".to_owned()));
    let before = audio.events.len();
    app.sync_audio(&mut audio);
    assert_eq!(audio.events.len(), before);

    app.advance(
        Duration::ZERO,
        Controls {
            sound: true,
            ..Controls::default()
        },
    );
    assert_eq!(app.sound_level(), SoundLevel::Normal);
    app.sync_audio(&mut audio);
    assert_eq!(app.sound.current(), Some(Ambience::Port));
    assert_eq!(audio.count("loop_start:pirates.ambience.port"), 2);
    assert!(audio.events.contains(&"bus:Music:0.50".to_owned()));
    assert!(audio.events.contains(&"bus:Sfx:0.65".to_owned()));

    app.advance(
        Duration::ZERO,
        Controls {
            sound: true,
            ..Controls::default()
        },
    );
    assert_eq!(app.sound_level(), SoundLevel::Discreet);
}

#[test]
fn trade_discovery_arrival_and_voyage_emit_their_short_effects() {
    let mut app = App::default();
    let mut audio = RecordingAudio::default();
    let confirm = Controls {
        market: true,
        ..Controls::default()
    };
    app.advance(Duration::ZERO, confirm);
    app.advance(Duration::ZERO, confirm);
    app.sync_audio(&mut audio);
    assert_eq!(
        audio
            .events
            .iter()
            .filter(|event| *event == &format!("play:{}:Sfx", TRADE_ID.as_str()))
            .count(),
        1
    );

    app.advance(
        Duration::ZERO,
        Controls {
            market_close: true,
            ..Controls::default()
        },
    );
    app.sim.position = [
        SEA_SITES[0].position[0] * SCALE,
        SEA_SITES[0].position[1] * SCALE,
    ];
    app.sim.ports_inside = [false; 3];
    app.sim.sails = true;
    app.advance(ms(20), Controls::default());
    app.sync_audio(&mut audio);
    assert!(
        audio
            .events
            .contains(&format!("play:{}:Sfx", DISCOVERY_ID.as_str()))
    );

    app.sim.position = [PORTS[1].position[0] * SCALE, PORTS[1].position[1] * SCALE];
    app.sim.ports_inside = [false; 3];
    app.sim.sails = true;
    app.advance(ms(20), Controls::default());
    app.sync_audio(&mut audio);
    assert!(
        audio
            .events
            .contains(&format!("play:{}:Sfx", ARRIVAL_ID.as_str()))
    );

    app.advance(Duration::ZERO, confirm);
    app.advance(
        Duration::ZERO,
        Controls {
            market_side: true,
            ..Controls::default()
        },
    );
    app.advance(Duration::ZERO, confirm);
    app.sync_audio(&mut audio);
    assert!(
        audio
            .events
            .contains(&format!("play:{}:Sfx", VOYAGE_ID.as_str()))
    );
}

#[test]
fn missing_audio_device_is_silent_and_never_blocks_the_game() {
    let mut app = App::default();
    let mut audio = RecordingAudio {
        fail_register: true,
        ..RecordingAudio::default()
    };
    app.sync_audio(&mut audio);
    assert_eq!(app.sound.current(), None);
    assert_eq!(audio.count("register:"), 0);
    let before = app.sim.clone();
    app.advance(
        ms(20),
        Controls {
            raise: true,
            ..Controls::default()
        },
    );
    assert!(app.sim.sails);
    assert_ne!(app.sim, before);
    app.sync_audio(&mut audio);
    assert_eq!(app.sound.current(), None);
    assert_eq!(audio.count("loop_start:"), 0);
    assert_eq!(audio.count("register:"), 0);
}

#[test]
fn embedded_sound_ids_are_stable() {
    assert_eq!(SEA_ID.as_str(), "pirates.ambience.sea");
    assert_eq!(PORT_ID.as_str(), "pirates.ambience.port");
}
