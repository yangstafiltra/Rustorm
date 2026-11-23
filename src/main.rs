mod api;
mod app;
mod art;
mod astro;
mod chart;
mod config;
mod i18n;
mod model;
mod theme;
mod ui;

use std::io::{self, stdout};
use std::panic;
use std::time::Duration;

use anyhow::Result;
use clap::Parser;
use crossterm::cursor::Show;
use crossterm::event::{self, DisableMouseCapture, EnableMouseCapture, Event};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use unicode_width::UnicodeWidthStr;

use crate::app::App;
use crate::config::Config;
use crate::i18n::Lang;
use crate::model::{ProviderId, Units};

#[derive(Parser, Debug)]
#[command(
    name = "rustorm",
    version,
    about = "A seven-day weather station for the terminal"
)]
struct Args {
    /// Start with a city (geocoded if it is not in the config)
    #[arg(long)]
    city: Option<String>,
    /// Use deterministic offline data
    #[arg(long)]
    demo: bool,
    /// Replace decorative glyphs with plain ASCII
    #[arg(long)]
    ascii: bool,
    /// Units: metric or imperial
    #[arg(long, value_parser = ["metric", "imperial"])]
    units: Option<String>,
    /// Language: en or zh
    #[arg(long, value_parser = ["en", "zh"])]
    lang: Option<String>,
    /// Disable animations
    #[arg(long)]
    no_anim: bool,
    /// Provider: open-meteo, met-no, demo
    #[arg(long, value_parser = ["open-meteo", "met-no", "demo"])]
    provider: Option<String>,
    /// Render one frame headlessly and exit (development aid)
    #[arg(long, hide = true)]
    dump: bool,
    /// Dump width
    #[arg(long, default_value_t = 120, hide = true)]
    width: u16,
    /// Dump height
    #[arg(long, default_value_t = 40, hide = true)]
    height: u16,
    /// Force a stage in dump mode
    #[arg(long, hide = true)]
    stage: Option<String>,
    /// Force an overlay in dump mode (help, settings, board, search)
    #[arg(long, hide = true)]
    overlay: Option<String>,
    /// Freeze the animation at this progress (0.0-1.0) in dump mode
    #[arg(long, hide = true)]
    reveal: Option<f32>,
    /// Select a forecast day in dump mode (0 = today)
    #[arg(long, hide = true)]
    day: Option<usize>,
    /// Force a details readout metric in dump mode (0-based)
    #[arg(long, hide = true)]
    readout: Option<usize>,
    /// Force the numeric stage view in dump mode (curve, numbers)
    #[arg(long, hide = true)]
    view: Option<String>,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let mut config = Config::load();

    let mut city_added = false;
    if let Some(city) = &args.city {
        // Prefer a saved city: it works offline and avoids a needless network
        // round trip. Only unknown names go through geocoding.
        if let Some(idx) = config.find_city(city) {
            config.set_active(idx);
            city_added = true;
        } else {
            match api::geocode(city) {
                Ok(results) if !results.is_empty() => {
                    let city = results[0].clone();
                    let idx = config.add_city(city);
                    config.set_active(idx);
                    city_added = true;
                }
                Ok(_) => eprintln!("rustorm: no geocoding result for {city:?}"),
                Err(err) => eprintln!("rustorm: city lookup failed: {err:#}"),
            }
        }
    }
    if args.demo {
        config.provider = ProviderId::Demo;
    }
    if let Some(provider) = &args.provider {
        config.provider = match provider.as_str() {
            "met-no" => ProviderId::MetNo,
            "demo" => ProviderId::Demo,
            _ => ProviderId::OpenMeteo,
        };
    }
    if args.ascii {
        config.ascii = true;
    }
    if args.no_anim {
        config.animations = false;
    }
    if let Some(units) = &args.units {
        config.units = if units == "imperial" {
            Units::Imperial
        } else {
            Units::Metric
        };
    }
    if let Some(lang) = &args.lang {
        config.lang = Lang::parse(lang).unwrap_or(Lang::En);
    }
    // Command-line switches apply to this run only; in-app changes still save.
    // `--city` is the exception: adding a city is meant to be durable.
    if city_added {
        let _ = config.save();
    }

    if args.dump {
        return dump_frame(
            &config,
            DumpOptions {
                width: args.width.max(20),
                height: args.height.max(10),
                stage: args.stage,
                overlay: args.overlay,
                reveal: args.reveal,
                day: args.day,
                view: args.view,
                readout: args.readout,
            },
        );
    }

    // First launch: resolve the device location before the first frame, so the
    // opening page is the user's own weather. A saved city, demo data, or an
    // explicit provider choice means the user already said where they are.
    if config.needs_location()
        && args.city.is_none()
        && !args.demo
        && config.provider != ProviderId::Demo
    {
        locate_first_run(&mut config);
    }

    enable_raw_mode()?;
    let mut out = stdout();
    execute!(out, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(out);
    let mut terminal = Terminal::new(backend)?;

    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let _ = disable_raw_mode();
        let _ = execute!(
            io::stdout(),
            LeaveAlternateScreen,
            DisableMouseCapture,
            Show
        );
        default_hook(info);
    }));

    let mut app = App::new(config);
    let result = run(&mut terminal, &mut app);
    restore(&mut terminal)?;
    result
}

