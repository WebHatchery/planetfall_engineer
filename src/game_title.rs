//! Title, campaign, and verification-map entry screens.

use crate::{
    devices::DeviceId,
    game::{FrontendMode, Game},
    mission::MissionId,
    state::GameSession,
    ui,
    ui_action::UiAction,
};
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::draw_ui_text_ex;
use macroquad_toolkit::ui::{Pointer, VirtualUi};

const MENU_X: f32 = 418.0;
const MENU_WIDTH: f32 = 444.0;
const BUTTON_HEIGHT: f32 = 48.0;

impl Game {
    pub(crate) fn update_frontend(&mut self) {
        if self.frontend_mode != FrontendMode::Title && macroquad_toolkit::menu::take_escape() {
            self.frontend_mode = FrontendMode::Title;
            return;
        }
        let choice = keyboard_choice(self.frontend_mode);
        let choice = choice.or_else(|| mouse_choice(self.frontend_mode));
        let Some(choice) = choice else { return };

        match (self.frontend_mode, choice) {
            (FrontendMode::Title, 0) => {
                self.dispatch_action(UiAction::StartNewCampaign);
            }
            (FrontendMode::Title, 1) => {
                self.dispatch_action(UiAction::OpenCampaignSelect);
            }
            (FrontendMode::Title, 2) => {
                self.dispatch_action(UiAction::OpenVerificationSelect);
            }
            (FrontendMode::Title, 3) => macroquad_toolkit::menu::open_settings(),
            (FrontendMode::Title, 4) => macroquad_toolkit::menu::quit_game(),
            (FrontendMode::CampaignSelect, 0..=2) => {
                let id = MissionId::ALL[choice];
                self.dispatch_action(UiAction::SelectMission(id));
            }
            (FrontendMode::VerificationSelect, 0) => {
                self.verification_returns_to_menu = true;
                self.toggle_lab_mode();
            }
            (FrontendMode::VerificationSelect, 1..=10) => {
                self.verification_returns_to_menu = true;
                self.enter_showcase(DeviceId::ALL[choice - 1]);
            }
            _ => {}
        }
    }

    pub(crate) fn draw_frontend(&self) {
        draw_rectangle(
            0.0,
            0.0,
            ui::LOGICAL_WIDTH,
            ui::LOGICAL_HEIGHT,
            Color::new(0.025, 0.04, 0.07, 1.0),
        );
        for ring in [0.0, 1.0, 2.0] {
            draw_circle_lines(
                640.0,
                340.0,
                150.0 + ring * 62.0,
                1.0,
                Color::new(0.14, 0.29, 0.35, 0.35 - ring * 0.08),
            );
        }
        draw_ui_text_ex(
            "PLANETFALL",
            386.0,
            120.0,
            TextStyle::new(54.0, Color::new(0.94, 0.84, 0.48, 1.0)).params(),
        );
        draw_ui_text_ex(
            "ENGINEER",
            507.0,
            178.0,
            TextStyle::new(54.0, Color::new(0.66, 0.84, 0.88, 1.0)).params(),
        );
        draw_ui_text_ex(
            "A deterministic planetary-restoration field manual",
            410.0,
            210.0,
            TextStyle::new(16.0, Color::new(0.55, 0.66, 0.73, 1.0)).params(),
        );

        match self.frontend_mode {
            FrontendMode::Title => self.draw_title_menu(),
            FrontendMode::CampaignSelect => self.draw_campaign_menu(),
            FrontendMode::VerificationSelect => self.draw_verification_menu(),
            FrontendMode::Playing => unreachable!(),
        }
    }

