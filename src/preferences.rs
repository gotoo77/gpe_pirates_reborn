//! Minimal preferences persistence through GPE's LocalStorage contract.
use crate::controls::GameControls;
use crate::display::RenderResolution;
use gotoo_pixel_engine::{LocalStorage, ui::menu::AudioSettings};

pub const AUDIO_KEY: &str = "pirates.audio.v1";
pub const CONTROLS_KEY: &str = "pirates.controls.v1";
pub const DISPLAY_KEY: &str = "pirates.display.v1";

pub fn encode_audio(settings: AudioSettings) -> String {
    format!(
        "master={:.4}\nmusic={:.4}\nsfx={:.4}\nui={:.4}\n",
        settings.master, settings.music, settings.sfx, settings.ui
    )
}

pub fn decode_audio(value: &str) -> Option<AudioSettings> {
    let mut settings = AudioSettings::default();
    for line in value.lines() {
        let (name, raw) = line.split_once('=')?;
        let value: f32 = raw.trim().parse().ok()?;
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        match name.trim() {
            "master" => settings.master = value,
            "music" => settings.music = value,
            "sfx" => settings.sfx = value,
            "ui" => settings.ui = value,
            _ => return None,
        }
    }
    Some(settings)
}

pub fn load_audio(storage: &mut dyn LocalStorage) -> Option<AudioSettings> {
    storage
        .get(AUDIO_KEY)
        .ok()
        .flatten()
        .as_deref()
        .and_then(decode_audio)
}

pub fn save_audio(storage: &mut dyn LocalStorage, settings: AudioSettings) -> bool {
    storage.set(AUDIO_KEY, &encode_audio(settings)).is_ok()
}

pub fn load_controls(storage: &mut dyn LocalStorage, controls: &mut GameControls) -> bool {
    let Some(value) = storage.get(CONTROLS_KEY).ok().flatten() else {
        return false;
    };
    controls.decode(&value)
}

pub fn save_controls(storage: &mut dyn LocalStorage, controls: &GameControls) -> bool {
    storage.set(CONTROLS_KEY, &controls.encode()).is_ok()
}

pub fn load_display(storage: &mut dyn LocalStorage) -> Option<RenderResolution> {
    storage
        .get(DISPLAY_KEY)
        .ok()
        .flatten()
        .as_deref()
        .and_then(RenderResolution::from_name)
}

pub fn save_display(storage: &mut dyn LocalStorage, resolution: RenderResolution) -> bool {
    storage.set(DISPLAY_KEY, resolution.label()).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sound::DEFAULT_AUDIO;
    use gotoo_pixel_engine::ControlBinding;
    use std::collections::HashMap;

    #[derive(Default)]
    struct MemoryStorage(HashMap<String, String>);

    impl LocalStorage for MemoryStorage {
        fn get(&mut self, key: &str) -> Result<Option<String>, gotoo_pixel_engine::StorageError> {
            Ok(self.0.get(key).cloned())
        }
        fn set(&mut self, key: &str, value: &str) -> Result<(), gotoo_pixel_engine::StorageError> {
            self.0.insert(key.to_owned(), value.to_owned());
            Ok(())
        }
    }

    #[test]
    fn audio_round_trips_and_rejects_invalid_values() {
        let audio = AudioSettings {
            master: 0.8,
            music: 0.3,
            sfx: 0.45,
            ui: 0.4,
        };
        assert_eq!(decode_audio(&encode_audio(audio)), Some(audio));
        assert_eq!(decode_audio("master=1.5\nmusic=1\nsfx=1\nui=1\n"), None);
        assert_eq!(decode_audio("master=nope\n"), None);
        assert_eq!(decode_audio("unknown=0.5\n"), None);
    }

    #[test]
    fn preferences_survive_a_storage_round_trip() {
        let mut storage = MemoryStorage::default();
        assert!(save_audio(&mut storage, DEFAULT_AUDIO));
        let mut controls = GameControls::new();
        assert!(
            controls
                .replace(0, 0, ControlBinding::Key(gotoo_pixel_engine::Key::A))
                .is_ok()
        );
        assert!(save_controls(&mut storage, &controls));
        assert_eq!(load_audio(&mut storage), Some(DEFAULT_AUDIO));
        let mut loaded = GameControls::new();
        assert!(load_controls(&mut storage, &mut loaded));
        assert_eq!(
            loaded.binding(0, 0),
            Some(ControlBinding::Key(gotoo_pixel_engine::Key::A))
        );
    }
}
