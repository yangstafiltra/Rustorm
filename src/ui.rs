use chrono::{Datelike, NaiveDate, Timelike, Utc};
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::app::{App, Overlay, Stage};
use crate::art;
use crate::astro;
use crate::chart::{self, Series};
use crate::i18n::{Lang, month_name, t, weekday, weekday_initial};
use crate::model::{
    AirProvider, AqiCategory, Condition, DayPoint, ProviderId, Units, WeatherData, beaufort, dir16,
    pressure, temp, temp_short, visibility, weekday_key, wind,
};
use crate::theme::{self, Palette};

pub fn draw(f: &mut Frame, app: &App) {
    let area = f.area();
    let hour = app.active_city().local_now().hour();
    let colors = Palette::for_hour(hour);
    if area.width < 80 || area.height < 22 {
        draw_too_small(f, area, colors);
        return;
    }
    let full = area.width >= 112 && area.height >= 36;
    if full {
        draw_full(f, app, area, colors);
    } else {
        draw_compact(f, app, area, colors);
    }
    draw_overlay(f, app, area, colors);
}

fn draw_full(f: &mut Frame, app: &App, area: Rect, colors: Palette) {
    if app.numbers_view() {
        draw_numbers_screen(f, app, area, colors);
        return;
    }
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4),
            Constraint::Min(20),
            Constraint::Length(1),
            Constraint::Length(15),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(area);

    draw_header(f, app, rows[0], colors);

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(28),
            Constraint::Length(1),
            Constraint::Min(60),
        ])
        .split(rows[1]);
    draw_now(f, app, cols[0], colors);
    draw_stage(f, app, cols[2], colors);
    draw_forecast(f, app, rows[3], colors);
    draw_footer(f, app, rows[5], colors);
}

/// The numeric view is its own page, not a table tucked under the chart.
/// It keeps the header and key hints, then gives the whole body to one
/// full-width data sheet.
fn draw_numbers_screen(f: &mut Frame, app: &App, area: Rect, colors: Palette) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4),
            Constraint::Min(8),
            Constraint::Length(1),
        ])
        .split(area);
    draw_header(f, app, rows[0], colors);
    draw_numbers_panel(f, app, rows[1], colors);
    draw_footer(f, app, rows[2], colors);
}

fn draw_numbers_panel(f: &mut Frame, app: &App, area: Rect, colors: Palette) {
    let effective = app.stage;
    let compass_page = effective == Stage::Dir && app.numbers_view();
    let panel_key = if compass_page { "COMPASS" } else { "DATA" };
    let block = panel(app, t(app.lang(), panel_key), colors.secondary, colors);
    let inner = block.inner(area);
    f.render_widget(block, area);
    let width = inner.width as usize;
    let height = inner.height as usize;
    if width < 20 || height < 6 {
        return;
    }
    let day = app.selected_day;
    let day_info = app.active().and_then(|d| d.daily.get(day));
    let day_label = day_info
        .map(|d| {
            format!(
                "{} {}",
                weekday(app.lang(), weekday_key(d.date)),
                d.date.format("%d")
            )
        })
        .unwrap_or_else(|| "—".into());
    let mut lines: Vec<Line<'static>> = Vec::new();
    lines.push(stage_tabs(app, colors, width));

    let stage_name = t(app.lang(), stage_title(effective));
    let mut title = if app.stage == Stage::Details {
        format!(
            "  {}→{} · {} · {}",
            t(app.lang(), "DETAILS"),
            effective.label(),
            stage_name,
            day_label
        )
    } else {
        format!("  {stage_name} · {day_label}")
    };
    // The split table on short panels has no room for unit-suffixed headers,
    // so the page title carries the unit once instead.
    if width >= 76 && height < 27 && !compass_page {
        let hint = stage_unit_hint(app, effective);
        if !hint.is_empty() {
            title = format!("{title} · {hint}");
        }
    }
    let day_based = app.day_based() || matches!(effective, Stage::Moon | Stage::Week);
    let clock = if day_based {
        String::new()
    } else {
        app.cursor_label()
    };
    let mut right = if day_based {
        format!(
            "{} · [i] {}",
            t(app.lang(), app.view_page_label()),
            t(app.lang(), "CURVE")
        )
    } else {
        format!(
            "{} · {} · [i] {}",
            t(app.lang(), app.view_page_label()),
            clock,
            t(app.lang(), "CURVE")
        )
    };
    if width_of(&title) + width_of(&right) + 1 > width.saturating_sub(1) {
        right = if day_based {
            t(app.lang(), app.view_page_label()).to_string()
        } else {
            format!("{} · {}", t(app.lang(), app.view_page_label()), clock)
        };
    }
    if width_of(&title) + width_of(&right) + 1 > width.saturating_sub(1) {
        right = clock;
    }
    lines.push(Line::from(vec![Span::styled(
        lr(&title, &right, width.saturating_sub(1)),
        Style::default().fg(colors.secondary),
    )]));
    lines.push(Line::from(""));

    let body_h = height.saturating_sub(lines.len());
    if compass_page {
        if let Some(data) = app.active() {
            lines.extend(compass_body(app, data, width, body_h, colors));
        }
    } else {
        lines.extend(numbers_body(app, effective, width, body_h));
    }
    lines.truncate(height);
    f.render_widget(Paragraph::new(lines), inner);
}

fn draw_compact(f: &mut Frame, app: &App, area: Rect, colors: Palette) {
    if app.numbers_view() {
        draw_numbers_screen(f, app, area, colors);
        return;
    }
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4),
            Constraint::Min(11),
            Constraint::Length(0),
            Constraint::Length(6),
            Constraint::Length(0),
            Constraint::Length(1),
        ])
        .split(area);
    draw_header(f, app, rows[0], colors);

    if area.width >= 94 {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Length(22),
                Constraint::Length(1),
                Constraint::Min(40),
            ])
            .split(rows[1]);
        draw_now(f, app, cols[0], colors);
        draw_stage(f, app, cols[2], colors);
    } else {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Length(24),
                Constraint::Length(1),
                Constraint::Min(40),
            ])
            .split(rows[1]);
        draw_now(f, app, cols[0], colors);
        draw_stage(f, app, cols[2], colors);
    }
    draw_forecast(f, app, rows[3], colors);
    draw_footer(f, app, rows[5], colors);
}

fn draw_header(f: &mut Frame, app: &App, area: Rect, colors: Palette) {
    let ascii = app.config.ascii;
    let block = Block::default()
        .borders(Borders::ALL)
        .border_set(theme::header_border_set(ascii))
        .border_style(Style::default().fg(colors.border))
        .style(Style::default().fg(colors.text));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let now = app.active_city().local_now();
    let data = app.active();
    let condition = data
        .map(|d| Condition::from_code(d.current.code))
        .unwrap_or(Condition::Unknown);
    let cond_name = t(app.lang(), condition.key());
    let stale = data
        .map(|d| d.stale_minutes() > app.config.refresh_minutes as i64 * 2)
        .unwrap_or(false);
    // Three distinct states: no data at all (offline), cached data past its
    // freshness window, and a fresh fetch. Reporting "STALE" when nothing has
    // ever loaded is misleading — there is no cache to be stale.
    let (live_key, live_color) = match data {
        None => (t(app.lang(), "OFFLINE"), colors.moderate),
        Some(_) if app.config.provider == ProviderId::Demo => {
            // Synthetic data must never wear the LIVE badge.
            (t(app.lang(), "DEMO"), colors.secondary)
        }
        Some(_) if stale => (t(app.lang(), "STALE"), colors.moderate),
        Some(_) => (t(app.lang(), "LIVE"), colors.good),
    };
    let tier = if inner.width >= 110 {
        0
    } else if inner.width >= 90 {
        1
    } else {
        2
    };
    let left_w = ((inner.width as usize) * 62 / 100).max(20);
    let right_w = (inner.width as usize).saturating_sub(left_w);

    let date = format!(
        "{} · {:02}:{:02} {}",
        now.format("%Y-%m-%d"),
        now.hour(),
        now.minute(),
        now.format("%Z")
    );
    let mut left_lines: Vec<Line<'static>> = Vec::new();
    if tier < 2 {
        let logo = art::logo(ascii);
        let logo_w = UnicodeWidthStr::width(logo[0]);
        if tier == 0 {
            left_lines.push(Line::from(vec![
                Span::styled(logo[0].to_string(), Style::default().fg(colors.accent)),
                Span::styled(
                    fit(
                        &format!("  // {}", t(app.lang(), "WEATHER STATION")),
                        left_w.saturating_sub(logo_w),
                    ),
                    Style::default().fg(colors.dim),
                ),
            ]));
        } else {
            left_lines.push(Line::from(Span::styled(
                logo[0].to_string(),
                Style::default().fg(colors.accent),
            )));
        }
        left_lines.push(Line::from(vec![
            Span::styled(logo[1].to_string(), Style::default().fg(colors.accent)),
            Span::styled(
                fit(&format!("  {date}"), left_w.saturating_sub(logo_w)),
                Style::default().fg(colors.text),
            ),
        ]));
    } else {
        left_lines.push(Line::from(vec![
            Span::styled(
                " RUSTORM",
                Style::default()
                    .fg(colors.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("  // {}", t(app.lang(), "WEATHER STATION")),
                Style::default().fg(colors.dim),
            ),
        ]));
        left_lines.push(Line::from(Span::styled(
            fit(&format!(" {date}"), left_w),
            Style::default().fg(colors.text),
        )));
    }
    f.render_widget(
        Paragraph::new(left_lines),
        Rect {
            width: left_w as u16,
            ..inner
        },
    );

    let city = app.active_city().label();
    let mut top = vec![(city, colors.text)];
    if tier == 0 {
        top.push(("  ·  ".to_string(), colors.dim));
        top.push((app.active_city().coords(), colors.dim));
    }
    let mut bottom = vec![(cond_name.to_string(), colors.temp)];
    bottom.push(("  ·  ".to_string(), colors.dim));
    bottom.push((format!("◈ {live_key}"), live_color));
    if tier < 2 {
        bottom.push(("  ·  ".to_string(), colors.dim));
        bottom.push((app.config.lang.label().to_string(), colors.dim));
    }
    if tier == 0 {
        bottom.push(("  ·  ".to_string(), colors.dim));
        bottom.push((app.config.provider.label().to_string(), colors.dim));
    }
    let right_w = right_w.saturating_sub(1);
    let right_lines = vec![right_spans(&top, right_w), right_spans(&bottom, right_w)];
    f.render_widget(
        Paragraph::new(right_lines),
        Rect {
            x: inner.x + left_w as u16,
            width: right_w as u16,
            ..inner
        },
    );
}

fn right_spans(parts: &[(String, Color)], width: usize) -> Line<'static> {
    let total: usize = parts
        .iter()
        .map(|(text, _)| UnicodeWidthStr::width(text.as_str()))
        .sum();
    let mut spans = Vec::new();
    if total < width {
        spans.push(Span::raw(" ".repeat(width - total)));
    }
    let mut remaining = width;
    for (text, color) in parts {
        if remaining == 0 {
            break;
        }
        let clipped = clip(text, remaining);
        if clipped.is_empty() {
            break;
        }
        remaining = remaining.saturating_sub(UnicodeWidthStr::width(clipped.as_str()));
        spans.push(Span::styled(clipped, Style::default().fg(*color)));
    }
    Line::from(spans)
}

/// Reduce a provider error to one short, translatable phrase.
fn error_summary(app: &App, err: &str) -> String {
    let lower = err.to_ascii_lowercase();
    let key = if lower.contains("timed out") || lower.contains("timeout") {
        "timeout"
    } else {
        "network error"
    };
    t(app.lang(), key).to_string()
}

struct NowRow {
    label: &'static str,
    value: String,
    color: Color,
}

/// Current-observation rows for the NOW panel. The AQI band and UV band are
/// optional: when the panel is too narrow, keep the number and its colour
/// rather than clipping a word or touching the border.
fn now_metric_rows(app: &App, data: &WeatherData, colors: Palette, width: usize) -> Vec<NowRow> {
    let lang = app.lang();
    let units = app.units();
    let aqi = data.air.as_ref().map(|a| a.us_aqi);
    let cat = AqiCategory::from_aqi(aqi);
    let air_off = data.air.is_none() && app.config.air_provider == AirProvider::Off;
    let aqi_text = aqi.map(|v| format!("{v:.0}")).unwrap_or_else(|| "—".into());
    let aqi_color = if aqi.is_some() {
        colors.aqi(cat)
    } else {
        colors.dim
    };
    let mut rows = vec![
        NowRow {
            label: "HUM",
            value: format!("{:.0}%", data.current.humidity),
            color: colors.text,
        },
        NowRow {
            label: "WIND",
            value: wind(data.current.wind_speed, units),
            color: colors.text,
        },
        NowRow {
            label: "AIR",
            value: aqi_text.clone(),
            color: aqi_color,
        },
        NowRow {
            label: "UV",
            value: format!("{:.1}", data.current.uv),
            color: colors.temp,
        },
        NowRow {
            label: "VIS",
            value: visibility(data.current.visibility, units),
            color: colors.text,
        },
        NowRow {
            label: "PRESS",
            value: pressure(data.current.pressure, units),
            color: colors.text,
        },
    ];

    let gutter = rows
        .iter()
        .map(|r| width_of(t(lang, r.label)))
        .max()
        .unwrap_or(0);
    let avail = width.saturating_sub(2);
    let fits = |value: &str| gutter + 1 + width_of(value) <= avail;

    let air = if air_off {
        Some(format!("{} {}", aqi_text, t(lang, "OFF")))
    } else if aqi.is_some() {
        Some(format!("{} {}", aqi_text, t(lang, cat.key())))
    } else {
        None
    };
    if let Some(air) = air
        && fits(&air)
    {
        rows[2].value = air;
    }

    let uv = format!("{} {}", rows[3].value, uv_band(app, data.current.uv));
    if fits(&uv) {
        rows[3].value = uv;
    }
    rows
}

/// Today's high and low. The daily summary is authoritative, but a live
/// reading outside it still has to be shown.
fn now_high_low(data: &WeatherData, units: Units, lang: Lang) -> String {
    let high = data
        .current
        .temp
        .max(data.daily.first().map_or(data.current.temp, |d| d.tmax));
    let low = data
        .current
        .temp
        .min(data.daily.first().map_or(data.current.temp, |d| d.tmin));
    format!(
        "{} {}   {} {}",
        t(lang, "H"),
        temp_short(high, units),
        t(lang, "L"),
        temp_short(low, units)
    )
}

/// Condition and feels-like share one centred row. It is the widest text in
/// the panel at 80 columns, so the full reading gives way to the rounded one,
/// then to the condition alone, always keeping a one-cell margin.
fn now_condition_line(
    lang: Lang,
    cond: Condition,
    feels: f32,
    units: Units,
    colors: Palette,
    width: usize,
) -> Line<'static> {
    let condition = t(lang, cond.key()).to_string();
    let room = width.saturating_sub(2);
    let mut label = format!("{} {}", t(lang, "FEELS"), temp(feels, units));
    let mut combined = format!("{condition} · {label}");
    if width_of(&combined) > room {
        label = format!("{} {}", t(lang, "FEELS"), temp_short(feels, units));
        combined = format!("{condition} · {label}");
    }
    if width_of(&combined) > room {
        return Line::from(Span::styled(
            center(&clip(&condition, room), width),
            Style::default()
                .fg(colors.text)
                .add_modifier(Modifier::BOLD),
        ));
    }
    let pad = width.saturating_sub(width_of(&combined)) / 2;
    Line::from(vec![
        Span::raw(" ".repeat(pad)),
        Span::styled(
            condition,
            Style::default()
                .fg(colors.text)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" · ", Style::default().fg(colors.dim)),
        Span::styled(label, Style::default().fg(colors.secondary)),
    ])
}

fn draw_now(f: &mut Frame, app: &App, area: Rect, colors: Palette) {
    let block = panel(app, t(app.lang(), "NOW"), colors.accent, colors);
    let inner = block.inner(area);
    f.render_widget(block, area);
    let width = inner.width as usize;
    let Some(data) = app.active() else {
        let mut lines = Vec::new();
        if let Some(err) = app.errors.get(app.config.active).and_then(|e| e.as_ref()) {
            lines.push(Line::from(Span::styled(
                center(t(app.lang(), "OFFLINE"), width),
                Style::default().fg(colors.moderate),
            )));
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                center(&error_summary(app, err), width),
                Style::default().fg(colors.dim),
            )));
            lines.push(Line::from(Span::styled(
                center(&format!("[r] {}", t(app.lang(), "RETRY")), width),
                Style::default().fg(colors.accent),
            )));
        } else {
            let radar = loading_radar(app.config.ascii, app.tick);
            for line in radar {
                lines.push(Line::from(Span::styled(
                    center(&line, width),
                    Style::default().fg(colors.secondary),
                )));
            }
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                center(t(app.lang(), "loading"), width),
                Style::default().fg(colors.dim),
            )));
            lines.push(Line::from(Span::styled(
                center(t(app.lang(), "ACQUIRING SATELLITE"), width),
                Style::default().fg(colors.dim),
            )));
        }
        f.render_widget(Paragraph::new(lines), inner);
        return;
    };

    let cond = Condition::from_code(data.current.code);
    let icon = art::condition_icon_anim(
        cond,
        data.current.is_day,
        app.config.ascii,
        app.icon_frame(),
    );
    let lang = app.lang();
    let compact = inner.height < 15;
    let short_icon = inner.height < 18;
    let icon_color = if data.current.is_day {
        colors.temp
    } else {
        colors.secondary
    };
    let temp_style = Style::default()
        .fg(temp_color(data.current.temp, colors))
        .add_modifier(Modifier::BOLD);

    let mut top: Vec<Line<'static>> = Vec::new();
    let mut middle: Vec<Line<'static>> = Vec::new();
    if compact {
        // One compact glyph plus the current reading replaces the large art
        // when seven metric rows and the greeting must share eleven rows.
        let head = format!(
            "{} {}",
            compact_icon(cond, data.current.is_day, app.config.ascii),
            temp(data.current.temp, app.units())
        );
        top.push(Line::from(Span::styled(center(&head, width), temp_style)));
        top.push(now_condition_line(
            lang,
            cond,
            data.current.feels,
            app.units(),
            colors,
            width,
        ));
    } else {
        if short_icon {
            top.push(Line::from(Span::styled(
                center(
                    compact_icon(cond, data.current.is_day, app.config.ascii),
                    width,
                ),
                Style::default().fg(icon_color),
            )));
        } else {
            for line in &icon {
                top.push(Line::from(Span::styled(
                    center(line, width),
                    Style::default().fg(icon_color),
                )));
            }
        }
        let mut temp_art = art::big_temp_with(data.current.temp, app.units(), app.config.ascii);
        if temp_art.iter().any(|line| width_of(line) > width) {
            temp_art = art::big_temp_int(data.current.temp, app.units(), app.config.ascii);
        }
        if temp_art.iter().any(|line| width_of(line) > width) {
            temp_art = vec![temp(data.current.temp, app.units())];
        }
        for line in temp_art {
            middle.push(Line::from(Span::styled(center(&line, width), temp_style)));
        }

        middle.push(now_condition_line(
            lang,
            cond,
            data.current.feels,
            app.units(),
            colors,
            width,
        ));
    }

    let hl = now_high_low(data, app.units(), lang);

    let rows = now_metric_rows(app, data, colors, width);
    let gutter = rows
        .iter()
        .map(|r| width_of(t(lang, r.label)))
        .max()
        .unwrap_or(0);
    let block_w = rows
        .iter()
        .map(|r| gutter + 1 + width_of(&r.value))
        .max()
        .unwrap_or(0)
        .min(width);
    let left = width.saturating_sub(block_w) / 2;
    let mut metrics: Vec<Line<'static>> = Vec::new();
    metrics.push(Line::from(clip_spans(
        vec![
            Span::raw(" ".repeat(left)),
            Span::styled(hl, Style::default().fg(colors.dim)),
        ],
        width,
    )));
    for row in rows {
        metrics.push(Line::from(clip_spans(
            vec![
                Span::raw(" ".repeat(left)),
                Span::styled(
                    pad(t(lang, row.label), gutter),
                    Style::default().fg(colors.dim),
                ),
                Span::raw(" "),
                Span::styled(row.value, Style::default().fg(row.color)),
            ],
            width,
        )));
    }

    let greeting = astro::greeting_key(app.active_city().local_now().hour());
    // A centred line that exactly fills the inner width sits flush against
    // both borders; keep two spare cells so the greeting always breathes.
    let room = width.saturating_sub(2);
    let mut footer = format!("{}  ·  {}", t(lang, greeting), app.cursor_label());
    if width_of(&footer) > room {
        footer = t(lang, greeting).to_string();
    }
    if width_of(&footer) > room {
        footer = clip(&footer, room);
    }
    let greeting_line = Line::from(Span::styled(
        center(&footer, width),
        Style::default().fg(colors.accent),
    ));

    // Blank lines are a luxury: at 120x40 the mandatory content is exactly
    // 18 rows. Add separators only when the panel is taller.
    let mandatory = top.len() + middle.len() + metrics.len() + 1;
    let spare = (inner.height as usize).saturating_sub(mandatory);
    let mut lines = top;
    if spare > 0 {
        lines.push(Line::from(""));
    }
    lines.extend(middle);
    if spare > 1 {
        lines.push(Line::from(""));
    }
    lines.extend(metrics);
    if spare > 2 {
        lines.push(Line::from(""));
    }
    lines.push(greeting_line);
    lines.truncate(inner.height as usize);
    if inner.height as usize > lines.len() {
        let pad = (inner.height as usize - lines.len()) / 2;
        for _ in 0..pad {
            lines.insert(0, Line::from(""));
        }
    }
    f.render_widget(Paragraph::new(lines), inner);
}

/// One row in the details stage: a label, a primary value, and an optional
/// trailing note. Both value and note carry their own colour so the AQI band,
/// pressure trend, and feels-like delta keep their semantic tint. The marker
/// dot gives the eye a colour-coded anchor before it reads the label.
struct DetailCell {
    label: &'static str,
    value: String,
    note: String,
    color: Color,
    note_color: Color,
    marker: Color,
}

fn detail_cell(
    app: &App,
    cell: &DetailCell,
    colors: Palette,
    value_w: usize,
) -> Vec<Span<'static>> {
    let text = t(app.lang(), cell.label);
    let label = pad(text, 6);
    // A translated label can be wider than the six-cell gutter; keep one
    // separating space so the value never touches the word.
    let gap = if width_of(text) >= 6 { " " } else { "" };
    let marker = if app.config.ascii { 'o' } else { '●' };
    // Keep values in a shared column so the notes start on one line. Long
    // values (sun times, moon phase) simply push past it.
    let value_pad = value_w.saturating_sub(width_of(&cell.value));
    let mut spans = vec![
        Span::styled(format!("  {marker} "), Style::default().fg(cell.marker)),
        Span::styled(format!("{label}{gap}"), Style::default().fg(colors.dim)),
        Span::styled(
            format!("{}{}", cell.value, " ".repeat(value_pad)),
            Style::default().fg(cell.color).add_modifier(Modifier::BOLD),
        ),
    ];
    if !cell.note.is_empty() {
        spans.push(Span::styled(
            format!("  {}", cell.note),
            Style::default().fg(cell.note_color),
        ));
    }
    spans
}

