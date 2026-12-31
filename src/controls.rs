//! Semantic actions for Pirates Reborn, mapped through GPE's ControlMap and
//! ControlConfiguration. Defaults preserve the P3/P4 controls.
use gotoo_pixel_engine::{
    ActionId, BindingSlot, ConfigurationError, ControlAction, ControlBinding, ControlConfiguration,
    ControlContext, ControlMap, GamepadButton, Input, Key, ui::standard_menu_controls,
};

pub const STEER_LEFT: ActionId = ActionId::new("pirates.steer.left");
pub const STEER_RIGHT: ActionId = ActionId::new("pirates.steer.right");
pub const SAILS_RAISE: ActionId = ActionId::new("pirates.sails.raise");
pub const SAILS_LOWER: ActionId = ActionId::new("pirates.sails.lower");
pub const INTERACT: ActionId = ActionId::new("pirates.interact");
pub const TAVERN: ActionId = ActionId::new("pirates.tavern");
pub const SWITCH_SIDE: ActionId = ActionId::new("pirates.market.side");
pub const JOURNAL: ActionId = ActionId::new("pirates.journal");
pub const CHART: ActionId = ActionId::new("pirates.chart");
pub const PAUSE: ActionId = ActionId::new("pirates.pause");
pub const SOUND: ActionId = ActionId::new("pirates.sound");
pub const RESET: ActionId = ActionId::new("pirates.reset");

pub const MENU_UP: ActionId = ActionId::new("pirates.menu.up");
pub const MENU_DOWN: ActionId = ActionId::new("pirates.menu.down");
pub const MENU_LEFT: ActionId = ActionId::new("pirates.menu.left");
pub const MENU_RIGHT: ActionId = ActionId::new("pirates.menu.right");
pub const MENU_CONFIRM: ActionId = ActionId::new("pirates.menu.confirm");
pub const MENU_CANCEL: ActionId = ActionId::new("pirates.menu.cancel");

pub const KEYBOARD_SLOT: usize = 0;
pub const GAMEPAD_SLOT: usize = 1;

#[derive(Clone, Copy, Debug)]
pub struct ActionSpec {
    pub id: ActionId,
    pub label: &'static str,
    pub key: Key,
    pub pad: GamepadButton,
}

pub const ACTION_SPECS: [ActionSpec; 12] = [
    ActionSpec {
        id: STEER_LEFT,
        label: "BARRE À GAUCHE",
        key: Key::Left,
        pad: GamepadButton::DPadLeft,
    },
    ActionSpec {
        id: STEER_RIGHT,
        label: "BARRE À DROITE",
        key: Key::Right,
        pad: GamepadButton::DPadRight,
    },
    ActionSpec {
        id: SAILS_RAISE,
        label: "HISSER LES VOILES",
        key: Key::Up,
        pad: GamepadButton::DPadUp,
    },
    ActionSpec {
        id: SAILS_LOWER,
        label: "BAISSER LES VOILES",
        key: Key::Down,
        pad: GamepadButton::DPadDown,
    },
    ActionSpec {
        id: INTERACT,
        label: "OUVRIR / CONFIRMER",
        key: Key::Enter,
        pad: GamepadButton::South,
    },
    ActionSpec {
        id: TAVERN,
        label: "ENTRER À LA TAVERNE",
        key: Key::E,
        pad: GamepadButton::RightTrigger,
    },
    ActionSpec {
        id: SWITCH_SIDE,
        label: "ACHAT / VENTE",
        key: Key::Tab,
        pad: GamepadButton::North,
    },
    ActionSpec {
        id: JOURNAL,
        label: "JOURNAL DE BORD",
        key: Key::H,
        pad: GamepadButton::LeftShoulder,
    },
    ActionSpec {
        id: CHART,
        label: "CARTE",
        key: Key::M,
        pad: GamepadButton::West,
    },
    ActionSpec {
        id: PAUSE,
        label: "PAUSE / RETOUR",
        key: Key::Escape,
        pad: GamepadButton::Start,
    },
    ActionSpec {
        id: SOUND,
        label: "SON",
        key: Key::S,
        pad: GamepadButton::RightShoulder,
    },
    ActionSpec {
        id: RESET,
        label: "NOUVELLE PARTIE",
        key: Key::R,
        pad: GamepadButton::Select,
    },
];

pub const KEYS: [Key; 24] = [
    Key::Escape,
    Key::Space,
    Key::Up,
    Key::Down,
    Key::Left,
    Key::Right,
    Key::A,
    Key::D,
    Key::E,
    Key::F,
    Key::R,
    Key::S,
    Key::W,
    Key::X,
    Key::LeftShift,
    Key::RightShift,
    Key::LeftControl,
    Key::RightControl,
    Key::C,
    Key::L,
    Key::M,
    Key::H,
    Key::Enter,
    Key::Tab,
];

