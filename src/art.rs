use crate::astro::MoonInfo;
use crate::model::{Condition, Units};

pub fn logo(ascii: bool) -> [&'static str; 2] {
    if ascii {
        ["  R U S T O R M  ", "  =============  "]
    } else {
        [
            "  █▀█ █░█ █▀ ▀█▀ █▀█ █▀█ █▀▄▀█",
            "  █▀▄ █▄█ ▄█ ░█░ █▄█ █▀▄ █░▀░█",
        ]
    }
}

fn raw_icon(cond: Condition, day: bool) -> &'static [&'static str] {
    match cond {
        Condition::Clear if day => &["    \\   /", "     .-.", "  --(   )--", "     `-'"],
        Condition::Clear => &["     .--.", "    /    \\", "    \\    /", "     `--'"],
        Condition::Partly if day => &["    \\  /", "   .-. .--.", "    (  (    )", "     `--`--'"],
        Condition::Partly => &["   .--.  .--.", "  /   \\(    )", "  \\   /`--'", "   `-'"],
        Condition::Overcast => &["      .--.", "   .-(    ).", " (___(____)__)", ""],
        Condition::Fog => &["   _ _ _ _ _", "    _ _ _ _", "   _ _ _ _ _", ""],
        Condition::Drizzle => &[
            "      .--.",
            "   .-(    ).",
            " (___(____)__)",
            "    . . . .",
        ],
        Condition::Rain | Condition::Showers => &[
            "      .--.",
            "   .-(    ).",
            " (___(____)__)",
            "   ' ' ' ' '",
        ],
        Condition::FreezingRain => &[
            "      .--.",
            "   .-(    ).",
            " (___(____)__)",
            "   * . * . *",
        ],
        Condition::Snow => &[
            "      .--.",
            "   .-(    ).",
            " (___(____)__)",
            "   *  *  *  *",
        ],
        Condition::Thunder => &["      .--.", "   .-(    ).", " (___(____)__)", "     /_/"],
        Condition::Unknown => &["    ?   ?", "      ?", "    ?   ?", ""],
    }
}

fn pad_block(rows: &[String]) -> Vec<String> {
    let width = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0);
    pad_block_to(rows, width)
}

fn pad_block_to(rows: &[String], width: usize) -> Vec<String> {
    rows.iter()
        .map(|row| {
            let mut line: String = row.chars().take(width).collect();
            let used = line.chars().count();
            line.push_str(&" ".repeat(width.saturating_sub(used)));
            line
        })
        .collect()
}

/// A one-line ASCII sky tag for tables. The multi-line icons are great in the
/// forecast cards, but a table row only has one line, so each condition gets a
/// compact three-cell signature that reads at a glance.
pub fn condition_tag(cond: Condition, is_day: bool) -> &'static str {
    match cond {
        // A sun by day, a star by night; the other tags read the same either
        // way because cloud and precipitation do not care about the clock.
        Condition::Clear if is_day => "\\O/",
        Condition::Clear => " * ",
        Condition::Partly => "(c)",
        Condition::Overcast => "###",
        Condition::Fog => "===",
        Condition::Drizzle => ".,.",
        Condition::Rain => "///",
        Condition::FreezingRain => "/*/",
        Condition::Snow => "***",
        Condition::Showers => "// ",
        Condition::Thunder => "/!\\",
        Condition::Unknown => " ? ",
    }
}

pub fn condition_icon(cond: Condition, is_day: bool, ascii: bool) -> Vec<String> {
    let day = is_day || ascii;
    let rows: Vec<String> = raw_icon(cond, day).iter().map(|s| s.to_string()).collect();
    pad_block(&rows)
}