/// Crop a coloured span list to a terminal cell width without losing the
/// colour of the surviving prefix. `fit` works on plain strings; the details
/// grid needs the same guarantee while keeping its semantic colours.
fn clip_spans(spans: Vec<Span<'static>>, width: usize) -> Vec<Span<'static>> {
    let mut out = Vec::new();
    let mut used = 0;
    for span in spans {
        if used >= width {
            break;
        }
        let w = width_of(&span.content);
        if used + w <= width {
            used += w;
            out.push(span);
        } else {
            let clipped = clip(&span.content, width - used);
            if !clipped.is_empty() {
                out.push(Span::styled(clipped, span.style));
            }
            break;
        }
    }
    out
}

fn detail_cells(app: &App, data: &WeatherData, colors: Palette, wide: bool) -> Vec<DetailCell> {
    let aqi = data.air.as_ref().map(|a| a.us_aqi);
    let cat = AqiCategory::from_aqi(aqi);
    let air_off = data.air.is_none() && app.config.air_provider == AirProvider::Off;
    let cat_key = if air_off { "OFF" } else { cat.key() };
    let aqi_text = aqi.map(|v| format!("{v:.0}")).unwrap_or_else(|| "—".into());
    let aqi_color = colors.aqi(cat);

    let air_pm = match &data.air {
        Some(air) => format!("{:.0} µg/m³", air.pm25),
        None => if air_off { t(app.lang(), "OFF") } else { "—" }.to_string(),
    };
    let air_note = match &data.air {
        Some(air) => format!("PM10 {:.0}", air.pm10),
        None => String::new(),
    };

    let diff = data.current.feels - data.current.temp;
    // A temperature difference scales by 9/5 without the +32 offset.
    let diff = if app.units() == Units::Imperial {
        diff * 9.0 / 5.0
    } else {
        diff
    };
    let delta = format!("{}{:.1}°", if diff < 0.0 { "▼" } else { "▲" }, diff.abs());
    let delta_color = if diff < 0.0 {
        colors.secondary
    } else {
        colors.hot
    };

    let bft = beaufort(data.current.wind_speed);
    let wind_note = if wide {
        format!(
            "{} {} {} · Bft {bft}",
            t(app.lang(), "FROM"),
            dir16(data.current.wind_dir),
            art::wind_arrow(data.current.wind_dir)
        )
    } else {
        format!(
            "{} {} Bft {bft}",
            dir16(data.current.wind_dir),
            art::wind_arrow(data.current.wind_dir)
        )
    };

    let uv = data.current.uv;
    let pressure_trend = pressure_trend(data);
    let (trend_key, trend_color) = match pressure_trend {
        Some(v) if v > 1.0 => ("RISING", colors.good),
        Some(v) if v < -1.0 => ("FALLING", colors.unhealthy),
        _ => ("STEADY", colors.dim),
    };

    let date = data
        .daily
        .get(app.selected_day)
        .map(|d| d.date)
        .unwrap_or_else(|| app.active_city().local_now().date_naive());
    let day = data.daily.get(app.selected_day);
    let sun = astro::sun_times(date, app.active_city());
    let rise = day
        .and_then(|d| d.sunrise.clone())
        .or(sun.sunrise)
        .unwrap_or_else(|| "—".into());
    let set = day
        .and_then(|d| d.sunset.clone())
        .or(sun.sunset)
        .unwrap_or_else(|| "—".into());
    let sun_text = if rise == "—" && set == "—" {
        t(app.lang(), "POLAR NIGHT").to_string()
    } else if wide {
        format!("{rise} → {set}")
    } else {
        format!("{rise}-{set}")
    };

    let moon = moon_for_date(app, date);
    let moon_text = if wide {
        format!(
            "{} {:.0}%",
            t(app.lang(), astro::moon_name_key(moon.fraction)),
            moon.illumination * 100.0
        )
    } else {
        format!(
            "{} {:.0}%",
            art::moon_glyph(moon),
            moon.illumination * 100.0
        )
    };

    let cells = vec![
        DetailCell {
            label: "AQI",
            value: aqi_text,
            note: t(app.lang(), cat_key).to_string(),
            color: aqi_color,
            note_color: aqi_color,
            marker: aqi_color,
        },
        DetailCell {
            label: "PM2.5",
            value: air_pm,
            note: air_note,
            color: colors.text,
            note_color: colors.dim,
            marker: colors.accent,
        },
        DetailCell {
            label: "FEELS",
            value: temp(data.current.feels, app.units()),
            note: delta,
            color: colors.secondary,
            note_color: delta_color,
            marker: colors.secondary,
        },
        DetailCell {
            label: "WIND",
            value: wind(data.current.wind_speed, app.units()),
            note: wind_note,
            color: colors.text,
            note_color: colors.accent,
            marker: colors.accent,
        },
        DetailCell {
            label: "GUSTS",
            value: wind(data.current.gust, app.units()),
            note: format!("Bft {bft}"),
            color: colors.text,
            note_color: colors.dim,
            marker: colors.secondary,
        },
        DetailCell {
            label: "SUN",
            value: sun_text,
            note: String::new(),
            color: colors.temp,
            note_color: colors.dim,
            marker: colors.temp,
        },
        DetailCell {
            label: "MOON",
            value: moon_text,
            note: String::new(),
            color: colors.secondary,
            note_color: colors.dim,
            marker: colors.secondary,
        },
        DetailCell {
            label: "UV",
            value: format!("{uv:.1}"),
            note: uv_band(app, uv),
            color: colors.temp,
            note_color: colors.dim,
            marker: colors.temp,
        },
        DetailCell {
            label: "VIS",
            value: visibility(data.current.visibility, app.units()),
            note: String::new(),
            color: colors.text,
            note_color: colors.dim,
            marker: colors.secondary,
        },
        DetailCell {
            label: "PRESS",
            value: pressure(data.current.pressure, app.units()),
            note: if wide {
                format!(
                    "{} {}",
                    trend_arrow(pressure_trend),
                    t(app.lang(), trend_key)
                )
            } else {
                trend_arrow(pressure_trend).to_string()
            },
            color: colors.text,
            note_color: trend_color,
            marker: trend_color,
        },
    ];
    cells
}

struct StripCell {
    label: String,
    value: String,
}

struct DetailsStrip {
    cells: Vec<StripCell>,
    highlight: Option<usize>,
    unit: &'static str,
}

/// Whole-day values for the rotating readout. Hourly stages walk the local
/// day; `WEEK` uses its natural seven-day span. The highlighted cell is the
/// cursor hour (or the selected day), and every other cell fades toward `dim`
/// with distance from it, so the near hours stay legible and the far ends
/// recede like a btop history graph.
fn details_strip_data(app: &App, data: &WeatherData, stage: Stage) -> Option<DetailsStrip> {
    let units = app.units();
    let ascii = app.config.ascii;
    let missing = if ascii { "-" } else { "—" };
    let temp_unit = if units == Units::Imperial {
        "°F"
    } else {
        "°C"
    };
    if stage == Stage::Week {
        let cells: Vec<StripCell> = data
            .daily
            .iter()
            .take(7)
            .enumerate()
            .map(|(index, day)| {
                let mean = data
                    .mean_temp_for_day(index)
                    .unwrap_or((day.tmax + day.tmin) / 2.0);
                StripCell {
                    label: format!("{:02}", day.date.day()),
                    value: strip_number(display_value(mean, Stage::Temp, units), 0),
                }
            })
            .collect();
        if cells.is_empty() {
            return None;
        }
        return Some(DetailsStrip {
            highlight: (app.selected_day < cells.len()).then_some(app.selected_day),
            cells,
            unit: temp_unit,
        });
    }

    let date = data.daily.get(app.selected_day)?.date;
    let city = app.active_city();
    let highlight = app.cursor_fraction().floor().clamp(0.0, 23.0) as usize;
    let mut cells = Vec::with_capacity(24);
    for hour in 0..24u32 {
        let point = data.hour(app.selected_day, hour);
        let value = match stage {
            Stage::Temp => point
                .map(|p| strip_number(display_value(p.temp, stage, units), 0))
                .unwrap_or_else(|| missing.to_string()),
            Stage::Rain => point
                .map(|p| strip_number(p.precip_prob, 0))
                .unwrap_or_else(|| missing.to_string()),
            Stage::Wind => point
                .map(|p| strip_number(display_value(p.wind_speed, stage, units), 0))
                .unwrap_or_else(|| missing.to_string()),
            Stage::Dir => point
                .map(|p| strip_wind_arrow(p.wind_dir, ascii))
                .unwrap_or_else(|| missing.to_string()),
            Stage::Moon => {
                let altitude = date
                    .and_hms_opt(hour, 0, 0)
                    .map(|naive| city.local_datetime(naive).with_timezone(&Utc))
                    .map(|at| astro::moon_position(at, city).altitude_deg);
                altitude
                    .map(|v| strip_number(v as f32, 0))
                    .unwrap_or_else(|| missing.to_string())
            }
            Stage::Sun => strip_number(astro::solar_elevation(date, city, hour as f64) as f32, 0),
            Stage::Air => point
                .and_then(|p| p.aqi)
                .filter(|v| v.is_finite())
                .map(|v| strip_number(v, 0))
                .unwrap_or_else(|| missing.to_string()),
            Stage::Uv => point
                .map(|p| strip_number(p.uv, 1))
                .unwrap_or_else(|| missing.to_string()),
            Stage::Vis => point
                .map(|p| strip_number(display_value(p.visibility, stage, units), 0))
                .unwrap_or_else(|| missing.to_string()),
            Stage::Press => point
                .map(|p| {
                    let decimals = if units == Units::Imperial { 2 } else { 0 };
                    strip_number(display_value(p.pressure, stage, units), decimals)
                })
                .unwrap_or_else(|| missing.to_string()),
            Stage::Details | Stage::Week => String::new(),
        };
        cells.push(StripCell {
            label: format!("{hour:02}"),
            value,
        });
    }
    let unit = match stage {
        Stage::Temp => temp_unit,
        Stage::Rain => "%",
        Stage::Wind => {
            if units == Units::Imperial {
                "mph"
            } else {
                "km/h"
            }
        }
        Stage::Dir => "",
        Stage::Moon | Stage::Sun => {
            if app.lang() == Lang::Zh {
                "高度 °"
            } else {
                "ELEV °"
            }
        }
        Stage::Air => "AQI",
        Stage::Uv => "UVI",
        Stage::Vis => {
            if units == Units::Imperial {
                "mi"
            } else {
                "km"
            }
        }
        Stage::Press => {
            if units == Units::Imperial {
                "inHg"
            } else {
                "hPa"
            }
        }
        Stage::Details | Stage::Week => temp_unit,
    };
    Some(DetailsStrip {
        cells,
        highlight: Some(highlight),
        unit,
    })
}

/// Render the whole-day strip as a value row and an hour ruler. Columns are
/// sampled uniformly from the start of the span, but the cursor hour and the
/// final hour are inserted when they fall between samples, so the current
/// moment and the end of the day are always visible.
fn render_details_strip(strip: &DetailsStrip, width: usize, colors: Palette) -> Vec<Line<'static>> {
    let total = strip.cells.len();
    if total == 0 {
        return Vec::new();
    }
    let value_w = strip
        .cells
        .iter()
        .map(|cell| width_of(&cell.value))
        .max()
        .unwrap_or(1);
    let label_w = strip
        .cells
        .iter()
        .map(|cell| width_of(&cell.label))
        .max()
        .unwrap_or(2);
    let inner_w = value_w.max(label_w).max(2);
    let base_cell = inner_w + 1;
    let available = width.saturating_sub(2);
    let mut step = total;
    let mut columns: Vec<usize> = Vec::new();
    for candidate in [1usize, 2, 3, 4, 6, 8, 12, 24] {
        if candidate > total {
            break;
        }
        let mut candidates: Vec<usize> = (0..total).step_by(candidate).collect();
        if let Some(hour) = strip.highlight
            && !candidates.contains(&hour)
        {
            candidates.push(hour);
            candidates.sort_unstable();
        }
        // Keep both ends of the span visible: a sampled day should still read
        // from its first hour to its last.
        if total > 1 && !candidates.contains(&(total - 1)) {
            candidates.push(total - 1);
            candidates.sort_unstable();
        }
        if candidates.len() * base_cell <= available {
            step = candidate;
            columns = candidates;
            break;
        }
    }
    if columns.is_empty() {
        // Even one column per cell does not fit: show the highlighted hour.
        let column = strip.highlight.unwrap_or(0).min(total - 1);
        columns.push(column);
    }
    let cell_w = base_cell.max(available / columns.len()).min(base_cell + 2);
    let label_stride = if columns.len() <= 7 {
        1
    } else if step == 1 && cell_w >= 3 {
        3
    } else {
        1
    };
    let gap = cell_w.saturating_sub(inner_w);
    let mut values = vec![Span::raw("  ")];
    let mut ruler = vec![Span::raw("  ")];
    for (column, &cell_index) in columns.iter().enumerate() {
        let cell = &strip.cells[cell_index];
        let current = strip.highlight == Some(cell_index);
        let distance = strip
            .highlight
            .map(|h| h.abs_diff(cell_index))
            .unwrap_or(usize::MAX);
        let value_style = if current {
            Style::default()
                .fg(colors.accent)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(fade_color(colors, distance))
        };
        values.push(Span::styled(
            format!("{}{}", pad_left(&cell.value, inner_w), " ".repeat(gap)),
            value_style,
        ));
        let show_label = current || column % label_stride == 0 || cell_index == total - 1;
        let label = if show_label { cell.label.as_str() } else { "" };
        let label_style = if current {
            Style::default()
                .fg(colors.accent)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(colors.dim)
        };
        ruler.push(Span::styled(
            format!("{}{}", pad_left(label, inner_w), " ".repeat(gap)),
            label_style,
        ));
    }
    vec![Line::from(values), Line::from(ruler)]
}

fn fade_color(colors: Palette, distance: usize) -> Color {
    // Twelve hours is far enough for the ends of a day to disappear into the
    // panel without making the middle of the strip hard to read.
    let t = (distance as f32 / 12.0).clamp(0.0, 1.0);
    match (colors.text, colors.dim) {
        (Color::Rgb(tr, tg, tb), Color::Rgb(dr, dg, db)) => {
            let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
            Color::Rgb(mix(tr, dr), mix(tg, dg), mix(tb, db))
        }
        _ => colors.dim,
    }
}

fn strip_number(value: f32, decimals: usize) -> String {
    if !value.is_finite() {
        return String::new();
    }
    let text = format!("{value:.decimals$}");
    // `-0` is a formatting artifact, never a reading.
    if text.starts_with("-0") && text[1..].parse::<f32>() == Ok(0.0) {
        text[1..].to_string()
    } else {
        text
    }
}

fn strip_wind_arrow(deg: f32, ascii: bool) -> String {
    let arrow = crate::model::wind_arrow(deg);
    if !ascii {
        return arrow.to_string();
    }
    match arrow {
        '↑' => "^",
        '↗' | '→' => ">",
        '↘' | '↓' => "v",
        '↙' | '←' => "<",
        '↖' => "^",
        _ => "?",
    }
    .to_string()
}

/// The rotating numeric strip under the two details columns. The tab order
/// defines the sequence, and `details_rotate_secs` controls how long each
/// metric stays on screen. The heading doubles as the indicator of where we
/// are in the cycle, so no extra footer key is needed.
fn details_readout(
    app: &App,
    data: &WeatherData,
    colors: Palette,
    width: usize,
    height: usize,
) -> Vec<Line<'static>> {
    if height == 0 {
        return Vec::new();
    }
    let stage = app.details_readout_stage();
    let strip = details_strip_data(app, data, stage);
    let index = app.details_readout_index();
    let total = Stage::READOUT.len();
    let period = app.config.details_rotate_secs.max(1);
    let elapsed = app.stage_changed.elapsed().as_secs();
    let remain = period.saturating_sub(elapsed % period);
    let marker = if app.config.ascii { "|" } else { "▌" };
    let unit = strip
        .as_ref()
        .map(|strip| strip.unit)
        .filter(|unit| !unit.is_empty())
        .map(|unit| format!(" {unit}"))
        .unwrap_or_default();
    let left = format!(
        "  {marker} {} · {}{unit} ",
        t(app.lang(), "READOUT"),
        stage_tab_label(app.lang(), stage)
    );
    let right = format!("{}/{}  {remain:02}s ", index + 1, total);
    let rule = if app.config.ascii { "-" } else { "─" };
    let fill = width.saturating_sub(width_of(&left) + width_of(&right) + 2);
    let mut out = vec![Line::from(vec![
        Span::styled(
            left,
            Style::default()
                .fg(colors.accent)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(rule.repeat(fill), Style::default().fg(colors.dim)),
        Span::raw(" "),
        Span::styled(right, Style::default().fg(colors.secondary)),
    ])];
    let detail = || {
        Line::from(Span::styled(
            stage_readout(app, stage, app.selected_day, width),
            Style::default().fg(colors.text),
        ))
    };
    let summary = || numbers_day_summary(app, data, stage, width, colors);
    if height >= 5
        && let Some(strip) = &strip
    {
        out.push(detail());
        if height >= 6 {
            out.push(Line::from(""));
        }
        out.extend(render_details_strip(strip, width, colors));
        if let Some(line) = summary() {
            out.push(line);
        }
    } else if height >= 3
        && let Some(strip) = &strip
    {
        out.extend(render_details_strip(strip, width, colors));
        if height >= 4 {
            if let Some(line) = summary() {
                out.push(line);
            } else {
                out.push(detail());
            }
        }
    } else if height >= 2 {
        out.push(detail());
        if height >= 3
            && let Some(line) = summary()
        {
            out.push(line);
        }
    }
    out.truncate(height);
    out
}

/// The heading for the embedded stage preview. It carries the rotating
/// metric, and the countdown that used to sit on the numeric-strip header.
fn details_preview_header(app: &App, colors: Palette, width: usize) -> Line<'static> {
    let stage = app.details_readout_stage();
    let index = app.details_readout_index();
    let total = Stage::READOUT.len();
    let period = app.config.details_rotate_secs.max(1);
    let elapsed = app.stage_changed.elapsed().as_secs();
    let remain = period.saturating_sub(elapsed % period);
    let marker = if app.config.ascii { "|" } else { "▌" };
    let left = format!(
        "  {marker} {} · {} ",
        t(app.lang(), "READOUT"),
        t(app.lang(), stage_title(stage))
    );
    let right = format!("{}/{}  {remain:02}s ", index + 1, total);
    let rule = if app.config.ascii { "-" } else { "─" };
    let fill = width.saturating_sub(width_of(&left) + width_of(&right) + 2);
    Line::from(vec![
        Span::styled(
            left,
            Style::default()
                .fg(colors.accent)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(rule.repeat(fill), Style::default().fg(colors.border)),
        Span::raw(" "),
        Span::styled(right, Style::default().fg(colors.secondary)),
    ])
}

fn centered_note(text: &str, width: usize, color: Color) -> Line<'static> {
    Line::from(Span::styled(
        center(text, width),
        Style::default().fg(color),
    ))
}

/// Center a short block in the preview body. Unavailable data (offline, AQ
/// turned off) would otherwise sit at the top and leave the bottom of the
/// panel looking unfinished.
fn centered_block(lines: Vec<Line<'static>>, height: usize) -> Vec<Line<'static>> {
    if lines.is_empty() || lines.len() >= height {
        return lines;
    }
    let top = (height - lines.len()) / 2;
    let mut out = Vec::with_capacity(height);
    out.extend(std::iter::repeat_with(|| Line::from("")).take(top));
    out.extend(lines);
    out.resize_with(height, || Line::from(""));
    out
}

/// A whole stage page compressed into the bottom of `DETAILS`: chart, axis,
/// hourly ribbon, readout, and scrubber when the height allows, with the
/// moon and week pages using their own compact bodies.
fn details_stage_preview(
    app: &App,
    colors: Palette,
    width: usize,
    height: usize,
) -> Vec<Line<'static>> {
    if height == 0 {
        return Vec::new();
    }
    let stage = app.details_readout_stage();
    let mut out = vec![details_preview_header(app, colors, width)];
    let body_h = height.saturating_sub(1);
    if body_h == 0 {
        return out;
    }
    let Some(data) = app.active() else {
        let (text, color) = match app.errors.get(app.config.active).and_then(|e| e.as_ref()) {
            Some(err) => (
                format!(
                    "{} · {}  [r] {}",
                    t(app.lang(), "OFFLINE"),
                    error_summary(app, err),
                    t(app.lang(), "RETRY")
                ),
                colors.moderate,
            ),
            None => (t(app.lang(), "loading").to_string(), colors.dim),
        };
        let mut body = centered_block(vec![centered_note(&text, width, color)], body_h);
        out.append(&mut body);
        out.truncate(height);
        return out;
    };
    match stage {
        Stage::Moon => {
            // The body already carries rise/set and next full; a readout only
            // joins it when there is a spare row.
            let with_readout = body_h >= 10;
            let moon_h = body_h.saturating_sub(usize::from(with_readout));
            out.extend(moon_body(app, colors, width, moon_h));
            if with_readout {
                out.push(Line::from(Span::styled(
                    stage_readout(app, stage, app.selected_day, width),
                    Style::default().fg(colors.text),
                )));
            }
        }
        Stage::Week => {
            let body = week_body(app, width, body_h, colors);
            let used = body.len();
            out.extend(body);
            if used < body_h {
                out.push(Line::from(Span::styled(
                    stage_readout(app, stage, app.selected_day, width),
                    Style::default().fg(colors.text),
                )));
            }
        }
        _ => out.extend(details_chart_preview(
            app, data, colors, width, body_h, stage,
        )),
    }
    out.truncate(height);
    out
}

/// Chart stages in the preview keep the same ingredients as their full page.
/// The height budget decides whether the ribbon gets its sky row and whether
/// the scrubber fits; the chart always gets at least two rows.
fn details_chart_preview(
    app: &App,
    data: &WeatherData,
    colors: Palette,
    width: usize,
    height: usize,
    stage: Stage,
) -> Vec<Line<'static>> {
    if stage == Stage::Air && data.air.is_none() {
        return centered_block(
            vec![
                centered_note(t(app.lang(), "AIR QUALITY OFF"), width, colors.moderate),
                centered_note(t(app.lang(), "TURN IT ON IN SETTINGS"), width, colors.dim),
            ],
            height,
        );
    }
    let date = data
        .daily
        .get(app.selected_day)
        .map(|d| d.date)
        .unwrap_or_else(|| app.active_city().local_now().date_naive());
    let chart = stage_chart_data(app, data, stage, app.selected_day, date);
    let show_readout = height >= 2;
    let show_scrub = height >= 5;
    let ribbon_rows = if height >= 9 {
        3
    } else if height >= 7 {
        2
    } else {
        0
    };
    let reserved = 1 + usize::from(show_readout) + usize::from(show_scrub) + ribbon_rows;
    let mut chart_h = height.saturating_sub(reserved).max(2);
    let mut out = Vec::new();
    if stage == Stage::Sun && chart_h >= 5 {
        out.push(centered_note(
            &sun_summary(app, data, app.selected_day, date),
            width,
            colors.dim,
        ));
        chart_h -= 1;
    }
    let (chart_lines, pad, chart_w) = stage_chart_lines(app, data, colors, width, chart_h, &chart);
    out.extend(chart_lines);
    if ribbon_rows > 0 {
        out.extend(hourly_ribbon(
            app,
            data,
            RibbonSpec {
                day: app.selected_day,
                stage,
                plot_w: chart_w,
                pad,
                full: false,
                sky: ribbon_rows >= 3,
            },
            colors,
        ));
    }
    if show_readout {
        out.push(Line::from(Span::styled(
            stage_readout(app, stage, app.selected_day, width),
            Style::default().fg(colors.text),
        )));
    }
    if show_scrub {
        let scrub = chart::scrubber(
            width.saturating_sub(2).min(54),
            app.cursor_fraction(),
            app.config.ascii,
        );
        out.push(Line::from(Span::styled(
            format!("  {scrub}"),
            Style::default().fg(colors.secondary),
        )));
    }
    out.truncate(height);
    out
}

fn detail_section(app: &App, key: &'static str, width: usize, colors: Palette) -> Line<'static> {
    let label = t(app.lang(), key);
    let rule = if app.config.ascii { "-" } else { "─" };
    let fill = width.saturating_sub(width_of(label) + 5);
    Line::from(vec![
        Span::styled(
            format!("  {} ", if app.config.ascii { "|" } else { "▌" }),
            Style::default().fg(colors.accent),
        ),
        Span::styled(
            label.to_string(),
            Style::default()
                .fg(colors.accent)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!(" {}", rule.repeat(fill)),
            Style::default().fg(colors.dim),
        ),
    ])
}

fn details_body(app: &App, colors: Palette, width: usize, height: usize) -> Vec<Line<'static>> {
    let Some(data) = app.active() else {
        let (text, color) = match app.errors.get(app.config.active).and_then(|e| e.as_ref()) {
            Some(err) => (
                format!(
                    "{} · {}  [r] {}",
                    t(app.lang(), "OFFLINE"),
                    error_summary(app, err),
                    t(app.lang(), "RETRY")
                ),
                colors.moderate,
            ),
            None => (t(app.lang(), "loading").to_string(), colors.dim),
        };
        return vec![Line::from(Span::styled(
            center(&text, width),
            Style::default().fg(color),
        ))];
    };
    if height == 0 {
        return Vec::new();
    }
    let mut lines: Vec<Line<'static>> = Vec::new();
    let two_col = width >= 48;
    let gutter = 2;
    let left_w = width.saturating_sub(gutter) / 2;
    let right_w = width.saturating_sub(gutter + left_w);
    // A shared value column gives the notes a single left edge. On a narrow
    // panel there is no room for it, so values flow naturally instead.
    let value_w = if left_w >= 34 { 8 } else { 0 };
    // Long notes ("FROM E ... · Bft 2", full moon phases) only fit when the
    // column is wide. Keep the compact variants otherwise, rather than letting
    // clip_spans cut a note mid-word.
    let notes_wide = left_w >= 36;
    let cells = detail_cells(app, data, colors, notes_wide);
    if two_col {
        let (air, sky) = cells.split_at(5);
        let headers = height >= 11;
        if headers {
            let mut spans = detail_section(app, "AIR & WIND", left_w, colors).spans;
            let used: usize = spans.iter().map(|s| width_of(&s.content)).sum();
            if used < left_w {
                spans.push(Span::raw(" ".repeat(left_w - used)));
            }
            spans.push(Span::raw(" ".repeat(gutter)));
            spans.extend(detail_section(app, "SKY & LIGHT", right_w, colors).spans);
            lines.push(Line::from(spans));
        }
        for i in 0..air.len().max(sky.len()) {
            let mut spans = if let Some(cell) = air.get(i) {
                clip_spans(detail_cell(app, cell, colors, value_w), left_w)
            } else {
                Vec::new()
            };
            let used: usize = spans.iter().map(|s| width_of(&s.content)).sum();
            if used < left_w {
                spans.push(Span::raw(" ".repeat(left_w - used)));
            }
            spans.push(Span::raw(" ".repeat(gutter)));
            if let Some(cell) = sky.get(i) {
                spans.extend(clip_spans(detail_cell(app, cell, colors, value_w), right_w));
            }
            lines.push(Line::from(spans));
        }
    } else {
        for cell in &cells {
            lines.push(Line::from(clip_spans(
                detail_cell(app, cell, colors, value_w),
                width,
            )));
        }
    }

    // With enough room below the two metric columns, promote the rotating
    // readout into a real stage preview: the same chart, ribbon, readout, and
    // scrubber the dedicated stage page shows. Short panels keep the numeric
    // strip, which packs the day into two rows.
    let remaining = height.saturating_sub(lines.len());
    if remaining >= 5 {
        lines.extend(details_stage_preview(app, colors, width, remaining));
    } else {
        lines.extend(details_readout(app, data, colors, width, remaining));
    }
    lines.truncate(height);
    lines
}

