//! Shared logical-space geometry and pointer routing for every Pirates screen.
//!
//! GPE maps host/CSS pointer and touch coordinates into the framebuffer,
//! including viewport letterboxing and resize. This module only converts the
//! framebuffer position to the 960 x 540 logical space used by both the
//! renderer and the hit targets, then lets GPE's resolved interaction kernel
//! own capture, hover, activation and touch lifecycle.
use crate::{
    app::Controls,
    controls::{CHART, INTERACT, JOURNAL, PAUSE},
};
use gotoo_pixel_engine::{
    ActionId, Rect,
    ui::{
        ControlPlacement, DPadConfig, DirectionMode, DirectionalActions, FaceButtons,
        FaceButtonsPlacement, Insets, MovementControl, TouchAnchor, TouchButtonConfig,
        TouchButtonShape, TouchControls, TouchControlsConfig, TouchControlsLayout,
        TouchControlsStyle, TouchLayoutError, TouchNavigationConfig, TouchVisibility,
        experimental::{UiInput, UiNavInput},
        resolved::{
            Activation, ResolvedOutput, ResolvedState, ResolvedTarget, UiId, UiPointerInput, update,
        },
    },
};

pub const LOGICAL_WIDTH: i32 = 960;
pub const LOGICAL_HEIGHT: i32 = 540;

// HUD geometry (logical 960 x 540).
pub const HUD_TOP: i32 = 452;
pub const HUD_BUTTON_Y: i32 = 492;
pub const HUD_BUTTON_HEIGHT: u32 = 30;

// Market geometry (logical 960 x 540).
pub const MARKET_BUY_TAB: Rect = Rect {
    x: 408,
    y: 120,
    width: 250,
    height: 34,
};
pub const MARKET_SELL_TAB: Rect = Rect {
    x: 672,
    y: 120,
    width: 250,
    height: 34,
};
pub const MARKET_MINUS5: Rect = Rect {
    x: 408,
    y: 180,
    width: 38,
    height: 34,
};
pub const MARKET_MINUS: Rect = Rect {
    x: 450,
    y: 180,
    width: 38,
    height: 34,
};
pub const MARKET_QTY: Rect = Rect {
    x: 492,
    y: 180,
    width: 82,
    height: 34,
};
pub const MARKET_PLUS: Rect = Rect {
    x: 578,
    y: 180,
    width: 38,
    height: 34,
};
pub const MARKET_PLUS5: Rect = Rect {
    x: 620,
    y: 180,
    width: 38,
    height: 34,
};
pub const MARKET_CONFIRM: Rect = Rect {
    x: 408,
    y: 252,
    width: 516,
    height: 34,
};
pub const MARKET_BACK: Rect = Rect {
    x: 808,
    y: 18,
    width: 132,
    height: 40,
};

// Tavern geometry (logical 960 x 540).
pub const TAVERN_SPEAKER_Y: i32 = 248;
pub const TAVERN_SPEAKER_HEIGHT: u32 = 32;
pub const TAVERN_PRIMARY: Rect = Rect {
    x: 238,
    y: 472,
    width: 400,
    height: 26,
};
pub const TAVERN_SECONDARY: Rect = Rect {
    x: 648,
    y: 472,
    width: 264,
    height: 26,
};
pub const TAVERN_BACK: Rect = Rect {
    x: 828,
    y: 286,
    width: 96,
    height: 28,
};

// World overlays.
pub const PORT_PANEL: Rect = Rect {
    x: 14,
    y: 78,
    width: 224,
    height: 260,
};
pub const PORT_ART: Rect = Rect {
    x: 26,
    y: 90,
    width: 200,
    height: 112,
};
pub const PORT_CLOSE: Rect = Rect {
    x: 176,
    y: 84,
    width: 54,
    height: 24,
};
pub const PORT_MARKET: Rect = Rect {
    x: 24,
    y: 234,
    width: 204,
    height: 38,
};
pub const PORT_TAVERN: Rect = Rect {
    x: 24,
    y: 278,
    width: 204,
    height: 38,
};
pub const INTRO_START: Rect = Rect {
    x: 132,
    y: 294,
    width: 696,
    height: 38,
};
pub const JOURNAL_BACK: Rect = Rect {
    x: 762,
    y: 26,
    width: 140,
    height: 34,
};
pub const CHART_BACK: Rect = Rect {
    x: 646,
    y: 6,
    width: 150,
    height: 30,
};