/// The same icon with a small looping motion: rays twinkle, precipitation
/// drifts. The block width is preserved so the art stays centred.
pub fn condition_icon_anim(
    cond: Condition,
    is_day: bool,
    ascii: bool,
    frame: usize,
) -> Vec<String> {
    let day = is_day || ascii;
    let raw = raw_icon(cond, day);
    let width = raw.iter().map(|s| s.chars().count()).max().unwrap_or(0);
    let mut rows: Vec<String> = raw.iter().map(|s| s.to_string()).collect();
    // Clear and cloud icons get a four-phase breathing loop; precipitation
    // keeps a two-phase drift so it still moves on every other frame.
    let f = frame % 2;
    let phase = frame % 4;
    match cond {
        Condition::Clear if day => {
            // The rays rotate rather than blinking between two states, which
            // reads as a slow shimmer instead of a strobe.
            rows[0] = match phase {
                0 => "    \\   /",
                1 => "     \\ /",
                2 => "    /   \\",
                _ => "     / \\",
            }
            .into();
        }
        Condition::Partly if day => {
            // Twinkle the sun rays peeking over the cloud.
            if f == 1 {
                rows[0] = "    /  \\".into();
            }
        }
        Condition::Clear => {
            // A single star drifts beside the night moon, then disappears.
            rows[0] = match phase {
                0 => "     .--.",
                1 => " *   .--.",
                2 => "     .--.",
                _ => "  *  .--.",
            }
            .into();
        }
        Condition::Partly => {
            // Nudge the upper cloud so the night icon also breathes.
            if f == 1 {
                rows[0] = "  .--.  .--.".into();
            }
        }
        Condition::Overcast => {
            // Drift the cloud cap left and right; the base stays put so the
            // icon reads as weather rather than a sliding block.
            rows[0] = match phase {
                0 => "      .--.",
                1 => "     .--.",
                2 => "      .--.",
                _ => "       .--.",
            }
            .into();
        }
        Condition::Rain | Condition::Showers => {
            if let Some(row) = rows.last_mut() {
                *row = if f == 0 {
                    "   ' ' ' ' '".into()
                } else {
                    "    ' ' ' ' '".into()
                };
            }
        }
        Condition::Drizzle => {
            if let Some(row) = rows.last_mut() {
                *row = if f == 0 {
                    "    . . . .".into()
                } else {
                    "     . . . .".into()
                };
            }
        }
        Condition::FreezingRain => {
            if let Some(row) = rows.last_mut() {
                *row = if f == 0 {
                    "   * . * . *".into()
                } else {
                    "    * . * . *".into()
                };
            }
        }
        Condition::Snow => {
            if let Some(row) = rows.last_mut() {
                *row = if f == 0 {
                    "   *  *  *  *".into()
                } else {
                    "    *  *  *  *".into()
                };
            }
        }
        Condition::Fog => {
            // The rows drift in opposite directions, like layered mist.
            match phase {
                1 => {
                    rows[0] = "  _ _ _ _ _".into();
                    rows[1] = "   _ _ _ _".into();
                    rows[2] = "  _ _ _ _ _".into();
                }
                3 => {
                    rows[1] = "     _ _ _ _".into();
                }
                _ => {}
            }
        }
        Condition::Thunder => {
            if let Some(row) = rows.last_mut() {
                *row = if f == 0 {
                    "     /_/".into()
                } else {
                    "      /_/".into()
                };
            }
        }
        _ => {}
    }
    // Keep the static block width so the icon never jitters when it animates.
    pad_block_to(&rows, width)
}