fn draw_details_stage(f: &mut Frame, app: &App, inner: Rect, colors: Palette) {
    let width = inner.width as usize;
    let height = inner.height as usize;
    let mut lines = vec![stage_tabs(app, colors, width)];
    let day_label = app
        .active()
        .and_then(|d| d.daily.get(app.selected_day))
        .map(|d| {
            format!(
                "{} {}",
                weekday(app.lang(), weekday_key(d.date)),
                d.date.format("%d")
            )
        })
        .unwrap_or_else(|| "—".into());
    let title = format!(
        "  {} · {}",
        t(app.lang(), stage_title(Stage::Details)),
        day_label
    );
    lines.push(Line::from(Span::styled(
        lr(&title, "", width.saturating_sub(1)),
        Style::default().fg(colors.secondary),
    )));
    // No spacer row: the section rule under the title already separates the
    // header from the metric grid, and the freed row goes to the stage
    // preview at the bottom.
    let body_h = height.saturating_sub(2);
    lines.extend(details_body(app, colors, width, body_h));
    lines.truncate(height);
    f.render_widget(Paragraph::new(lines), inner);
}

fn table_metrics(width: usize, columns: usize) -> (usize, bool) {
    let gaps = columns.saturating_sub(1);
    let cell = width.saturating_sub(gaps).max(4) / columns.max(1);
    let value_w = cell.saturating_sub(2).clamp(4, 7);
    let annotation = cell >= 9 && width >= 64;
    (value_w, annotation)
}

fn stage_tab_label(lang: crate::i18n::Lang, stage: Stage) -> &'static str {
    if lang == crate::i18n::Lang::Zh {
        return match stage {
            Stage::Details => "详情",
            Stage::Temp => "温度",
            Stage::Rain => "降水",
            Stage::Wind => "风",
            Stage::Dir => "风向",
            Stage::Moon => "月相",
            Stage::Sun => "日照",
            Stage::Air => "空气",
            Stage::Uv => "紫外线",
            Stage::Vis => "能见度",
            Stage::Press => "气压",
            Stage::Week => "周曲线",
        };
    }
    stage.label()
}

fn stage_tab_tiny(lang: crate::i18n::Lang, stage: Stage) -> &'static str {
    if lang == crate::i18n::Lang::Zh {
        return match stage {
            Stage::Details => "详",
            Stage::Temp => "温",
            Stage::Rain => "雨",
            Stage::Wind => "风",
            Stage::Dir => "向",
            Stage::Moon => "月",
            Stage::Sun => "日",
            Stage::Air => "气",
            Stage::Uv => "紫",
            Stage::Vis => "见",
            Stage::Press => "压",
            Stage::Week => "周",
        };
    }
    // English tabs also need a shorter form: at 80 columns the full twelve
    // labels do not fit once the panel loses the old details column.
    match stage {
        Stage::Details => "DET",
        Stage::Temp => "TMP",
        Stage::Rain => "RAN",
        Stage::Wind => "WND",
        Stage::Dir => "DIR",
        Stage::Moon => "MON",
        Stage::Sun => "SUN",
        Stage::Air => "AIR",
        Stage::Uv => "UV",
        Stage::Vis => "VIS",
        Stage::Press => "PRS",
        Stage::Week => "WK",
    }
}

fn tabs_width(labels: &[&str], active: usize, padded: bool, sep: &str, lead: usize) -> usize {
    let mut total = lead;
    for (i, label) in labels.iter().enumerate() {
        total += if i == active || padded {
            width_of(label) + 2
        } else {
            width_of(label)
        };
        if i + 1 < labels.len() {
            total += width_of(sep);
        }
    }
    total
}

fn tab_line(
    app: &App,
    colors: Palette,
    labels: &[&'static str],
    padded: bool,
    sep: &'static str,
    lead: usize,
) -> Line<'static> {
    let mut spans: Vec<Span<'static>> = Vec::new();
    if lead > 0 {
        spans.push(Span::raw(" ".repeat(lead)));
    }
    let active_idx = Stage::ALL.iter().position(|s| *s == app.stage).unwrap_or(0);
    for (i, stage) in Stage::ALL.iter().enumerate() {
        let active = *stage == app.stage;
        let label = labels[i];
        let text = if active {
            format!("[{label}]")
        } else if padded {
            format!(" {label} ")
        } else {
            label.to_string()
        };
        spans.push(Span::styled(
            text,
            if active {
                Style::default()
                    .fg(colors.accent)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(colors.dim)
            },
        ));
        if i + 1 < Stage::ALL.len() {
            spans.push(Span::raw(sep));
        }
    }
    let _ = active_idx;
    Line::from(spans)
}

fn stage_tabs(app: &App, colors: Palette, width: usize) -> Line<'static> {
    let lang = app.lang();
    let active = Stage::ALL.iter().position(|s| *s == app.stage).unwrap_or(0);
    let full: Vec<&'static str> = Stage::ALL
        .iter()
        .map(|s| stage_tab_label(lang, *s))
        .collect();
    let tiny: Vec<&'static str> = Stage::ALL
        .iter()
        .map(|s| stage_tab_tiny(lang, *s))
        .collect();
    if tabs_width(&full, active, true, " ", 2) <= width {
        return tab_line(app, colors, &full, true, " ", 2);
    }
    if tabs_width(&full, active, false, " ", 1) <= width {
        return tab_line(app, colors, &full, false, " ", 1);
    }
    if tabs_width(&tiny, active, false, " ", 1) <= width {
        return tab_line(app, colors, &tiny, false, " ", 1);
    }
    let label = full[active];
    let text = format!("◀ [{label}] ▶");
    let clipped = clip(&text, width);
    Line::from(Span::styled(
        clipped,
        Style::default()
            .fg(colors.accent)
            .add_modifier(Modifier::BOLD),
    ))
}

fn draw_stage(f: &mut Frame, app: &App, area: Rect, colors: Palette) {
    let panel_key = if app.stage == Stage::Details {
        "DETAILS"
    } else {
        "STAGE"
    };
    let block = panel(app, t(app.lang(), panel_key), colors.accent, colors);
    let inner = block.inner(area);
    f.render_widget(block, area);
    let width = inner.width as usize;
    let height = inner.height as usize;
    if width < 20 || height < 8 {
        return;
    }
    draw_stage_body(f, app, inner, colors);
}

fn draw_stage_body(f: &mut Frame, app: &App, inner: Rect, colors: Palette) {
    let width = inner.width as usize;
    let height = inner.height as usize;
    if app.stage == Stage::Details {
        draw_details_stage(f, app, inner, colors);
        return;
    }
    let compact = width < 50 || height < 14;
    let effective = app.stage;
    let ascii = app.config.ascii;
    let mut lines: Vec<Line<'static>> = Vec::new();

    lines.push(stage_tabs(app, colors, width));

    let day = app.selected_day;
    let day_info = app.active().and_then(|d| d.daily.get(day));
    let day_label = day_info
        .map(|d| {
            format!(
                "{} {}",
                weekday(app.lang(), weekday_key(d.date)),
                d.date.format("%d")
            )
        })
        .unwrap_or_else(|| "—".into());
    let title = format!(
        "  {} · {}  [{}]",
        t(app.lang(), stage_title(effective)),
        day_label,
        t(app.lang(), app.view.label())
    );
    let day_based = app.day_based();
    let mut right = if day_based {
        // Time-of-day has no meaning on the moon or weekly pages; the title
        // already carries the selected date, so leave the right side clear.
        String::new()
    } else if effective == Stage::Dir {
        // The direction chart's second page is the compass, so name the
        // destination here even on widths where the footer drops the hint.
        format!("{} · [i] {}", app.cursor_label(), t(app.lang(), "COMPASS"))
    } else {
        format!(
            "{} · {}",
            app.cursor_label(),
            if app.cursor_now {
                t(app.lang(), "VIEWING NOW")
            } else {
                t(app.lang(), "VIEWING")
            }
        )
    };
    // At 80 columns the full caption and "VIEWING NOW" cannot share the row.
    // Keep the title plus the clock; the tabs still say where we are.
    if width_of(&title) + width_of(&right) + 1 > width.saturating_sub(1) {
        right = if day_based {
            String::new()
        } else if effective == Stage::Dir {
            format!("[i] {}", t(app.lang(), "COMPASS"))
        } else {
            app.cursor_label()
        };
    }
    lines.push(Line::from(vec![Span::styled(
        lr(&title, &right, width.saturating_sub(1)),
        Style::default().fg(colors.secondary),
    )]));

    // Rows reserved outside the chart body: tabs, title, readout, scrubber,
    // plus breathing room and the hourly ribbon when the panel is tall enough.
    // Moon and week are day-based, so they have no hourly scrubber; week also
    // folds its summary into the chart body.
    let show_ribbon = !compact && effective != Stage::Moon && effective != Stage::Week;
    let show_readout = effective != Stage::Week;
    let show_scrub = !matches!(effective, Stage::Moon | Stage::Week);
    // A tall panel can afford the full 24-hour table, one column per hour.
    let full_hours = show_ribbon && height >= 18;
    let ribbon_rows = if show_ribbon && effective == Stage::Press {
        3
    } else if full_hours {
        // Two 12-hour blocks, each with hour, value, and sky rows.
        6
    } else if show_ribbon {
        3
    } else {
        0
    };
    let mut reserved = 2;
    if !compact {
        reserved += 1;
    }
    if show_readout {
        reserved += 1;
    }
    if show_scrub {
        reserved += 1;
    }
    reserved += ribbon_rows;
    let body_h = height.saturating_sub(reserved).max(3);
    if !compact {
        lines.push(Line::from(""));
    }

    let mut body: Vec<Line<'static>> = Vec::new();
    let mut ribbon: Vec<Line<'static>> = Vec::new();

    match effective {
        Stage::Moon => {
            body = moon_body(app, colors, width, body_h);
        }
        Stage::Week => {
            body = week_body(app, width, body_h, colors);
        }
        _ => {
            let Some(data) = app.active() else {
                let (text, color) = match app.errors.get(app.config.active).and_then(|e| e.as_ref())
                {
                    // Surface the failure instead of spinning "loading" forever.
                    Some(err) => (
                        format!(
                            "{} · {}  [r] {}",
                            t(app.lang(), "OFFLINE"),
                            error_summary(app, err),
                            t(app.lang(), "RETRY")
                        ),
                        colors.moderate,
                    ),
                    None => (t(app.lang(), "loading").to_string(), colors.dim),
                };
                lines.push(Line::from(Span::styled(
                    center(&text, width),
                    Style::default().fg(color),
                )));
                f.render_widget(Paragraph::new(lines), inner);
                return;
            };
            if effective == Stage::Air && data.air.is_none() {
                // An empty chart with an "AQI —" readout looks like a bug.
                // Name the reason and point at the setting that fixes it.
                lines.push(Line::from(""));
                lines.push(Line::from(Span::styled(
                    center(t(app.lang(), "AIR QUALITY OFF"), width),
                    Style::default().fg(colors.moderate),
                )));
                lines.push(Line::from(Span::styled(
                    center(t(app.lang(), "TURN IT ON IN SETTINGS"), width),
                    Style::default().fg(colors.dim),
                )));
                f.render_widget(Paragraph::new(lines), inner);
                return;
            }
            let date = day_info
                .map(|d| d.date)
                .unwrap_or_else(|| app.active_city().local_now().date_naive());
            let chart = stage_chart_data(app, data, effective, day, date);
            let mut chart_h = body_h;
            if effective == Stage::Sun {
                body.push(Line::from(Span::styled(
                    center(&sun_summary(app, data, day, date), width),
                    Style::default().fg(colors.dim),
                )));
                chart_h = chart_h.saturating_sub(1);
            }
            let (chart_lines, pad, chart_w) =
                stage_chart_lines(app, data, colors, width, chart_h, &chart);
            body.extend(chart_lines);

            if show_ribbon {
                ribbon = hourly_ribbon(
                    app,
                    data,
                    RibbonSpec {
                        day,
                        stage: effective,
                        plot_w: chart_w,
                        pad,
                        full: full_hours,
                        sky: true,
                    },
                    colors,
                );
            }
        }
    }

    lines.extend(body);
    if show_ribbon {
        lines.extend(ribbon);
    }

    if show_readout {
        let readout = stage_readout(app, effective, day, width);
        lines.push(Line::from(Span::styled(
            readout,
            Style::default().fg(colors.text),
        )));
    }
    if show_scrub {
        let scrub = chart::scrubber(
            width.saturating_sub(2).min(54),
            app.cursor_fraction(),
            ascii,
        );
        lines.push(Line::from(Span::styled(
            format!("  {scrub}"),
            Style::default().fg(colors.secondary),
        )));
    }
    lines.truncate(height);
    f.render_widget(Paragraph::new(lines), inner);
}

fn cells_to_lines(
    cells: Vec<Vec<(char, Color)>>,
    labels: Vec<String>,
    axis: &str,
    colors: Palette,
) -> Vec<Line<'static>> {
    let mut out = Vec::new();
    for (i, row) in cells.into_iter().enumerate() {
        let mut spans = vec![Span::styled(
            labels.get(i).cloned().unwrap_or_else(|| "      ".into()),
            Style::default().fg(colors.dim),
        )];
        let mut run = String::new();
        let mut current: Option<Color> = None;
        for (ch, color) in row {
            if current != Some(color) {
                if !run.is_empty() {
                    spans.push(Span::styled(
                        std::mem::take(&mut run),
                        Style::default().fg(current.unwrap_or(colors.text)),
                    ));
                }
                current = Some(color);
            }
            run.push(ch);
        }
        if !run.is_empty() {
            spans.push(Span::styled(
                run,
                Style::default().fg(current.unwrap_or(colors.text)),
            ));
        }
        let line = Line::from(spans);
        out.push(line);
    }
    // Match the plot's left gutter so the axis sits under the data, not one
    // column to the side of it.
    let pad = labels
        .first()
        .map(|l| UnicodeWidthStr::width(l.as_str()))
        .unwrap_or(6);
    out.push(Line::from(Span::styled(
        format!("{}{axis}", " ".repeat(pad)),
        Style::default().fg(colors.dim),
    )));
    out
}

struct StageChartData {
    stage: Stage,
    date: NaiveDate,
    values: Vec<f32>,
    second: Option<Vec<f32>>,
    min: f32,
    max: f32,
    unit: &'static str,
}

/// Build the 24-hour series a stage page plots. Shared by the full stage page
/// and the compact preview on `DETAILS`, so both always agree on units,
/// ranges, and the dashed comparison line.
fn stage_chart_data(
    app: &App,
    data: &WeatherData,
    stage: Stage,
    day: usize,
    date: NaiveDate,
) -> StageChartData {
    if stage == Stage::Sun {
        let values: Vec<f32> = (0..24)
            .map(|h| astro::solar_elevation(date, app.active_city(), h as f64) as f32)
            .collect();
        let peak = values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        return StageChartData {
            stage,
            date,
            values,
            second: None,
            min: -20.0,
            max: (peak + 12.0).max(25.0),
            unit: "°",
        };
    }
    // Charts plot in display units, not the raw API units, so the axis, curve,
    // cursor, and readout all agree when the user switches to imperial.
    let convert = |v: f32| display_value(v, stage, app.units());
    let values: Vec<f32> = (0..24)
        .map(|h| {
            convert(
                data.hour(day, h)
                    .map(|p| stage_value(p, stage))
                    .unwrap_or(f32::NAN),
            )
        })
        .collect();
    let second: Option<Vec<f32>> = match stage {
        Stage::Temp => Some(
            (0..24)
                .map(|h| convert(data.hour(day, h).map(|p| p.feels).unwrap_or(f32::NAN)))
                .collect(),
        ),
        Stage::Wind => Some(
            (0..24)
                .map(|h| convert(data.hour(day, h).map(|p| p.gust).unwrap_or(f32::NAN)))
                .collect(),
        ),
        _ => None,
    };
    let (min, max, unit) = stage_range(&values, second.as_deref(), stage, app.units());
    StageChartData {
        stage,
        date,
        values,
        second,
        min,
        max,
        unit,
    }
}

fn stage_cursor_value(
    app: &App,
    data: &WeatherData,
    stage: Stage,
    day: usize,
    date: NaiveDate,
) -> Option<f32> {
    if stage == Stage::Sun {
        Some(astro::solar_elevation(date, app.active_city(), app.cursor_fraction() as f64) as f32)
    } else {
        data.hour(day, app.cursor_fraction().floor() as u32)
            .map(|p| display_value(stage_value(p, stage), stage, app.units()))
    }
}

/// Plot one stage in a given rectangle and return the lines plus the gutter and
/// plot widths, which the hourly ribbon needs to line up underneath.
fn stage_chart_lines(
    app: &App,
    data: &WeatherData,
    colors: Palette,
    width: usize,
    chart_h: usize,
    chart: &StageChartData,
) -> (Vec<Line<'static>>, usize, usize) {
    let ascii = app.config.ascii;
    let stage = chart.stage;
    let date = chart.date;
    let mut series = vec![Series {
        values: &chart.values,
        color: stage_color(stage, colors),
        dashed: false,
    }];
    if let Some(second) = &chart.second {
        series.push(Series {
            values: second,
            color: if stage == Stage::Temp {
                colors.secondary
            } else {
                colors.dim
            },
            dashed: true,
        });
    }
    let cursor_value = stage_cursor_value(app, data, stage, app.selected_day, date);
    let cursor = cursor_value.map(|v| (app.cursor_fraction() / 24.0, v));
    // Axis labels decide the plot width: a four-digit pressure label is three
    // cells wider than a temperature label and must not push the chart past
    // the panel border.
    let labels = if stage == Stage::Dir {
        direction_axis_labels(chart_h)
    } else {
        let mut labels = Vec::new();
        for r in 0..chart_h {
            let value = chart.max
                - (chart.max - chart.min) * r as f32 / (chart_h.saturating_sub(1).max(1)) as f32;
            if stage == Stage::Press {
                labels.push(format!("{value:>5.1}{} ┤", chart.unit));
            } else {
                labels.push(format!("{value:>4.0}{} ┤", chart.unit));
            }
        }
        labels
    };
    let pad = labels
        .first()
        .map(|l| UnicodeWidthStr::width(l.as_str()))
        .unwrap_or(7);
    let chart_w = width.saturating_sub(pad).max(8);
    let cells = if stage == Stage::Dir {
        chart::direction(
            &chart.values,
            chart_w,
            chart_h,
            app.chart_reveal(),
            cursor,
            colors.accent,
            stage_color(stage, colors),
            ascii,
        )
    } else {
        chart::bezier(
            &series,
            chart_w,
            chart_h,
            chart.min,
            chart.max,
            app.chart_reveal(),
            cursor,
            colors.accent,
            (stage == Stage::Sun).then_some((0.0, colors.dim)),
            ascii,
        )
    };
    let axis = chart::axis(chart_w, ascii);
    (cells_to_lines(cells, labels, &axis, colors), pad, chart_w)
}

/// The one-line sunrise/noon/sunset caption above the solar arc. The `DETAILS`
/// metric column already shows rise and set; this adds solar noon for the
/// engraved-instrument look the full `SUN` page has.
fn sun_summary(app: &App, data: &WeatherData, day: usize, date: NaiveDate) -> String {
    let sun = astro::sun_times(date, app.active_city());
    let day_info = data.daily.get(day);
    let rise = day_info
        .and_then(|d| d.sunrise.clone())
        .or(sun.sunrise)
        .unwrap_or_else(|| "—".into());
    let set = day_info
        .and_then(|d| d.sunset.clone())
        .or(sun.sunset)
        .unwrap_or_else(|| "—".into());
    let noon = astro::format_minutes(astro::solar_noon(date, app.active_city()));
    format!(
        "{} {}  ·  {} {}  ·  {} {}",
        t(app.lang(), "SUNRISE"),
        rise,
        t(app.lang(), "NOON"),
        noon,
        t(app.lang(), "SUNSET"),
        set
    )
}

/// The moon is deliberately achromatic. Phase, craters, and the limb are all
/// encoded in glyph density, so the disc does not need amber/blue shading; a
/// single white foreground keeps it reading as the moon rather than as a
/// colored chart. `None` stays reset so the space around the disc is untouched.
fn shade_color(shade: art::MoonShade) -> Color {
    match shade {
        art::MoonShade::None => Color::Reset,
        _ => Color::White,
    }
}

/// Push one run of same-colored characters into a span list.
fn push_run(spans: &mut Vec<Span<'static>>, run: &mut String, color: Option<Color>) {
    if !run.is_empty() {
        spans.push(Span::styled(
            std::mem::take(run),
            Style::default().fg(color.unwrap_or(Color::Reset)),
        ));
    }
}

/// The weekly mean-temperature curve: one point per day, with the daily high
/// and low as dashed guides. The selected day is the cursor, not the hour.
fn week_body(app: &App, width: usize, height: usize, colors: Palette) -> Vec<Line<'static>> {
    let Some(data) = app.active() else {
        return vec![Line::from(Span::styled(
            center(t(app.lang(), "loading"), width),
            Style::default().fg(colors.dim),
        ))];
    };
    let n = data.daily.len().min(7);
    if n == 0 {
        return vec![Line::from(Span::styled(
            center(t(app.lang(), "loading"), width),
            Style::default().fg(colors.dim),
        ))];
    }
    let ascii = app.config.ascii;
    let imperial = app.units() == Units::Imperial;
    let convert = |v: f32| {
        if imperial { v * 9.0 / 5.0 + 32.0 } else { v }
    };
    let means: Vec<f32> = (0..n)
        .map(|i| convert(data.mean_temp_for_day(i).unwrap_or(0.0)))
        .collect();
    let highs: Vec<f32> = data.daily.iter().take(n).map(|d| convert(d.tmax)).collect();
    let lows: Vec<f32> = data.daily.iter().take(n).map(|d| convert(d.tmin)).collect();
    let lo = lows.iter().copied().fold(f32::INFINITY, f32::min);
    let hi = highs.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let min = (lo.floor() - 2.0).max(-60.0);
    let max = (hi.ceil() + 2.0).min(140.0);
    let label_w = 7usize;
    let chart_w = width.saturating_sub(label_w).max(10);
    let chart_h = height.saturating_sub(3).max(3);
    let selected = app.selected_day.min(n.saturating_sub(1));
    let cursor_x = if n <= 1 {
        0.0
    } else {
        selected as f32 / (n - 1) as f32
    };
    let series = [
        Series {
            values: &means,
            color: colors.accent,
            dashed: false,
        },
        Series {
            values: &highs,
            color: colors.secondary,
            dashed: true,
        },
        Series {
            values: &lows,
            color: colors.dim,
            dashed: true,
        },
    ];
    let cells = chart::bezier(
        &series,
        chart_w,
        chart_h,
        min,
        max,
        app.chart_reveal(),
        Some((cursor_x, means[selected])),
        colors.accent,
        None,
        ascii,
    );
    let mut labels = Vec::new();
    for r in 0..chart_h {
        let value = max - (max - min) * r as f32 / (chart_h.saturating_sub(1).max(1)) as f32;
        labels.push(format!("{value:>4.0}° ┤"));
    }
    let axis = week_axis(app, chart_w, n);
    let mut out = cells_to_lines(cells, labels, &axis, colors);
    // The summary line is the readout for this stage: selected day, mean,
    // high, low, and the daily swing.
    let day = &data.daily[selected];
    let mean = data
        .mean_temp_for_day(selected)
        .unwrap_or((day.tmax + day.tmin) / 2.0);
    let label = if selected == 0 {
        t(app.lang(), "TODAY").to_string()
    } else {
        format!(
            "{} {:02}",
            weekday(app.lang(), weekday_key(day.date)),
            day.date.day()
        )
    };
    let swing = day.tmax - day.tmin;
    let mut summary = format!(
        "  ● {label}  {} {}  ·  {} {}  ·  {} {}",
        t(app.lang(), "AVG"),
        temp(mean, app.units()),
        t(app.lang(), "H"),
        temp_short(day.tmax, app.units()),
        t(app.lang(), "L"),
        temp_short(day.tmin, app.units()),
    );
    let range = format!(
        "  ·  {} {}",
        t(app.lang(), "RANGE"),
        temp_short(swing, app.units())
    );
    if width_of(&summary) + width_of(&range) <= width {
        summary.push_str(&range);
    }
    out.push(Line::from(Span::styled(
        fit(&summary, width),
        Style::default().fg(colors.text),
    )));
    out
}