/// Resolve the device's own location before the first interactive frame.
///
/// The lookup is one-shot by design: success moves the city to the top and
/// failure is remembered as well, so an offline machine waits five seconds
/// once instead of on every start. Both paths only write a config that
/// `Config::load` considered safe to rewrite.
fn locate_first_run(config: &mut Config) {
    use std::sync::mpsc;

    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(api::geolocate());
    });
    match rx.recv_timeout(Duration::from_secs(5)) {
        Ok(Ok(city)) => {
            config.place_home_city(city);
        }
        Ok(Err(_)) | Err(_) => {
            config.located = true;
        }
    }
    if config.may_save {
        let _ = config.save();
    }
}

fn wait_for_data(app: &mut App) {
    use std::time::Instant;
    if app.config.provider == ProviderId::Demo {
        return;
    }
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        if app.pending_fetches == 0 {
            break;
        }
        app.drain();
        std::thread::sleep(Duration::from_millis(40));
    }
    app.drain();
    app.tick();
}

struct DumpOptions {
    width: u16,
    height: u16,
    stage: Option<String>,
    overlay: Option<String>,
    reveal: Option<f32>,
    day: Option<usize>,
    view: Option<String>,
    readout: Option<usize>,
}

fn dump_frame(config: &Config, opts: DumpOptions) -> Result<()> {
    use ratatui::backend::TestBackend;
    let mut app = App::new(config.clone());
    app.config.animations = false;
    app.anim_override = opts.reveal;
    if let Some(day) = opts.day {
        let day = day.min(6);
        app.selected_day = day;
        app.day_sel_from = 0;
        app.cursor_now = day == 0;
        if day != 0 {
            app.cursor_hour = 12;
        }
    }
    // Network fetches are asynchronous. Without this wait a dump of a live
    // provider would capture the loading frame instead of the real data, which
    // makes offline layout checks look like a data bug.
    wait_for_data(&mut app);
    if let Some(stage) = opts.stage.as_deref() {
        let stage = match stage.to_ascii_lowercase().as_str() {
            "details" => app::Stage::Details,
            "temp" => app::Stage::Temp,
            "rain" => app::Stage::Rain,
            "wind" => app::Stage::Wind,
            "dir" | "winddir" | "direction" => app::Stage::Dir,
            "moon" => app::Stage::Moon,
            "sun" => app::Stage::Sun,
            "air" => app::Stage::Air,
            "uv" => app::Stage::Uv,
            "vis" => app::Stage::Vis,
            "press" => app::Stage::Press,
            "week" => app::Stage::Week,
            _ => app::Stage::Details,
        };
        app.set_stage(stage);
    }
    if let Some(readout) = opts.readout {
        let period = app.config.details_rotate_secs.max(1);
        app.stage_changed =
            std::time::Instant::now() - Duration::from_secs(period * readout as u64 + 1);
    }
    if let Some(view) = opts.view.as_deref()
        && view.eq_ignore_ascii_case("numbers")
    {
        app.toggle_view();
    }
    let backend = TestBackend::new(opts.width, opts.height);
    let mut terminal = Terminal::new(backend)?;
    if let Some(overlay) = opts.overlay.as_deref() {
        app.overlay = match overlay.to_ascii_lowercase().as_str() {
            "help" => app::Overlay::Help,
            "settings" => app::Overlay::Settings,
            "board" => app::Overlay::CityBoard,
            "search" => app::Overlay::Search,
            _ => app::Overlay::None,
        };
        if app.overlay == app::Overlay::Search {
            app.search.query = "Berlin".into();
            app.search.results = vec![
                crate::model::City::new("Berlin", "DE", 52.52, 13.405, "Europe/Berlin"),
                crate::model::City::new("Bern", "CH", 46.948, 7.4474, "Europe/Zurich"),
            ];
        }
        if app.overlay == app::Overlay::CityBoard {
            app.board_sel = 1;
        }
    }
    terminal.draw(|f| ui::draw(f, &app))?;
    let buffer = terminal.backend().buffer();
    for y in 0..opts.height {
        let mut line = String::new();
        let mut x = 0;
        while x < opts.width {
            let symbol = buffer[(x, y)].symbol();
            let w = UnicodeWidthStr::width(symbol).max(1) as u16;
            let fits = w == 1 || UnicodeWidthStr::width(line.as_str()) as u16 + w <= opts.width;
            if !fits {
                break;
            }
            line.push_str(symbol);
            x += w;
        }
        println!("{}", line.trim_end());
    }
    Ok(())
}

/// Frame budget: 60 fps while animating, 10 fps when the screen is static.
/// Ratatui diffs buffers, so idle frames cost almost nothing.
const FRAME_ANIMATING: Duration = Duration::from_millis(16);
const FRAME_IDLE: Duration = Duration::from_millis(100);

fn run(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>, app: &mut App) -> Result<()> {
    loop {
        let frame_start = std::time::Instant::now();
        app.drain();
        app.tick();
        terminal.draw(|f| ui::draw(f, app))?;
        let budget = if app.is_animating() {
            FRAME_ANIMATING
        } else {
            FRAME_IDLE
        };
        // Subtract the time this frame already spent drawing, otherwise the
        // real cadence becomes budget + draw time and the animation runs slow.
        let wait = budget.saturating_sub(frame_start.elapsed());
        if event::poll(wait)?
            && let Event::Key(key) = event::read()?
            && key.kind == event::KeyEventKind::Press
        {
            app.on_key(key);
        }
        if app.quit {
            break;
        }
    }
    Ok(())
}

fn restore(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture,
        Show
    )?;
    terminal.show_cursor()?;
    Ok(())
}