pub fn compass(deg: f32, ascii: bool, sweep: f32, compact: bool) -> Vec<String> {
    let height = if compact { 5 } else { 7 };
    let mut grid: Vec<Vec<char>> = (0..height).map(|_| vec![' '; 19]).collect();
    let bar = if ascii { '-' } else { '─' };
    let pipe = if ascii { '|' } else { '│' };
    let slash = if ascii { '/' } else { '╱' };
    let back = if ascii { '\\' } else { '╲' };
    let mid = if compact { 2 } else { 3 };
    let low = if compact { 3 } else { 5 };
    let bottom = if compact { 4 } else { 6 };
    put(&mut grid, 0, 6, ".- N -.");
    put(&mut grid, 1, 3, "NW");
    put(&mut grid, 1, 9, &pipe.to_string());
    put(&mut grid, 1, 14, "NE");
    put(&mut grid, mid, 2, "W");
    put(&mut grid, mid, 16, "E");
    put(&mut grid, low, 3, "SW");
    put(&mut grid, low, 9, &pipe.to_string());
    put(&mut grid, low, 14, "SE");
    put(&mut grid, bottom, 6, "'- S -'");
    for col in 4..=8 {
        put(&mut grid, mid, col, &bar.to_string());
    }
    for col in 10..=14 {
        put(&mut grid, mid, col, &bar.to_string());
    }
    put(&mut grid, mid, 9, if ascii { "+" } else { "●" });
    if !compact {
        put(&mut grid, 2, 7, &back.to_string());
        put(&mut grid, 2, 9, &pipe.to_string());
        put(&mut grid, 2, 11, &slash.to_string());
        put(&mut grid, 4, 7, &slash.to_string());
        put(&mut grid, 4, 9, &pipe.to_string());
        put(&mut grid, 4, 11, &back.to_string());
    }

    // The dial sweeps clockwise from north and settles on the wind's
    // destination, so the first seconds after launch feel like calibration.
    let target = compass_slot(deg);
    let idx = if sweep >= 1.0 {
        target
    } else {
        ((sweep.clamp(0.0, 1.0) * (8 + target) as f32).floor() as usize) % 8
    };
    // Leave a dotted wake behind the moving needle while the dial calibrates.
    // Empty cells only, so cardinal labels and spokes stay readable.
    if sweep < 1.0 {
        let slots: [(usize, usize); 8] = if compact {
            [
                (1, 9),
                (1, 11),
                (2, 14),
                (3, 11),
                (3, 9),
                (3, 7),
                (2, 4),
                (1, 7),
            ]
        } else {
            [
                (1, 9),
                (1, 11),
                (3, 14),
                (5, 11),
                (5, 9),
                (5, 7),
                (3, 4),
                (1, 7),
            ]
        };
        let dot = if ascii { "." } else { "·" };
        for &(r, c) in slots.iter().take(idx + 1) {
            if grid[r][c] == ' ' {
                put(&mut grid, r, c, dot);
            }
        }
    }
    let arrow = if ascii {
        ['^', '^', '>', 'v', 'v', 'v', '<', '^'][idx]
    } else {
        ['↑', '↗', '→', '↘', '↓', '↙', '←', '↖'][idx]
    };
    if compact {
        // Five rows keep every compass point while leaving room for the
        // readings below the dial. Diagonals sit beside their labels.
        match idx {
            0 => put(&mut grid, 1, 9, &arrow.to_string()),
            1 => put(&mut grid, 1, 11, &arrow.to_string()),
            2 => {
                put(&mut grid, 2, 14, &arrow.to_string());
                for col in 10..=13 {
                    put(&mut grid, 2, col, &bar.to_string());
                }
            }
            3 => put(&mut grid, 3, 11, &arrow.to_string()),
            4 => put(&mut grid, 3, 9, &arrow.to_string()),
            5 => put(&mut grid, 3, 7, &arrow.to_string()),
            6 => {
                put(&mut grid, 2, 4, &arrow.to_string());
                for col in 5..=8 {
                    put(&mut grid, 2, col, &bar.to_string());
                }
            }
            _ => put(&mut grid, 1, 7, &arrow.to_string()),
        }
    } else {
        match idx {
            0 => {
                put(&mut grid, 1, 9, &arrow.to_string());
                put(&mut grid, 2, 9, &pipe.to_string());
            }
            1 => {
                put(&mut grid, 1, 11, &arrow.to_string());
                put(&mut grid, 2, 10, &slash.to_string());
            }
            2 => {
                put(&mut grid, 3, 14, &arrow.to_string());
                for col in 10..=13 {
                    put(&mut grid, 3, col, &bar.to_string());
                }
            }
            3 => {
                put(&mut grid, 5, 11, &arrow.to_string());
                put(&mut grid, 4, 10, &back.to_string());
            }
            4 => {
                put(&mut grid, 5, 9, &arrow.to_string());
                put(&mut grid, 4, 9, &pipe.to_string());
            }
            5 => {
                put(&mut grid, 5, 7, &arrow.to_string());
                put(&mut grid, 4, 8, &slash.to_string());
            }
            6 => {
                put(&mut grid, 3, 4, &arrow.to_string());
                for col in 5..=8 {
                    put(&mut grid, 3, col, &bar.to_string());
                }
            }
            _ => {
                put(&mut grid, 1, 7, &arrow.to_string());
                put(&mut grid, 2, 8, &back.to_string());
            }
        }
    }
    grid.iter().map(|r| r.iter().collect()).collect()
}

/// Braille dot bit for each sub-cell, indexed row-then-column.
const BRAILLE_BITS: [[u8; 2]; 4] = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];