/// Day labels under the weekly chart, one per point.
fn week_axis(app: &App, plot_w: usize, n: usize) -> String {
    let slot = (plot_w / n.max(1)).max(3);
    let mut out = String::new();
    for i in 0..n {
        let label = if i == 0 {
            t(app.lang(), "TODAY").to_string()
        } else {
            app.active()
                .and_then(|d| d.daily.get(i))
                .map(|d| weekday(app.lang(), weekday_key(d.date)).to_string())
                .unwrap_or_default()
        };
        out.push_str(&slot_center(&label, slot));
    }
    fit(&out, plot_w)
}

/// The whole month as a 7-column grid: day number plus phase glyph per cell.
/// Four glyph states cover new, waxing, full, and waning; the disc and the
/// phase dial above carry the finer detail.
fn moon_calendar_lines(
    app: &App,
    year: i32,
    month: u32,
    selected: chrono::NaiveDate,
    width: usize,
    colors: Palette,
    compact: bool,
) -> Vec<Line<'static>> {
    const CELL_W: usize = 4;
    let grid_w = CELL_W * 7;
    if width < grid_w {
        return Vec::new();
    }
    let ascii = app.config.ascii;
    let lang = app.lang();
    let Some(first) = chrono::NaiveDate::from_ymd_opt(year, month, 1) else {
        return Vec::new();
    };
    let offset = first.weekday().num_days_from_monday() as usize;
    let days = days_in_month(year, month);
    let mut out: Vec<Line<'static>> = Vec::new();
    let mut head: Vec<Span<'static>> = Vec::new();
    // The compact form folds the month, earth distance, and weekday initials
    // into one 50-cell line, which is what lets the full six-week month fit
    // under the stats at 80x24.
    if compact {
        let distance = astro::moon_distance_km(selected, app.active_city());
        let with_km = format!(
            "{} {} · {:.0} km  ",
            month_name(lang, month),
            year,
            distance
        );
        let prefix = if UnicodeWidthStr::width(with_km.as_str()) + grid_w <= width {
            with_km
        } else {
            format!("{} {}  ", month_name(lang, month), year)
        };
        head.push(Span::styled(prefix, Style::default().fg(colors.secondary)));
    } else {
        out.push(Line::from(Span::styled(
            format!("{} {}", month_name(lang, month), year),
            Style::default().fg(colors.secondary),
        )));
    }
    for key in [
        "MONDAY",
        "TUESDAY",
        "WEDNESDAY",
        "THURSDAY",
        "FRIDAY",
        "SATURDAY",
        "SUNDAY",
    ] {
        let initial = weekday_initial(lang, key);
        let w = UnicodeWidthStr::width(initial);
        let pad = CELL_W.saturating_sub(w);
        head.push(Span::styled(
            format!("{}{}", " ".repeat(pad / 2), initial),
            Style::default().fg(colors.dim),
        ));
        if pad % 2 == 1 {
            head.push(Span::raw(" "));
        }
    }
    out.push(Line::from(head));
    let mut day = 1u32;
    let mut week = 0usize;
    while day <= days {
        let mut spans: Vec<Span<'static>> = Vec::new();
        for col in 0..7 {
            if week == 0 && col < offset {
                spans.push(Span::raw(" ".repeat(CELL_W)));
                continue;
            }
            if day > days {
                spans.push(Span::raw(" ".repeat(CELL_W)));
                continue;
            }
            let Some(date) = chrono::NaiveDate::from_ymd_opt(year, month, day) else {
                day += 1;
                continue;
            };
            let fraction = moon_fraction_local(app.active_city(), date);
            let glyph = art::moon_glyph_for(fraction, ascii);
            let selected_day = date == selected;
            spans.push(Span::styled(
                format!("{day:>2}"),
                Style::default()
                    .fg(if selected_day {
                        colors.accent
                    } else {
                        colors.text
                    })
                    .add_modifier(if selected_day {
                        Modifier::BOLD
                    } else {
                        Modifier::empty()
                    }),
            ));
            spans.push(Span::styled(
                glyph.to_string(),
                Style::default().fg(if selected_day {
                    colors.accent
                } else {
                    colors.secondary
                }),
            ));
            spans.push(Span::raw(" "));
            day += 1;
        }
        week += 1;
        out.push(Line::from(spans));
        if week >= 6 {
            break;
        }
    }
    out
}

fn moon_body(app: &App, colors: Palette, width: usize, height: usize) -> Vec<Line<'static>> {
    let ascii = app.config.ascii;
    let date = app
        .active()
        .and_then(|d| d.daily.get(app.selected_day))
        .map(|d| d.date)
        .unwrap_or_else(|| app.active_city().local_now().date_naive());
    let moon = moon_for_date(app, date);
    let name = t(app.lang(), astro::moon_name_key(moon.fraction)).to_string();
    let pct = moon.illumination * 100.0;
    // Six body rows are enough for the five stat lines beside a compact disc.
    // Without this, 80x24 falls back to a big disc and loses rise/set/full/
    // distance, which are the reason to open the moon page.
    let side = width >= 42 && height >= 6;

    if side {
        let disc_w = ((height * 2).saturating_sub(1))
            .min(width * 45 / 100)
            .max(11);
        let lead = 1usize;
        let disc = art::moon_disc(moon, disc_w, ascii);
        let art_h = disc.len();
        let top = height.saturating_sub(art_h) / 2;
        let right_w = width.saturating_sub(disc_w + lead + 2);
        let (rise, set) = astro::moon_rise_set(date, app.active_city());
        let distance = astro::moon_distance_km(date, app.active_city());
        let next_full = astro::next_full_at(date, app.active_city())
            .map(|d| d.format("%m-%d %H:%M").to_string())
            .unwrap_or_else(|| "—".into());
        // The right column is only about 29 cells wide at 120 columns, so the
        // stats are three short lines instead of eight labelled rows. The
        // month grid below is the part that needs the room.
        let dial_w = right_w.saturating_sub(8).clamp(6, 21);
        let phase_glyph = art::moon_glyph_for(moon.fraction, ascii);
        let mut stats: Vec<Line<'static>> = Vec::new();
        stats.push(Line::from(vec![
            Span::styled(
                fit(&name, right_w.saturating_sub(5)),
                Style::default()
                    .fg(colors.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(format!(" {pct:.0}%"), Style::default().fg(colors.text)),
        ]));
        stats.push(Line::from(Span::styled(
            fit(
                &format!("{:.1} d · {:.0} km", moon.age_days, distance),
                right_w,
            ),
            Style::default().fg(colors.dim),
        )));
        stats.push(Line::from(vec![
            Span::styled("↑ ", Style::default().fg(colors.secondary)),
            Span::styled(
                rise.unwrap_or_else(|| "—".into()),
                Style::default().fg(colors.text),
            ),
            Span::raw("  "),
            Span::styled("↓ ", Style::default().fg(colors.secondary)),
            Span::styled(
                set.unwrap_or_else(|| "—".into()),
                Style::default().fg(colors.text),
            ),
        ]));
        stats.push(Line::from(vec![
            Span::styled(
                format!("{} ", t(app.lang(), "NEXT FULL")),
                Style::default().fg(colors.dim),
            ),
            Span::styled(next_full, Style::default().fg(colors.text)),
        ]));
        stats.push(Line::from(vec![
            Span::styled(
                format!("{} ", t(app.lang(), "PHASE")),
                Style::default().fg(colors.dim),
            ),
            Span::styled(
                phase_glyph.to_string(),
                Style::default().fg(colors.secondary),
            ),
            Span::styled(
                format!(" {}", phase_dial(moon.fraction, dial_w, ascii)),
                Style::default().fg(colors.accent),
            ),
        ]));
        // Five stat lines plus a blank leave room for the whole grid only on
        // tall panels. On 80x24 a lone "NOV 2026" header looked like a bug, so
        // the numeric page (which has a compact calendar) carries the month.
        if height >= 13 {
            if height >= 14 {
                stats.push(Line::from(""));
            }
            stats.extend(moon_calendar_lines(
                app,
                date.year(),
                date.month(),
                date,
                right_w,
                colors,
                false,
            ));
        }

        let mut out = Vec::with_capacity(height);
        for row in 0..height {
            let mut spans: Vec<Span<'static>> = Vec::new();
            spans.push(Span::raw(" ".repeat(lead)));
            if row >= top && row < top + art_h {
                let mut run = String::new();
                let mut current: Option<Color> = None;
                for cell in &disc[row - top] {
                    let color = shade_color(cell.shade);
                    if current != Some(color) {
                        push_run(&mut spans, &mut run, current);
                        current = Some(color);
                    }
                    run.push(cell.ch);
                }
                push_run(&mut spans, &mut run, current);
            } else {
                spans.push(Span::raw(" ".repeat(disc_w)));
            }
            spans.push(Span::raw("  "));
            if let Some(line) = stats.get(row) {
                spans.extend(line.spans.iter().cloned());
            }
            out.push(Line::from(spans));
        }
        return out;
    }

    // Stacked: disc, then one caption line. The readout below carries the rest.
    let disc_w = ((height.saturating_sub(1) * 2).saturating_sub(1))
        .min(width.saturating_sub(2))
        .max(9);
    let disc = art::moon_disc(moon, disc_w, ascii);
    let art_h = disc.len();
    let top = height.saturating_sub(art_h + 1) / 2;
    let lead = width.saturating_sub(disc_w) / 2;
    let mut out = Vec::with_capacity(height);
    for row in 0..height {
        if row == top + art_h {
            out.push(Line::from(Span::styled(
                center(&format!("{name}  {pct:.0}%"), width),
                Style::default().fg(colors.accent),
            )));
        } else if row >= top && row < top + art_h {
            let mut spans = vec![Span::raw(" ".repeat(lead))];
            let mut run = String::new();
            let mut current: Option<Color> = None;
            for cell in &disc[row - top] {
                let color = shade_color(cell.shade);
                if current != Some(color) {
                    push_run(&mut spans, &mut run, current);
                    current = Some(color);
                }
                run.push(cell.ch);
            }
            push_run(&mut spans, &mut run, current);
            out.push(Line::from(spans));
        } else {
            out.push(Line::from(""));
        }
    }
    out
}

/// A wide phase bar: the filled portion is the illuminated side, so the bar
/// length and the disc agree arc for arc.
fn phase_dial(fraction: f64, width: usize, ascii: bool) -> String {
    let width = width.max(4);
    let lit = (fraction.rem_euclid(1.0) * width as f64).round() as usize;
    let (on, off) = if ascii { ('#', '-') } else { ('▰', '▱') };
    let waxing = fraction.rem_euclid(1.0) < 0.5;
    // Waxing fills from the left, waning from the right, matching the disc.
    let mut cells: Vec<char> = Vec::with_capacity(width);
    for i in 0..width {
        let filled = if waxing { i < lit } else { i >= width - lit };
        cells.push(if filled { on } else { off });
    }
    cells.into_iter().collect()
}

/// Where the numeric ribbon goes and what it measures.
struct RibbonSpec {
    day: usize,
    stage: Stage,
    plot_w: usize,
    pad: usize,
    full: bool,
    sky: bool,
}

/// Numeric companion to the curve: the same 24h span, sampled every 2-4 hours
/// depending on the width, printed as a small table aligned with the plot.
fn hourly_ribbon(
    app: &App,
    data: &WeatherData,
    spec: RibbonSpec,
    colors: Palette,
) -> Vec<Line<'static>> {
    let RibbonSpec {
        day,
        stage,
        plot_w,
        pad,
        full,
        sky: show_sky,
    } = spec;
    let cursor = app.cursor_fraction();
    let date = app
        .active()
        .and_then(|d| d.daily.get(day))
        .map(|d| d.date)
        .unwrap_or_else(|| app.active_city().local_now().date_naive());
    let value_at = |hour: u32| -> String {
        if stage == Stage::Sun {
            return format!(
                "{:.0}",
                astro::solar_elevation(date, app.active_city(), hour as f64)
            );
        }
        data.hour(day, hour)
            .map(|p| match stage {
                Stage::Rain => format!("{:.0}%", p.precip_prob),
                Stage::Wind => format!("{:.0}", p.wind_speed),
                Stage::Dir => dir16(p.wind_dir).to_string(),
                Stage::Air => p
                    .aqi
                    .map(|v| format!("{v:.0}"))
                    .unwrap_or_else(|| "—".into()),
                Stage::Uv => format!("{:.1}", p.uv),
                Stage::Vis => format!("{:.0}", display_value(p.visibility, stage, app.units())),
                Stage::Press => format!("{:.0}", display_value(p.pressure, stage, app.units())),
                _ => temp_short(p.temp, app.units()),
            })
            .unwrap_or_else(|| "—".into())
    };

    let mut out = Vec::new();
    // Four-digit pressure readings need a wider slot than temperatures. One
    // eight-column row sampled every three hours keeps 1019 and 1018 apart.
    let pressure = stage == Stage::Press;
    let blocks: &[(u32, usize)] = if pressure {
        &[(0, 8)]
    } else if full {
        &[(0, 12), (12, 12)]
    } else if plot_w >= 46 {
        &[(0, 12)]
    } else if plot_w >= 30 {
        &[(0, 8)]
    } else {
        &[(0, 6)]
    };
    let step = if pressure {
        3
    } else if full || (plot_w >= 46 && !full) {
        if full { 1 } else { 2 }
    } else if plot_w >= 30 {
        3
    } else {
        4
    };
    for (start, count) in blocks {
        let slot = (plot_w / *count).max(3);
        let lead = pad + plot_w.saturating_sub(slot * *count) / 2;
        let mut hours = vec![Span::raw(" ".repeat(lead))];
        let mut values = vec![Span::raw(" ".repeat(lead))];
        let mut sky = show_sky.then(|| vec![Span::raw(" ".repeat(lead))]);
        for i in 0..*count {
            let hour = start + i as u32 * step;
            if hour > 23 {
                break;
            }
            let active = cursor >= hour as f32 && cursor < (hour + step) as f32;
            hours.push(Span::styled(
                slot_center(&format!("{hour:02}"), slot),
                Style::default().fg(if active { colors.accent } else { colors.dim }),
            ));
            values.push(Span::styled(
                slot_center(&value_at(hour), slot),
                Style::default().fg(if active { colors.accent } else { colors.text }),
            ));
            if let Some(sky) = sky.as_mut() {
                // A sky line under the numbers: three ASCII cells per sampled
                // hour, so the ribbon says what the weather is doing, not just
                // how warm it gets.
                let cond = data.hour(day, hour).map(|p| Condition::from_code(p.code));
                let is_day = astro::solar_elevation(date, app.active_city(), hour as f64) > 0.0;
                let tag = cond.map(|c| art::condition_tag(c, is_day)).unwrap_or(" ? ");
                sky.push(Span::styled(
                    slot_center(tag, slot),
                    Style::default().fg(match cond {
                        Some(Condition::Clear) => colors.temp,
                        Some(c) if c.is_wet() => colors.secondary,
                        _ => colors.dim,
                    }),
                ));
            }
        }
        out.push(Line::from(hours));
        out.push(Line::from(values));
        if let Some(sky) = sky {
            out.push(Line::from(sky));
        }
    }
    out
}

/// Compass labels for the direction chart gutter. Bearings increase downward
/// from north, so E sits a quarter down, S halfway and W three quarters down;
/// rows between the cardinals stay blank rather than showing a misleading
/// intermediate point.
fn direction_axis_labels(rows: usize) -> Vec<String> {
    let mut out = vec!["    ┤".to_string(); rows];
    if rows == 0 {
        return out;
    }
    for (bearing, name) in [
        (0.0_f32, "N"),
        (90.0, "E"),
        (180.0, "S"),
        (270.0, "W"),
        (360.0, "N"),
    ] {
        let idx = (bearing / 360.0 * rows.saturating_sub(1) as f32).round() as usize;
        out[idx.min(rows - 1)] = format!("{name:>3} ┤");
    }
    out
}

/// UV band used by both the readout and the details panel.
fn uv_category(uv: f32) -> &'static str {
    if uv < 3.0 {
        "UV LOW"
    } else if uv < 6.0 {
        "UV MODERATE"
    } else if uv < 8.0 {
        "UV HIGH"
    } else {
        "UV EXTREME"
    }
}

/// "UV LOW" reads twice next to a `UV 2.7` label; the row already supplies
/// the prefix, so the note keeps only the band name.
fn uv_band(app: &App, uv: f32) -> String {
    let text = t(app.lang(), uv_category(uv));
    text.strip_prefix("UV ").unwrap_or(text).to_string()
}

fn stage_readout(app: &App, stage: Stage, day: usize, width: usize) -> String {
    let Some(data) = app.active() else {
        return String::new();
    };
    let hour = app.cursor_fraction().floor() as u32;
    let p = data.hour(day, hour);
    // On "now" the readout should speak with the same voice as the NOW and
    // DETAILS pages, which use the latest observation. Falling back to the
    // top-of-hour row here made wind read SSW 2 km/h in one place and SW
    // 1 km/h in the other.
    let live = app.cursor_now && day == 0;
    let text = match stage {
        Stage::Air => {
            let aqi = p.and_then(|h| h.aqi).or_else(|| data.aqi_for_day(day));
            match aqi {
                Some(v) => format!(
                    "  ● {} {:.0}  {:<12} PM2.5 {:.0}  PM10 {:.0}",
                    t(app.lang(), "AQI"),
                    v,
                    t(app.lang(), AqiCategory::from_aqi(Some(v)).key()),
                    data.air.as_ref().map(|a| a.pm25).unwrap_or(0.0),
                    data.air.as_ref().map(|a| a.pm10).unwrap_or(0.0)
                ),
                None => format!("  ● {} —  {}", t(app.lang(), "AQI"), t(app.lang(), "N/A")),
            }
        }
        Stage::Rain => format!(
            "  ● {}  {} {:.0}%  {:.1} mm  {} {:.0}%",
            app.cursor_label(),
            t(app.lang(), "RAIN"),
            p.map(|h| h.precip_prob).unwrap_or(0.0),
            p.map(|h| h.precip).unwrap_or(0.0),
            t(app.lang(), "CLOUD"),
            p.map(|h| h.cloud).unwrap_or(0.0)
        ),
        Stage::Wind => {
            let speed = if live {
                data.current.wind_speed
            } else {
                p.map(|h| h.wind_speed).unwrap_or(data.current.wind_speed)
            };
            let dir = if live {
                data.current.wind_dir
            } else {
                p.map(|h| h.wind_dir).unwrap_or(data.current.wind_dir)
            };
            let gust = if live {
                data.current.gust
            } else {
                p.map(|h| h.gust).unwrap_or(data.current.gust)
            };
            format!(
                "  ● {}  {}  {} {}  {} {}  {} {}",
                app.cursor_label(),
                wind(speed, app.units()),
                t(app.lang(), "GUST"),
                wind(gust, app.units()),
                t(app.lang(), "FROM"),
                dir16(dir),
                t(app.lang(), "Bft"),
                beaufort(speed)
            )
        }
        Stage::Dir => {
            let dir = if live {
                data.current.wind_dir
            } else {
                p.map(|h| h.wind_dir).unwrap_or(data.current.wind_dir)
            };
            let speed = if live {
                data.current.wind_speed
            } else {
                p.map(|h| h.wind_speed).unwrap_or(data.current.wind_speed)
            };
            format!(
                "  ● {}  {} {:.0}° {}  ·  {}  ·  {} {}",
                app.cursor_label(),
                t(app.lang(), "FROM"),
                dir,
                dir16(dir),
                wind(speed, app.units()),
                t(app.lang(), "Bft"),
                beaufort(speed)
            )
        }
        Stage::Temp => {
            let temp_now = if live {
                data.current.temp
            } else {
                p.map(|h| h.temp).unwrap_or(data.current.temp)
            };
            let feels_now = if live {
                data.current.feels
            } else {
                p.map(|h| h.feels).unwrap_or(data.current.feels)
            };
            let wind_dir = if live {
                data.current.wind_dir
            } else {
                p.map(|h| h.wind_dir).unwrap_or(0.0)
            };
            let wind_speed = if live {
                data.current.wind_speed
            } else {
                p.map(|h| h.wind_speed).unwrap_or(0.0)
            };
            format!(
                "  ● {}  {}  {} {}  {} {} {}",
                app.cursor_label(),
                temp(temp_now, app.units()),
                t(app.lang(), "FEELS"),
                temp(feels_now, app.units()),
                t(app.lang(), "WIND"),
                dir16(wind_dir),
                wind(wind_speed, app.units())
            )
        }
        Stage::Moon => {
            let date = data
                .daily
                .get(day)
                .map(|d| d.date)
                .unwrap_or_else(|| app.active_city().local_now().date_naive());
            let moon = moon_for_date(app, date);
            let (rise, set) = astro::moon_rise_set(date, app.active_city());
            let rise = rise.unwrap_or_else(|| "—".into());
            let set = set.unwrap_or_else(|| "—".into());
            let name = t(app.lang(), astro::moon_name_key(moon.fraction));
            let pct = moon.illumination * 100.0;
            if width >= 62 {
                format!(
                    "  ● {name}  ·  {pct:.0}%  ·  {} {:.1} d  ·  ↑{rise} ↓{set}  ·  {:.0} km",
                    t(app.lang(), "MOON AGE"),
                    moon.age_days,
                    astro::moon_distance_km(date, app.active_city())
                )
            } else {
                // The body already carries next full, distance, and the phase
                // dial; the readout keeps the two clock times that change daily.
                format!("  ● {name}  ·  {pct:.0}%  ·  ↑{rise} ↓{set}")
            }
        }
        Stage::Sun => {
            let date = data
                .daily
                .get(day)
                .map(|d| d.date)
                .unwrap_or_else(|| app.active_city().local_now().date_naive());
            let city = app.active_city();
            let elevation = astro::solar_elevation(date, city, app.cursor_fraction() as f64);
            let peak = (0..24)
                .map(|h| astro::solar_elevation(date, city, h as f64))
                .fold(f64::NEG_INFINITY, f64::max);
            let sun = astro::sun_times(date, city);
            let daylight = if sun.polar_day {
                t(app.lang(), "POLAR DAY").to_string()
            } else if sun.polar_night {
                t(app.lang(), "POLAR NIGHT").to_string()
            } else {
                format_minutes_span(sun.day_minutes)
            };
            format!(
                "  ● {}  {} {:.0}°  ·  {} {:.0}°  ·  {}",
                app.cursor_label(),
                t(app.lang(), "ELEV"),
                elevation,
                t(app.lang(), "PEAK"),
                peak,
                daylight
            )
        }
        Stage::Uv => format!(
            "  ● {}  {} {:.1}  {}",
            app.cursor_label(),
            t(app.lang(), "UV"),
            p.map(|h| h.uv).unwrap_or(0.0),
            uv_band(app, p.map(|h| h.uv).unwrap_or(0.0))
        ),
        Stage::Vis => format!(
            "  ● {}  {} {}",
            app.cursor_label(),
            t(app.lang(), "VIS"),
            visibility(p.map(|h| h.visibility).unwrap_or(0.0), app.units())
        ),
        Stage::Press => {
            let now = p.map(|h| h.pressure).unwrap_or(data.current.pressure);
            let past = p
                .and_then(|h| {
                    data.hour(day, hour.saturating_sub(3))
                        .map(|p| h.pressure - p.pressure)
                })
                .unwrap_or(0.0);
            format!(
                "  ● {}  {} {}  {}",
                app.cursor_label(),
                t(app.lang(), "PRESS"),
                pressure(now, app.units()),
                match past {
                    v if v > 1.0 => "↑",
                    v if v < -1.0 => "↓",
                    _ => "→",
                }
            )
        }
        Stage::Week => {
            let avg = data.mean_temp_for_day(day);
            let counts = data.day_hours(day).count();
            format!(
                "  ● {}  {} {}  ·  {}/24 {}",
                app.cursor_label(),
                t(app.lang(), "AVG"),
                avg.map(|v| temp(v, app.units()))
                    .unwrap_or_else(|| "—".into()),
                counts,
                t(app.lang(), "HOURS SHOWN")
            )
        }
        Stage::Details => String::new(),
    };
    fit(&text, width)
}