pub const PAD_BUTTONS: [GamepadButton; 25] = [
    GamepadButton::South,
    GamepadButton::East,
    GamepadButton::North,
    GamepadButton::West,
    GamepadButton::LeftShoulder,
    GamepadButton::RightShoulder,
    GamepadButton::Start,
    GamepadButton::Select,
    GamepadButton::DPadUp,
    GamepadButton::DPadDown,
    GamepadButton::DPadLeft,
    GamepadButton::DPadRight,
    GamepadButton::LeftStickUp,
    GamepadButton::LeftStickDown,
    GamepadButton::LeftStickLeft,
    GamepadButton::LeftStickRight,
    GamepadButton::LeftTrigger,
    GamepadButton::RightTrigger,
    GamepadButton::LeftStickPress,
    GamepadButton::RightStickPress,
    GamepadButton::Guide,
    GamepadButton::RightStickUp,
    GamepadButton::RightStickDown,
    GamepadButton::RightStickLeft,
    GamepadButton::RightStickRight,
];

pub fn action_index(id: ActionId) -> Option<usize> {
    ACTION_SPECS.iter().position(|spec| spec.id == id)
}

pub fn action_label(id: ActionId) -> &'static str {
    action_index(id)
        .map(|index| ACTION_SPECS[index].label)
        .unwrap_or("ACTION")
}

pub fn key_label(key: Key) -> &'static str {
    match key {
        Key::Escape => "ÉCHAP",
        Key::Space => "ESPACE",
        Key::Up => "HAUT",
        Key::Down => "BAS",
        Key::Left => "GAUCHE",
        Key::Right => "DROITE",
        Key::A => "A",
        Key::D => "D",
        Key::E => "E",
        Key::F => "F",
        Key::R => "R",
        Key::S => "S",
        Key::W => "W",
        Key::X => "X",
        Key::LeftShift => "MAJ G",
        Key::RightShift => "MAJ D",
        Key::LeftControl => "CTRL G",
        Key::RightControl => "CTRL D",
        Key::C => "C",
        Key::L => "L",
        Key::M => "M",
        Key::H => "H",
        Key::Enter => "ENTRÉE",
        Key::Tab => "TAB",
    }
}

pub fn pad_label(button: GamepadButton) -> &'static str {
    match button {
        GamepadButton::South => "SUD",
        GamepadButton::East => "EST",
        GamepadButton::North => "NORD",
        GamepadButton::West => "OUEST",
        GamepadButton::LeftShoulder => "L1",
        GamepadButton::RightShoulder => "R1",
        GamepadButton::Start => "START",
        GamepadButton::Select => "SELECT",
        GamepadButton::DPadUp => "D-PAD H",
        GamepadButton::DPadDown => "D-PAD B",
        GamepadButton::DPadLeft => "D-PAD G",
        GamepadButton::DPadRight => "D-PAD D",
        GamepadButton::LeftStickUp => "STICK G H",
        GamepadButton::LeftStickDown => "STICK G B",
        GamepadButton::LeftStickLeft => "STICK G G",
        GamepadButton::LeftStickRight => "STICK G D",
        GamepadButton::LeftTrigger => "GACHETTE G",
        GamepadButton::RightTrigger => "GACHETTE D",
        GamepadButton::LeftStickPress => "CLIC G",
        GamepadButton::RightStickPress => "CLIC D",
        GamepadButton::Guide => "GUIDE",
        GamepadButton::RightStickUp => "STICK D H",
        GamepadButton::RightStickDown => "STICK D B",
        GamepadButton::RightStickLeft => "STICK D G",
        GamepadButton::RightStickRight => "STICK D D",
    }
}

pub fn binding_label(binding: ControlBinding) -> &'static str {
    match binding {
        ControlBinding::Key(key) => key_label(key),
        ControlBinding::Gamepad(button) => pad_label(button),
        ControlBinding::GamepadDevice(_, button) => pad_label(button),
    }
}

pub fn binding_code(binding: ControlBinding) -> String {
    match binding {
        ControlBinding::Key(key) => format!("key:{key:?}"),
        ControlBinding::Gamepad(button) => format!("pad:{button:?}"),
        ControlBinding::GamepadDevice(_, button) => format!("pad:{button:?}"),
    }
}

pub fn binding_from_code(code: &str) -> Option<ControlBinding> {
    let (kind, name) = code.split_once(':')?;
    match kind {
        "key" => KEYS
            .iter()
            .copied()
            .find(|key| format!("{key:?}") == name)
            .map(ControlBinding::Key),
        "pad" => PAD_BUTTONS
            .iter()
            .copied()
            .find(|button| format!("{button:?}") == name)
            .map(ControlBinding::Gamepad),
        _ => None,
    }
}