/// A braille compass rose for the wind-direction page. The sensor is drawn at
/// a 2×4 dot grid per cell, so a circle stays circular in a terminal cell.
/// `sweep` animates the needle clockwise from north on first display, leaving
/// a dotted calibration arc behind it.
pub fn compass_rose(deg: f32, width: usize, height: usize, sweep: f32, ascii: bool) -> Vec<String> {
    if ascii {
        return compass(deg, true, sweep, false);
    }
    let width = width.max(15);
    let height = height.max(7);
    let dw = width * 2;
    let dh = height * 4;
    let cx = (dw as f32 - 1.0) / 2.0;
    let cy = (dh as f32 - 1.0) / 2.0;
    let radius = ((dw as f32).min(dh as f32) / 2.0 - 5.0).max(4.0);
    let mut dots = vec![vec![false; dw]; dh];
    let point = |angle: f32, r: f32| (cx + angle.sin() * radius * r, cy - angle.cos() * radius * r);

    // Rim, then sixteen ticks. The cardinal ticks reach further in so the
    // dial still reads as a compass when the labels are cropped.
    for step in 0..1440 {
        let angle = step as f32 / 1440.0 * std::f32::consts::TAU;
        let (x, y) = point(angle, 1.0);
        dot_plot(&mut dots, x, y);
    }
    for tick in 0..16 {
        let angle = tick as f32 / 16.0 * std::f32::consts::TAU;
        let inner = if tick % 4 == 0 { 0.72 } else { 0.82 };
        let (x1, y1) = point(angle, inner);
        let (x2, y2) = point(angle, 0.95);
        dot_line(&mut dots, x1, y1, x2, y2);
    }

    let target = deg.rem_euclid(360.0);
    let shown = if sweep >= 1.0 {
        target
    } else {
        (sweep.clamp(0.0, 1.0) * (360.0 + target)) % 360.0
    };
    let theta = shown.to_radians();
    let (tip_x, tip_y) = point(theta, 0.78);
    dot_line(&mut dots, cx, cy, tip_x, tip_y);
    for side in [-0.38_f32, 0.38] {
        let barb = theta + std::f32::consts::PI + side;
        dot_line(
            &mut dots,
            tip_x,
            tip_y,
            tip_x + barb.sin() * radius * 0.20,
            tip_y - barb.cos() * radius * 0.20,
        );
    }
    let (tail_x, tail_y) = point(theta + std::f32::consts::PI, 0.20);
    dot_line(&mut dots, cx, cy, tail_x, tail_y);
    for dx in [-0.5_f32, 0.5] {
        for dy in [-0.5_f32, 0.5] {
            dot_plot(&mut dots, cx + dx, cy + dy);
        }
    }
    if sweep < 1.0 {
        let limit = shown.max(1.0);
        let mut angle = 0.0;
        while angle < limit {
            let (x, y) = point(angle.to_radians(), 0.50);
            dot_plot(&mut dots, x, y);
            angle += 7.0;
        }
    }

    let mut rows: Vec<Vec<char>> = Vec::with_capacity(height);
    for row in 0..height {
        let mut line = Vec::with_capacity(width);
        for col in 0..width {
            let mut bits = 0u8;
            for (r, row_bits) in BRAILLE_BITS.iter().enumerate() {
                for (c, bit) in row_bits.iter().enumerate() {
                    if dots[row * 4 + r][col * 2 + c] {
                        bits |= *bit;
                    }
                }
            }
            line.push(char::from_u32(0x2800 + bits as u32).unwrap_or(' '));
        }
        rows.push(line);
    }
    let mid = height / 2;
    put_text(&mut rows, 0, width / 2, "N");
    put_text(&mut rows, height - 1, width / 2, "S");
    put_text(&mut rows, mid, 0, "W");
    put_text(&mut rows, mid, width.saturating_sub(1), "E");
    rows.into_iter()
        .map(|row| row.into_iter().collect())
        .collect()
}

fn dot_plot(dots: &mut [Vec<bool>], x: f32, y: f32) {
    let xi = x.round() as isize;
    let yi = y.round() as isize;
    if xi >= 0
        && (xi as usize) < dots.first().map_or(0, Vec::len)
        && yi >= 0
        && (yi as usize) < dots.len()
    {
        dots[yi as usize][xi as usize] = true;
    }
}

fn dot_line(dots: &mut [Vec<bool>], x1: f32, y1: f32, x2: f32, y2: f32) {
    let steps = ((x2 - x1).abs().max((y2 - y1).abs()) * 1.6).ceil() as usize + 1;
    for step in 0..=steps {
        let t = step as f32 / steps as f32;
        dot_plot(dots, x1 + (x2 - x1) * t, y1 + (y2 - y1) * t);
    }
}

fn put_text(rows: &mut [Vec<char>], row: usize, col: usize, text: &str) {
    let len = text.chars().count();
    let start = col.saturating_sub(len / 2);
    for (offset, ch) in text.chars().enumerate() {
        if let Some(cell) = rows.get_mut(row).and_then(|r| r.get_mut(start + offset)) {
            *cell = ch;
        }
    }
}

fn compass_slot(deg: f32) -> usize {
    ((((deg % 360.0 + 360.0) % 360.0) + 180.0) / 45.0).round() as usize % 8
}

fn put(grid: &mut [Vec<char>], row: usize, col: usize, text: &str) {
    for (i, ch) in text.chars().enumerate() {
        if let Some(cell) = grid.get_mut(row).and_then(|r| r.get_mut(col + i)) {
            *cell = ch;
        }
    }
}

/// A lunar disc with a correctly curved terminator and anti-aliased edges.
/// `width` is the disc diameter in cells; the row count follows the terminal
/// aspect ratio (a cell is roughly twice as tall as it is wide), so the result
/// reads as a circle rather than an ellipse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoonShade {
    None,
    Dark,
    Dim,
    Mid,
    Lit,
}

impl MoonShade {
    pub fn ch(self, ascii: bool) -> char {
        match (self, ascii) {
            (MoonShade::None, _) => ' ',
            (MoonShade::Dark, false) => '░',
            (MoonShade::Dim, false) => '▒',
            (MoonShade::Mid, false) => '▓',
            (MoonShade::Lit, false) => '█',
            (MoonShade::Dark, true) => '.',
            (MoonShade::Dim, true) => ':',
            (MoonShade::Mid, true) => '+',
            (MoonShade::Lit, true) => '#',
        }
    }
}

/// A one-character phase marker, for tables where a full disc will not fit.
pub fn moon_glyph(info: MoonInfo) -> char {
    let k = info.illumination;
    if k < 0.06 {
        '○'
    } else if k > 0.94 {
        '●'
    } else if info.waxing {
        '☽'
    } else {
        '☾'
    }
}

