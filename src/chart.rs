use ratatui::style::Color;

pub struct Series<'a> {
    pub values: &'a [f32],
    pub color: Color,
    pub dashed: bool,
}

/// Bézier sub-samples per control-point span.
const SUBSTEPS: usize = 64;

const BITS: [[u8; 2]; 4] = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];

/// Catmull-Rom -> cubic Bézier -> braille raster.
#[allow(clippy::too_many_arguments)]
pub fn bezier(
    series: &[Series<'_>],
    width: usize,
    height: usize,
    min: f32,
    max: f32,
    reveal: f32,
    cursor: Option<(f32, f32)>,
    cursor_color: Color,
    baseline: Option<(f32, Color)>,
    ascii: bool,
) -> Vec<Vec<(char, Color)>> {
    if width == 0 || height == 0 {
        return Vec::new();
    }
    // Snap the reveal to this chart's real pixel grid so the edge advances at a
    // steady speed instead of visibly stepping column by column.
    let reveal = (reveal.clamp(0.0, 1.0) * (width * 2) as f32).round();
    let dw = width * 2;
    let dh = height * 4;
    let span = (max - min).max(0.001);
    let mut canvas: Vec<Vec<Option<Color>>> = vec![vec![None; dw]; dh];

    for s in series {
        if s.values.is_empty() {
            continue;
        }
        let mut finite = Vec::with_capacity(s.values.len());
        let pts: Vec<(f32, f32)> = s
            .values
            .iter()
            .enumerate()
            .map(|(i, v)| {
                finite.push(v.is_finite());
                let v = if v.is_finite() { *v } else { min };
                let x = if s.values.len() == 1 {
                    0.0
                } else {
                    i as f32 * (dw - 1) as f32 / (s.values.len() - 1) as f32
                };
                let y = (max - v) / span * (dh - 1) as f32;
                (x, y)
            })
            .collect();

        for i in 0..pts.len().saturating_sub(1) {
            if !finite[i] || !finite[i + 1] {
                continue;
            }
            let p0 = pts[i.saturating_sub(1)];
            let p1 = pts[i];
            let p2 = pts[i + 1];
            let p3 = pts[(i + 2).min(pts.len() - 1)];
            let c1 = (p1.0 + (p2.0 - p0.0) / 6.0, p1.1 + (p2.1 - p0.1) / 6.0);
            let c2 = (p2.0 - (p3.0 - p1.0) / 6.0, p2.1 - (p3.1 - p1.1) / 6.0);
            // Sub-sample densely: Catmull-Rom control points can sit up to one
            // full data step apart, so 32 segments would alias on 7-day curves.
            for step in 0..=SUBSTEPS {
                let t = step as f32 / SUBSTEPS as f32;
                let mt = 1.0 - t;
                let x = mt * mt * mt * p1.0
                    + 3.0 * mt * mt * t * c1.0
                    + 3.0 * mt * t * t * c2.0
                    + t * t * t * p2.0;
                let y = mt * mt * mt * p1.1
                    + 3.0 * mt * mt * t * c1.1
                    + 3.0 * mt * t * t * c2.1
                    + t * t * t * p2.1;
                if x > reveal {
                    continue;
                }
                if s.dashed && (x.max(0.0) as usize / 3).is_multiple_of(2) {
                    continue;
                }
                let xi = x.round() as isize;
                let yi = y.round() as isize;
                if xi >= 0 && (xi as usize) < dw && yi >= 0 && (yi as usize) < dh {
                    let cell = &mut canvas[yi as usize][xi as usize];
                    if cell.is_none() {
                        *cell = Some(s.color);
                    }
                }
            }
        }
    }

    // A reference line (the horizon for the sun arc) drawn as one dot per
    // cell. A full dashed series is too dense and reads as noise.
    if let Some((value, color)) = baseline {
        let y = ((max - value) / span * (dh - 1) as f32).round() as isize;
        if y >= 0 && (y as usize) < dh {
            for x in (0..dw).step_by(4) {
                if canvas[y as usize][x].is_none() {
                    canvas[y as usize][x] = Some(color);
                }
            }
        }
    }

    let mut out = vec![vec![(' ', Color::Reset); width]; height];
    for (row, line) in out.iter_mut().enumerate() {
        for (col, cell) in line.iter_mut().enumerate() {
            let mut bits = 0u8;
            let mut color = Color::Reset;
            let mut any = false;
            for (r, row_bits) in BITS.iter().enumerate() {
                for (c, bit) in row_bits.iter().enumerate() {
                    let y = row * 4 + r;
                    let x = col * 2 + c;
                    if let Some(px) = canvas.get(y).and_then(|line| line.get(x)).and_then(|v| *v) {
                        bits |= *bit;
                        if !any {
                            color = px;
                            any = true;
                        }
                    }
                }
            }
            if any {
                let ch = if ascii {
                    '#'
                } else {
                    char::from_u32(0x2800 + bits as u32).unwrap_or(' ')
                };
                *cell = (ch, color);
            }
        }
    }

    if let Some((fx, value)) = cursor {
        let col = ((fx.clamp(0.0, 1.0) * (width.saturating_sub(1)) as f32).round() as usize)
            .min(width - 1);
        let row = (((max - value) / span).clamp(0.0, 1.0) * (height.saturating_sub(1)) as f32)
            .round() as usize;
        for line in out.iter_mut() {
            line[col] = (if ascii { '|' } else { '┊' }, cursor_color);
        }
        if let Some(line) = out.get_mut(row.min(height - 1)) {
            line[col] = (if ascii { '+' } else { '◆' }, cursor_color);
        }
    }

    out
}

/// A 24-hour wind-direction line. The y axis is circular: 0° and 360° are
/// both north, so a segment that crosses north leaves at one edge and
/// re-enters at the other instead of cutting through the middle of the plot.
#[allow(clippy::too_many_arguments)]
pub fn direction(
    values: &[f32],
    width: usize,
    height: usize,
    reveal: f32,
    cursor: Option<(f32, f32)>,
    cursor_color: Color,
    color: Color,
    ascii: bool,
) -> Vec<Vec<(char, Color)>> {
    if width == 0 || height == 0 {
        return Vec::new();
    }
    let reveal = (reveal.clamp(0.0, 1.0) * (width * 2) as f32).round();
    let dw = width * 2;
    let dh = height * 4;
    let span = (dh - 1) as f32;
    let x_of = |i: usize| {
        if values.len() <= 1 {
            0.0
        } else {
            i as f32 * (dw - 1) as f32 / (values.len() - 1) as f32
        }
    };
    let y_of = |v: f32| v.rem_euclid(360.0) / 360.0 * span;
    let mut canvas: Vec<Vec<Option<Color>>> = vec![vec![None; dw]; dh];

    let mut plot = |x: f32, y: f32| {
        let xi = x.round() as isize;
        let yi = y.round() as isize;
        if x <= reveal && xi >= 0 && (xi as usize) < dw && yi >= 0 && (yi as usize) < dh {
            canvas[yi as usize][xi as usize] = Some(color);
        }
    };
    let mut line = |x1: f32, y1: f32, x2: f32, y2: f32| {
        let steps = (((x2 - x1).abs().max((y2 - y1).abs())) * 1.5).ceil() as usize + 1;
        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            plot(x1 + (x2 - x1) * t, y1 + (y2 - y1) * t);
        }
    };

    for i in 0..values.len().saturating_sub(1) {
        if !values[i].is_finite() || !values[i + 1].is_finite() {
            continue;
        }
        let x1 = x_of(i);
        let x2 = x_of(i + 1);
        let v1 = values[i].rem_euclid(360.0);
        // Take the shorter way around the compass. A raw 350→10 step is a
        // 20° change, not a 340° one.
        let mut delta = (values[i + 1] - values[i]).rem_euclid(360.0);
        if delta > 180.0 {
            delta -= 360.0;
        }
        let v2 = v1 + delta;
        if v2 > 360.0 {
            let at = (360.0 - v1) / delta;
            let xc = x1 + (x2 - x1) * at;
            line(x1, y_of(v1), xc, y_of(360.0));
            line(xc, y_of(0.0), x2, y_of(v2 - 360.0));
        } else if v2 < 0.0 {
            let at = (0.0 - v1) / delta;
            let xc = x1 + (x2 - x1) * at;
            line(x1, y_of(v1), xc, y_of(0.0));
            line(xc, y_of(360.0), x2, y_of(v2 + 360.0));
        } else {
            line(x1, y_of(v1), x2, y_of(v2));
        }
    }

    let mut out = vec![vec![(' ', Color::Reset); width]; height];
    for (row, line) in out.iter_mut().enumerate() {
        for (col, cell) in line.iter_mut().enumerate() {
            let mut bits = 0u8;
            let mut cell_color = Color::Reset;
            let mut any = false;
            for (r, row_bits) in BITS.iter().enumerate() {
                for (c, bit) in row_bits.iter().enumerate() {
                    let y = row * 4 + r;
                    let x = col * 2 + c;
                    if let Some(px) = canvas.get(y).and_then(|line| line.get(x)).and_then(|v| *v) {
                        bits |= *bit;
                        if !any {
                            cell_color = px;
                            any = true;
                        }
                    }
                }
            }
            if any {
                let ch = if ascii {
                    '#'
                } else {
                    char::from_u32(0x2800 + bits as u32).unwrap_or(' ')
                };
                *cell = (ch, cell_color);
            }
        }
    }

    if let Some((fx, deg)) = cursor {
        let col = ((fx.clamp(0.0, 1.0) * (width.saturating_sub(1)) as f32).round() as usize)
            .min(width - 1);
        let row =
            ((deg.rem_euclid(360.0) / 360.0) * (height.saturating_sub(1)) as f32).round() as usize;
        for line in out.iter_mut() {
            line[col] = (if ascii { '|' } else { '┊' }, cursor_color);
        }
        if let Some(line) = out.get_mut(row.min(height - 1)) {
            line[col] = (if ascii { '+' } else { '◆' }, cursor_color);
        }
    }
    out
}