fn stage_title(stage: Stage) -> &'static str {
    match stage {
        Stage::Details => "CURRENT CONDITIONS",
        Stage::Temp => "24H TEMPERATURE",
        Stage::Rain => "24H RAIN",
        Stage::Wind => "24H WIND",
        Stage::Dir => "24H WIND DIRECTION",
        Stage::Moon => "MOON PHASE",
        Stage::Sun => "SUN ARC",
        Stage::Air => "24H AIR QUALITY",
        Stage::Uv => "24H UV INDEX",
        Stage::Vis => "24H VISIBILITY",
        Stage::Press => "24H PRESSURE",
        Stage::Week => "7-DAY TEMPERATURE",
    }
}

/// The unit a numeric stage works in, shown in the page title when the split
/// table has no room for unit-suffixed column headers.
fn stage_unit_hint(app: &App, stage: Stage) -> &'static str {
    let imperial = app.units() == Units::Imperial;
    match stage {
        Stage::Details | Stage::Temp => {
            if imperial {
                "°F"
            } else {
                "°C"
            }
        }
        Stage::Rain => "mm",
        Stage::Dir => "°",
        Stage::Wind => {
            if imperial {
                "mph"
            } else {
                "km/h"
            }
        }
        Stage::Vis => {
            if imperial {
                "mi"
            } else {
                "km"
            }
        }
        Stage::Press => {
            if imperial {
                "inHg"
            } else {
                "hPa"
            }
        }
        _ => "",
    }
}

/// Convert a raw model value into the unit the rest of the interface shows.
/// Rain, AQI, and solar elevation are unit-neutral.
fn display_value(v: f32, stage: Stage, units: Units) -> f32 {
    if !v.is_finite() {
        return v;
    }
    match (stage, units) {
        (Stage::Temp, Units::Imperial) => v * 9.0 / 5.0 + 32.0,
        (Stage::Wind | Stage::Vis, Units::Imperial) => v * 0.621_371,
        (Stage::Press, Units::Imperial) => v * 0.029_53,
        _ => v,
    }
}

fn stage_value(p: &crate::model::HourPoint, stage: Stage) -> f32 {
    match stage {
        Stage::Rain => p.precip_prob,
        Stage::Wind => p.wind_speed,
        Stage::Dir => p.wind_dir,
        Stage::Air => p.aqi.unwrap_or(f32::NAN),
        Stage::Uv => p.uv,
        Stage::Vis => p.visibility,
        Stage::Press => p.pressure,
        _ => p.temp,
    }
}

fn stage_range(
    values: &[f32],
    second: Option<&[f32]>,
    stage: Stage,
    units: Units,
) -> (f32, f32, &'static str) {
    let finite_max = |vals: &[f32]| {
        vals.iter()
            .copied()
            .filter(|v| v.is_finite())
            .fold(0.0_f32, f32::max)
    };
    match stage {
        Stage::Rain => (0.0, 100.0, "%"),
        Stage::Dir => (0.0, 360.0, ""),
        Stage::Air => {
            let peak = finite_max(values);
            (0.0, (peak * 1.3).max(100.0).ceil(), "")
        }
        Stage::Wind => {
            let peak = finite_max(values).max(second.map(finite_max).unwrap_or(0.0));
            let _ = units;
            (0.0, (peak * 1.15).max(5.0).ceil(), "")
        }
        Stage::Uv => {
            let peak = finite_max(values);
            (0.0, (peak * 1.2).max(11.0).ceil(), "")
        }
        Stage::Vis => {
            let peak = finite_max(values);
            let unit = if units == Units::Imperial { "mi" } else { "km" };
            (0.0, (peak * 1.2).max(10.0).ceil(), unit)
        }
        Stage::Press => {
            let min = values
                .iter()
                .copied()
                .filter(|v| v.is_finite())
                .fold(f32::INFINITY, f32::min);
            let max = values
                .iter()
                .copied()
                .filter(|v| v.is_finite())
                .fold(f32::NEG_INFINITY, f32::max);
            let imperial = units == Units::Imperial;
            if !min.is_finite() || !max.is_finite() {
                return if imperial {
                    (29.0, 31.0, "inHg")
                } else {
                    (1010.0, 1020.0, "hPa")
                };
            }
            let pad = ((max - min) * 0.15).max(if imperial { 0.02 } else { 1.0 });
            (
                (min - pad).floor(),
                (max + pad).ceil(),
                if imperial { "inHg" } else { "hPa" },
            )
        }
        _ => {
            let mut min = values
                .iter()
                .copied()
                .filter(|v| v.is_finite())
                .fold(f32::INFINITY, f32::min);
            let mut max = values
                .iter()
                .copied()
                .filter(|v| v.is_finite())
                .fold(f32::NEG_INFINITY, f32::max);
            if let Some(second) = second {
                min = min.min(
                    second
                        .iter()
                        .copied()
                        .filter(|v| v.is_finite())
                        .fold(f32::INFINITY, f32::min),
                );
                max = max.max(
                    second
                        .iter()
                        .copied()
                        .filter(|v| v.is_finite())
                        .fold(f32::NEG_INFINITY, f32::max),
                );
            }
            if !min.is_finite() || !max.is_finite() {
                return (0.0, 30.0, "°");
            }
            let pad = ((max - min) * 0.15).max(1.0);
            ((min - pad).floor(), (max + pad).ceil(), "°")
        }
    }
}

fn stage_color(stage: Stage, colors: Palette) -> Color {
    match stage {
        Stage::Rain => colors.secondary,
        Stage::Wind => colors.accent,
        Stage::Dir => colors.accent,
        Stage::Air => colors.moderate,
        Stage::Uv => colors.temp,
        Stage::Vis => colors.secondary,
        Stage::Press => colors.accent,
        _ => colors.temp,
    }
}

fn draw_forecast(f: &mut Frame, app: &App, area: Rect, colors: Palette) {
    let block = panel_block(
        app.config.ascii,
        format!(" {} ", t(app.lang(), "7-DAY OUTLOOK")),
        colors.accent,
        colors,
    );
    let inner = block.inner(area);
    f.render_widget(block, area);
    let Some(data) = app.active() else {
        // An empty framed box looks like a rendering bug; say why it is empty.
        let text = match app.errors.get(app.config.active).and_then(|e| e.as_ref()) {
            Some(err) => format!("{} · {}", t(app.lang(), "OFFLINE"), error_summary(app, err)),
            None => t(app.lang(), "loading").to_string(),
        };
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                fit(&text, inner.width as usize),
                Style::default().fg(colors.dim),
            ))),
            inner,
        );
        return;
    };
    let ascii = app.config.ascii;
    let days: Vec<&DayPoint> = data.daily.iter().take(7).collect();
    // Eleven rows is exactly header + four icon rows + condition + HIGH +
    // LOW + HUM + sparkline + WIND. Requiring 13 would drop the vertical
    // readings at the target 120x40 size, so only AQI and moon are sacrificed
    // when the panel is short.
    let full = inner.width as usize >= 110 && inner.height as usize >= 11;
    let rows = inner.height as usize;

    // All seven cards get the same width and the row spans the panel exactly.
    // Any cells left over after dividing go into the separators instead of the
    // cards; otherwise one or two days would be a cell wider than the rest.
    let n = days.len().max(1);
    let gaps = days.len().saturating_sub(1);
    let available = inner.width as usize;
    let base = available.saturating_sub(gaps) / n;
    let extra = available.saturating_sub(gaps + base * n);
    let widths = vec![base; n];
    let gap_widths: Vec<usize> = (0..gaps).map(|i| 1 + usize::from(i < extra)).collect();

    let mut lines: Vec<Line<'static>> = Vec::new();
    for row in 0..rows {
        let mut spans: Vec<Span<'static>> = Vec::new();
        for (i, day) in days.iter().enumerate() {
            if i > 0 {
                // Centre the divider inside its gap so a wider gap still reads
                // as one evenly spaced rule rather than a double border.
                let gap = gap_widths[i - 1];
                let left = (gap - 1) / 2;
                let right = gap - 1 - left;
                if left > 0 {
                    spans.push(Span::raw(" ".repeat(left)));
                }
                spans.push(Span::styled(
                    if ascii { "|" } else { "│" },
                    Style::default().fg(colors.dim),
                ));
                if right > 0 {
                    spans.push(Span::raw(" ".repeat(right)));
                }
            }
            let width = widths[i];
            let selected = i == app.selected_day;
            let content = card_line(app, data, day, i, row, width, full);
            let color = if selected {
                colors.accent
            } else if i == 0 {
                colors.text
            } else {
                colors.panel
            };
            spans.push(Span::styled(
                fit(&content, width),
                Style::default().fg(color),
            ));
        }
        lines.push(Line::from(spans));
    }
    f.render_widget(Paragraph::new(lines), inner);

    // The selected day marker lives on the bottom border so it never steals a
    // content row. It slides between cards instead of jumping, and the accent
    // run is exactly as wide as the card it belongs to.
    let slide = app.day_slide();
    let from = app.day_sel_from.min(days.len().saturating_sub(1));
    let to = app.selected_day.min(days.len().saturating_sub(1));
    let card_x = |idx: usize| -> f32 {
        let mut x = 0usize;
        for j in 0..idx.min(days.len()) {
            x += widths[j];
            if j < gaps {
                x += gap_widths[j];
            }
        }
        x as f32
    };
    let x = card_x(from) + (card_x(to) - card_x(from)) * slide;
    let bar = if ascii { "-" } else { "━" }.repeat(base.max(1));
    let bar_rect = Rect {
        x: inner.x.saturating_add(x.round() as u16),
        y: area.y + area.height.saturating_sub(1),
        width: base.min(inner.width as usize) as u16,
        height: 1,
    };
    let bar_rect = bar_rect.intersection(area);
    if bar_rect.width > 0 && bar_rect.height > 0 {
        f.render_widget(
            Paragraph::new(Span::styled(
                bar,
                Style::default()
                    .fg(colors.accent)
                    .add_modifier(Modifier::BOLD),
            )),
            bar_rect,
        );
    }
}

fn card_line(
    app: &App,
    data: &WeatherData,
    day: &DayPoint,
    idx: usize,
    row: usize,
    width: usize,
    full: bool,
) -> String {
    let lang = app.lang();
    let cond = Condition::from_code(day.code);
    let head = if idx == 0 {
        t(lang, "TODAY").to_string()
    } else {
        format!(
            "{} {:02}",
            weekday(lang, weekday_key(day.date)),
            day.date.day()
        )
    };
    if !full {
        let line = match row {
            0 => head,
            1 => format!(
                "{} {}/{}",
                compact_icon(cond, true, app.config.ascii),
                temp_short(day.tmax, app.units()),
                temp_short(day.tmin, app.units())
            ),
            2 => short_condition(lang, cond),
            3 => format!(
                "AQI {}",
                day.aqi_max
                    .map(|v| format!("{v:.0}"))
                    .unwrap_or_else(|| "—".into())
            ),
            _ => String::new(),
        };
        return center(&line, width);
    }
    let line = match row {
        0 => head,
        1..=4 => {
            let icon = if idx == app.selected_day {
                art::condition_icon_anim(cond, true, app.config.ascii, app.selected_icon_frame())
            } else {
                art::condition_icon(cond, true, app.config.ascii)
            };
            icon.get(row - 1).cloned().unwrap_or_default()
        }
        5 => t(lang, cond.key()).to_string(),
        // High, low, and humidity each get their own row instead of sharing a
        // crowded "18°/7°" line: the card is read top to bottom.
        6 => format!("{} {}", t(lang, "HIGH"), temp_short(day.tmax, app.units())),
        7 => format!("{} {}", t(lang, "LOW"), temp_short(day.tmin, app.units())),
        8 => match data.humidity_for_day(idx) {
            Some(h) => format!("{} {:.0}%", t(lang, "HUM"), h),
            None => format!("{} —", t(lang, "HUM")),
        },
        9 => {
            let vals: Vec<f32> = (0..24)
                .map(|h| data.hour(idx, h).map(|p| p.temp).unwrap_or(day.tmin))
                .collect();
            art::sparkline(&vals, 8, app.config.ascii)
        }
        10 => {
            let arrow = art::wind_arrow(day.wind_dir);
            // The direction arrow is the visual anchor; the label stays on the
            // row so the four vertical readings read HIGH / LOW / HUM / WIND.
            let full = format!(
                "{} {arrow} {}",
                t(lang, "WIND"),
                wind(day.wind_max, app.units())
            );
            if UnicodeWidthStr::width(full.as_str()) <= width {
                return center(&full, width);
            }
            let speed = display_value(day.wind_max, Stage::Wind, app.units());
            let short = format!("{} {arrow} {speed:.0}", t(lang, "WIND"));
            if UnicodeWidthStr::width(short.as_str()) <= width {
                return center(&short, width);
            }
            format!("{arrow} {}", wind(day.wind_max, app.units()))
        }
        11 => format!(
            "{} {}",
            t(app.lang(), "AQI"),
            day.aqi_max
                .map(|v| format!("{v:.0}"))
                .unwrap_or_else(|| "—".into())
        ),
        12 => {
            let moon = moon_for_date(app, day.date);
            let bar = art::bar(
                (moon.illumination * 100.0) as f32,
                100.0,
                6,
                app.config.ascii,
            );
            let glyph = if app.config.ascii {
                'm'
            } else {
                art::moon_glyph(moon)
            };
            format!("{} {} {:>3.0}%", glyph, bar, moon.illumination * 100.0)
        }
        _ => String::new(),
    };
    center(&line, width)
}

fn compact_icon(cond: Condition, is_day: bool, ascii: bool) -> &'static str {
    if ascii {
        return match cond {
            Condition::Clear => "O",
            Condition::Partly => "~",
            Condition::Overcast => "#",
            Condition::Fog => "=",
            Condition::Drizzle | Condition::Rain | Condition::Showers => "/",
            Condition::FreezingRain | Condition::Snow => "*",
            Condition::Thunder => "!",
            Condition::Unknown => "?",
        };
    }
    match cond {
        Condition::Clear if !is_day => "☾",
        Condition::Clear => "☀",
        Condition::Partly => "☁",
        Condition::Overcast => "☁",
        Condition::Fog => "≡",
        Condition::Drizzle | Condition::Rain | Condition::Showers => "☂",
        Condition::FreezingRain | Condition::Snow => "❄",
        Condition::Thunder => "↯",
        Condition::Unknown => "?",
    }
}

fn short_condition(lang: crate::i18n::Lang, cond: Condition) -> String {
    if lang == crate::i18n::Lang::Zh {
        return t(lang, cond.key()).to_string();
    }
    match cond {
        Condition::Clear => "CLEAR",
        Condition::Partly => "PARTLY",
        Condition::Overcast => "CLOUDY",
        Condition::Fog => "FOG",
        Condition::Drizzle => "DRIZZLE",
        Condition::Rain => "RAIN",
        Condition::FreezingRain => "ICE",
        Condition::Snow => "SNOW",
        Condition::Showers => "SHOWERS",
        Condition::Thunder => "STORM",
        Condition::Unknown => "—",
    }
    .to_string()
}

fn draw_footer(f: &mut Frame, app: &App, area: Rect, colors: Palette) {
    let width = area.width as usize;
    let lang = app.lang();
    if app.presentation {
        draw_present_footer(f, app, area, colors, width, lang);
        return;
    }
    let mut items: Vec<(String, Color)> = if width >= 118 {
        let mut items = vec![
            (format!(" [q] {}", t(lang, "quit")), colors.dim),
            (format!("  [r] {}", t(lang, "refresh")), colors.dim),
            (format!("  [c] {}", t(lang, "add")), colors.dim),
            (format!("  [m] {}", t(lang, "board")), colors.dim),
            (format!("  [s] {}", t(lang, "settings")), colors.dim),
            ("  [l] EN/中".to_string(), colors.accent),
            (format!("  [Tab] {}", t(lang, "slide")), colors.dim),
        ];
        // DETAILS has no numeric page, so it must not advertise one.
        if app.stage != Stage::Details {
            items.push((
                format!("  [i] {}", t(lang, app.view_toggle_label())),
                colors.dim,
            ));
        }
        items.push((format!("  [p] {}", t(lang, "present")), colors.dim));
        items.push((format!("  [?] {}", t(lang, "help")), colors.dim));
        items
    } else if width >= 96 {
        vec![
            (format!(" [q] {}", t(lang, "quit")), colors.dim),
            (format!("  [r] {}", t(lang, "refresh")), colors.dim),
            (format!("  [m] {}", t(lang, "board")), colors.dim),
            (format!("  [s] {}", t(lang, "settings")), colors.dim),
            ("  [l] EN/中".to_string(), colors.accent),
            (format!("  [Tab] {}", t(lang, "slide")), colors.dim),
            (format!("  [?] {}", t(lang, "help")), colors.dim),
        ]
    } else {
        vec![
            (format!(" [q] {}", t(lang, "quit")), colors.dim),
            (format!("  [r] {}", t(lang, "refresh")), colors.dim),
            (format!("  [m] {}", t(lang, "board")), colors.dim),
            (format!("  [s] {}", t(lang, "settings")), colors.dim),
            ("  [l] EN/中".to_string(), colors.accent),
            (format!("  [?] {}", t(lang, "help")), colors.dim),
        ]
    };
    let mut used: usize = items.iter().map(|(text, _)| width_of(text)).sum();
    while used > width && !items.is_empty() {
        let (text, _) = items.pop().unwrap();
        used = used.saturating_sub(width_of(&text));
    }
    // A transient status ("PRESENT OFF", "refreshed") matters more than the
    // last few key hints. Reserve its cells by dropping hints from the right,
    // otherwise the crowded 120-column footer silently swallows it.
    if let Some((status, _)) = &app.status {
        let text = format!("   {status}");
        while used + width_of(&text) > width && !items.is_empty() {
            let (hint, _) = items.pop().unwrap();
            used = used.saturating_sub(width_of(&hint));
        }
    }
    let mut extra: Option<(String, Color)> = None;
    if let Some((status, _)) = &app.status {
        let text = format!("   {status}");
        if used + width_of(&text) <= width {
            extra = Some((text, colors.moderate));
        }
    } else {
        let text = format!("   SRC:{}", app.config.provider.label().to_uppercase());
        if used + width_of(&text) <= width {
            extra = Some((text, colors.dim));
        }
    }
    let mut spans = items
        .iter()
        .map(|(text, color)| Span::styled(text.clone(), Style::default().fg(*color)))
        .collect::<Vec<_>>();
    if let Some((text, color)) = extra {
        spans.push(Span::styled(text, Style::default().fg(color)));
    }
    f.render_widget(Paragraph::new(Line::from(spans)), area);
}

/// Presentation mode swaps the key-hint footer for a small show HUD: a
/// play mark, a progress bar that fills with the slide timer, and the one key
/// that actually matters. Any key exits, so keeping the normal hints there
/// would be misleading.
fn draw_present_footer(
    f: &mut Frame,
    app: &App,
    area: Rect,
    colors: Palette,
    width: usize,
    lang: crate::i18n::Lang,
) {
    let mark = if app.config.ascii { ">" } else { "▶" };
    let left = format!(" {mark} {}", t(lang, "PRESENT"));
    let right = format!(" [p] {} ", t(lang, "STOP"));
    let bar_cells = width
        .saturating_sub(width_of(&left) + width_of(&right) + 2)
        .min(14);
    let ratio = app.present_progress();
    let filled = ((ratio * bar_cells as f32).ceil() as usize).min(bar_cells);
    let (on, off) = if app.config.ascii {
        ('#', '-')
    } else {
        ('▰', '▱')
    };
    let full: String = std::iter::repeat_n(on, filled).collect();
    let empty: String = std::iter::repeat_n(off, bar_cells.saturating_sub(filled)).collect();
    let gap = width
        .saturating_sub(width_of(&left) + bar_cells + width_of(&right))
        .max(1);
    let line = Line::from(vec![
        Span::styled(
            left,
            Style::default()
                .fg(colors.accent)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" ".repeat(gap), Style::default()),
        Span::styled(full, Style::default().fg(colors.accent)),
        Span::styled(empty, Style::default().fg(colors.dim)),
        Span::styled(right, Style::default().fg(colors.dim)),
    ]);
    f.render_widget(Paragraph::new(line), area);
}

fn draw_overlay(f: &mut Frame, app: &App, area: Rect, colors: Palette) {
    if app.overlay != Overlay::None {
        f.render_widget(Clear, area);
    }
    match app.overlay {
        Overlay::None => {}
        Overlay::Help => draw_help(f, app, area, colors),
        Overlay::Settings => draw_settings(f, app, area, colors),
        Overlay::CityBoard => draw_board(f, app, area, colors),
        Overlay::Search => draw_search(f, app, area, colors),
    }
}

fn overlay_rect(area: Rect, w: u16, h: u16) -> Rect {
    let w = w.min(area.width.saturating_sub(2)).max(20);
    let h = h.min(area.height.saturating_sub(2)).max(6);
    Rect {
        x: area.x + area.width.saturating_sub(w) / 2,
        y: area.y + area.height.saturating_sub(h) / 2,
        width: w,
        height: h,
    }
}

fn draw_help(f: &mut Frame, app: &App, area: Rect, colors: Palette) {
    let rect = overlay_rect(area, 80, 30);
    f.render_widget(Clear, rect);
    let block = panel_block(
        app.config.ascii,
        format!(" {} ", t(app.lang(), "HELP")),
        colors.accent,
        colors,
    );
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    let lang = app.lang();
    let mut rows: Vec<(&str, &str)> = vec![
        ("q / Esc", t(lang, "QUIT")),
        ("r", t(lang, "REFRESH")),
        ("c", t(lang, "ADD CITY")),
        ("m", t(lang, "CITY BOARD")),
        (", / .", t(lang, "PREV/NEXT STAGE")),
        ("g", t(lang, "GEOLOCATE")),
        ("s", t(lang, "SETTINGS")),
        ("l", t(lang, "LANGUAGE")),
        ("u", t(lang, "UNITS")),
        ("P", t(lang, "PROVIDER")),
        ("Tab / Ctrl+Tab", t(lang, "STAGE NEXT/PREV")),
        ("1 – 9 / 0", t(lang, "PICK STAGE 1–10")),
        ("Shift+1–9/0", t(lang, "PICK STAGE 11–20")),
        ("Alt + 1 – 7", t(lang, "PICK CITY")),
        ("p", t(lang, "PRESENT")),
        ("← / →", t(lang, "PREV/NEXT DAY")),
        ("[ / ]", t(lang, "HOUR / DAY CURSOR")),
        ("n", t(lang, "BACK TO NOW")),
        ("i / v", t(lang, "TOGGLE CURVE / DATA")),
        ("a", t(lang, "ANIMATIONS")),
        ("d", t(lang, "DEMO")),
        ("Alt + , / .", t(lang, "NEXT/PREV CITY")),
    ];
    if app.stage == Stage::Details {
        rows.retain(|(key, _)| *key != "i / v");
    }
    let mut lines: Vec<Line<'static>> = Vec::new();
    lines.push(Line::from(Span::styled(
        format!("  {}", t(lang, "KEYS")),
        Style::default().fg(colors.secondary),
    )));
    if inner.height < 24 && inner.width >= 56 {
        let col_w = (inner.width as usize).saturating_sub(2) / 2;
        for pair in rows.chunks(2) {
            let mut spans: Vec<Span<'static>> = Vec::new();
            for (idx, (key, desc)) in pair.iter().enumerate() {
                if idx == 1 {
                    spans.push(Span::raw("  "));
                }
                let key_part = format!("  {key:<16}");
                let desc_w = col_w.saturating_sub(width_of(&key_part));
                let desc = fit(desc, desc_w);
                let used = width_of(&key_part) + width_of(&desc);
                spans.push(Span::styled(key_part, Style::default().fg(colors.accent)));
                spans.push(Span::styled(desc, Style::default().fg(colors.text)));
                if used < col_w {
                    spans.push(Span::raw(" ".repeat(col_w - used)));
                }
            }
            lines.push(Line::from(spans));
        }
    } else {
        for (key, desc) in rows {
            lines.push(Line::from(vec![
                Span::styled(format!("  {key:<16}"), Style::default().fg(colors.accent)),
                Span::styled(desc.to_string(), Style::default().fg(colors.text)),
            ]));
        }
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        format!("  {}: {}", t(lang, "DATA"), app.config.provider.label()),
        Style::default().fg(colors.dim),
    )));
    lines.push(Line::from(Span::styled(
        format!(
            "  {}",
            fit(
                t(
                    lang,
                    "AQI is US EPA scale. Model values can differ from local agencies."
                ),
                inner.width.saturating_sub(2) as usize
            )
        ),
        Style::default().fg(colors.dim),
    )));
    f.render_widget(Paragraph::new(lines), inner);
}