    fn draw_title_menu(&self) {
        draw_ui_text_ex(
            "FIELD COMMAND",
            553.0,
            278.0,
            TextStyle::new(16.0, Color::new(0.8, 0.68, 0.4, 1.0)).params(),
        );
        draw_menu_button(0, "NEW CAMPAIGN", "Begin at L01: First Flow", true);
        draw_menu_button(
            1,
            "CAMPAIGN BOARD",
            "Choose an unlocked restoration stage",
            true,
        );
        draw_menu_button(
            2,
            "VERIFICATION GROUNDS",
            "Test every fluid and device",
            true,
        );
        draw_menu_button(3, "SETTINGS", "Volume and display", true);
        draw_menu_button(4, "EXIT GAME", "Close the field manual", true);
        draw_ui_text_ex(
            "Tap an option to begin",
            320.0,
            640.0,
            TextStyle::new(14.0, Color::new(0.54, 0.63, 0.68, 1.0)).params(),
        );
    }

    fn draw_campaign_menu(&self) {
        draw_ui_text_ex(
            "CAMPAIGN BOARD",
            520.0,
            260.0,
            TextStyle::new(24.0, Color::new(0.9, 0.8, 0.48, 1.0)).params(),
        );
        for (index, id) in MissionId::ALL.into_iter().enumerate() {
            let unlocked = self.session.campaign.unlocked[id.sequence() - 1];
            let detail = if unlocked {
                "Ready for deployment"
            } else {
                "Locked — complete the preceding stage"
            };
            draw_menu_button(
                index,
                &format!(
                    "L0{} — {}",
                    id.sequence(),
                    self.data
                        .content
                        .mission(id.content_id())
                        .map_or(id.content_id(), |mission| mission.title.as_str())
                ),
                detail,
                unlocked,
            );
        }
        draw_ui_text_ex(
            "Tap an unlocked stage to deploy it.",
            296.0,
            520.0,
            TextStyle::new(14.0, Color::new(0.54, 0.63, 0.68, 1.0)).params(),
        );
    }

    fn draw_verification_menu(&self) {
        draw_ui_text_ex(
            "VERIFICATION GROUNDS",
            492.0,
            252.0,
            TextStyle::new(24.0, Color::new(0.9, 0.8, 0.48, 1.0)).params(),
        );
        draw_menu_button(
            0,
            "ALL-FLUID LABORATORY",
            "Observe water, lava, steam, and toxic slurry",
            true,
        );
        for (index, device) in DeviceId::ALL.into_iter().enumerate() {
            let column = index % 2;
            let row = index / 2;
            let x = 300.0 + column as f32 * 344.0;
            let y = 366.0 + row as f32 * 48.0;
            draw_button_at(
                x,
                y,
                320.0,
                42.0,
                &format!("{} TEST BAY", device.name().to_uppercase()),
                "Launch",
                true,
            );
        }
        draw_ui_text_ex(
            "Tap a verification option to open it.",
            282.0,
            652.0,
            TextStyle::new(14.0, Color::new(0.54, 0.63, 0.68, 1.0)).params(),
        );
    }

    pub(crate) fn start_new_campaign(&mut self) {
        self.session = GameSession::new(&self.data.config);
        self.checkpoint_session = None;
        self.saved_campaign_session = None;
        self.verification_mode = None;
        self.verification_returns_to_menu = false;
        self.load_mission(MissionId::L01FirstFlow, "new campaign deployment");
    }
}

fn draw_menu_button(index: usize, title: &str, detail: &str, enabled: bool) {
    draw_button_at(
        MENU_X,
        300.0 + index as f32 * 62.0,
        MENU_WIDTH,
        BUTTON_HEIGHT,
        title,
        detail,
        enabled,
    );
}

