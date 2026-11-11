use ratatui::style::Color;
use ratatui::symbols::border;

use crate::model::AqiCategory;

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub bg: Color,
    pub surface: Color,
    pub border: Color,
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
    /// GitHub's dark palette: layered blue-grey surfaces, quiet borders, and
    /// the primer blue as the single accent. The theme is deliberately fixed
    /// around the clock so the dashboard reads as a tool, not a mood ring.
    pub const fn github_dark() -> Self {
        Self {
            bg: Color::Rgb(13, 17, 23),
            surface: Color::Rgb(22, 27, 34),
            border: Color::Rgb(48, 54, 61),
            accent: Color::Rgb(88, 166, 255),
            secondary: Color::Rgb(57, 197, 207),
            temp: Color::Rgb(227, 179, 65),
            hot: Color::Rgb(219, 109, 40),
            text: Color::Rgb(201, 209, 217),
            dim: Color::Rgb(139, 148, 158),
            good: Color::Rgb(63, 185, 80),
            moderate: Color::Rgb(210, 153, 34),
            sensitive: Color::Rgb(219, 109, 40),
            unhealthy: Color::Rgb(248, 81, 73),
            very_unhealthy: Color::Rgb(188, 140, 255),
            hazardous: Color::Rgb(182, 35, 36),
            panel: Color::Rgb(125, 133, 144),
        }
    }

    /// Kept for call sites that used to vary the accent by time of day. The
    /// hour is ignored now; the fixed palette keeps every screen consistent.
    pub fn for_hour(_hour: u32) -> Self {
        Self::github_dark()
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