fn draw_settings(f: &mut Frame, app: &App, area: Rect, colors: Palette) {
    let rect = overlay_rect(area, 74, 20);
    f.render_widget(Clear, rect);
    let block = panel_block(
        app.config.ascii,
        format!(" {} ", t(app.lang(), "SETTINGS")),
        colors.accent,
        colors,
    );
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    let lang = app.lang();
    let items = settings_items(app);
    let mut lines: Vec<Line<'static>> = Vec::new();
    for (i, (label, value)) in items.iter().enumerate() {
        let selected = i == app.settings_sel;
        let style = if selected {
            Style::default()
                .fg(colors.accent)
                .add_modifier(Modifier::BOLD | Modifier::REVERSED)
        } else {
            Style::default().fg(colors.text)
        };
        let marker = if selected { "▶" } else { " " };
        lines.push(Line::from(vec![
            Span::styled(format!(" {marker} {}", pad(label, 24)), style),
            Span::styled(format!("{value:>16}"), style),
        ]));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        format!("  {}", t(lang, "ENTER/Space change · ESC close")),
        Style::default().fg(colors.dim),
    )));
    f.render_widget(Paragraph::new(lines), inner);
}

fn settings_items(app: &App) -> Vec<(String, String)> {
    let lang = app.lang();
    let units = match app.config.units {
        Units::Metric => t(lang, "Metric"),
        Units::Imperial => t(lang, "Imperial"),
    };
    let provider = match app.config.provider {
        ProviderId::OpenMeteo => "Open-Meteo",
        ProviderId::MetNo => "MET Norway",
        ProviderId::Demo => "Demo",
    };
    let air = match app.config.air_provider {
        crate::model::AirProvider::OpenMeteo => "Open-Meteo",
        crate::model::AirProvider::Off => t(lang, "Off"),
    };
    vec![
        (
            t(lang, "Language").to_string(),
            app.config.lang.label().to_string(),
        ),
        (t(lang, "Units").to_string(), units.to_string()),
        (
            t(lang, "Weather provider").to_string(),
            provider.to_string(),
        ),
        (t(lang, "Air quality").to_string(), air.to_string()),
        (
            t(lang, "Animations").to_string(),
            t(lang, if app.config.animations { "On" } else { "Off" }).to_string(),
        ),
        (
            t(lang, "Presentation speed").to_string(),
            format!("{}s", app.config.presentation_secs),
        ),
        (
            t(lang, "Details rotation").to_string(),
            if lang == Lang::Zh {
                format!("{} 秒", app.config.details_rotate_secs)
            } else {
                format!("{}s", app.config.details_rotate_secs)
            },
        ),
        (
            t(lang, "Refresh interval").to_string(),
            format!("{} min", app.config.refresh_minutes),
        ),
        (
            t(lang, "ASCII mode").to_string(),
            t(lang, if app.config.ascii { "On" } else { "Off" }).to_string(),
        ),
        (
            t(lang, "Manage cities").to_string(),
            format!("{} →", app.config.cities.len()),
        ),
    ]
}

fn draw_board(f: &mut Frame, app: &App, area: Rect, colors: Palette) {
    let height = (app.config.cities.len() as u16 + 7).min(30);
    let rect = overlay_rect(area, 108, height);
    f.render_widget(Clear, rect);
    let block = panel_block(
        app.config.ascii,
        format!(" {} ", t(app.lang(), "CITY BOARD")),
        colors.accent,
        colors,
    );
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    let lang = app.lang();
    let mut lines: Vec<Line<'static>> = Vec::new();
    for (i, city) in app.config.cities.iter().enumerate() {
        let selected = i == app.board_sel;
        let data = app.data.get(i).and_then(|d| d.as_ref());
        let marker = if selected {
            if app.config.ascii { ">" } else { "▶" }
        } else {
            " "
        };
        let name = fit(&format!("{} {}", marker, city.label()), 26);
        let (cond, temp_s, feels_s, wind_s, aqi_s, local) = if let Some(d) = data {
            (
                t(lang, Condition::from_code(d.current.code).key()).to_string(),
                temp(d.current.temp, app.units()),
                temp(d.current.feels, app.units()),
                format!(
                    "{} {}",
                    art::wind_arrow(d.current.wind_dir),
                    wind(d.current.wind_speed, app.units())
                ),
                d.air
                    .as_ref()
                    .map(|a| format!("AQI {:.0}", a.us_aqi))
                    .unwrap_or_else(|| "AQI —".into()),
                city.local_now().format("%H:%M").to_string(),
            )
        } else {
            (
                t(lang, "no data yet").to_string(),
                "—".into(),
                "—".into(),
                "—".into(),
                "—".into(),
                city.local_now().format("%H:%M").to_string(),
            )
        };
        let line = if inner.width >= 100 {
            format!(
                "{name}  {:<12}  {:<9}  {:<12}  {:<12}  {:<8}  {local}",
                fit(&cond, 12),
                fit(&temp_s, 9),
                fit(&format!("F {}", feels_s), 12),
                fit(&wind_s, 12),
                fit(&aqi_s, 8),
            )
        } else {
            format!(
                "{name}  {:<7}  {:<10}  {:<7}  {local}",
                fit(&temp_s, 7),
                fit(
                    &short_condition(
                        lang,
                        Condition::from_code(data.map_or(0, |d| d.current.code))
                    ),
                    10
                ),
                fit(&aqi_s, 7),
            )
        };
        let style = if selected {
            Style::default()
                .fg(colors.accent)
                .add_modifier(Modifier::BOLD | Modifier::REVERSED)
        } else {
            Style::default().fg(colors.text)
        };
        lines.push(Line::from(Span::styled(line, style)));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        format!(
            "  {}",
            fit(
                t(
                    lang,
                    "↑/↓ select · ENTER view · a add city · g geolocate · ESC close"
                ),
                inner.width.saturating_sub(2) as usize
            )
        ),
        Style::default().fg(colors.dim),
    )));
    f.render_widget(Paragraph::new(lines), inner);
}

fn draw_search(f: &mut Frame, app: &App, area: Rect, colors: Palette) {
    let rect = overlay_rect(area, 76, 16);
    f.render_widget(Clear, rect);
    let block = panel_block(
        app.config.ascii,
        format!(" {} ", t(app.lang(), "ADD CITY")),
        colors.accent,
        colors,
    );
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    let lang = app.lang();
    let width = inner.width as usize;
    let saved_mark = if app.config.ascii { "+" } else { "✓" };
    let cursor = if app.config.ascii { "_" } else { "▌" };
    let mut lines = vec![
        Line::from(Span::styled(
            fit(&format!("  > {}{cursor}", app.search.query), width),
            Style::default().fg(colors.text),
        )),
        Line::from(""),
    ];
    if app.search.busy {
        lines.push(Line::from(Span::styled(
            fit(&format!("  {}", t(lang, "Searching…")), width),
            Style::default().fg(colors.secondary),
        )));
    } else if let Some(err) = &app.search.error {
        lines.push(Line::from(Span::styled(
            fit(&format!("  {err}"), width),
            Style::default().fg(colors.unhealthy),
        )));
    } else if app.search.results.is_empty() {
        lines.push(Line::from(Span::styled(
            fit(
                &format!(
                    "  {}",
                    t(lang, "Type a city, ENTER to search, ESC to cancel")
                ),
                width,
            ),
            Style::default().fg(colors.dim),
        )));
    } else {
        for (i, city) in app.search.results.iter().enumerate() {
            let selected = i == app.search.selected;
            let marker = if selected {
                if app.config.ascii { ">" } else { "▶" }
            } else {
                " "
            };
            let saved = if app.config.has_city(city) {
                saved_mark
            } else {
                " "
            };
            let left = format!("{marker} {saved} {}, {}", city.name, city.country);
            let right = format!(
                "{:.2},{:.2}  {}",
                city.latitude, city.longitude, city.timezone
            );
            let text = lr(&left, &right, width.saturating_sub(4));
            lines.push(Line::from(Span::styled(
                format!("  {text}  "),
                if selected {
                    Style::default()
                        .fg(colors.accent)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(colors.text)
                },
            )));
        }
        lines.push(Line::from(""));
        let hint = format!(
            "{} · {saved_mark} {}",
            t(lang, "↑/↓ select · ENTER add/open · ESC cancel"),
            t(lang, "saved")
        );
        lines.push(Line::from(Span::styled(
            fit(&format!("  {hint}"), width.saturating_sub(2)),
            Style::default().fg(colors.dim),
        )));
    }
    f.render_widget(Paragraph::new(lines), inner);
}

fn panel(app: &App, title: &str, accent: Color, colors: Palette) -> Block<'static> {
    panel_block(app.config.ascii, format!(" {title} "), accent, colors)
}

fn panel_block(ascii: bool, title: String, accent: Color, colors: Palette) -> Block<'static> {
    Block::default()
        .borders(Borders::ALL)
        .border_set(theme::border_set(ascii))
        .border_style(Style::default().fg(colors.border))
        .style(Style::default().fg(colors.text))
        .title(Line::from(Span::styled(
            title,
            Style::default().fg(accent).add_modifier(Modifier::BOLD),
        )))
}

fn draw_too_small(f: &mut Frame, area: Rect, colors: Palette) {
    let text = vec![
        Line::from(Span::styled(
            "RUSTORM",
            Style::default()
                .fg(colors.accent)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "TERMINAL TOO SMALL",
            Style::default().fg(colors.temp),
        )),
        Line::from(Span::styled(
            format!("RESIZE TO 80×24  ·  NOW {}×{}", area.width, area.height),
            Style::default().fg(colors.dim),
        )),
    ];
    f.render_widget(Paragraph::new(text).alignment(Alignment::Center), area);
}

fn loading_radar(ascii: bool, tick: u64) -> Vec<String> {
    let frames = if ascii {
        vec![
            vec!["    .-.", "   /   \\", "  |  o  |", "   \\   /", "    `-'"],
            vec!["    .-.", "   / | \\", "  |  o  |", "   \\   /", "    `-'"],
            vec!["    .-.", "   /  |\\", "  |  o  |", "   \\   /", "    `-'"],
            vec!["    .-.", "   /   \\", "  |  o  |", "   \\  |/", "    `-'"],
        ]
    } else {
        vec![
            vec!["    .-.", "   /   \\", "  |  ◉  |", "   \\   /", "    `-'"],
            vec!["    .-.", "   / │ \\", "  |  ◉  |", "   \\   /", "    `-'"],
            vec!["    .-.", "   /  │\\", "  |  ◉  |", "   \\   /", "    `-'"],
            vec!["    .-.", "   /   \\", "  |  ◉  |", "   \\  │/", "    `-'"],
        ]
    };
    frames[(tick as usize / 4) % frames.len()]
        .iter()
        .map(|s| s.to_string())
        .collect()
}

fn temp_color(v: f32, colors: Palette) -> Color {
    if v >= 28.0 {
        colors.hot
    } else if v <= 2.0 {
        colors.secondary
    } else {
        colors.temp
    }
}

fn pressure_trend(data: &WeatherData) -> Option<f32> {
    let offset = data.city.offset_for(data.city.local_now().date_naive());
    let now = Utc::now().with_timezone(&offset);
    let target = now - chrono::Duration::hours(3);
    let past = data
        .hourly
        .iter()
        .min_by_key(|h| (h.time - target).num_minutes().abs())
        .map(|h| h.pressure)?;
    Some(data.current.pressure - past)
}

fn trend_arrow(trend: Option<f32>) -> &'static str {
    match trend {
        Some(v) if v > 1.0 => "↑",
        Some(v) if v < -1.0 => "↓",
        _ => "→",
    }
}

fn moon_for_date(app: &App, date: chrono::NaiveDate) -> astro::MoonInfo {
    // Same local clock time as "now", so today's stage and DETAILS agree.
    let time = app.active_city().local_now().time();
    let local = app.active_city().local_datetime(date.and_time(time));
    astro::moon_info(local.with_timezone(&Utc))
}

fn format_minutes_span(minutes: u32) -> String {
    format!("{}h {:02}m", minutes / 60, minutes % 60)
}

/// Center inside an exact-width cell, padding both sides. `center` only adds
/// leading spaces, which leaves variable gaps when values have mixed widths.
fn slot_center(s: &str, width: usize) -> String {
    let w = UnicodeWidthStr::width(s);
    if w >= width {
        return fit(s, width);
    }
    let left = (width - w) / 2;
    let right = width - w - left;
    format!("{}{}{}", " ".repeat(left), s, " ".repeat(right))
}

fn center(s: &str, width: usize) -> String {
    let w = UnicodeWidthStr::width(s);
    if w >= width {
        return fit(s, width);
    }
    format!("{}{}", " ".repeat((width - w) / 2), s)
}

fn lr(left: &str, right: &str, width: usize) -> String {
    let l = UnicodeWidthStr::width(left);
    let r = UnicodeWidthStr::width(right);
    if l + r + 1 > width {
        return fit(&format!("{left} {right}"), width);
    }
    format!("{}{}{}", left, " ".repeat(width - l - r), right)
}

fn width_of(s: &str) -> usize {
    UnicodeWidthStr::width(s)
}

fn pad(s: &str, width: usize) -> String {
    let w = width_of(s);
    if w >= width {
        s.to_string()
    } else {
        format!("{s}{}", " ".repeat(width - w))
    }
}

fn pad_left(s: &str, width: usize) -> String {
    let w = width_of(s);
    if w >= width {
        s.to_string()
    } else {
        format!("{}{s}", " ".repeat(width - w))
    }
}

fn clip(s: &str, width: usize) -> String {
    let mut out = String::new();
    let mut used = 0;
    for ch in s.chars() {
        let w = UnicodeWidthChar::width(ch).unwrap_or(0);
        if used + w > width {
            break;
        }
        out.push(ch);
        used += w;
    }
    out
}

fn fit(s: &str, width: usize) -> String {
    let mut out = String::new();
    let mut used = 0;
    for ch in s.chars() {
        let w = UnicodeWidthChar::width(ch).unwrap_or(0);
        if used + w > width {
            break;
        }
        out.push(ch);
        used += w;
    }
    if used < width {
        out.push_str(&" ".repeat(width - used));
    }
    out
}

// ------------------------------------------------------------------ numbers
//
// The numeric view is a separate read of the same data: the curves stay in
// CHARTS, and `v` swaps the whole stage body for a table. Every numeric stage
// has its own table shape, because a 24-hour temperature list and a whole-month
// moon calendar have nothing in common.

/// Stage body for the numeric view. Never empty: any stage without a bespoke
/// table falls back to the hourly readout.
/// The direction stage's second page: a braille compass rose, a numeric
/// readout for the cursor hour, and a compact hours-by-sector histogram when
/// the panel is tall enough to earn one.
fn compass_body(
    app: &App,
    data: &WeatherData,
    width: usize,
    height: usize,
    colors: Palette,
) -> Vec<Line<'static>> {
    let lang = app.lang();
    let day = app.selected_day;
    let hour = app.cursor_fraction().floor() as u32;
    let p = data.hour(day, hour);
    let live = app.cursor_now && day == 0;
    let dir = if live {
        data.current.wind_dir
    } else {
        p.map(|h| h.wind_dir).unwrap_or(data.current.wind_dir)
    };
    let speed = if live {
        data.current.wind_speed
    } else {
        p.map(|h| h.wind_speed).unwrap_or(data.current.wind_speed)
    };
    let gust = if live {
        data.current.gust
    } else {
        p.map(|h| h.gust).unwrap_or(data.current.gust)
    };
    let day_info = data.daily.get(day);
    let dominant = day_info.map_or(dir, |d| d.wind_dir);
    let max_wind = day_info.map_or(speed, |d| d.wind_max);
    let peak_hour = (0..24u32)
        .filter_map(|h| data.hour(day, h))
        .max_by(|a, b| a.wind_speed.total_cmp(&b.wind_speed))
        .map(|h| h.time.hour())
        .unwrap_or(hour);
    let ascii = app.config.ascii;

    let mut right: Vec<Line<'static>> = vec![
        Line::from(Span::styled(
            format!("  ▌ {}", app.cursor_label()),
            Style::default()
                .fg(colors.accent)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        compass_stat(
            app,
            "FROM",
            format!("{} · {:.0}°", dir16(dir), dir.rem_euclid(360.0)),
            colors.accent,
            colors,
        ),
        compass_stat(
            app,
            "SPEED",
            format!("{} · Bft {}", wind(speed, app.units()), beaufort(speed)),
            colors.text,
            colors,
        ),
        compass_stat(
            app,
            "GUSTS",
            wind(gust, app.units()),
            colors.secondary,
            colors,
        ),
        Line::from(""),
        compass_stat(
            app,
            "DOMINANT",
            format!(
                "{} · {} {}",
                dir16(dominant),
                t(lang, "MAX"),
                wind(max_wind, app.units())
            ),
            colors.secondary,
            colors,
        ),
        compass_stat(
            app,
            "PEAK",
            format!("{peak_hour:02}:00"),
            colors.dim,
            colors,
        ),
    ];

    let two_col = width >= 58 && height >= 9;
    let gap = 2;
    let left_w = if two_col {
        (width.saturating_sub(gap) * 55 / 100).max(22)
    } else {
        width
    };
    let right_w = width.saturating_sub(gap + left_w);
    let caption_h = usize::from(two_col && height >= 12);
    let rose_h = if two_col {
        height.saturating_sub(caption_h).min(left_w / 2).max(7)
    } else {
        (height.saturating_sub(6)).clamp(7, 12)
    };
    let rose_w = (rose_h * 2).min(left_w).max(15).min(left_w);

    // The histogram only fits when the right rail has room below the readout.
    if two_col && height >= 20 && right_w >= 28 {
        let mut counts = [0u32; 8];
        for h in 0..24u32 {
            if let Some(point) = data.hour(day, h) {
                let idx = ((point.wind_dir.rem_euclid(360.0) / 45.0).round() as usize) % 8;
                counts[idx] += 1;
            }
        }
        let max_count = counts.iter().copied().max().unwrap_or(0).max(1);
        let names = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
        let bar_w = right_w.saturating_sub(12).clamp(4, 16);
        right.push(Line::from(""));
        right.push(Line::from(Span::styled(
            format!("  ▌ {}", t(lang, "HOURS BY DIRECTION")),
            Style::default().fg(colors.dim),
        )));
        for (i, name) in names.iter().enumerate() {
            let count = counts[i];
            let color = if count == max_count {
                colors.accent
            } else {
                colors.secondary
            };
            right.push(Line::from(vec![
                Span::styled(format!("  {name:<3}"), Style::default().fg(colors.dim)),
                Span::styled(
                    art::bar(count as f32, max_count as f32, bar_w, ascii),
                    Style::default().fg(color),
                ),
                Span::styled(format!(" {count:>2}h"), Style::default().fg(colors.dim)),
            ]));
        }
    }

    let rose = art::compass_rose(dir, rose_w, rose_h, app.compass_sweep(), speed, ascii);
    let mut left: Vec<Line<'static>> = rose
        .iter()
        .map(|row| {
            Line::from(Span::styled(
                center(row, left_w),
                Style::default().fg(colors.accent),
            ))
        })
        .collect();
    if caption_h > 0 {
        left.push(Line::from(Span::styled(
            center(t(lang, "F BARB POINTS TO SOURCE"), left_w),
            Style::default().fg(colors.dim),
        )));
    }

    if !two_col {
        left.extend(right);
        left.truncate(height);
        return left;
    }

    let rows = left.len().max(right.len()).min(height);
    let mut out = Vec::with_capacity(rows);
    for i in 0..rows {
        let mut spans: Vec<Span<'static>> = Vec::new();
        if let Some(line) = left.get(i) {
            let used: usize = line.spans.iter().map(|s| width_of(&s.content)).sum();
            spans.extend(line.spans.clone());
            if used < left_w {
                spans.push(Span::raw(" ".repeat(left_w - used)));
            }
        } else {
            spans.push(Span::raw(" ".repeat(left_w)));
        }
        spans.push(Span::raw(" ".repeat(gap)));
        if let Some(line) = right.get(i) {
            spans.extend(clip_spans(line.spans.clone(), right_w));
        }
        out.push(Line::from(spans));
    }
    out
}

fn compass_stat(
    app: &App,
    label: &'static str,
    value: String,
    color: Color,
    colors: Palette,
) -> Line<'static> {
    Line::from(vec![
        Span::styled(
            format!("  {}", pad(t(app.lang(), label), 9)),
            Style::default().fg(colors.dim),
        ),
        Span::styled(
            value,
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        ),
    ])
}

fn numbers_body(app: &App, stage: Stage, width: usize, height: usize) -> Vec<Line<'static>> {
    let Some(data) = app.active() else {
        return vec![Line::from(Span::styled(
            center(t(app.lang(), "loading"), width),
            Style::default().fg(Color::Rgb(100, 116, 139)),
        ))];
    };
    let colors = Palette::for_hour(app.active_city().local_now().hour());
    let mut lines = match stage {
        Stage::Moon => moon_numbers(app, data, width, height, colors),
        Stage::Sun => sun_numbers(app, data, width, colors),
        Stage::Week => week_numbers(app, data, width, colors),
        _ => hourly_numbers(app, data, stage, width, height, colors),
    };
    // A tall sheet has room for one day-summary line under the hourly table.
    // Short sheets keep every row for the hours themselves.
    if !matches!(stage, Stage::Moon | Stage::Sun | Stage::Week)
        && let Some(line) = numbers_day_summary(app, data, stage, width, colors)
        && lines.len() + 2 <= height
    {
        lines.push(Line::from(""));
        lines.push(line);
    }
    lines
}

/// One line of day-level numbers: the reason to read the table rather than
/// a single current value. It is stage-specific but deliberately terse.
fn numbers_day_summary(
    app: &App,
    data: &WeatherData,
    stage: Stage,
    width: usize,
    colors: Palette,
) -> Option<Line<'static>> {
    let day = data.daily.get(app.selected_day)?;
    let lang = app.lang();
    let units = app.units();
    let hours: Vec<&crate::model::HourPoint> = data.day_hours(app.selected_day).collect();
    let finite = |v: f32| v.is_finite();
    let mut parts: Vec<String> = Vec::new();
    match stage {
        Stage::Temp | Stage::Details => {
            let mean = data.mean_temp_for_day(app.selected_day)?;
            parts.push(format!("{} {}", t(lang, "AVG"), temp(mean, units)));
            parts.push(format!("{} {}", t(lang, "HIGH"), temp(day.tmax, units)));
            parts.push(format!("{} {}", t(lang, "LOW"), temp(day.tmin, units)));
            if let Some(hum) = data.humidity_for_day(app.selected_day) {
                parts.push(format!("{} {hum:.0}%", t(lang, "HUM")));
            }
        }
        Stage::Rain => {
            parts.push(format!("{} {:.0}%", t(lang, "MAX"), day.precip_prob));
            parts.push(format!("{} {:.1} mm", t(lang, "TOTAL"), day.precip_sum));
            if let Some(hum) = data.humidity_for_day(app.selected_day) {
                parts.push(format!("{} {hum:.0}%", t(lang, "HUM")));
            }
        }
        Stage::Wind => {
            let gust = hours
                .iter()
                .map(|h| h.gust)
                .filter(|v| finite(*v))
                .fold(f32::NAN, f32::max);
            parts.push(format!("{} {}", t(lang, "MAX"), wind(day.wind_max, units)));
            if gust.is_finite() {
                parts.push(format!("{} {}", t(lang, "GUST"), wind(gust, units)));
            }
            parts.push(format!("{} {}", t(lang, "DOMINANT"), dir16(day.wind_dir)));
        }
        Stage::Dir => {
            parts.push(format!("{} {}", t(lang, "DOMINANT"), dir16(day.wind_dir)));
            parts.push(format!("{} {}", t(lang, "MAX"), wind(day.wind_max, units)));
            if let Some(hour) = hours
                .iter()
                .max_by(|a, b| a.gust.total_cmp(&b.gust))
                .map(|h| h.time.hour())
            {
                parts.push(format!("{} {hour:02}:00", t(lang, "PEAK")));
            }
        }
        Stage::Uv => {
            let peak = hours
                .iter()
                .max_by(|a, b| a.uv.total_cmp(&b.uv))
                .map(|h| h.time.hour())
                .unwrap_or(0);
            parts.push(format!("{} {:.1}", t(lang, "MAX"), day.uv_max));
            parts.push(format!("{} {peak:02}:00", t(lang, "PEAK")));
            parts.push(t(lang, uv_category(day.uv_max)).to_string());
        }
        Stage::Vis => {
            let min = hours
                .iter()
                .map(|h| h.visibility)
                .filter(|v| finite(*v))
                .fold(f32::NAN, f32::min);
            if min.is_finite() {
                parts.push(format!("{} {}", t(lang, "MIN"), visibility(min, units)));
            }
            if let Some(hum) = data.humidity_for_day(app.selected_day) {
                parts.push(format!("{} {hum:.0}%", t(lang, "HUM")));
            }
        }
        Stage::Press => {
            let min = hours
                .iter()
                .map(|h| h.pressure)
                .filter(|v| finite(*v))
                .fold(f32::NAN, f32::min);
            let max = hours
                .iter()
                .map(|h| h.pressure)
                .filter(|v| finite(*v))
                .fold(f32::NAN, f32::max);
            if min.is_finite() && max.is_finite() {
                parts.push(format!("{} {}", t(lang, "MIN"), pressure(min, units)));
                parts.push(format!("{} {}", t(lang, "MAX"), pressure(max, units)));
                parts.push(format!(
                    "{} {}",
                    t(lang, "RANGE"),
                    pressure(max - min, units)
                ));
            }
        }
        Stage::Air => {
            if let Some(max) = day.aqi_max {
                parts.push(format!("{} {max:.0}", t(lang, "MAX")));
            }
            if let Some(air) = &data.air {
                parts.push(format!("PM2.5 {:.0}", air.pm25));
                parts.push(format!("PM10 {:.0}", air.pm10));
            }
        }
        _ => return None,
    }
    if parts.is_empty() {
        return None;
    }
    let text = format!("  {}", parts.join(" · "));
    if width_of(&text) > width {
        return None;
    }
    Some(Line::from(Span::styled(
        text,
        Style::default().fg(colors.dim),
    )))
}