pub const WORLD_MARKET: ActionId = ActionId::new("pirates.ui.world.market");
pub const WORLD_TAVERN: ActionId = ActionId::new("pirates.ui.world.tavern");
pub const WORLD_CHART: ActionId = ActionId::new("pirates.ui.world.chart");
pub const WORLD_JOURNAL: ActionId = ActionId::new("pirates.ui.world.journal");
pub const WORLD_PAUSE: ActionId = ActionId::new("pirates.ui.world.pause");
pub const PORT_CLOSE_ACTION: ActionId = ActionId::new("pirates.ui.port.close");
pub const PORT_MARKET_ACTION: ActionId = ActionId::new("pirates.ui.port.market");
pub const PORT_TAVERN_ACTION: ActionId = ActionId::new("pirates.ui.port.tavern");
pub const INTRO_START_ACTION: ActionId = ActionId::new("pirates.ui.intro.start");

pub const MARKET_BUY_ACTION: ActionId = ActionId::new("pirates.ui.market.buy");
pub const MARKET_SELL_ACTION: ActionId = ActionId::new("pirates.ui.market.sell");
pub const MARKET_MINUS5_ACTION: ActionId = ActionId::new("pirates.ui.market.minus5");
pub const MARKET_MINUS_ACTION: ActionId = ActionId::new("pirates.ui.market.minus");
pub const MARKET_PLUS_ACTION: ActionId = ActionId::new("pirates.ui.market.plus");
pub const MARKET_PLUS5_ACTION: ActionId = ActionId::new("pirates.ui.market.plus5");
pub const MARKET_CONFIRM_ACTION: ActionId = ActionId::new("pirates.ui.market.confirm");
pub const MARKET_BACK_ACTION: ActionId = ActionId::new("pirates.ui.market.back");
pub const MARKET_GOOD_ACTIONS: [ActionId; 3] = [
    ActionId::new("pirates.ui.market.good.0"),
    ActionId::new("pirates.ui.market.good.1"),
    ActionId::new("pirates.ui.market.good.2"),
];

pub const TAVERN_PRIMARY_ACTION: ActionId = ActionId::new("pirates.ui.tavern.primary");
pub const TAVERN_SECONDARY_ACTION: ActionId = ActionId::new("pirates.ui.tavern.secondary");
pub const TAVERN_BACK_ACTION: ActionId = ActionId::new("pirates.ui.tavern.back");
pub const TAVERN_SPEAKER_ACTIONS: [ActionId; 4] = [
    ActionId::new("pirates.ui.tavern.speaker.0"),
    ActionId::new("pirates.ui.tavern.speaker.1"),
    ActionId::new("pirates.ui.tavern.speaker.2"),
    ActionId::new("pirates.ui.tavern.speaker.3"),
];
pub const JOURNAL_BACK_ACTION: ActionId = ActionId::new("pirates.ui.journal.back");
pub const CHART_BACK_ACTION: ActionId = ActionId::new("pirates.ui.chart.back");

/// Virtual helm intents. They are fed by GPE TouchControls (or the mouse in
/// Visible mode) and converted to one-tick steering/sail commands; keyboard
/// and gamepad still use the original persistent bindings directly.
pub const TOUCH_LEFT: ActionId = ActionId::new("pirates.touch.left");
pub const TOUCH_RIGHT: ActionId = ActionId::new("pirates.touch.right");
pub const TOUCH_UP: ActionId = ActionId::new("pirates.touch.up");
pub const TOUCH_DOWN: ActionId = ActionId::new("pirates.touch.down");

pub const MARKET_BUTTON: Rect = Rect {
    x: 10,
    y: HUD_BUTTON_Y,
    width: 118,
    height: HUD_BUTTON_HEIGHT,
};
pub const TAVERN_BUTTON: Rect = Rect {
    x: 132,
    y: HUD_BUTTON_Y,
    width: 118,
    height: HUD_BUTTON_HEIGHT,
};
pub const CHART_BUTTON: Rect = Rect {
    x: 254,
    y: HUD_BUTTON_Y,
    width: 96,
    height: HUD_BUTTON_HEIGHT,
};
pub const JOURNAL_BUTTON: Rect = Rect {
    x: 354,
    y: HUD_BUTTON_Y,
    width: 96,
    height: HUD_BUTTON_HEIGHT,
};
pub const PAUSE_BUTTON: Rect = Rect {
    x: 454,
    y: HUD_BUTTON_Y,
    width: 86,
    height: HUD_BUTTON_HEIGHT,
};

