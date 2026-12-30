//! Original ambience and short effects for the first voyage.
//!
//! Volumes come from a single `AudioSettings` value owned by the application.
//! Every backend error is ignored so the game stays fully playable without an
//! audio device or before a Web gesture.
use gotoo_pixel_engine::{
    Audio, AudioBus, PlaybackId, SoundId, pcm16_mono_wav, ui::menu::AudioSettings,
};
use std::sync::OnceLock;

pub const SEA_WAV: &[u8] = include_bytes!("../assets/audio/sea_ambience.wav");
pub const PORT_WAV: &[u8] = include_bytes!("../assets/audio/port_ambience.wav");

pub const SEA_ID: SoundId = SoundId::new("pirates.ambience.sea");
pub const PORT_ID: SoundId = SoundId::new("pirates.ambience.port");
pub const TRADE_ID: SoundId = SoundId::new("pirates.sfx.trade");
pub const DISCOVERY_ID: SoundId = SoundId::new("pirates.sfx.discovery");
pub const ARRIVAL_ID: SoundId = SoundId::new("pirates.sfx.arrival");
pub const VOYAGE_ID: SoundId = SoundId::new("pirates.sfx.voyage");
pub const UI_CONFIRM_ID: SoundId = SoundId::new("pirates.sfx.ui.confirm");

pub const DEFAULT_AUDIO: AudioSettings = AudioSettings {
    master: 0.80,
    music: 0.30,
    sfx: 0.45,
    ui: 0.45,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ambience {
    Sea,
    Port,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Trade,
    Discovery,
    Arrival,
    Voyage,
    UiConfirm,
}

impl Cue {
    const fn sound_id(self) -> SoundId {
        match self {
            Self::Trade => TRADE_ID,
            Self::Discovery => DISCOVERY_ID,
            Self::Arrival => ARRIVAL_ID,
            Self::Voyage => VOYAGE_ID,
            Self::UiConfirm => UI_CONFIRM_ID,
        }
    }

    const fn bus(self) -> AudioBus {
        match self {
            Self::UiConfirm => AudioBus::Ui,
            _ => AudioBus::Sfx,
        }
    }
}

/// Named quick presets. They only produce an `AudioSettings` value; the
/// application keeps that value as the single volume source of truth.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SoundLevel {
    #[default]
    Discreet,
    Normal,
    Off,
    Custom,
}

impl SoundLevel {
    pub const fn cycle(self) -> Self {
        match self {
            Self::Discreet => Self::Off,
            Self::Off => Self::Normal,
            Self::Normal => Self::Discreet,
            Self::Custom => Self::Off,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Discreet => "SON : DISCRET",
            Self::Normal => "SON : NORMAL",
            Self::Off => "SON : COUPE",
            Self::Custom => "SON : PERSONNALISE",
        }
    }

    pub const fn preset(self) -> AudioSettings {
        match self {
            Self::Discreet => DEFAULT_AUDIO,
            Self::Normal => AudioSettings {
                master: 1.0,
                music: 0.50,
                sfx: 0.65,
                ui: 0.65,
            },
            Self::Off | Self::Custom => AudioSettings {
                master: 0.80,
                music: 0.0,
                sfx: 0.0,
                ui: 0.0,
            },
        }
    }

    pub const fn ambience_volume(self) -> f32 {
        self.preset().music
    }

    pub const fn effects_volume(self) -> f32 {
        self.preset().sfx
    }

    pub fn from_settings(settings: AudioSettings) -> Self {
        if settings == Self::Discreet.preset() {
            Self::Discreet
        } else if settings == Self::Normal.preset() {
            Self::Normal
        } else if settings == Self::Off.preset() {
            Self::Off
        } else {
            Self::Custom
        }
    }
}

fn bell(frequency: f32, milliseconds: u32, gain: f32) -> Vec<i16> {
    let count = 44_100 * milliseconds / 1000;
    (0..count)
        .map(|index| {
            let t = index as f32 / 44_100.0;
            let attack = (index as f32 / 220.0).min(1.0);
            let envelope = attack * (-6.0 * t).exp();
            let wave = (std::f32::consts::TAU * frequency * t).sin()
                + 0.25 * (std::f32::consts::TAU * frequency * 2.0 * t).sin();
            (envelope * wave * gain * f32::from(i16::MAX)) as i16
        })
        .collect()
}

fn sequence(notes: &[(f32, u32, f32)]) -> Vec<u8> {
    let mut samples = Vec::new();
    for &(frequency, milliseconds, gain) in notes {
        samples.extend(bell(frequency, milliseconds, gain));
    }
    pcm16_mono_wav(44_100, &samples).unwrap_or_default()
}

fn trade_wav() -> &'static [u8] {
    static WAV: OnceLock<Vec<u8>> = OnceLock::new();
    WAV.get_or_init(|| sequence(&[(660.0, 55, 0.30), (990.0, 80, 0.24)]))
}

fn discovery_wav() -> &'static [u8] {
    static WAV: OnceLock<Vec<u8>> = OnceLock::new();
    WAV.get_or_init(|| {
        sequence(&[
            (523.0, 70, 0.24),
            (659.0, 70, 0.24),
            (784.0, 70, 0.24),
            (1046.0, 130, 0.22),
        ])
    })
}

fn arrival_wav() -> &'static [u8] {
    static WAV: OnceLock<Vec<u8>> = OnceLock::new();
    WAV.get_or_init(|| sequence(&[(392.0, 140, 0.28), (294.0, 220, 0.22)]))
}