/// A numeric column: label, value, and the colour that ties it back to its
/// curve. Bundled into an alias because the table row nests it twice.
type NumberCell = (&'static str, f32, Color);
type NumberRow = (u32, Condition, Vec<NumberCell>);

/// One hour per row: the number the curve was drawing, six decimals of it.
fn hourly_numbers(
    app: &App,
    data: &WeatherData,
    stage: Stage,
    width: usize,
    height: usize,
    colors: Palette,
) -> Vec<Line<'static>> {
    let day = app.selected_day;
    let cursor = app.cursor_fraction();
    let date = data
        .daily
        .get(day)
        .map(|d| d.date)
        .unwrap_or_else(|| app.active_city().local_now().date_naive());
    let convert = |v: f32| display_value(v, stage, app.units());
    let mut table: Vec<NumberRow> = Vec::new();
    for hour in 0..24u32 {
        let Some(p) = data.hour(day, hour) else {
            continue;
        };
        let mut cols: Vec<(&'static str, f32, Color)> = Vec::new();
        match stage {
            Stage::Temp | Stage::Details => {
                cols.push(("TEMP", convert(p.temp), colors.temp));
                cols.push(("FEELS", convert(p.feels), colors.secondary));
                cols.push(("HUM", p.humidity, colors.accent));
            }
            Stage::Rain => {
                cols.push(("PROB", p.precip_prob, colors.secondary));
                cols.push(("MM", p.precip, colors.accent));
                cols.push(("CLOUD", p.cloud, colors.dim));
            }
            Stage::Wind => {
                cols.push(("WIND", convert(p.wind_speed), colors.accent));
                cols.push(("GUST", convert(p.gust), colors.dim));
                cols.push(("DIR", p.wind_dir, colors.secondary));
            }
            Stage::Dir => {
                cols.push(("DIR", p.wind_dir, colors.secondary));
                cols.push(("WIND", convert(p.wind_speed), colors.accent));
                cols.push(("GUST", convert(p.gust), colors.dim));
            }
            Stage::Uv => {
                cols.push(("UV", p.uv, colors.temp));
                cols.push(("CLOUD", p.cloud, colors.dim));
                cols.push(("HUM", p.humidity, colors.accent));
            }
            Stage::Vis => {
                cols.push((
                    "VIS",
                    display_value(p.visibility, stage, app.units()),
                    colors.secondary,
                ));
                cols.push(("HUM", p.humidity, colors.accent));
                cols.push(("CLOUD", p.cloud, colors.dim));
            }
            Stage::Press => {
                cols.push((
                    "PRESS",
                    display_value(p.pressure, stage, app.units()),
                    colors.accent,
                ));
                cols.push(("HUM", p.humidity, colors.accent));
                cols.push(("CLOUD", p.cloud, colors.dim));
            }
            Stage::Air => {
                cols.push(("AQI", p.aqi.unwrap_or(f32::NAN), colors.moderate));
                cols.push((
                    "PM2.5",
                    data.air.as_ref().map(|a| a.pm25).unwrap_or(f32::NAN),
                    colors.dim,
                ));
                cols.push(("HUM", p.humidity, colors.accent));
            }
            _ => {
                cols.push(("TEMP", convert(p.temp), colors.temp));
            }
        }
        table.push((hour, Condition::from_code(p.code), cols));
    }
    let header: Vec<&'static str> = table
        .first()
        .map(|(_, _, c)| c.iter().map(|(name, _, _)| *name).collect())
        .unwrap_or_default();

    // A wide, tall panel can show the whole day in one column. Short panels
    // split the day into 00–11 / 12–23 so all 24 hours stay visible instead
    // of scrolling a narrow window.
    if width >= 76 && height < 27 {
        return hourly_numbers_split(app, &table, &header, width, height, date, colors);
    }
    let (col_ws, wx_w, name_w) = hourly_columns(app, &table, &header, width);

    let mut lines = vec![hourly_header(app, &header, &col_ws, wx_w, name_w, colors)];
    let rows = height.saturating_sub(lines.len() + 1);
    let start = if table.len() <= rows {
        0
    } else {
        // Keep the cursor hour in view when the panel cannot show all 24 rows.
        let cur = cursor.floor() as usize;
        cur.saturating_sub(rows / 2).min(table.len() - rows)
    };
    for (hour, cond, cells) in table.iter().skip(start).take(rows) {
        lines.push(hourly_row(
            app, *hour, *cond, cells, date, &col_ws, wx_w, name_w, cursor, colors,
        ));
    }
    lines
}

/// Column widths for one hourly block. Widths are content widths; the gutter
/// between columns is added by the header and row renderers so two columns can
/// never glue their digits together. Any slack goes back into the numeric
/// columns, which keeps the table filling its panel.
fn hourly_columns(
    app: &App,
    table: &[NumberRow],
    header: &[&'static str],
    width: usize,
) -> (Vec<usize>, usize, usize) {
    let cols = header.len().max(1);
    // The weather tag needs room beside the numbers. Below this width the
    // numeric columns win: a clipped sky label is worse than no sky label.
    let wx_w = if width >= 38 { 5 } else { 0 };
    let value_ws: Vec<usize> = (0..cols)
        .map(|i| {
            table
                .iter()
                .filter_map(|(_, _, c)| c.get(i))
                .map(|(_, v, _)| UnicodeWidthStr::width(fmt_number(*v).as_str()))
                .max()
                .unwrap_or(1)
                .max(4)
        })
        .collect();
    // Widths follow the widest of the translated label and any value, so a
    // translated label like "PM2.5" or "WIND km/h" never collides with the
    // column to its right.
    let mut col_ws: Vec<usize> = (0..cols)
        .map(|i| {
            let label = header
                .get(i)
                .map(|n| localized_label(app, n))
                .unwrap_or_default();
            UnicodeWidthStr::width(label.as_str())
                .max(value_ws[i])
                .max(4)
        })
        .collect();
    let fixed = 8 + wx_w;
    let gaps = cols.saturating_sub(1);
    let mut name_w = if wx_w > 0 {
        width
            .saturating_sub(fixed + col_ws.iter().sum::<usize>() + gaps + 1)
            .min(10)
    } else {
        0
    };
    // The condition name is the first thing to go when space is tight; below
    // a half-width panel there is no room for it at all.
    if name_w < 7 || width < 42 {
        name_w = 0;
    }
    loop {
        let total = fixed + col_ws.iter().sum::<usize>() + gaps + name_w + usize::from(name_w > 0);
        if total <= width {
            break;
        }
        let mut shrunk = false;
        if name_w > 0 {
            name_w = 0;
            shrunk = true;
        }
        let widest = col_ws
            .iter()
            .enumerate()
            .filter(|(i, w)| **w > value_ws[*i].max(4))
            .max_by_key(|(_, w)| **w)
            .map(|(i, _)| i);
        if let Some(i) = widest {
            col_ws[i] -= 1;
            shrunk = true;
        }
        if !shrunk {
            break;
        }
    }
    let used = fixed + col_ws.iter().sum::<usize>() + gaps + name_w + usize::from(name_w > 0);
    let extra = width.saturating_sub(used + 1);
    if extra > 0 {
        let add = extra / cols;
        for w in &mut col_ws {
            *w += add;
        }
    }
    (col_ws, wx_w, name_w)
}

fn hourly_header(
    app: &App,
    header: &[&'static str],
    col_ws: &[usize],
    wx_w: usize,
    name_w: usize,
    colors: Palette,
) -> Line<'static> {
    let mut head = vec![Span::styled(
        format!("  {}", pad(t(app.lang(), "TIME"), 6)),
        Style::default().fg(colors.dim),
    )];
    if wx_w > 0 {
        head.push(Span::styled(
            format!(" {}", " ".repeat(4)),
            Style::default().fg(colors.dim),
        ));
        if name_w > 0 {
            head.push(Span::styled(
                fit(t(app.lang(), "WEATHER"), name_w),
                Style::default().fg(colors.dim),
            ));
        }
    }
    for (i, name) in header.iter().enumerate() {
        let w = col_ws.get(i).copied().unwrap_or(6);
        if i > 0 || name_w > 0 {
            head.push(Span::raw(" "));
        }
        let label = localized_label(app, name);
        let label = if width_of(&label) > w {
            // A squeezed column drops its unit suffix before it drops the
            // meaning: "WIND km/h" becomes "WIND", not "WIND k".
            let base = t(app.lang(), name).to_string();
            if width_of(&base) <= w {
                pad_left(&base, w)
            } else {
                fit(&base, w)
            }
        } else {
            pad_left(&label, w)
        };
        head.push(Span::styled(label, Style::default().fg(colors.dim)));
    }
    Line::from(head)
}

#[allow(clippy::too_many_arguments)]
fn hourly_row(
    app: &App,
    hour: u32,
    cond: Condition,
    cells: &[NumberCell],
    date: chrono::NaiveDate,
    col_ws: &[usize],
    wx_w: usize,
    name_w: usize,
    cursor: f32,
    colors: Palette,
) -> Line<'static> {
    let active = hour as f32 <= cursor && cursor < (hour + 1) as f32;
    let mut spans = vec![Span::styled(
        format!(" {}{:>2}:00 ", if active { "●" } else { " " }, hour),
        Style::default().fg(if active { colors.accent } else { colors.dim }),
    )];
    if wx_w > 0 {
        let is_day = astro::solar_elevation(date, app.active_city(), hour as f64) > 0.0;
        spans.push(Span::styled(
            format!(" {} ", art::condition_tag(cond, is_day)),
            Style::default().fg(if cond == Condition::Clear {
                colors.temp
            } else if cond.is_wet() {
                colors.secondary
            } else {
                colors.dim
            }),
        ));
        if name_w > 0 {
            spans.push(Span::styled(
                fit(t(app.lang(), cond.short_key()), name_w),
                Style::default().fg(colors.text),
            ));
        }
    }
    for (i, (_, value, color)) in cells.iter().enumerate() {
        let w = col_ws.get(i).copied().unwrap_or(6);
        if i > 0 || name_w > 0 {
            spans.push(Span::raw(" "));
        }
        spans.push(Span::styled(
            format!("{:>width$}", fmt_number(*value), width = w),
            Style::default().fg(*color),
        ));
    }
    Line::from(spans)
}

fn hourly_numbers_split(
    app: &App,
    table: &[NumberRow],
    header: &[&'static str],
    width: usize,
    height: usize,
    date: chrono::NaiveDate,
    colors: Palette,
) -> Vec<Line<'static>> {
    let gap = 2usize;
    let half_w = width.saturating_sub(gap) / 2;
    let cursor = app.cursor_fraction();
    let rows = height.saturating_sub(1).clamp(1, 12);
    let mut halves: Vec<Vec<Line<'static>>> = Vec::with_capacity(2);
    for part in 0..2 {
        let start = part * 12;
        let block: Vec<NumberRow> = table.iter().skip(start).take(rows).cloned().collect();
        if block.is_empty() {
            halves.push(Vec::new());
            continue;
        }
        let (col_ws, wx_w, name_w) = hourly_columns(app, &block, header, half_w);
        let mut lines = vec![hourly_header(app, header, &col_ws, wx_w, name_w, colors)];
        for (hour, cond, cells) in &block {
            lines.push(hourly_row(
                app, *hour, *cond, cells, date, &col_ws, wx_w, name_w, cursor, colors,
            ));
        }
        halves.push(lines);
    }
    let count = halves[0].len().max(halves[1].len());
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let mut spans: Vec<Span<'static>> = Vec::new();
        let mut used = 0usize;
        if let Some(line) = halves[0].get(i) {
            used = line.width();
            spans.extend(line.spans.iter().cloned());
        }
        spans.push(Span::raw(
            " ".repeat(half_w.saturating_sub(used).saturating_add(gap)),
        ));
        if let Some(line) = halves[1].get(i) {
            spans.extend(line.spans.iter().cloned());
        }
        out.push(Line::from(spans));
    }
    out
}

/// Equal-weight mean of the daily means, matching the points on the week
/// curve. Missing days are skipped rather than counted as zero.
fn weekly_mean_temp(data: &WeatherData) -> Option<f32> {
    let mut sum = 0.0;
    let mut count = 0usize;
    for day in 0..data.daily.len().min(7) {
        if let Some(mean) = data.mean_temp_for_day(day) {
            sum += mean;
            count += 1;
        }
    }
    (count > 0).then_some(sum / count as f32)
}

/// Week curve as numbers: one row per day with high, low, mean and the swing.
fn week_numbers(
    app: &App,
    data: &WeatherData,
    width: usize,
    colors: Palette,
) -> Vec<Line<'static>> {
    let mut lines: Vec<Line<'static>> = Vec::new();
    let days: Vec<&DayPoint> = data.daily.iter().take(7).collect();
    if days.is_empty() {
        return lines;
    }
    let (value_w, _) = table_metrics(width, 4);
    let mut head = vec![Span::styled(
        format!("  {:<8}", ""),
        Style::default().fg(colors.dim),
    )];
    for name in ["MAX", "MIN", "AVG", "RANGE"] {
        head.push(Span::styled(
            format!("{:>width$}", t(app.lang(), name), width = value_w + 1),
            Style::default().fg(colors.dim),
        ));
    }
    lines.push(Line::from(head));
    // A tiny sparkline of the weekly means, so the table has a shape too.
    let means: Vec<f32> = days
        .iter()
        .enumerate()
        .map(|(i, d)| data.mean_temp_for_day(i).unwrap_or((d.tmax + d.tmin) / 2.0))
        .collect();
    lines.push(Line::from(Span::styled(
        format!("  {}", art::sparkline(&means, 7, app.config.ascii)),
        Style::default().fg(colors.accent),
    )));
    for (i, day) in days.iter().enumerate() {
        let avg = data
            .mean_temp_for_day(i)
            .unwrap_or((day.tmax + day.tmin) / 2.0);
        let label = if i == 0 {
            t(app.lang(), "TODAY").to_string()
        } else {
            format!(
                "{} {:02}",
                weekday(app.lang(), weekday_key(day.date)),
                day.date.day()
            )
        };
        let selected = i == app.selected_day;
        let mut spans = vec![Span::styled(
            format!("  {:<8}", fit(&label, 8)),
            Style::default().fg(if selected { colors.accent } else { colors.dim }),
        )];
        let cells = [
            display_value(day.tmax, Stage::Temp, app.units()),
            display_value(day.tmin, Stage::Temp, app.units()),
            display_value(avg, Stage::Temp, app.units()),
            display_value(day.tmax - day.tmin, Stage::Temp, app.units()),
        ];
        for (j, v) in cells.iter().enumerate() {
            spans.push(Span::styled(
                format!("{:>width$}", format!("{v:.1}°"), width = value_w + 1),
                Style::default().fg(if j == 2 {
                    colors.secondary
                } else {
                    colors.text
                }),
            ));
        }
        lines.push(Line::from(spans));
    }
    lines.push(Line::from(""));
    let week_mean = weekly_mean_temp(data).unwrap_or(0.0);
    let caption = t(app.lang(), "AVERAGE TEMPERATURE ACROSS THE WEEK");
    let value = format!("{} {}", t(app.lang(), "AVG"), temp(week_mean, app.units()));
    let summary = if width_of(caption) + width_of(&value) + 4 <= width {
        format!("  {caption}  ·  {value}")
    } else {
        format!("  {caption}")
    };
    lines.push(Line::from(Span::styled(
        fit(&summary, width),
        Style::default().fg(colors.dim),
    )));
    lines
}

/// The sun as a table: hour, elevation, and whether it is above the horizon.
fn sun_numbers(app: &App, data: &WeatherData, width: usize, colors: Palette) -> Vec<Line<'static>> {
    let mut lines: Vec<Line<'static>> = Vec::new();
    let date = data
        .daily
        .get(app.selected_day)
        .map(|d| d.date)
        .unwrap_or_else(|| app.active_city().local_now().date_naive());
    let city = app.active_city();
    let sun = astro::sun_times(date, city);
    let summary = format!(
        "{} {}  ·  {} {}  ·  {} {}",
        t(app.lang(), "SUNRISE"),
        sun.sunrise.clone().unwrap_or_else(|| "—".into()),
        t(app.lang(), "NOON"),
        astro::format_minutes(astro::solar_noon(date, city)),
        t(app.lang(), "SUNSET"),
        sun.sunset.clone().unwrap_or_else(|| "—".into())
    );
    lines.push(Line::from(Span::styled(
        format!("  {summary}"),
        Style::default().fg(colors.dim),
    )));
    lines.push(Line::from(""));
    let (value_w, _) = table_metrics(width, 2);
    lines.push(Line::from(vec![
        Span::styled(
            format!("  {:<6}", t(app.lang(), "TIME")),
            Style::default().fg(colors.dim),
        ),
        Span::styled(
            format!("{:>width$}", t(app.lang(), "ELEV"), width = value_w + 1),
            Style::default().fg(colors.dim),
        ),
        Span::styled("  STATE", Style::default().fg(colors.dim)),
    ]));
    let cursor = app.cursor_fraction();
    for hour in 0..24u32 {
        let elevation = astro::solar_elevation(date, city, hour as f64);
        let active = hour as f32 <= cursor && cursor < (hour + 1) as f32;
        lines.push(Line::from(vec![
            Span::styled(
                format!("{}{:>2}:00 ", if active { "●" } else { " " }, hour),
                Style::default().fg(if active { colors.accent } else { colors.dim }),
            ),
            Span::styled(
                format!(
                    "{:>width$}",
                    format!("{elevation:.1}°"),
                    width = value_w + 1
                ),
                Style::default().fg(if elevation > 0.0 {
                    colors.temp
                } else {
                    colors.dim
                }),
            ),
            Span::styled(
                format!(
                    "  {}",
                    if elevation > 0.0 {
                        t(app.lang(), "DAYLIGHT")
                    } else {
                        t(app.lang(), "NIGHT")
                    }
                ),
                Style::default().fg(if elevation > 0.0 {
                    colors.secondary
                } else {
                    colors.dim
                }),
            ),
        ]));
    }
    lines
}

/// The moon as a calendar: every day of the month with its phase, plus the
/// month's rise/set span and distance range.
fn moon_numbers(
    app: &App,
    data: &WeatherData,
    width: usize,
    height: usize,
    colors: Palette,
) -> Vec<Line<'static>> {
    let mut lines: Vec<Line<'static>> = Vec::new();
    let date = data
        .daily
        .get(app.selected_day)
        .map(|d| d.date)
        .unwrap_or_else(|| app.active_city().local_now().date_naive());
    let city = app.active_city();
    let moon = moon_for_date(app, date);
    let (rise, set) = astro::moon_rise_set(date, city);
    let distance = astro::moon_distance_km(date, city);
    let rise = rise.unwrap_or_else(|| "—".into());
    let set = set.unwrap_or_else(|| "—".into());
    let name = t(app.lang(), astro::moon_name_key(moon.fraction));
    // The summary sheds detail as the panel narrows, so the oldest and most
    // important number (the phase itself) is never the one that gets clipped.
    // Below 56 cells the compact calendar carries the distance in its header,
    // which buys the row that would otherwise be spent on a blank separator.
    let compact = width < 56 || height < 12;
    let mut summary = if compact {
        format!(
            "  {name} · {:.0}% · ↑{rise} ↓{set}",
            moon.illumination * 100.0
        )
    } else {
        format!(
            "  {name} · {:.0}% · ↑{rise} ↓{set} · {distance:.0} km",
            moon.illumination * 100.0
        )
    };
    // Next full moon belongs on the numeric page too, but only when the
    // summary still fits; a clipped date is worse than no date.
    if !compact && let Some(next) = astro::next_full_at(date, city) {
        let extra = format!(
            " · {} {}",
            t(app.lang(), "NEXT FULL"),
            next.format("%m-%d %H:%M")
        );
        if width_of(&summary) + width_of(&extra) <= width {
            summary.push_str(&extra);
        }
    }
    lines.push(Line::from(Span::styled(
        fit(&summary, width),
        Style::default().fg(colors.secondary),
    )));
    let year = chrono::Datelike::year(&date);
    let month = chrono::Datelike::month(&date);
    for line in moon_calendar_lines(
        app,
        year,
        month,
        date,
        width.saturating_sub(2),
        colors,
        compact,
    ) {
        let mut spans = vec![Span::raw("  ")];
        spans.extend(line.spans);
        lines.push(Line::from(spans));
    }
    // With a tall panel, fill the remaining rows with the next week of rise
    // and set times. The horizon changes fastest day to day, so these are the
    // numbers worth keeping beside the month calendar.
    let remaining = height.saturating_sub(lines.len());
    let rows = remaining.saturating_sub(1).min(7);
    if !compact && rows > 0 {
        // The first column carries a marker plus a weekday and day, so it is
        // wider than a bare day number. Every numeric column then gets one
        // separator cell; without it PHASE ran straight into MOONRISE.
        let day_w = 9usize;
        let value_w = table_metrics(width, 3).0 + 2;
        lines.push(Line::from(vec![
            Span::styled(
                format!("  {:<day_w$}", t(app.lang(), "DAY")),
                Style::default().fg(colors.dim),
            ),
            Span::styled(
                format!("{:>width$}", t(app.lang(), "PHASE"), width = value_w),
                Style::default().fg(colors.dim),
            ),
            Span::styled(
                format!("{:>width$}", t(app.lang(), "MOONRISE"), width = value_w),
                Style::default().fg(colors.dim),
            ),
            Span::styled(
                format!("{:>width$}", t(app.lang(), "MOONSET"), width = value_w),
                Style::default().fg(colors.dim),
            ),
        ]));
        for (i, day) in data
            .daily
            .iter()
            .skip(app.selected_day)
            .take(rows)
            .enumerate()
        {
            let fraction = moon_fraction_local(city, day.date);
            let illum = (1.0 - (std::f64::consts::TAU * fraction).cos()) / 2.0 * 100.0;
            let (r, s) = astro::moon_rise_set(day.date, city);
            let selected = i == 0;
            lines.push(Line::from(vec![
                Span::styled(
                    format!(
                        "  {:<day_w$}",
                        format!(
                            "{} {} {:02}",
                            if selected { "●" } else { " " },
                            weekday(app.lang(), weekday_key(day.date)),
                            day.date.day()
                        )
                    ),
                    Style::default().fg(if selected { colors.accent } else { colors.dim }),
                ),
                Span::styled(
                    format!(
                        "{:>width$}",
                        format!(
                            "{} {illum:.0}%",
                            art::moon_glyph_for(fraction, app.config.ascii)
                        ),
                        width = value_w
                    ),
                    Style::default().fg(colors.secondary),
                ),
                Span::styled(
                    format!(
                        "{:>width$}",
                        r.unwrap_or_else(|| "—".into()),
                        width = value_w
                    ),
                    Style::default().fg(colors.text),
                ),
                Span::styled(
                    format!(
                        "{:>width$}",
                        s.unwrap_or_else(|| "—".into()),
                        width = value_w
                    ),
                    Style::default().fg(colors.text),
                ),
            ]));
        }
    }
    lines
}

fn days_in_month(year: i32, month: u32) -> u32 {
    let (next_y, next_m) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    let first = chrono::NaiveDate::from_ymd_opt(year, month, 1);
    let next = chrono::NaiveDate::from_ymd_opt(next_y, next_m, 1);
    match (first, next) {
        (Some(first), Some(next)) => (next - first).num_days() as u32,
        _ => 30,
    }
}

/// Lunation fraction at local noon, so the calendar strip matches the disc.
fn moon_fraction_local(city: &crate::model::City, date: chrono::NaiveDate) -> f64 {
    let Some(naive) = date.and_hms_opt(12, 0, 0) else {
        return 0.0;
    };
    let at = city.local_datetime(naive).with_timezone(&Utc);
    astro::moon_info(at).fraction
}