/// A phase marker from a raw lunation fraction, so the month strip and the
/// 7-day cards can share one vocabulary.
pub fn moon_glyph_for(fraction: f64, ascii: bool) -> char {
    let fraction = fraction.rem_euclid(1.0);
    if ascii {
        let k = (1.0 - (std::f64::consts::TAU * fraction).cos()) / 2.0;
        if k < 0.06 {
            'o'
        } else if k > 0.94 {
            '@'
        } else if fraction < 0.5 {
            ')'
        } else {
            '('
        }
    } else {
        moon_glyph(MoonInfo {
            fraction,
            illumination: (1.0 - (std::f64::consts::TAU * fraction).cos()) / 2.0,
            age_days: fraction * crate::astro::SYNODIC_MONTH,
            waxing: fraction < 0.5,
        })
    }
}

/// One rendered lunar cell. Braille cells carry a small dot pattern; ASCII
/// cells carry a shade glyph. Both keep the shade so the UI can colour them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MoonCell {
    pub shade: MoonShade,
    pub ch: char,
}

impl MoonCell {
    fn blank() -> Self {
        Self {
            shade: MoonShade::None,
            ch: ' ',
        }
    }
}

// Maria and craters, in disc coordinates (-1..1). Depths dim the surface;
// the braille renderer also drops dots in the deepest bowls so the patterns
// stay visible after the colour is flattened.
const MOON_CRATERS: [(f64, f64, f64, f64); 11] = [
    (-0.46, -0.26, 0.17, 0.70), // Mare Imbrium
    (0.28, -0.38, 0.13, 0.74),  // Mare Serenitatis
    (0.40, 0.05, 0.11, 0.78),   // Mare Tranquillitatis
    (0.16, 0.34, 0.15, 0.75),   // Mare Nubium
    (-0.18, 0.42, 0.10, 0.80),  // Mare Humorum
    (-0.58, 0.20, 0.08, 0.78),  // Oceanus Procellarum
    (-0.10, -0.62, 0.06, 0.82), // north polar crater
    (0.56, -0.16, 0.05, 0.70),  // small eastern crater
    (-0.30, 0.08, 0.05, 0.78),  // central crater
    (0.12, -0.10, 0.035, 0.70), // tiny central peak
    (0.62, 0.34, 0.06, 0.82),   // southern highland crater
];

fn moon_surface(x: f64, y: f64, lx: f64, lz: f64) -> Option<f64> {
    let r2 = x * x + y * y;
    if r2 > 1.0 {
        return None;
    }
    let z = (1.0 - r2).max(0.0).sqrt();
    // Diffuse reflection plus a little earthshine on the dark side, weighted
    // towards the limb so the sphere reads even as a crescent.
    let diffuse = (x * lx + z * lz).max(0.0);
    let limb = 0.60 + 0.40 * z;
    let mut value = diffuse * limb + 0.055 * (0.35 + 0.65 * z);
    for (ox, oy, radius, depth) in MOON_CRATERS {
        if (x - ox).powi(2) + (y - oy).powi(2) < radius * radius {
            value *= depth;
        }
    }
    // A faint deterministic regolith texture, strongest near the limb.
    let grain = ((x * 41.7 + y * 27.3).sin() * (x * 17.1 - y * 33.9).cos()).abs();
    value *= 1.0 - 0.035 * grain * (1.0 - z);
    Some(value)
}

fn shade_for(value: f64) -> MoonShade {
    if value >= 0.56 {
        MoonShade::Lit
    } else if value >= 0.24 {
        MoonShade::Mid
    } else if value >= 0.07 {
        MoonShade::Dim
    } else {
        MoonShade::Dark
    }
}

/// A lunar disc with a correctly curved terminator and anti-aliased edges.
/// `width` is the disc diameter in cells; the row count follows the terminal
/// aspect ratio (a cell is roughly twice as tall as it is wide).
///
/// Unicode mode renders with braille so each cell becomes a 2×4 dot grid:
/// four times the vertical resolution of the old half-block glyphs. ASCII mode
/// keeps the `. : + #` palette for terminals without braille fonts.
pub fn moon_disc(info: MoonInfo, width: usize, ascii: bool) -> Vec<Vec<MoonCell>> {
    if ascii {
        return moon_disc_ascii(info, width);
    }
    moon_disc_braille(info, width)
}