/// A horizontal 24h axis with hour labels.
pub fn axis(width: usize, ascii: bool) -> String {
    if width == 0 {
        return String::new();
    }
    let dash = if ascii { '-' } else { '─' };
    let corner = if ascii { '+' } else { '└' };
    let mut chars: Vec<char> = std::iter::once(corner)
        .chain(std::iter::repeat_n(dash, width.saturating_sub(1)))
        .collect();
    for h in [0usize, 6, 12, 18, 24] {
        let label = format!("{h:02}h");
        let raw = (h as f32 / 24.0 * (width.saturating_sub(1)) as f32).round() as usize;
        let pos = raw.min(width.saturating_sub(label.chars().count()));
        for (offset, ch) in label.chars().enumerate() {
            if pos + offset < width {
                chars[pos + offset] = ch;
            }
        }
    }
    chars.into_iter().collect()
}

/// A 24h scrubber with a cursor at `hour`.
pub fn scrubber(width: usize, hour: f32, ascii: bool) -> String {
    if width == 0 {
        return String::new();
    }
    let dash = if ascii { '-' } else { '─' };
    let mut chars = vec![dash; width];
    for h in [0usize, 6, 12, 18, 24] {
        let label = format!("{h:02}h");
        let raw = (h as f32 / 24.0 * (width.saturating_sub(1)) as f32).round() as usize;
        let pos = raw.min(width.saturating_sub(label.chars().count()));
        for (offset, ch) in label.chars().enumerate() {
            if pos + offset < width {
                chars[pos + offset] = ch;
            }
        }
    }
    let mut pos =
        ((hour.clamp(0.0, 24.0) / 24.0) * (width.saturating_sub(1)) as f32).round() as usize;
    if pos < width && chars[pos] != dash {
        let mut found = None;
        for d in 1..width {
            if pos + d < width && chars[pos + d] == dash {
                found = Some(pos + d);
                break;
            }
            if pos >= d && chars[pos - d] == dash {
                found = Some(pos - d);
                break;
            }
        }
        if let Some(p) = found {
            pos = p;
        }
    }
    if pos < width {
        chars[pos] = if ascii { '*' } else { '●' };
    }
    chars.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bezier_respects_bounds_and_nan() {
        let values = [1.0, f32::NAN, 3.0, 2.0];
        let series = [Series {
            values: &values,
            color: Color::Reset,
            dashed: false,
        }];
        let cells = bezier(
            &series,
            20,
            6,
            0.0,
            4.0,
            1.0,
            Some((0.5, 2.0)),
            Color::Reset,
            None,
            false,
        );
        assert_eq!(cells.len(), 6);
        assert!(cells.iter().all(|row| row.len() == 20));
    }

    #[test]
    fn axis_and_scrubber_fit_width() {
        for width in [1usize, 8, 20, 54] {
            assert_eq!(axis(width, false).chars().count(), width.max(1));
            let row = scrubber(width, 0.0, false);
            assert_eq!(row.chars().count(), width);
        }
    }

    #[test]
    fn scrubber_does_not_eat_labels() {
        let row = scrubber(54, 0.0, false);
        assert!(row.starts_with("00h"));
        assert!(row.contains('●'));
    }
}