fn fmt_number(v: f32) -> String {
    if !v.is_finite() {
        "—".into()
    } else if v.abs() >= 100.0 {
        format!("{v:.0}")
    } else {
        format!("{v:.1}")
    }
}

/// Column headers come from the model as stable English keys; translate them
/// and append the unit once, in the header rather than on every cell.
fn localized_label(app: &App, key: &'static str) -> String {
    let unit = match key {
        "WIND" | "GUST" => {
            if app.units() == Units::Imperial {
                " mph"
            } else {
                " km/h"
            }
        }
        "TEMP" | "FEELS" => {
            if app.units() == Units::Imperial {
                "°F"
            } else {
                "°C"
            }
        }
        "PROB" | "HUM" | "CLOUD" => "%",
        "MM" => " mm",
        "DIR" => "°",
        "UV" => "",
        "VIS" => {
            if app.units() == Units::Imperial {
                " mi"
            } else {
                " km"
            }
        }
        "PRESS" => {
            if app.units() == Units::Imperial {
                " inHg"
            } else {
                " hPa"
            }
        }
        _ => "",
    };
    format!("{}{unit}", t(app.lang(), key))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::model::{AirQuality, City, ProviderId};
    use std::time::{Duration, Instant};

    fn demo_app() -> App {
        App::new(Config {
            provider: ProviderId::Demo,
            ..Config::default()
        })
    }

    fn line_text(line: &Line<'_>) -> String {
        line.spans.iter().map(|s| s.content.as_ref()).collect()
    }

    #[test]
    fn stages_cover_all_twelve_in_display_order() {
        let labels: Vec<&str> = Stage::ALL.iter().map(|s| s.label()).collect();
        assert_eq!(
            labels,
            [
                "DETAILS", "TEMP", "RAIN", "WIND", "DIR", "MOON", "SUN", "AIR", "UV", "VIS",
                "PRESS", "WEEK"
            ]
        );
        assert_eq!(Stage::Dir.next(), Stage::Moon);
        assert_eq!(Stage::Wind.next(), Stage::Dir);
        assert_eq!(Stage::Press.next(), Stage::Week);
        assert_eq!(Stage::Week.next(), Stage::Details);
        assert_eq!(Stage::Details.prev(), Stage::Week);
    }

    #[test]
    fn direction_view_toggle_names_the_compass() {
        let mut app = demo_app();
        app.set_stage(Stage::Dir);
        assert_eq!(app.view_toggle_label(), "COMPASS");
        assert_eq!(app.view_page_label(), "CURVE");
        app.toggle_view();
        assert_eq!(app.view_toggle_label(), "CURVE");
        assert_eq!(app.view_page_label(), "COMPASS");
        app.set_stage(Stage::Temp);
        assert_eq!(app.view_toggle_label(), "NUMBERS");
        assert_eq!(app.view_page_label(), "CURVE");
        app.toggle_view();
        assert_eq!(app.view_page_label(), "NUMBERS");
    }

    #[test]
    fn numeric_view_is_remembered_per_stage() {
        let mut app = demo_app();
        app.set_stage(Stage::Uv);
        app.toggle_view();
        assert!(app.numbers_view());
        app.set_stage(Stage::Week);
        assert!(!app.numbers_view());
        app.toggle_view();
        assert!(app.numbers_view());
        app.set_stage(Stage::Uv);
        assert!(app.numbers_view());
        app.toggle_view();
        assert!(!app.numbers_view());
    }

    #[test]
    fn theme_is_fixed_github_dark() {
        let dawn = Palette::for_hour(6);
        let night = Palette::for_hour(21);
        assert_eq!(dawn.accent, night.accent);
        assert_eq!(dawn.border, Color::Rgb(48, 54, 61));
        assert_eq!(dawn.accent, Color::Rgb(88, 166, 255));

        use ratatui::Terminal;
        use ratatui::backend::TestBackend;
        let mut app = demo_app();
        app.config.animations = false;
        let backend = TestBackend::new(120, 40);
        let mut terminal = Terminal::new(backend).expect("terminal");
        terminal.draw(|f| draw(f, &app)).expect("draw");
        let buffer = terminal.backend().buffer();
        // The dashboard uses the terminal's own background; only foreground
        // colors are set, so no cell should carry a concrete background.
        let no_bg = |bg: Option<Color>| bg.is_none() || bg == Some(Color::Reset);
        assert!(no_bg(buffer[(28, 10)].style().bg));
        assert!(no_bg(buffer[(2, 10)].style().bg));
        assert!(no_bg(buffer[(2, 1)].style().bg));
    }

    #[test]
    fn moon_disc_uses_white_only() {
        use art::MoonShade;
        for shade in [
            MoonShade::Dark,
            MoonShade::Dim,
            MoonShade::Mid,
            MoonShade::Lit,
        ] {
            assert_eq!(shade_color(shade), Color::White, "{shade:?}");
        }
        assert_eq!(shade_color(MoonShade::None), Color::Reset);
    }

    #[test]
    fn moon_body_renders_the_disc_in_white_only() {
        let app = demo_app();
        let colors = Palette::for_hour(12);
        let lines = moon_body(&app, colors, 80, 20);
        let mut disc_spans = 0;
        for line in &lines {
            for span in &line.spans {
                if span
                    .content
                    .chars()
                    .any(|c| ('\u{2800}'..='\u{28ff}').contains(&c))
                {
                    disc_spans += 1;
                    assert_eq!(
                        span.style.fg,
                        Some(Color::White),
                        "disc span is not white: {:?}",
                        span.content
                    );
                }
            }
        }
        assert!(disc_spans > 0, "the moon page should draw a braille disc");
    }

    #[test]
    fn details_preview_fills_the_panel_with_the_stage_page() {
        let mut app = demo_app();
        let colors = Palette::for_hour(12);
        app.stage_changed = Instant::now();
        app.config.animations = false;
        let lines = details_body(&app, colors, 87, 16);
        assert_eq!(lines.len(), 16);
        let text = lines.iter().map(line_text).collect::<Vec<_>>().join("\n");
        assert!(text.contains("READOUT · 24H TEMPERATURE"), "{text}");
        assert!(text.contains("00h"), "axis missing: {text}");
        assert!(text.contains("00    02"), "ribbon missing: {text}");
        // The readout speaks with the demo's current observation, which moves
        // with the clock. Assert the structure, not a frozen temperature.
        let readout = line_text(&lines[lines.len() - 2]);
        assert!(readout.contains("FEELS"), "readout missing: {readout:?}");
        assert!(
            readout.contains(&app.cursor_label()),
            "readout lost its cursor label: {readout:?}"
        );
        let last = line_text(lines.last().expect("preview"));
        assert!(last.contains("00h"), "scrubber missing: {last:?}");
        for line in &lines {
            assert!(
                width_of(&line_text(line)) <= 87,
                "{:?} wider than 87",
                line_text(line)
            );
        }
    }

    #[test]
    fn details_preview_covers_every_rotating_stage() {
        let mut app = demo_app();
        let colors = Palette::for_hour(12);
        app.config.animations = false;
        for (index, stage) in Stage::READOUT.iter().enumerate() {
            app.stage_changed = Instant::now() - Duration::from_secs(index as u64 * 15 + 1);
            let lines = details_body(&app, colors, 87, 16);
            assert_eq!(lines.len(), 16, "{stage:?}");
            let text = lines.iter().map(line_text).collect::<Vec<_>>().join("\n");
            assert!(
                text.contains(t(Lang::En, stage_title(*stage))),
                "{stage:?}: {text}"
            );
            let last = line_text(lines.last().expect("preview"));
            assert!(!last.trim().is_empty(), "{stage:?} leaves an empty bottom");
            for line in &lines {
                assert!(
                    width_of(&line_text(line)) <= 87,
                    "{stage:?}: {:?} wider than 87",
                    line_text(line)
                );
            }
        }
    }

    #[test]
    fn details_readout_rotates_through_every_metric() {
        let mut app = demo_app();
        let colors = Palette::for_hour(12);
        app.config.animations = false;
        for (index, stage) in Stage::READOUT.iter().enumerate() {
            app.stage_changed = Instant::now() - Duration::from_secs(index as u64 * 15 + 1);
            let lines = details_body(&app, colors, 89, 15);
            assert!(!lines.is_empty());
            let text = lines.iter().map(line_text).collect::<Vec<_>>().join("\n");
            assert!(text.contains("READOUT"), "{text}");
            assert!(
                text.contains(t(Lang::En, stage_title(*stage))),
                "{stage:?}: {text}"
            );
            for line in &lines {
                assert!(
                    width_of(&line_text(line)) <= 89,
                    "{:?} wider than 89",
                    line_text(line)
                );
            }
        }
    }

    #[test]
    fn details_rotation_grows_the_curve_without_wiping() {
        let mut app = demo_app();
        let colors = Palette::for_hour(12);
        app.config.animations = true;
        app.day_changed = Instant::now() - Duration::from_secs(5);
        app.stage_changed = Instant::now() - Duration::from_secs(15) - Duration::from_millis(60);

        let ink = |lines: &[Line<'static>]| {
            lines
                .iter()
                .flat_map(|line| line_text(line).chars().collect::<Vec<_>>())
                .filter(|ch| *ch != ' ' && *ch != '\u{2800}')
                .count()
        };
        let early = details_stage_preview(&app, colors, 87, 14);
        assert!(
            early.iter().all(|line| !line_text(line).contains('┃')),
            "the rotating preview must not draw a reveal edge"
        );

        app.stage_changed = Instant::now() - Duration::from_secs(16);
        let settled = details_stage_preview(&app, colors, 87, 14);
        assert!(
            ink(&early) < ink(&settled),
            "the curve should still be growing early in the rotation"
        );
    }

    #[test]
    fn add_city_screen_marks_saved_cities() {
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;
        let mut app = demo_app();
        app.overlay = Overlay::Search;
        app.search.query = "Berlin".into();
        app.search.results = vec![
            City::new("Berlin", "DE", 52.52, 13.405, "Europe/Berlin"),
            City::new("Beijing", "CN", 39.9042, 116.4074, "Asia/Shanghai"),
        ];
        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).expect("terminal");
        terminal.draw(|f| draw(f, &app)).expect("draw");
        let buffer = terminal.backend().buffer();
        let mut text = String::new();
        for y in 0..24 {
            for x in 0..80 {
                text.push_str(buffer[(x, y)].symbol());
            }
        }
        assert!(text.contains("ADD CITY"), "{text}");
        assert!(text.contains("Berlin"), "{text}");
        assert!(text.contains("Beijing"), "{text}");
        assert!(
            text.contains('✓'),
            "a saved city should be marked as already added"
        );
    }

    #[test]
    fn details_page_does_not_advertise_numbers() {
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;
        let app = demo_app();
        let backend = TestBackend::new(120, 40);
        let mut terminal = Terminal::new(backend).expect("terminal");
        terminal.draw(|f| draw(f, &app)).expect("draw");
        let buffer = terminal.backend().buffer();
        let mut text = String::new();
        for y in 0..40 {
            for x in 0..120 {
                text.push_str(buffer[(x, y)].symbol());
            }
        }
        assert!(
            !text.contains("NUMBERS"),
            "DETAILS should not offer a numeric page"
        );
    }

    fn screen_lines(app: &App, width: u16, height: u16) -> Vec<String> {
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;
        let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("terminal");
        terminal.draw(|f| draw(f, app)).expect("draw");
        let buffer = terminal.backend().buffer();
        (0..height)
            .map(|y| {
                (0..width)
                    .map(|x| buffer[(x, y)].symbol())
                    .collect::<String>()
            })
            .collect()
    }

    /// The NOW panel is the left column; return its inner cells with the
    /// borders and the DETAILS column stripped.
    fn now_inner_lines(lines: &[String], panel_width: usize) -> Vec<String> {
        let mut inner = Vec::new();
        let mut inside = false;
        for line in lines {
            let cells: Vec<char> = line.chars().collect();
            if !inside {
                let head: String = cells.iter().take(panel_width).collect();
                let compact: String = head.chars().filter(|ch| !ch.is_whitespace()).collect();
                if head.starts_with('┌') && (head.contains("NOW") || compact.contains("此刻")) {
                    inside = true;
                }
                continue;
            }
            match cells.first() {
                Some('│') => inner.push(cells.iter().skip(1).take(panel_width - 2).collect()),
                Some('└') => break,
                _ => {}
            }
        }
        inner
    }

    #[test]
    fn now_metrics_use_the_current_observation() {
        let mut app = demo_app();
        let colors = Palette::for_hour(12);
        {
            let data = app.data[0].as_mut().expect("demo data");
            data.current.temp = 2.0;
            data.current.humidity = 41.4;
            data.current.wind_speed = 23.0;
            data.current.uv = 4.6;
            data.current.visibility = 12.34;
            data.current.pressure = 1007.2;
            data.air = Some(AirQuality {
                us_aqi: 123.0,
                pm25: 88.0,
                pm10: 120.0,
            });
            // Hourly and daily aggregates must not leak into the added rows.
            for hour in &mut data.hourly {
                hour.humidity = 99.0;
                hour.wind_speed = 99.0;
                hour.uv = 11.0;
                hour.visibility = 99.0;
                hour.pressure = 900.0;
            }
            if let Some(day) = data.daily.first_mut() {
                day.tmax = 9.0;
                day.tmin = -4.0;
                day.uv_max = 12.0;
                day.aqi_max = Some(400.0);
            }
        }
        let data = app.data[0].as_ref().expect("demo data");
        let rows = now_metric_rows(&app, data, colors, 26);
        let labels: Vec<&str> = rows.iter().map(|row| row.label).collect();
        assert_eq!(labels, ["HUM", "WIND", "AIR", "UV", "VIS", "PRESS"]);
        assert_eq!(rows[0].value, "41%");
        assert_eq!(rows[1].value, "23 km/h");
        assert_eq!(rows[2].value, "123 SENSITIVE");
        assert_eq!(rows[2].color, colors.aqi(AqiCategory::Sensitive));
        assert_eq!(rows[3].value, "4.6 MODERATE");
        assert_eq!(rows[4].value, "12.3 km");
        assert_eq!(rows[5].value, "1007 hPa");
        assert_eq!(now_high_low(data, Units::Metric, Lang::En), "H 9°   L -4°");

        // A reading beyond today's summary still wins.
        app.data[0].as_mut().expect("demo data").current.temp = 14.0;
        let data = app.data[0].as_ref().expect("demo data");
        assert_eq!(now_high_low(data, Units::Metric, Lang::En), "H 14°   L -4°");
    }

    #[test]
    fn now_metrics_drop_long_bands_before_clipping() {
        let mut app = demo_app();
        let colors = Palette::for_hour(12);
        {
            let data = app.data[0].as_mut().expect("demo data");
            data.air = Some(AirQuality {
                us_aqi: 356.0,
                pm25: 280.0,
                pm10: 400.0,
            });
            data.current.uv = 10.5;
        }
        let data = app.data[0].as_ref().expect("demo data");
        let rows = now_metric_rows(&app, data, colors, 20);
        assert_eq!(rows[2].value, "356");
        assert_eq!(rows[2].color, colors.aqi(AqiCategory::Hazardous));

        app.config.lang = Lang::Zh;
        let rows = now_metric_rows(&app, data, colors, 20);
        let labels: Vec<&str> = rows.iter().map(|row| row.label).collect();
        assert_eq!(labels, ["HUM", "WIND", "AIR", "UV", "VIS", "PRESS"]);
        let rendered: String = rows
            .iter()
            .map(|row| format!("{} {}", t(Lang::Zh, row.label), row.value))
            .collect::<Vec<_>>()
            .join("\n");
        let expected = [
            format!("湿度 {:.0}%", data.current.humidity),
            format!("风 {}", wind(data.current.wind_speed, app.units())),
            "空气 356".to_string(),
            "紫外线 10.5".to_string(),
            format!(
                "能见度 {}",
                visibility(data.current.visibility, app.units())
            ),
            format!("气压 {}", pressure(data.current.pressure, app.units())),
        ];
        for expected in expected {
            assert!(
                rendered.contains(&expected),
                "{expected} missing:\n{rendered}"
            );
        }
    }

    #[test]
    fn now_panel_stacks_every_metric_with_margins() {
        let mut app = demo_app();
        app.config.animations = false;
        let greeting = t(
            Lang::En,
            astro::greeting_key(app.active_city().local_now().hour()),
        );
        let data = app.data[0].as_ref().expect("demo data");
        let expected = [
            ("HUM", format!("{:.0}%", data.current.humidity)),
            ("WIND", wind(data.current.wind_speed, app.units())),
            (
                "AIR",
                format!("{:.0}", data.air.as_ref().expect("air").us_aqi),
            ),
            ("UV", format!("{:.1}", data.current.uv)),
            ("VIS", visibility(data.current.visibility, app.units())),
            ("PRESS", pressure(data.current.pressure, app.units())),
        ];
        for (width, height, panel_width) in [(120u16, 40u16, 28usize), (80, 24, 24)] {
            let lines = screen_lines(&app, width, height);
            let inner = now_inner_lines(&lines, panel_width);
            let text = inner.join("\n");
            for (label, value) in &expected {
                let row = inner
                    .iter()
                    .find(|line| line.contains(label))
                    .unwrap_or_else(|| panic!("{width}x{height}: {label} missing\n{text}"));
                assert!(
                    row.contains(value),
                    "{width}x{height}: {label} row lost {value:?}: {row:?}"
                );
                assert!(
                    row.starts_with(' ') && row.ends_with(' '),
                    "{width}x{height}: {label} row touches a border: {row:?}"
                );
            }
            let pair = inner
                .iter()
                .find(|line| line.contains("H ") && line.contains("L "))
                .unwrap_or_else(|| panic!("{width}x{height}: high/low missing\n{text}"));
            assert!(pair.starts_with(' ') && pair.ends_with(' '), "{pair:?}");
            let greeting_row = inner
                .iter()
                .find(|line| line.contains(greeting))
                .unwrap_or_else(|| panic!("{width}x{height}: greeting missing\n{text}"));
            assert!(
                greeting_row.starts_with(' ') && greeting_row.ends_with(' '),
                "{width}x{height}: greeting touches a border: {greeting_row:?}"
            );
        }
    }

    #[test]
    fn now_panel_speaks_chinese_at_both_sizes() {
        let mut app = demo_app();
        app.config.lang = Lang::Zh;
        app.config.animations = false;
        for (width, height, panel_width) in [(120u16, 40u16, 28usize), (80, 24, 24)] {
            let inner = now_inner_lines(&screen_lines(&app, width, height), panel_width);
            // TestBackend pads the second cell of a wide CJK glyph with a
            // space, so compare the labels without whitespace.
            let text: String = inner
                .join("")
                .chars()
                .filter(|ch| !ch.is_whitespace())
                .collect();
            for label in ["湿度", "风", "空气", "紫外线", "能见度", "气压"] {
                assert!(
                    text.contains(label),
                    "{width}x{height}: {label} missing\n{text:?}"
                );
            }
        }
    }

    #[test]
    fn details_strip_keeps_the_day_ends_and_the_cursor_hour() {
        let mut app = demo_app();
        app.cursor_now = false;
        app.cursor_hour = 19;
        let colors = Palette::for_hour(19);
        let data = app.active().expect("demo data");
        for stage in Stage::READOUT
            .iter()
            .copied()
            .filter(|stage| *stage != Stage::Week)
        {
            let strip = details_strip_data(&app, data, stage).expect("strip");
            assert_eq!(strip.highlight, Some(19), "{stage:?}");
            let lines = render_details_strip(&strip, 53, colors);
            assert_eq!(lines.len(), 2, "{stage:?}");
            for line in &lines {
                assert!(
                    width_of(&line_text(line)) <= 53,
                    "{stage:?}: {:?}",
                    line_text(line)
                );
            }
            let ruler = line_text(&lines[1]);
            assert!(ruler.contains("00"), "{stage:?}: {ruler}");
            assert!(ruler.contains("19"), "{stage:?}: {ruler}");
            assert!(ruler.contains("23"), "{stage:?}: {ruler}");
            let current = lines[0]
                .spans
                .iter()
                .find(|span| span.style.fg == Some(colors.accent))
                .expect("highlighted value");
            assert!(current.style.add_modifier.contains(Modifier::BOLD));
        }
    }

    #[test]
    fn week_strip_marks_the_selected_day() {
        let app = demo_app();
        let colors = Palette::for_hour(12);
        let data = app.active().expect("demo data");
        let strip = details_strip_data(&app, data, Stage::Week).expect("strip");
        assert_eq!(strip.cells.len(), 7);
        assert_eq!(strip.highlight, Some(0));
        let lines = render_details_strip(&strip, 53, colors);
        let ruler = line_text(&lines[1]);
        // The demo week rolls with the wall clock; assert the ends rather than
        // hard-coding today's date.
        assert!(
            ruler.contains(&data.daily[0].date.day().to_string()),
            "{ruler}"
        );
        assert!(
            ruler.contains(&data.daily[6].date.day().to_string()),
            "{ruler}"
        );
        let current = lines[0]
            .spans
            .iter()
            .find(|span| span.style.fg == Some(colors.accent))
            .expect("highlighted value");
        assert!(current.style.add_modifier.contains(Modifier::BOLD));
    }

    #[test]
    fn strip_fade_reaches_the_dim_colour() {
        let colors = Palette::for_hour(12);
        assert_eq!(fade_color(colors, 0), colors.text);
        assert_eq!(fade_color(colors, 12), colors.dim);
        assert_eq!(fade_color(colors, 24), colors.dim);
    }

    #[test]
    fn uv_categories_follow_who_bands() {
        assert_eq!(uv_category(0.0), "UV LOW");
        assert_eq!(uv_category(2.99), "UV LOW");
        assert_eq!(uv_category(3.0), "UV MODERATE");
        assert_eq!(uv_category(5.99), "UV MODERATE");
        assert_eq!(uv_category(6.0), "UV HIGH");
        assert_eq!(uv_category(7.99), "UV HIGH");
        assert_eq!(uv_category(8.0), "UV EXTREME");
        assert_eq!(uv_category(12.5), "UV EXTREME");
    }

    #[test]
    fn weekly_mean_weights_days_equally() {
        let app = demo_app();
        let data = app.active().expect("demo data");
        let per_day: Vec<f32> = (0..data.daily.len().min(7))
            .filter_map(|day| data.mean_temp_for_day(day))
            .collect();
        assert!(!per_day.is_empty());
        let expected = per_day.iter().sum::<f32>() / per_day.len() as f32;
        let got = weekly_mean_temp(data).expect("weekly mean");
        assert!((got - expected).abs() < 1e-5, "{got} != {expected}");
        for (day, point) in data.daily.iter().take(7).enumerate() {
            let mean = data.mean_temp_for_day(day).expect("daily mean");
            assert!(mean >= point.tmin.min(point.tmax) - 0.001);
            assert!(mean <= point.tmax.max(point.tmin) + 0.001);
        }
    }

    #[test]
    fn compact_moon_calendar_keeps_the_month_in_one_header() {
        let app = demo_app();
        let date = chrono::NaiveDate::from_ymd_opt(2026, 11, 6).unwrap();
        let colors = Palette::for_hour(12);
        let full = moon_calendar_lines(&app, 2026, 11, date, 52, colors, false);
        let compact = moon_calendar_lines(&app, 2026, 11, date, 52, colors, true);
        assert_eq!(compact.len() + 1, full.len());
        let first = line_text(&compact[0]);
        assert!(first.contains("NOV 2026"), "{first}");
        assert!(first.contains("km"), "{first}");
        for line in &compact {
            assert!(width_of(&line_text(line)) <= 52, "{:?}", line_text(line));
        }
        // Six-week months still need every row in the compact form.
        assert_eq!(compact.len(), 7);
        assert!(moon_calendar_lines(&app, 2026, 11, date, 27, colors, true).is_empty());
    }

    #[test]
    fn chart_values_follow_display_units() {
        assert_eq!(display_value(0.0, Stage::Temp, Units::Imperial), 32.0);
        assert_eq!(display_value(10.0, Stage::Temp, Units::Imperial), 50.0);
        assert_eq!(display_value(10.0, Stage::Temp, Units::Metric), 10.0);
        assert!((display_value(100.0, Stage::Wind, Units::Imperial) - 62.1371).abs() < 0.01);
        assert_eq!(display_value(100.0, Stage::Wind, Units::Metric), 100.0);
        assert!(display_value(f32::NAN, Stage::Temp, Units::Imperial).is_nan());
    }

    #[test]
    fn compact_clear_icon_follows_daylight() {
        assert_eq!(compact_icon(Condition::Clear, true, false), "☀");
        assert_eq!(compact_icon(Condition::Clear, false, false), "☾");
        assert_eq!(compact_icon(Condition::Clear, false, true), "O");
    }
}
