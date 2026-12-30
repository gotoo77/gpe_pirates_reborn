pub mod app;
pub mod controls;
pub mod draw;
pub mod economy;
pub mod menu;
pub mod navigation;
pub mod preferences;
pub mod sound;
pub mod typography;
use gotoo_pixel_engine::{EngineConfig, EngineError, Frame, Game, GameResult, run};
use navigation::{HEIGHT, WIDTH};

impl Game for app::App {
    fn update(&mut self, frame: &mut Frame<'_>) -> GameResult {
        self.sync_storage(frame.storage);
        let controls = self.read_controls(frame.input);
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
    run(
        EngineConfig {
            title: "Pirates Reborn - Premier voyage".into(),
            framebuffer_width: WIDTH,
            framebuffer_height: HEIGHT,
            window_width: WIDTH * 3 / 2,
            window_height: HEIGHT * 3 / 2,
        },
        app::App::with_main_menu(),
    )
}
