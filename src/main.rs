//! Planetfall Engineer prototype wired to macroquad-toolkit.

use macroquad::prelude::*;
use macroquad_toolkit::capture;
use macroquad_toolkit::menu::{self, PauseAction};
use macroquad_toolkit::settings::SettingsFeatures;
use planetfall_engineer::game::Game;

fn window_conf() -> Conf {
    capture::capture_window_conf("PLANETFALL_ENGINEER", "Planetfall Engineer", 1920, 1080)
}

#[macroquad::main(window_conf)]
async fn main() {
    menu::install(
        "planetfall_engineer",
        SettingsFeatures {
            fullscreen: true,
            ..Default::default()
        },
    );
    if capture::capture_requested("PLANETFALL_ENGINEER") {
        set_fullscreen(false);
    }
    menu::set_pause_actions(&[
        PauseAction {
            id: "save",
            label: "Save Checkpoint",
        },
        PauseAction {
            id: "load",
            label: "Load Checkpoint",
        },
        PauseAction {
            id: "reset",
            label: "Reset Mission",
        },
    ]);
    let mut game = Game::new().await;

    // Screenshot harness: when PLANETFALL_ENGINEER_CAPTURE_PATH is set, render
    // deterministic frames, write a PNG, and exit. This is a minimal starter
    // prototype with a single boot state, so the capture photographs
    // whatever the boot flow lands on.
    if let Some(configs) = capture::CaptureConfig::all_from_env("PLANETFALL_ENGINEER") {
        for config in configs {
            game.begin_capture_scene(&config.scene);
            capture::run_capture_once(&config, |dt| frame(&mut game, dt)).await;
        }
        return;
    }

    let mut analytics = macroquad_toolkit::analytics::GameAnalytics::start(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/analytics.json")),
        env!("CARGO_PKG_VERSION"),
        true,
        option_env!("WEBHATCHERY_ANALYTICS_SOURCE"),
    )
    .await;

    loop {
        frame(&mut game, get_frame_time().min(0.1));
        analytics.update(game.analytics_playing() && !menu::is_open());
        next_frame().await;
    }
}

/// One frame of the game under the shared menu.
fn frame(game: &mut Game, dt: f32) {
    menu::set_in_game(game.in_game());
    if menu::begin_frame() {
        game.update(dt);
        game.draw();
        menu::end_frame();
    }
    while let Some(event) = menu::take_event() {
        game.handle_menu(event);
    }
}