pub fn pressed_binding(input: &Input) -> Option<ControlBinding> {
    KEYS.iter()
        .copied()
        .find(|key| input.key(*key).pressed())
        .map(ControlBinding::Key)
        .or_else(|| {
            PAD_BUTTONS
                .iter()
                .copied()
                .find(|button| input.gamepad_button_any(*button).pressed())
                .map(ControlBinding::Gamepad)
        })
}

#[derive(Clone)]
pub struct GameControls {
    config: ControlConfiguration,
    map: ControlMap,
    menu_map: ControlMap,
}

impl Default for GameControls {
    fn default() -> Self {
        Self::new()
    }
}

impl GameControls {
    pub fn new() -> Self {
        let context = ControlContext("pirates.gameplay");
        let actions = ACTION_SPECS
            .iter()
            .map(|spec| ControlAction {
                id: spec.id,
                label: spec.label,
                context,
                slots: vec![
                    BindingSlot {
                        default: ControlBinding::Key(spec.key),
                        editable: true,
                    },
                    BindingSlot {
                        default: ControlBinding::Gamepad(spec.pad),
                        editable: true,
                    },
                ],
            })
            .collect();
        let config = ControlConfiguration::new(actions, Vec::new(), Vec::new())
            .expect("default Pirates bindings are unique");
        let mut map = ControlMap::new();
        config.apply_to(&mut map);
        Self {
            config,
            map,
            menu_map: default_menu_map(),
        }
    }

    pub fn update(&mut self, input: &Input) {
        self.map.update(input);
        self.menu_map.update(input);
    }

    /// Folds GPE touch controls and the mouse-only virtual control into the
    /// same ControlMap as keyboard and gamepad. `touch` must already be
    /// configured for the current host framebuffer size.
    pub fn update_with_virtual(
        &mut self,
        input: &Input,
        touch: Option<&mut gotoo_pixel_engine::ui::TouchControls>,
        mouse_action: Option<ActionId>,
    ) -> Vec<ActionId> {
        self.map.clear_virtual();
        let mut held = Vec::new();
        if let Some(touch) = touch {
            let update = touch.update(input, &mut self.map);
            held.extend_from_slice(update.held_actions());
        }
        if let Some(action) = mouse_action {
            self.map.set_virtual(action, true);
            if !held.contains(&action) {
                held.push(action);
            }
        }
        self.map.update(input);
        self.menu_map.update(input);
        held
    }

    /// Drops any touch ownership and virtual holds when leaving or entering a
    /// modal, so no helm action survives a view change.
    pub fn reset_touch(&mut self, touch: &mut gotoo_pixel_engine::ui::TouchControls) {
        self.map.clear_virtual();
        touch.reset(&mut self.map);
    }

    pub fn action(&self, id: ActionId) -> gotoo_pixel_engine::ButtonState {
        self.map.action(id)
    }

    pub fn menu_action(&self, id: ActionId) -> gotoo_pixel_engine::ButtonState {
        self.menu_map.action(id)
    }

    pub fn binding(&self, action_index: usize, slot: usize) -> Option<ControlBinding> {
        let spec = ACTION_SPECS.get(action_index)?;
        self.config.bindings(spec.id)?.get(slot).copied()
    }

    pub fn bindings_for(&self, action_index: usize) -> Option<&[ControlBinding]> {
        let spec = ACTION_SPECS.get(action_index)?;
        self.config.bindings(spec.id)
    }

    pub fn config(&self) -> &ControlConfiguration {
        &self.config
    }

    pub fn row_labels(&self) -> Vec<String> {
        (0..ACTION_SPECS.len())
            .map(|index| self.row_label(index))
            .collect()
    }

    pub fn binding_text(&self, action_index: usize, slot: usize) -> String {
        self.binding(action_index, slot)
            .map(binding_label)
            .unwrap_or("?")
            .to_owned()
    }

    pub fn action_short_label(&self, id: ActionId) -> String {
        let Some(index) = action_index(id) else {
            return "?".to_owned();
        };
        let key = self.binding_text(index, KEYBOARD_SLOT);
        let pad = self.binding_text(index, GAMEPAD_SLOT);
        format!("{key} / {pad}")
    }

    pub fn primary_label(&self, id: ActionId) -> String {
        let Some(index) = action_index(id) else {
            return "?".to_owned();
        };
        self.binding_text(index, KEYBOARD_SLOT)
    }

    pub fn pad_label(&self, id: ActionId) -> String {
        let Some(index) = action_index(id) else {
            return "?".to_owned();
        };
        self.binding_text(index, GAMEPAD_SLOT)
    }

