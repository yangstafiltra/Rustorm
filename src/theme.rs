use ratatui::style::Color;
use ratatui::symbols::border;

use crate::model::AqiCategory;

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub accent: Color,
    pub secondary: Color,
    pub temp: Color,
    pub hot: Color,
    pub text: Color,
    pub dim: Color,
    pub good: Color,
    pub moderate: Color,
    pub sensitive: Color,
    pub unhealthy: Color,
    pub very_unhealthy: Color,
    pub hazardous: Color,
    pub panel: Color,
}

impl Palette {
    pub fn for_hour(hour: u32) -> Self {
        let (accent, secondary) = match hour {
            5..=7 => (Color::Rgb(253, 164, 175), Color::Rgb(251, 191, 36)),
            8..=17 => (Color::Rgb(103, 232, 249), Color::Rgb(56, 189, 248)),
            18..=20 => (Color::Rgb(251, 146, 60), Color::Rgb(253, 186, 116)),
            _ => (Color::Rgb(129, 140, 248), Color::Rgb(56, 189, 248)),
        };
        Self {
            accent,
            secondary,
            temp: Color::Rgb(251, 191, 36),
            hot: Color::Rgb(251, 146, 60),
            text: Color::Rgb(226, 232, 240),
            dim: Color::Rgb(100, 116, 139),
            good: Color::Rgb(74, 222, 128),
            moderate: Color::Rgb(250, 204, 21),
            sensitive: Color::Rgb(251, 146, 60),
            unhealthy: Color::Rgb(248, 113, 113),
            very_unhealthy: Color::Rgb(192, 132, 252),
            hazardous: Color::Rgb(127, 29, 29),
            panel: Color::Rgb(148, 163, 184),
        }
    }

    pub fn aqi(self, cat: AqiCategory) -> Color {
        match cat {
            AqiCategory::Good => self.good,
            AqiCategory::Moderate => self.moderate,
            AqiCategory::Sensitive => self.sensitive,
            AqiCategory::Unhealthy => self.unhealthy,
            AqiCategory::VeryUnhealthy => self.very_unhealthy,
            AqiCategory::Hazardous => self.hazardous,
            AqiCategory::Unknown => self.dim,
        }
    }
}

pub fn border_set(ascii: bool) -> border::Set {
    if ascii {
        border::Set {
            top_left: "+",
            top_right: "+",
            bottom_left: "+",
            bottom_right: "+",
            vertical_left: "|",
            vertical_right: "|",
            horizontal_top: "-",
            horizontal_bottom: "-",
        }
    } else {
        border::Set {
            top_left: "┌",
            top_right: "┐",
            bottom_left: "└",
            bottom_right: "┘",
            vertical_left: "│",
            vertical_right: "│",
            horizontal_top: "─",
            horizontal_bottom: "─",
        }
    }
}

pub fn header_border_set(ascii: bool) -> border::Set {
    if ascii {
        border_set(true)
    } else {
        border::Set {
            top_left: "╔",
            top_right: "╗",
            bottom_left: "╚",
            bottom_right: "╝",
            vertical_left: "║",
            vertical_right: "║",
            horizontal_top: "═",
            horizontal_bottom: "═",
        }
    }
}