fn draw_button_at(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    title: &str,
    detail: &str,
    enabled: bool,
) {
    let fill = if enabled {
        Color::new(0.08, 0.15, 0.21, 0.96)
    } else {
        Color::new(0.08, 0.09, 0.11, 0.96)
    };
    let border = if enabled {
        Color::new(0.31, 0.58, 0.64, 0.95)
    } else {
        Color::new(0.25, 0.28, 0.31, 0.9)
    };
    draw_rectangle(x, y, width, height, fill);
    draw_rectangle_lines(x, y, width, height, 1.0, border);
    let title_color = if enabled {
        Color::new(0.84, 0.9, 0.88, 1.0)
    } else {
        Color::new(0.48, 0.5, 0.5, 1.0)
    };
    draw_ui_text_ex(
        title,
        x + 14.0,
        y + 21.0,
        TextStyle::new(16.0, title_color).params(),
    );
    draw_ui_text_ex(
        detail,
        x + 14.0,
        y + 39.0,
        TextStyle::new(11.0, Color::new(0.54, 0.63, 0.68, 1.0)).params(),
    );
}

fn keyboard_choice(mode: FrontendMode) -> Option<usize> {
    match mode {
        FrontendMode::Title => {
            if is_key_pressed(KeyCode::Enter) {
                Some(0)
            } else if is_key_pressed(KeyCode::C) {
                Some(1)
            } else if is_key_pressed(KeyCode::V) {
                Some(2)
            } else {
                None
            }
        }
        FrontendMode::CampaignSelect => {
            if is_key_pressed(KeyCode::Key1) {
                Some(0)
            } else if is_key_pressed(KeyCode::Key2) {
                Some(1)
            } else if is_key_pressed(KeyCode::Key3) {
                Some(2)
            } else {
                None
            }
        }
        FrontendMode::VerificationSelect => {
            if is_key_pressed(KeyCode::Key1) {
                Some(0)
            } else if is_key_pressed(KeyCode::Key2) {
                Some(1)
            } else if is_key_pressed(KeyCode::Key3) {
                Some(2)
            } else if is_key_pressed(KeyCode::Key4) {
                Some(3)
            } else if is_key_pressed(KeyCode::Key5) {
                Some(4)
            } else if is_key_pressed(KeyCode::Key6) {
                Some(5)
            } else if is_key_pressed(KeyCode::Key7) {
                Some(6)
            } else if is_key_pressed(KeyCode::Key8) {
                Some(7)
            } else if is_key_pressed(KeyCode::Key9) {
                Some(8)
            } else if is_key_pressed(KeyCode::Key0) {
                Some(9)
            } else if is_key_pressed(KeyCode::Minus) {
                Some(10)
            } else {
                None
            }
        }
        FrontendMode::Playing => None,
    }
}

fn mouse_choice(mode: FrontendMode) -> Option<usize> {
    let pointer = Pointer::read(|point| {
        VirtualUi::new(ui::LOGICAL_WIDTH, ui::LOGICAL_HEIGHT).screen_to_ui(point)
    });
    if !pointer.released {
        return None;
    }
    frontend_mouse_choice_at(mode, pointer.position.x, pointer.position.y)
}

pub fn frontend_mouse_choice_at(mode: FrontendMode, x: f32, y: f32) -> Option<usize> {
    match mode {
        FrontendMode::Title | FrontendMode::CampaignSelect => {
            let rows = if mode == FrontendMode::Title { 5 } else { 3 };
            (MENU_X..=MENU_X + MENU_WIDTH)
                .contains(&x)
                .then_some(((y - 300.0) / 62.0) as usize)
                .filter(|choice| {
                    *choice < rows && (300.0..=300.0 + rows as f32 * 62.0).contains(&y)
                })
        }
        FrontendMode::VerificationSelect => {
            if (MENU_X..=MENU_X + MENU_WIDTH).contains(&x) && (300.0..=348.0).contains(&y) {
                return Some(0);
            }
            if !(300.0..=964.0).contains(&x) || !(366.0..=608.0).contains(&y) {
                return None;
            }
            let column = usize::from(x >= 644.0);
            let row = ((y - 366.0) / 48.0) as usize;
            let choice = row * 2 + column + 1;
            (choice <= 10).then_some(choice)
        }
        FrontendMode::Playing => None,
    }
}