fn moon_disc_ascii(info: MoonInfo, width: usize) -> Vec<Vec<MoonCell>> {
    let width = width.max(7);
    let height = ((width as f64) * 0.5).round().max(3.0) as usize;
    let phase = std::f64::consts::TAU * info.fraction;
    let (lx, lz) = (phase.sin(), -phase.cos());
    let samples = 4.0_f64;
    let mut rows = Vec::with_capacity(height);
    for row in 0..height {
        let mut line = Vec::with_capacity(width);
        for col in 0..width {
            let mut inside = 0u32;
            let mut brightness = 0.0;
            for sy in 0..4 {
                for sx in 0..4 {
                    let x = ((col as f64 + (sx as f64 + 0.5) / samples) / width as f64) * 2.0 - 1.0;
                    let y =
                        ((row as f64 + (sy as f64 + 0.5) / samples) / height as f64) * 2.0 - 1.0;
                    if let Some(value) = moon_surface(x, y, lx, lz) {
                        inside += 1;
                        brightness += value;
                    }
                }
            }
            let coverage = inside as f64 / 16.0;
            if coverage < 0.18 {
                line.push(MoonCell::blank());
                continue;
            }
            let value = brightness / inside as f64 * (0.55 + 0.45 * coverage);
            let shade = shade_for(value);
            line.push(MoonCell {
                shade,
                ch: shade.ch(true),
            });
        }
        rows.push(line);
    }
    rows
}

fn moon_disc_braille(info: MoonInfo, width: usize) -> Vec<Vec<MoonCell>> {
    let width = width.max(7);
    let height = ((width as f64) * 0.5).round().max(3.0) as usize;
    let phase = std::f64::consts::TAU * info.fraction;
    let (lx, lz) = (phase.sin(), -phase.cos());
    let dots_x = width * 2;
    let dots_y = height * 4;
    let dx = 2.0 / dots_x as f64;
    let dy = 2.0 / dots_y as f64;
    let mut rows = Vec::with_capacity(height);
    for row in 0..height {
        let mut line = Vec::with_capacity(width);
        for col in 0..width {
            let mut bits = 0u8;
            let mut sum = 0.0;
            let mut lit_count = 0u32;
            for sy in 0..4 {
                for sx in 0..2 {
                    let x = -1.0 + (col * 2 + sx) as f64 * dx + dx * 0.5;
                    let y = -1.0 + (row * 4 + sy) as f64 * dy + dy * 0.5;
                    // Four sub-samples per dot keep the limb from turning into
                    // a staircase at small diameters.
                    let mut hits = 0u32;
                    let mut value = 0.0;
                    for oy in [-0.25, 0.25] {
                        for ox in [-0.25, 0.25] {
                            if let Some(v) = moon_surface(x + ox * dx, y + oy * dy, lx, lz) {
                                hits += 1;
                                value += v;
                            }
                        }
                    }
                    if hits == 0 {
                        continue;
                    }
                    let avg = value / hits as f64;
                    let bit = match (sx, sy) {
                        (0, 0) => 0x01,
                        (0, 1) => 0x02,
                        (0, 2) => 0x04,
                        (0, 3) => 0x40,
                        (1, 0) => 0x08,
                        (1, 1) => 0x10,
                        (1, 2) => 0x20,
                        (1, 3) => 0x80,
                        _ => 0,
                    };
                    // The earthshine side keeps only a one-dot rim: enough to
                    // draw the full sphere, not enough to compete with the
                    // sunlit crescent or turn the interior into noise.
                    if avg < 0.12 || (hits < 2 && avg < 0.35) {
                        if hits >= 2 && x * x + y * y > 0.72 && (sx + sy * 2) % 8 == 0 {
                            bits |= bit;
                        }
                        continue;
                    }
                    sum += avg;
                    lit_count += 1;
                    // Maria are stippled instead of flat-filled, so their
                    // shapes survive when a whole cell shares one colour.
                    let maria = MOON_CRATERS.iter().any(|(ox, oy, radius, _)| {
                        (x - ox).powi(2) + (y - oy).powi(2) < radius * radius
                    });
                    if !(maria && (sx + sy) % 2 == 0) {
                        bits |= bit;
                    }
                }
            }
            if bits == 0 {
                line.push(MoonCell::blank());
                continue;
            }
            let value = if lit_count == 0 {
                0.0
            } else {
                sum / lit_count as f64
            };
            line.push(MoonCell {
                shade: shade_for(value),
                ch: char::from_u32(0x2800 + bits as u32).unwrap_or(' '),
            });
        }
        rows.push(line);
    }
    rows
}

/// Big temperature at an explicit glyph set, so `--ascii` can avoid shaded
/// blocks without changing the layout box.
pub fn big_temp_with(value: f32, units: Units, ascii: bool) -> Vec<String> {
    let text = match units {
        Units::Metric => format!("{value:.1}°"),
        Units::Imperial => format!("{:.1}°", value * 9.0 / 5.0 + 32.0),
    };
    let pick = if ascii { glyph_ascii } else { glyph };
    let mut glyphs: Vec<[&str; 5]> = Vec::new();
    for ch in text.chars() {
        if let Some(g) = pick(ch) {
            glyphs.push(g);
        }
    }
    let mut out = vec![String::new(); 5];
    for (gi, g) in glyphs.iter().enumerate() {
        for (row, line) in out.iter_mut().enumerate() {
            if gi > 0 {
                line.push(' ');
            }
            line.push_str(g[row]);
        }
    }
    out
}