    pub fn row_label(&self, action_index: usize) -> String {
        let Some(spec) = ACTION_SPECS.get(action_index) else {
            return String::new();
        };
        format!(
            "{}   -   CLAVIER: {}   |   MANETTE: {}",
            spec.label,
            self.binding_text(action_index, KEYBOARD_SLOT),
            self.binding_text(action_index, GAMEPAD_SLOT)
        )
    }

    pub fn replace(
        &mut self,
        action_index: usize,
        slot: usize,
        binding: ControlBinding,
    ) -> Result<(), ConfigurationError> {
        let spec = ACTION_SPECS
            .get(action_index)
            .copied()
            .ok_or(ConfigurationError::UnknownSlot(STEER_LEFT, slot))?;
        let expected_keyboard = slot == KEYBOARD_SLOT;
        match (expected_keyboard, binding) {
            (true, ControlBinding::Key(_)) | (false, ControlBinding::Gamepad(_)) => {}
            _ => return Err(ConfigurationError::WrongSource(spec.id, slot)),
        }
        self.config.replace(&[(spec.id, slot, binding)])?;
        self.config.apply_to(&mut self.map);
        Ok(())
    }

    pub fn restore_defaults(&mut self) {
        self.config.restore_defaults();
        self.config.apply_to(&mut self.map);
    }

    pub fn encode(&self) -> String {
        let mut out = String::new();
        for (index, spec) in ACTION_SPECS.iter().enumerate() {
            for slot in [KEYBOARD_SLOT, GAMEPAD_SLOT] {
                let binding = self
                    .binding(index, slot)
                    .unwrap_or(ControlBinding::Key(spec.key));
                out.push_str(&format!(
                    "{}|{}|{}\n",
                    spec.id.as_str(),
                    slot,
                    binding_code(binding)
                ));
            }
        }
        out
    }

    /// Applies a saved binding table atomically. Invalid or conflicting saved
    /// data leaves the current bindings unchanged and returns false.
    pub fn decode(&mut self, value: &str) -> bool {
        let mut edits = Vec::new();
        for line in value.lines().filter(|line| !line.trim().is_empty()) {
            let mut parts = line.split('|');
            let (Some(action), Some(slot), Some(code), None) =
                (parts.next(), parts.next(), parts.next(), parts.next())
            else {
                return false;
            };
            let Some(index) = ACTION_SPECS
                .iter()
                .position(|spec| spec.id.as_str() == action)
            else {
                return false;
            };
            let Some(slot) = (match slot {
                "0" => Some(KEYBOARD_SLOT),
                "1" => Some(GAMEPAD_SLOT),
                _ => None,
            }) else {
                return false;
            };
            let Some(binding) = binding_from_code(code) else {
                return false;
            };
            let expected_keyboard = slot == KEYBOARD_SLOT;
            let source_ok = matches!(
                (expected_keyboard, binding),
                (true, ControlBinding::Key(_)) | (false, ControlBinding::Gamepad(_))
            );
            if !source_ok {
                return false;
            }
            edits.push((ACTION_SPECS[index].id, slot, binding));
        }
        if edits.is_empty() {
            return false;
        }
        if self.config.replace(&edits).is_err() {
            return false;
        }
        self.config.apply_to(&mut self.map);
        true
    }
}

fn default_menu_map() -> ControlMap {
    let mut map = standard_menu_controls(MENU_UP, MENU_DOWN, MENU_CONFIRM);
    map.bind_key(MENU_CONFIRM, Key::Enter)
        .bind_key(MENU_CONFIRM, Key::Space)
        .bind_gamepad(MENU_CONFIRM, GamepadButton::South);
    map.bind_key(MENU_LEFT, Key::Left)
        .bind_gamepad(MENU_LEFT, GamepadButton::DPadLeft)
        .bind_gamepad(MENU_LEFT, GamepadButton::LeftStickLeft);
    map.bind_key(MENU_RIGHT, Key::Right)
        .bind_gamepad(MENU_RIGHT, GamepadButton::DPadRight)
        .bind_gamepad(MENU_RIGHT, GamepadButton::LeftStickRight);
    map.bind_key(MENU_CANCEL, Key::Escape)
        .bind_gamepad(MENU_CANCEL, GamepadButton::Start)
        .bind_gamepad(MENU_CANCEL, GamepadButton::East);
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_bindings_cover_every_action_and_round_trip() {
        let controls = GameControls::new();
        for (index, spec) in ACTION_SPECS.iter().enumerate() {
            assert_eq!(
                controls.binding(index, KEYBOARD_SLOT),
                Some(ControlBinding::Key(spec.key))
            );
            assert_eq!(
                controls.binding(index, GAMEPAD_SLOT),
                Some(ControlBinding::Gamepad(spec.pad))
            );
        }
        let encoded = controls.encode();
        let mut loaded = GameControls::new();
        assert!(loaded.decode(&encoded));
        assert_eq!(loaded.encode(), encoded);
    }
}