pub const fn market_good_rect(good: usize) -> Rect {
    Rect {
        x: 20,
        y: 86 + good as i32 * 94,
        width: 360,
        height: 88,
    }
}

pub const fn tavern_speaker_rect(index: usize) -> Rect {
    Rect {
        x: 24 + index as i32 * 228,
        y: TAVERN_SPEAKER_Y,
        width: 212,
        height: TAVERN_SPEAKER_HEIGHT,
    }
}

/// Converts a GPE framebuffer position (already mapped through the viewport,
/// including CSS/DPR/letterboxing by the engine) into logical 960 x 540 space.
pub fn framebuffer_to_logical(position: (i32, i32), framebuffer: (u32, u32)) -> Option<(i32, i32)> {
    if framebuffer.0 == 0 || framebuffer.1 == 0 {
        return None;
    }
    let (x, y) = position;
    if x < 0 || y < 0 || x >= framebuffer.0 as i32 || y >= framebuffer.1 as i32 {
        return None;
    }
    let map = |value: i32, host: u32, logical: i32| -> i32 {
        let host = i64::from(host);
        let scaled = (i64::from(value) * i64::from(logical) + host / 2) / host;
        (scaled as i32).clamp(0, logical - 1)
    };
    Some((
        map(x, framebuffer.0, LOGICAL_WIDTH),
        map(y, framebuffer.1, LOGICAL_HEIGHT),
    ))
}

/// Converts a logical 960 x 540 point back to a host framebuffer point.
/// Used by tests and by pointer feedback that must match the physical render.
pub fn logical_to_framebuffer(position: (i32, i32), framebuffer: (u32, u32)) -> (i32, i32) {
    (
        (i64::from(position.0) * i64::from(framebuffer.0) / i64::from(LOGICAL_WIDTH)) as i32,
        (i64::from(position.1) * i64::from(framebuffer.1) / i64::from(LOGICAL_HEIGHT)) as i32,
    )
}

/// Normalized pointer facts for one frame, independent of keyboard/gamepad.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointerSnapshot {
    pub position: Option<(i32, i32)>,
    pub down: bool,
    pub up: bool,
    pub cancel: bool,
}

impl PointerSnapshot {
    pub fn from_controls(controls: &Controls) -> Self {
        Self {
            position: controls.pointer,
            down: controls.pointer_down,
            up: controls.pointer_up,
            cancel: controls.pointer_cancel,
        }
    }

    pub fn is_idle(self) -> bool {
        self.position.is_none() && !self.down && !self.up && !self.cancel
    }