fn glyph(ch: char) -> Option<[&'static str; 5]> {
    Some(match ch {
        '0' => ["████", "█  █", "█  █", "█  █", "████"],
        '1' => ["   █", "   █", "   █", "   █", "   █"],
        '2' => ["████", "   █", "████", "█   ", "████"],
        '3' => ["████", "   █", "████", "   █", "████"],
        '4' => ["█  █", "█  █", "████", "   █", "   █"],
        '5' => ["████", "█   ", "████", "   █", "████"],
        '6' => ["████", "█   ", "████", "█  █", "████"],
        '7' => ["████", "   █", "   █", "   █", "   █"],
        '8' => ["████", "█  █", "████", "█  █", "████"],
        '9' => ["████", "█  █", "████", "   █", "████"],
        '-' => ["    ", "    ", "████", "    ", "    "],
        '°' => ["██  ", "█ █ ", "██  ", "    ", "    "],
        '.' => ["    ", "    ", "    ", "    ", " ██ "],
        _ => return None,
    })
}

/// The `--ascii` variant of the five-row display font. Same metrics as
/// `glyph`, so the big temperature still lines up without block characters.
fn glyph_ascii(ch: char) -> Option<[&'static str; 5]> {
    Some(match ch {
        '0' => ["####", "#  #", "#  #", "#  #", "####"],
        '1' => ["   #", "   #", "   #", "   #", "   #"],
        '2' => ["####", "   #", "####", "#   ", "####"],
        '3' => ["####", "   #", "####", "   #", "####"],
        '4' => ["#  #", "#  #", "####", "   #", "   #"],
        '5' => ["####", "#   ", "####", "   #", "####"],
        '6' => ["####", "#   ", "####", "#  #", "####"],
        '7' => ["####", "   #", "   #", "   #", "   #"],
        '8' => ["####", "#  #", "####", "#  #", "####"],
        '9' => ["####", "#  #", "####", "   #", "####"],
        '-' => ["    ", "    ", "####", "    ", "    "],
        '°' => ["##  ", "# # ", "##  ", "    ", "    "],
        '.' => ["    ", "    ", "    ", "    ", " ## "],
        _ => return None,
    })
}

pub fn bar(value: f32, max: f32, width: usize, ascii: bool) -> String {
    let ratio = if max <= 0.0 {
        0.0
    } else {
        (value / max).clamp(0.0, 1.0)
    };
    let filled = (ratio * width as f32).round() as usize;
    let (on, off) = if ascii { ('#', '-') } else { ('█', '░') };
    let mut s = String::with_capacity(width);
    for i in 0..width {
        s.push(if i < filled { on } else { off });
    }
    s
}

pub fn sparkline(values: &[f32], width: usize, ascii: bool) -> String {
    if values.is_empty() || width == 0 {
        return String::new();
    }
    let min = values.iter().copied().fold(f32::INFINITY, f32::min);
    let max = values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let levels: [char; 8] = if ascii {
        ['.', ':', '-', '=', '+', '*', '#', '%']
    } else {
        ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█']
    };
    let span = (max - min).max(0.001);
    let mut out = String::with_capacity(width);
    for i in 0..width {
        let idx =
            (i as f32 / (width.max(2) - 1) as f32 * (values.len() - 1) as f32).round() as usize;
        let v = values[idx.min(values.len() - 1)];
        let level = (((v - min) / span) * 7.0).round().clamp(0.0, 7.0) as usize;
        out.push(levels[level]);
    }
    out
}

