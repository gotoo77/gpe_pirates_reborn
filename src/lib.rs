pub mod app;
pub mod contract;
pub mod controls;
pub mod display;
pub mod draw;
pub mod economy;
pub mod interface;
pub mod menu;
pub mod navigation;
pub mod preferences;
pub mod sound;
pub mod tavern;
pub mod traffic;
pub mod typography;
use gotoo_pixel_engine::{EngineConfig, EngineError, Frame, Game, GameResult, run};

impl Game for app::App {
    fn update(&mut self, frame: &mut Frame<'_>) -> GameResult {
        self.sync_storage(frame.storage);
        let host_size = (frame.framebuffer.width(), frame.framebuffer.height());
        let controls = self.read_controls_for_size(frame.input, host_size);
        self.step(frame.delta_time, controls);
        self.sync_audio(frame.audio);
        self.render(frame.framebuffer);
        if self.take_quit_request() {
            GameResult::Exit
        } else {
            GameResult::Continue
        }
    }
}

pub fn start() -> Result<(), EngineError> {
    let (width, height) = launch_size();
    run(
        EngineConfig {
            title: "Pirates Reborn - Premier voyage".into(),
            framebuffer_width: width,
            framebuffer_height: height,
            window_width: width,
            window_height: height,
        },
        app::App::with_main_menu(),
    )
}

/// Host framebuffer chosen at launch. The in-game "Affichage" page selects
/// the logical render resolution; `PIRATES_RESOLUTION` selects the native host size.
fn launch_size() -> (u32, u32) {
    match std::env::var("PIRATES_RESOLUTION").ok().as_deref() {
        Some("720p") => (1280, 720),
        Some("1440p") => (2560, 1440),
        _ => (1920, 1080),
    }
}