fn voyage_wav() -> &'static [u8] {
    static WAV: OnceLock<Vec<u8>> = OnceLock::new();
    WAV.get_or_init(|| {
        sequence(&[
            (523.0, 70, 0.24),
            (659.0, 70, 0.24),
            (784.0, 70, 0.24),
            (1046.0, 70, 0.24),
            (1318.0, 180, 0.20),
        ])
    })
}

fn ui_confirm_wav() -> &'static [u8] {
    static WAV: OnceLock<Vec<u8>> = OnceLock::new();
    WAV.get_or_init(|| sequence(&[(880.0, 40, 0.18)]))
}

#[derive(Default)]
pub struct SoundDirector {
    current: Option<Ambience>,
    loop_id: Option<PlaybackId>,
    registered: bool,
    unavailable: bool,
    applied_settings: Option<AudioSettings>,
    retry_frames: u8,
}

impl SoundDirector {
    pub fn current(&self) -> Option<Ambience> {
        self.current
    }

    fn stop_current(&mut self, audio: &mut dyn Audio) {
        if let Some(playback) = self.loop_id.take() {
            let _ = audio.stop_loop(playback);
        }
        self.current = None;
    }

    fn apply_settings(&mut self, audio: &mut dyn Audio, settings: AudioSettings) {
        if self.applied_settings == Some(settings) {
            return;
        }
        let _ = audio.set_master_volume(settings.master);
        let _ = audio.set_bus_volume(AudioBus::Music, settings.music);
        let _ = audio.set_bus_volume(AudioBus::Sfx, settings.sfx);
        let _ = audio.set_bus_volume(AudioBus::Ui, settings.ui);
        self.applied_settings = Some(settings);
    }

    fn ensure_registered(&mut self, audio: &mut dyn Audio) {
        if self.registered || self.unavailable {
            return;
        }
        let loops: [(SoundId, &[u8]); 2] = [(SEA_ID, SEA_WAV), (PORT_ID, PORT_WAV)];
        for (id, bytes) in loops {
            if audio.register_wav(id, bytes).is_err() {
                self.unavailable = true;
                return;
            }
        }
        let effects: [(SoundId, &[u8]); 5] = [
            (TRADE_ID, trade_wav()),
            (DISCOVERY_ID, discovery_wav()),
            (ARRIVAL_ID, arrival_wav()),
            (VOYAGE_ID, voyage_wav()),
            (UI_CONFIRM_ID, ui_confirm_wav()),
        ];
        for (id, bytes) in effects {
            if audio.register_wav(id, bytes).is_err() {
                self.unavailable = true;
                return;
            }
        }
        self.registered = true;
    }

    /// Reconciles the desired ambience and plays queued effects. It is safe to
    /// call every frame: loops are only started on an actual ambience change.
    pub fn sync(
        &mut self,
        audio: &mut dyn Audio,
        target: Option<Ambience>,
        cues: &[Cue],
        settings: AudioSettings,
    ) {
        self.apply_settings(audio, settings);
        let audible = settings.master > 0.0;
        let ambience_audible = audible && settings.music > 0.0;
        let any_effect_audible = audible && (settings.sfx > 0.0 || settings.ui > 0.0);
        if !ambience_audible {
            self.stop_current(audio);
        } else {
            self.ensure_registered(audio);
            if !self.unavailable {
                match target {
                    Some(ambience) => {
                        if self.current != Some(ambience) {
                            if self.retry_frames > 0 {
                                self.retry_frames -= 1;
                            } else {
                                self.stop_current(audio);
                                let id = match ambience {
                                    Ambience::Sea => SEA_ID,
                                    Ambience::Port => PORT_ID,
                                };
                                match audio.start_loop_on_bus(id, AudioBus::Music) {
                                    Ok(playback) => {
                                        self.loop_id = Some(playback);
                                        self.current = Some(ambience);
                                    }
                                    Err(_) => {
                                        self.current = None;
                                        self.retry_frames = 60;
                                    }
                                }
                            }
                        }
                    }
                    None => self.stop_current(audio),
                }
            }
        }
        if any_effect_audible && !self.unavailable {
            self.ensure_registered(audio);
            for cue in cues {
                let _ = audio.play_on_bus(cue.sound_id(), cue.bus());
            }
        }
    }

    pub fn stop(&mut self, audio: &mut dyn Audio) {
        self.stop_current(audio);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_ambiences_are_valid_pcm16_mono_wavs() {
        for bytes in [SEA_WAV, PORT_WAV] {
            assert!(bytes.len() > 44);
            assert_eq!(&bytes[0..4], b"RIFF");
            assert_eq!(&bytes[8..12], b"WAVE");
            assert_eq!(bytes.len(), 44 + 44_100 * 17 * 2);
        }
    }

    #[test]
    fn generated_effects_are_valid_wavs() {
        for bytes in [
            trade_wav(),
            discovery_wav(),
            arrival_wav(),
            voyage_wav(),
            ui_confirm_wav(),
        ] {
            assert!(bytes.len() > 44);
            assert_eq!(&bytes[0..4], b"RIFF");
            assert_eq!(&bytes[8..12], b"WAVE");
        }
    }

    #[test]
    fn sound_level_cycles_with_discreet_start() {
        let level = SoundLevel::default();
        assert_eq!(level, SoundLevel::Discreet);
        assert_eq!(level.cycle(), SoundLevel::Off);
        assert_eq!(SoundLevel::Off.cycle(), SoundLevel::Normal);
        assert_eq!(SoundLevel::Normal.cycle(), SoundLevel::Discreet);
        assert!(SoundLevel::Discreet.ambience_volume() < SoundLevel::Normal.ambience_volume());
        assert_eq!(SoundLevel::Off.effects_volume(), 0.0);
    }
}