pub fn wind_arrow(deg: f32) -> char {
    crate::model::wind_arrow(deg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compass_keeps_a_fixed_grid_for_both_heights() {
        for ascii in [false, true] {
            for compact in [false, true] {
                for deg in [0.0, 45.0, 90.0, 180.0, 275.0] {
                    let rows = compass(deg, ascii, 1.0, compact);
                    assert_eq!(rows.len(), if compact { 5 } else { 7 });
                    for row in rows {
                        assert_eq!(row.chars().count(), 19);
                    }
                }
            }
        }
    }

    #[test]
    fn icon_animation_keeps_the_block_and_moves() {
        for cond in [
            Condition::Clear,
            Condition::Partly,
            Condition::Overcast,
            Condition::Drizzle,
            Condition::Rain,
            Condition::Showers,
            Condition::FreezingRain,
            Condition::Fog,
            Condition::Snow,
            Condition::Thunder,
        ] {
            let still = condition_icon(cond, true, false);
            let width = |rows: &[String]| rows.iter().map(|r| r.chars().count()).max().unwrap_or(0);
            let frames: Vec<Vec<String>> = (0..4)
                .map(|f| condition_icon_anim(cond, true, false, f))
                .collect();
            for frame in &frames {
                assert_eq!(frame.len(), still.len());
                assert_eq!(width(frame), width(&still));
            }
            let a = frames[0].iter().map(|r| r.trim_end()).collect::<Vec<_>>();
            let b = frames[1].iter().map(|r| r.trim_end()).collect::<Vec<_>>();
            assert_ne!(a, b, "{cond:?} did not animate");
        }
    }

    #[test]
    fn clear_day_cycles_through_more_than_two_frames() {
        let frames: Vec<Vec<String>> = (0..4)
            .map(|f| condition_icon_anim(Condition::Clear, true, false, f))
            .collect();
        let width = |rows: &[String]| rows.iter().map(|r| r.chars().count()).max().unwrap_or(0);
        for frame in &frames {
            assert_eq!(width(frame), width(&frames[0]));
        }
        let distinct: std::collections::HashSet<Vec<String>> = frames
            .iter()
            .map(|f| f.iter().map(|r| r.trim_end().to_string()).collect())
            .collect();
        assert!(distinct.len() >= 3);
    }

    #[test]
    fn compass_sweep_leaves_a_dotted_wake() {
        let moving = compass(90.0, false, 0.5, false).join("\n");
        let settled = compass(90.0, false, 1.0, false).join("\n");
        assert!(moving.contains('·'));
        assert!(!settled.contains('·'));
    }

    #[test]
    fn night_icons_animate_too() {
        for cond in [Condition::Clear, Condition::Partly] {
            let a = condition_icon_anim(cond, false, false, 0);
            let b = condition_icon_anim(cond, false, false, 1);
            assert_ne!(a, b, "{cond:?} did not animate at night");
        }
    }

    #[test]
    fn ascii_moon_shades_are_plain_characters() {
        for shade in [
            MoonShade::None,
            MoonShade::Dark,
            MoonShade::Dim,
            MoonShade::Mid,
            MoonShade::Lit,
        ] {
            let ch = shade.ch(true);
            assert!(ch.is_ascii(), "{shade:?} -> {ch:?}");
        }
    }

    #[test]
    fn braille_moon_uses_the_full_dot_grid() {
        let quarter = MoonInfo {
            fraction: 0.25,
            illumination: 0.5,
            age_days: 7.4,
            waxing: true,
        };
        let disc = moon_disc(quarter, 31, false);
        assert_eq!(disc.len(), 16);
        for row in &disc {
            assert_eq!(row.len(), 31);
            for cell in row {
                if cell.ch != ' ' {
                    assert!(
                        ('\u{2800}'..='\u{28ff}').contains(&cell.ch),
                        "not a braille cell: {:?}",
                        cell.ch
                    );
                }
            }
        }
        let quarter_lit = disc
            .iter()
            .flatten()
            .filter(|cell| cell.shade != MoonShade::None && cell.shade != MoonShade::Dark)
            .count();
        assert!(quarter_lit > 0, "the quarter moon has no lit cells");

        let full = MoonInfo {
            fraction: 0.5,
            illumination: 1.0,
            age_days: 14.8,
            waxing: false,
        };
        let full_lit = moon_disc(full, 31, false)
            .iter()
            .flatten()
            .filter(|cell| cell.shade != MoonShade::None && cell.shade != MoonShade::Dark)
            .count();
        assert!(
            full_lit > quarter_lit,
            "full moon should expose more lit cells than a quarter"
        );

        let ascii = moon_disc(quarter, 31, true);
        for row in &ascii {
            for cell in row {
                assert!(cell.ch.is_ascii(), "ascii moon used {:?}", cell.ch);
            }
        }
    }

    #[test]
    fn ascii_big_temp_matches_unicode_metrics() {
        let unicode = big_temp_with(6.6, Units::Metric, false);
        let ascii = big_temp_with(6.6, Units::Metric, true);
        assert_eq!(unicode.len(), ascii.len());
        for (u, a) in unicode.iter().zip(&ascii) {
            assert_eq!(u.chars().count(), a.chars().count(), "{u:?} vs {a:?}");
            assert!(a.is_ascii(), "{a:?}");
        }
        assert!(ascii.iter().any(|row| row.contains('#')));
        assert!(!ascii.iter().any(|row| row.contains('█')));
    }

    #[test]
    fn condition_tags_are_three_ascii_cells() {
        // The ribbon centers each tag in a fixed slot; a two-cell or half-width
        // glyph would shear the columns under the numbers.
        let conditions = [
            Condition::Clear,
            Condition::Partly,
            Condition::Overcast,
            Condition::Fog,
            Condition::Drizzle,
            Condition::Rain,
            Condition::FreezingRain,
            Condition::Snow,
            Condition::Showers,
            Condition::Thunder,
            Condition::Unknown,
        ];
        for cond in conditions {
            for is_day in [true, false] {
                let tag = condition_tag(cond, is_day);
                assert_eq!(tag.chars().count(), 3, "{cond:?} {is_day}");
            }
        }
    }
}