    pub fn ui_pointer(self) -> UiPointerInput {
        if self.cancel {
            return UiPointerInput {
                position: None,
                pressed: false,
                released: true,
            };
        }
        UiPointerInput {
            position: self.position,
            pressed: self.down,
            released: self.up,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UiTarget {
    pub action: ActionId,
    pub rect: Rect,
    pub enabled: bool,
}

impl UiTarget {
    pub const fn new(action: ActionId, rect: Rect) -> Self {
        Self {
            action,
            rect,
            enabled: true,
        }
    }

    pub const fn disabled(action: ActionId, rect: Rect) -> Self {
        Self {
            action,
            rect,
            enabled: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Interaction {
    pub activation: Option<ActionId>,
    pub hovered: Option<ActionId>,
    pub active: Option<ActionId>,
}

fn stable_id(action: ActionId) -> UiId {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in action.as_str().bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    if hash == UiId::ROOT.raw() {
        hash ^= 1;
    }
    UiId::from_stable(hash).expect("non-root stable id")
}

/// Runs one GPE resolved interaction pass for a list of visible targets.
/// Geometry used for painting and hit testing is the same `UiTarget::rect`.
pub fn update_pointer(
    state: &mut ResolvedState,
    pointer: PointerSnapshot,
    targets: &[UiTarget],
) -> Interaction {
    let resolved: Vec<ResolvedTarget> = targets
        .iter()
        .map(|target| ResolvedTarget {
            id: stable_id(target.action),
            rect: target.rect,
            action: target.action,
            enabled: target.enabled,
        })
        .collect();
    let input = UiInput {
        nav: UiNavInput::default(),
        pointer: pointer.ui_pointer(),
        touches: &[],
    };
    let output: ResolvedOutput = match update(state, input, &resolved) {
        Ok(output) => output,
        Err(_) => return Interaction::default(),
    };
    let activation: Option<Activation> = output.activation;
    let hovered = output.hovered.and_then(|id| {
        resolved
            .iter()
            .find(|target| target.id == id)
            .map(|target| target.action)
    });
    let active = resolved
        .iter()
        .find(|target| output.active(target.id))
        .map(|target| target.action);
    Interaction {
        activation: activation.map(|value| value.action),
        hovered,
        active,
    }
}

pub fn in_rect(rect: Rect, position: (i32, i32)) -> bool {
    rect.contains(position)
}

pub fn world_targets(docked: bool, panel_hidden: bool) -> Vec<UiTarget> {
    let mut targets = Vec::with_capacity(8);
    targets.push(if docked {
        UiTarget::new(WORLD_MARKET, MARKET_BUTTON)
    } else {
        UiTarget::disabled(WORLD_MARKET, MARKET_BUTTON)
    });
    targets.push(if docked {
        UiTarget::new(WORLD_TAVERN, TAVERN_BUTTON)
    } else {
        UiTarget::disabled(WORLD_TAVERN, TAVERN_BUTTON)
    });
    targets.push(UiTarget::new(WORLD_CHART, CHART_BUTTON));
    targets.push(UiTarget::new(WORLD_JOURNAL, JOURNAL_BUTTON));
    targets.push(UiTarget::new(WORLD_PAUSE, PAUSE_BUTTON));
    if docked && !panel_hidden {
        targets.push(UiTarget::new(PORT_CLOSE_ACTION, PORT_CLOSE));
        targets.push(UiTarget::new(PORT_MARKET_ACTION, PORT_MARKET));
        targets.push(UiTarget::new(PORT_TAVERN_ACTION, PORT_TAVERN));
    }
    targets
}

pub fn market_targets() -> Vec<UiTarget> {
    let mut targets = Vec::with_capacity(12);
    for (good, action) in MARKET_GOOD_ACTIONS.iter().enumerate() {
        targets.push(UiTarget::new(*action, market_good_rect(good)));
    }
    targets.push(UiTarget::new(MARKET_BUY_ACTION, MARKET_BUY_TAB));
    targets.push(UiTarget::new(MARKET_SELL_ACTION, MARKET_SELL_TAB));
    targets.push(UiTarget::new(MARKET_MINUS5_ACTION, MARKET_MINUS5));
    targets.push(UiTarget::new(MARKET_MINUS_ACTION, MARKET_MINUS));
    targets.push(UiTarget::new(MARKET_PLUS_ACTION, MARKET_PLUS));
    targets.push(UiTarget::new(MARKET_PLUS5_ACTION, MARKET_PLUS5));
    targets.push(UiTarget::new(MARKET_CONFIRM_ACTION, MARKET_CONFIRM));
    targets.push(UiTarget::new(MARKET_BACK_ACTION, MARKET_BACK));
    targets
}

pub fn tavern_targets(character: usize, contract_active: bool) -> Vec<UiTarget> {
    let mut targets = Vec::with_capacity(7);
    for (index, action) in TAVERN_SPEAKER_ACTIONS.iter().enumerate() {
        targets.push(UiTarget::new(*action, tavern_speaker_rect(index)));
    }
    targets.push(UiTarget::new(TAVERN_BACK_ACTION, TAVERN_BACK));
    if character == 2 {
        targets.push(UiTarget::new(TAVERN_PRIMARY_ACTION, TAVERN_PRIMARY));
        if contract_active {
            targets.push(UiTarget::new(TAVERN_SECONDARY_ACTION, TAVERN_SECONDARY));
        }
    }
    targets
}

/// Explicit on-screen helm mode. Auto shows the GPE touch controls after the
/// first real touch event; Visible also lets a mouse-only player use them;
/// Hidden removes them completely.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TouchMode {
    #[default]
    Auto,
    Visible,
    Hidden,
}

impl TouchMode {
    pub const ALL: [TouchMode; 3] = [Self::Auto, Self::Visible, Self::Hidden];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Auto => "AUTOMATIQUE (AU PREMIER TOUCHER)",
            Self::Visible => "VISIBLES (SOURIS OU TACTILE)",
            Self::Hidden => "MASQUÉES",
        }
    }

    pub const fn short_label(self) -> &'static str {
        match self {
            Self::Auto => "AUTO",
            Self::Visible => "VISIBLES",
            Self::Hidden => "MASQUÉES",
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::Auto => Self::Visible,
            Self::Visible => Self::Hidden,
            Self::Hidden => Self::Auto,
        }
    }

    pub const fn visibility(self) -> TouchVisibility {
        match self {
            Self::Auto => TouchVisibility::AfterFirstTouch,
            Self::Visible => TouchVisibility::Always,
            Self::Hidden => TouchVisibility::Hidden,
        }
    }
}

/// GPE touch controls configured for the minimal first-voyage helm:
/// directional pad = steering + sails, face buttons = context action, pause,
/// chart and journal. All of them feed the same semantic actions as keyboard
/// and gamepad through ControlMap.
pub fn touch_controls_config(mode: TouchMode, surface: (u32, u32)) -> TouchControlsConfig {
    let unit = (surface.1 as f32 / 1080.0).max(0.25);
    let size = |value: f32| (value * unit).round().max(12.0) as u32;
    let margin = size(10.0).min(surface.0.min(surface.1) / 8).max(1);
    let padding = ((10.0 * unit) / 2.0).round().max(2.0) as u32;
    let hud = (88.0 * surface.1 as f32 / 540.0).round() as i32;
    let movement_size = size(180.0);
    let button_size = size(84.0);
    let center = size(100.0);
    let movement = MovementControl::DPad(DPadConfig {
        actions: DirectionalActions::new(TOUCH_UP, TOUCH_DOWN, TOUCH_LEFT, TOUCH_RIGHT),
        direction_mode: DirectionMode::FourWay,
        placement: Some(ControlPlacement {
            anchor: TouchAnchor::BottomLeft,
            offset: (0, -(hud + size(4.0) as i32)),
            visual_size: gotoo_pixel_engine::Size {
                width: movement_size,
                height: movement_size,
            },
            hit_padding: Insets::uniform(padding),
        }),
    });
    TouchControlsConfig {
        movement,
        buttons: FaceButtons {
            a: Some(TouchButtonConfig::new(INTERACT, "M")),
            b: Some(TouchButtonConfig::new(PAUSE, "P")),
            x: Some(TouchButtonConfig::new(CHART, "C")),
            y: Some(TouchButtonConfig::new(JOURNAL, "J")),
        },
        navigation: TouchNavigationConfig::default(),
        layout: TouchControlsLayout {
            safe_margin: Insets::uniform(margin),
            movement: ControlPlacement {
                anchor: TouchAnchor::BottomLeft,
                offset: (0, -(hud + size(4.0) as i32)),
                visual_size: gotoo_pixel_engine::Size {
                    width: movement_size,
                    height: movement_size,
                },
                hit_padding: Insets::uniform(padding),
            },
            face_buttons: FaceButtonsPlacement {
                anchor: TouchAnchor::BottomRight,
                offset: (0, -(hud + size(4.0) as i32)),
                button_size: gotoo_pixel_engine::Size {
                    width: button_size,
                    height: button_size,
                },
                center_offset: gotoo_pixel_engine::Size {
                    width: center,
                    height: center,
                },
                hit_padding: Insets::uniform(padding),
                arrangement: gotoo_pixel_engine::ui::FaceButtonArrangement::Diamond,
            },
            back: ControlPlacement {
                anchor: TouchAnchor::TopRight,
                offset: (0, 0),
                visual_size: gotoo_pixel_engine::Size {
                    width: 1,
                    height: 1,
                },
                hit_padding: Insets::uniform(0),
            },
        },
        style: TouchControlsStyle {
            face_button_shape: TouchButtonShape::Circle,
            opacity: 0.34,
            pressed_opacity: 0.82,
            border_width: 2,
            a_color: gotoo_pixel_engine::Pixel::rgb(206, 161, 83),
            b_color: gotoo_pixel_engine::Pixel::rgb(119, 60, 55),
            x_color: gotoo_pixel_engine::Pixel::rgb(52, 116, 128),
            y_color: gotoo_pixel_engine::Pixel::rgb(73, 132, 103),
            control_color: gotoo_pixel_engine::Pixel::rgb(20, 43, 51),
            border_color: gotoo_pixel_engine::Pixel::rgb(248, 235, 198),
            label_color: gotoo_pixel_engine::Pixel::rgb(248, 235, 198),
        },
        visibility: mode.visibility(),
    }
}

pub fn build_touch_controls(
    mode: TouchMode,
    surface: (u32, u32),
) -> Result<TouchControls, TouchLayoutError> {
    TouchControls::new(
        touch_controls_config(mode, surface),
        gotoo_pixel_engine::Size {
            width: surface.0,
            height: surface.1,
        },
    )
}

/// Directional action under a *mouse* position inside a GPE resolved DPad.
/// Touch input is resolved by GPE TouchControls itself; this helper only gives
/// the mouse-only Virtual mode access to the same resolved hit rectangles.
pub fn dpad_action_at(
    movement: gotoo_pixel_engine::ui::ResolvedMovementControl,
    position: (i32, i32),
) -> Option<ActionId> {
    let gotoo_pixel_engine::ui::ResolvedMovementControl::DPad {
        actions,
        visual_rect,
        ..
    } = movement
    else {
        return None;
    };
    if !visual_rect.contains(position) {
        return None;
    }
    let center_x = visual_rect.x + visual_rect.width as i32 / 2;
    let center_y = visual_rect.y + visual_rect.height as i32 / 2;
    let dx = i64::from(position.0) - i64::from(center_x);
    let dy = i64::from(position.1) - i64::from(center_y);
    let neutral_x = i64::from(visual_rect.width / 6);
    let neutral_y = i64::from(visual_rect.height / 6);
    if dx.abs() <= neutral_x && dy.abs() <= neutral_y {
        return None;
    }
    if dx.abs() >= dy.abs() {
        Some(if dx < 0 { actions.left } else { actions.right })
    } else {
        Some(if dy < 0 { actions.up } else { actions.down })
    }
}

/// Action obtained by holding the mouse on a visible GPE touch control.
pub fn touch_control_action_at(touch: &TouchControls, position: (i32, i32)) -> Option<ActionId> {
    let resolved = touch.resolved();
    if let Some(movement) = resolved.movement
        && let Some(action) = dpad_action_at(movement, position)
    {
        return Some(action);
    }
    resolved
        .buttons
        .iter()
        .chain(resolved.navigation.iter())
        .find(|button| button.hit_rect.contains(position))
        .map(|button| button.action)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gotoo_pixel_engine::{Size, Viewport};

    #[test]
    fn framebuffer_positions_convert_across_hd_resolutions() {
        for (w, h, expected) in [
            (1280, 720, (960, 540)),
            (1920, 1080, (960, 540)),
            (2560, 1440, (960, 540)),
            (960, 540, (960, 540)),
        ] {
            assert_eq!(
                framebuffer_to_logical((w as i32 - 1, h as i32 - 1), (w, h)),
                Some((expected.0 - 1, expected.1 - 1))
            );
            assert_eq!(framebuffer_to_logical((0, 0), (w, h)), Some((0, 0)));
            assert_eq!(framebuffer_to_logical((w as i32, 0), (w, h)), None);
            assert_eq!(framebuffer_to_logical((0, h as i32), (w, h)), None);
        }
        assert_eq!(
            framebuffer_to_logical((960, 540), (1920, 1080)),
            Some((480, 270))
        );
        assert_eq!(
            framebuffer_to_logical((960, 540), (1280, 720)),
            Some((720, 405))
        );
        assert_eq!(
            framebuffer_to_logical((960, 540), (2560, 1440)),
            Some((360, 203))
        );
    }

    #[test]
    fn viewport_letterboxing_then_logical_conversion_matches_centre() {
        // A 4:3-ish window around a 16:9 framebuffer creates letterbox bands;
        // GPE rejects positions in the bands before our logical conversion.
        let viewport = Viewport::new(
            Size {
                width: 1000,
                height: 640,
            },
            Size {
                width: 1920,
                height: 1080,
            },
        );
        assert!(viewport.rect.y > 0);
        assert_eq!(viewport.map_surface_position(500.0, 0.0), None);
        assert_eq!(viewport.map_surface_position(500.0, 639.0), None);
        let center = viewport.map_surface_position(500.0, 320.0).unwrap();
        assert_eq!(
            framebuffer_to_logical(center, (1920, 1080)),
            Some((480, 270))
        );
        let left = viewport.map_surface_position(0.0, 320.0).unwrap();
        assert!(left.0 <= 1);
        assert_eq!(framebuffer_to_logical(left, (1920, 1080)).unwrap().0, 0);
        let right = viewport.map_surface_position(999.0, 320.0).unwrap();
        assert_eq!(framebuffer_to_logical(right, (1920, 1080)).unwrap().0, 959);
    }

    #[test]
    fn logical_and_framebuffer_round_trip() {
        for fb in [(1280, 720), (1920, 1080), (2560, 1440)] {
            for point in [(0, 0), (480, 270), (959, 539), (10, 452)] {
                let physical = logical_to_framebuffer(point, fb);
                assert_eq!(framebuffer_to_logical(physical, fb), Some(point));
            }
        }
    }

    #[test]
    fn touch_controls_are_large_above_hud_and_use_semantic_actions() {
        use gotoo_pixel_engine::ui::{ResolvedMovementControl, TouchControlId};

        let controls = build_touch_controls(TouchMode::Auto, (1920, 1080)).unwrap();
        assert!(!controls.is_visible());
        assert_eq!(
            controls.config().visibility,
            TouchVisibility::AfterFirstTouch
        );
        let resolved = controls.resolved();
        let movement = resolved.movement.expect("touch helm");
        assert!(movement.hit_rect().y + movement.hit_rect().height as i32 <= HUD_TOP * 2);
        assert!(movement.visual_rect().width >= 160);
        let ResolvedMovementControl::DPad { visual_rect, .. } = movement else {
            panic!("four-way helm expected");
        };
        assert_eq!(
            dpad_action_at(
                movement,
                (
                    visual_rect.x + 2,
                    visual_rect.y + visual_rect.height as i32 / 2
                )
            ),
            Some(TOUCH_LEFT)
        );
        assert_eq!(
            dpad_action_at(
                movement,
                (
                    visual_rect.x + visual_rect.width as i32 - 3,
                    visual_rect.y + visual_rect.height as i32 / 2
                )
            ),
            Some(TOUCH_RIGHT)
        );
        assert_eq!(
            dpad_action_at(
                movement,
                (
                    visual_rect.x + visual_rect.width as i32 / 2,
                    visual_rect.y + 2
                )
            ),
            Some(TOUCH_UP)
        );
        assert_eq!(
            dpad_action_at(
                movement,
                (
                    visual_rect.x + visual_rect.width as i32 / 2,
                    visual_rect.y + visual_rect.height as i32 - 3
                )
            ),
            Some(TOUCH_DOWN)
        );
        assert_eq!(
            dpad_action_at(
                movement,
                (
                    visual_rect.x + visual_rect.width as i32 / 2,
                    visual_rect.y + visual_rect.height as i32 / 2
                )
            ),
            None
        );
        let face_a = resolved.button(TouchControlId::FaceA).unwrap();
        assert_eq!(face_a.action, INTERACT);
        assert!(face_a.hit_rect.width >= 84);
        assert_eq!(
            touch_control_action_at(
                &controls,
                (
                    face_a.visual_rect.x + face_a.visual_rect.width as i32 / 2,
                    face_a.visual_rect.y + face_a.visual_rect.height as i32 / 2,
                )
            ),
            Some(INTERACT)
        );
        for button in &resolved.buttons {
            assert!(
                button.hit_rect.y + button.hit_rect.height as i32 <= HUD_TOP * 2,
                "touch button stays above the HUD"
            );
        }
        let visible = build_touch_controls(TouchMode::Visible, (1920, 1080)).unwrap();
        assert!(visible.is_visible());
        let hidden = build_touch_controls(TouchMode::Hidden, (1920, 1080)).unwrap();
        assert!(!hidden.is_visible());
        assert!(build_touch_controls(TouchMode::Auto, (1280, 720)).is_ok());
        assert!(build_touch_controls(TouchMode::Auto, (2560, 1440)).is_ok());
        assert_eq!(TouchMode::Auto.next(), TouchMode::Visible);
        assert_eq!(TouchMode::Visible.next(), TouchMode::Hidden);
        assert_eq!(TouchMode::Hidden.next(), TouchMode::Auto);
    }

    #[test]
    fn pointer_targets_match_geometry_and_single_gesture_activation() {
        let targets = [
            UiTarget::new(WORLD_MARKET, MARKET_BUTTON),
            UiTarget::new(WORLD_TAVERN, TAVERN_BUTTON),
            UiTarget::disabled(WORLD_CHART, CHART_BUTTON),
        ];
        let mut state = ResolvedState::default();
        let inside = (
            MARKET_BUTTON.x + MARKET_BUTTON.width as i32 / 2,
            MARKET_BUTTON.y + MARKET_BUTTON.height as i32 / 2,
        );
        assert!(in_rect(MARKET_BUTTON, inside));
        assert!(!in_rect(MARKET_BUTTON, (900, 10)));

        // Press captures, moving outside and releasing cancels.
        let press = update_pointer(
            &mut state,
            PointerSnapshot {
                position: Some(inside),
                down: true,
                ..PointerSnapshot::default()
            },
            &targets,
        );
        assert_eq!(press.hovered, Some(WORLD_MARKET));
        assert_eq!(press.active, Some(WORLD_MARKET));
        assert_eq!(press.activation, None);

        let outside = update_pointer(
            &mut state,
            PointerSnapshot {
                position: Some((900, 10)),
                up: true,
                ..PointerSnapshot::default()
            },
            &targets,
        );
        assert_eq!(outside.activation, None);
        assert_eq!(outside.hovered, None);

        // A complete press+release inside activates exactly once.
        let press = update_pointer(
            &mut state,
            PointerSnapshot {
                position: Some(inside),
                down: true,
                ..PointerSnapshot::default()
            },
            &targets,
        );
        assert_eq!(press.activation, None);
        let release = update_pointer(
            &mut state,
            PointerSnapshot {
                position: Some(inside),
                up: true,
                ..PointerSnapshot::default()
            },
            &targets,
        );
        assert_eq!(release.activation, Some(WORLD_MARKET));
        let idle = update_pointer(&mut state, PointerSnapshot::default(), &targets);
        assert_eq!(idle.activation, None);

        // Disabled target never hovers or activates.
        let chart = (
            CHART_BUTTON.x + CHART_BUTTON.width as i32 / 2,
            CHART_BUTTON.y + CHART_BUTTON.height as i32 / 2,
        );
        let disabled = update_pointer(
            &mut state,
            PointerSnapshot {
                position: Some(chart),
                down: true,
                ..PointerSnapshot::default()
            },
            &targets,
        );
        assert_eq!(disabled.hovered, None);
        let disabled_release = update_pointer(
            &mut state,
            PointerSnapshot {
                position: Some(chart),
                up: true,
                ..PointerSnapshot::default()
            },
            &targets,
        );
        assert_eq!(disabled_release.activation, None);

        // Cancellation clears capture without activation.
        let _ = update_pointer(
            &mut state,
            PointerSnapshot {
                position: Some(inside),
                down: true,
                ..PointerSnapshot::default()
            },
            &targets,
        );
        let cancelled = update_pointer(
            &mut state,
            PointerSnapshot {
                position: Some(inside),
                cancel: true,
                ..PointerSnapshot::default()
            },
            &targets,
        );
        assert_eq!(cancelled.activation, None);
        let after_cancel = update_pointer(
            &mut state,
            PointerSnapshot {
                position: Some(inside),
                up: true,
                ..PointerSnapshot::default()
            },
            &targets,
        );
        assert_eq!(after_cancel.activation, None);
    }
}
