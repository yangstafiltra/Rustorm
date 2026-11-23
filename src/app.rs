use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use chrono::Timelike;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::api;
use crate::config::{self, Config};
use crate::i18n::{Lang, t};
use crate::model::{AirProvider, City, ProviderId, Units, WeatherData};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Details,
    Temp,
    Rain,
    Wind,
    Dir,
    Moon,
    Sun,
    Air,
    Uv,
    Vis,
    Press,
    Week,
}

impl Stage {
    pub const ALL: [Stage; 12] = [
        Stage::Details,
        Stage::Temp,
        Stage::Rain,
        Stage::Wind,
        Stage::Dir,
        Stage::Moon,
        Stage::Sun,
        Stage::Air,
        Stage::Uv,
        Stage::Vis,
        Stage::Press,
        Stage::Week,
    ];

    /// Metrics cycled by the readout at the bottom of `DETAILS`, in tab order.
    pub const READOUT: [Stage; 11] = [
        Stage::Temp,
        Stage::Rain,
        Stage::Wind,
        Stage::Dir,
        Stage::Moon,
        Stage::Sun,
        Stage::Air,
        Stage::Uv,
        Stage::Vis,
        Stage::Press,
        Stage::Week,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Stage::Details => "DETAILS",
            Stage::Temp => "TEMP",
            Stage::Rain => "RAIN",
            Stage::Wind => "WIND",
            Stage::Dir => "DIR",
            Stage::Moon => "MOON",
            Stage::Sun => "SUN",
            Stage::Air => "AIR",
            Stage::Uv => "UV",
            Stage::Vis => "VIS",
            Stage::Press => "PRESS",
            Stage::Week => "WEEK",
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|s| *s == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        let idx = Self::ALL.iter().position(|s| *s == self).unwrap_or(0);
        Self::ALL[(idx + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlay {
    None,
    Help,
    Settings,
    CityBoard,
    Search,
}

/// What occupies the stage panel. `View` chooses between the hourly curve and
/// the numeric table; the choice is remembered per stage so `v` toggles back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    #[default]
    Chart,
    Numbers,
}

impl View {
    pub fn toggled(self) -> Self {
        match self {
            View::Chart => View::Numbers,
            View::Numbers => View::Chart,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            View::Chart => "CURVE",
            View::Numbers => "NUMBERS",
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct SearchState {
    pub query: String,
    pub results: Vec<City>,
    pub selected: usize,
    pub busy: bool,
    pub error: Option<String>,
    /// Opened from the city board, so Esc and a successful add return there
    /// instead of dropping back to the dashboard.
    pub from_board: bool,
}

pub enum BgMsg {
    CityData {
        /// The config revision the request was issued against. `g` can move
        /// every city by one row; an answer tagged with an old revision would
        /// otherwise land on whichever city now owns that index.
        epoch: u64,
        idx: usize,
        result: Result<WeatherData, String>,
    },
    Search(String, Result<Vec<City>, String>),
    Geo(Result<City, String>),
}

pub struct App {
    pub config: Config,
    pub data: Vec<Option<WeatherData>>,
    pub errors: Vec<Option<String>>,
    pub loading: Vec<bool>,
    pub stage: Stage,
    pub started: Instant,
    pub stage_changed: Instant,
    pub compass_started: Instant,
    pub selected_day: usize,
    pub day_sel_from: usize,
    pub day_changed: Instant,
    pub cursor_hour: u32,
    pub cursor_now: bool,
    pub view: View,
    /// Per-stage view memory, indexed like `Stage::ALL`.
    pub stage_views: [View; Stage::ALL.len()],
    pub overlay: Overlay,
    pub settings_sel: usize,
    pub board_sel: usize,
    pub search: SearchState,
    pub presentation: bool,
    pub present_started: Instant,
    pub last_input: Instant,
    pub tx: Sender<BgMsg>,
    pub rx: Receiver<BgMsg>,
    pub pending_fetches: usize,
    pub last_refresh: Instant,
    /// Bumped whenever the city list is reordered; see `BgMsg::CityData`.
    pub fetch_epoch: u64,
    pub tick: u64,
    pub quit: bool,
    pub status: Option<(String, Instant)>,
    /// Test hook: pin the curve reveal so headless dumps can capture an
    /// intermediate animation frame. `None` in normal operation.
    pub anim_override: Option<f32>,
}

impl App {
    pub fn new(config: Config) -> Self {
        let (tx, rx) = channel();
        let n = config.cities.len();
        let mut app = Self {
            config,
            data: vec![None; n],
            errors: vec![None; n],
            loading: vec![false; n],
            stage: Stage::Details,
            started: Instant::now(),
            stage_changed: Instant::now(),
            compass_started: Instant::now(),
            selected_day: 0,
            day_sel_from: 0,
            day_changed: Instant::now(),
            cursor_hour: 0,
            cursor_now: true,
            view: View::Chart,
            stage_views: [View::Chart; Stage::ALL.len()],
            overlay: Overlay::None,
            settings_sel: 0,
            board_sel: 0,
            search: SearchState::default(),
            presentation: false,
            present_started: Instant::now(),
            last_input: Instant::now(),
            tx,
            rx,
            pending_fetches: 0,
            fetch_epoch: 0,
            last_refresh: Instant::now(),
            tick: 0,
            quit: false,
            status: None,
            anim_override: None,
        };
        app.cursor_hour = app.now_hour();
        app.load_caches();
        if app.config.provider == ProviderId::Demo {
            app.fill_demo();
        } else {
            app.refresh();
        }
        app
    }

    pub fn now_hour(&self) -> u32 {
        self.config.active_city().local_now().hour()
    }

    pub fn active(&self) -> Option<&WeatherData> {
        self.data.get(self.config.active).and_then(|d| d.as_ref())
    }

    pub fn active_city(&self) -> &City {
        self.config.active_city()
    }

    pub fn lang(&self) -> Lang {
        self.config.lang
    }

    pub fn units(&self) -> Units {
        self.config.units
    }

    pub fn cursor_fraction(&self) -> f32 {
        if self.cursor_now && self.selected_day == 0 {
            let now = self.config.active_city().local_now();
            now.hour() as f32 + now.minute() as f32 / 60.0
        } else {
            self.cursor_hour as f32
        }
    }

    pub fn cursor_label(&self) -> String {
        if self.cursor_now && self.selected_day == 0 {
            let now = self.config.active_city().local_now();
            format!("{:02}:{:02}", now.hour(), now.minute())
        } else {
            format!("{:02}:00", self.cursor_hour)
        }
    }

    /// Which metric the details readout is showing. The cycle starts when the
    /// page is entered (or when the interval changes) and walks the tab order.
    pub fn details_readout_index(&self) -> usize {
        let period = self.config.details_rotate_secs.max(1);
        let elapsed = self.stage_changed.elapsed().as_secs();
        (elapsed / period) as usize % Stage::READOUT.len()
    }

    pub fn details_readout_stage(&self) -> Stage {
        Stage::READOUT[self.details_readout_index()]
    }

    /// How long the chart grows in after a stage change.
    pub const REVEAL_MS: f32 = 900.0;
    /// How long the compass needle takes to sweep into place at startup.
    pub const COMPASS_MS: f32 = 1100.0;
    /// How long the 7-day selection underline takes to slide.
    pub const DAY_SLIDE_MS: f32 = 260.0;
    /// How long the curve takes to grow after the selected day changes.
    pub const DAY_REVEAL_MS: f32 = 340.0;
    /// How long the curve takes to grow after each `DETAILS` rotation.
    pub const DETAILS_REVEAL_MS: f32 = 420.0;

    /// Curve-growth progress. Stage changes, `DETAILS` rotations, and forecast
    /// day changes each run their own clock; the chart follows the youngest so
    /// the curve redraws after any of them.
    pub fn chart_reveal(&self) -> f32 {
        if let Some(v) = self.anim_override {
            return ease_out(v.clamp(0.0, 1.0));
        }
        if !self.config.animations {
            return 1.0;
        }
        let mut progress = self.stage_changed.elapsed().as_millis() as f32 / Self::REVEAL_MS;
        progress =
            progress.min(self.day_changed.elapsed().as_millis() as f32 / Self::DAY_REVEAL_MS);
        if self.stage == Stage::Details {
            let period_ms = self.config.details_rotate_secs.max(1) * 1000;
            let phase = (self.stage_changed.elapsed().as_millis() as u64 % period_ms) as f32;
            progress = progress.min(phase / Self::DETAILS_REVEAL_MS);
        }
        ease_out(progress.clamp(0.0, 1.0))
    }

    pub fn compass_sweep(&self) -> f32 {
        if let Some(v) = self.anim_override {
            return ease_out_cubic(v.clamp(0.0, 1.0));
        }
        if !self.config.animations {
            return 1.0;
        }
        ease_out_cubic(
            (self.compass_started.elapsed().as_millis() as f32 / Self::COMPASS_MS).clamp(0.0, 1.0),
        )
    }

    pub fn day_slide(&self) -> f32 {
        if let Some(v) = self.anim_override {
            return ease_out(v.clamp(0.0, 1.0));
        }
        if !self.config.animations {
            return 1.0;
        }
        ease_out(
            (self.day_changed.elapsed().as_millis() as f32 / Self::DAY_SLIDE_MS).clamp(0.0, 1.0),
        )
    }

    /// Slow loop for the NOW panel's weather icon. Wall-clock based so the
    /// twinkle does not speed up when the event loop switches to 60 fps.
    pub fn icon_frame(&self) -> usize {
        if !self.config.animations {
            return 0;
        }
        (self.started.elapsed().as_millis() / 750) as usize % 4
    }

    /// The selected forecast icon animates a little faster.
    pub fn selected_icon_frame(&self) -> usize {
        if !self.config.animations {
            return 0;
        }
        (self.started.elapsed().as_millis() / 360) as usize % 4
    }

    fn select_day(&mut self, day: usize) {
        if day != self.selected_day {
            self.day_sel_from = self.selected_day;
            self.selected_day = day;
            self.day_changed = Instant::now();
        }
    }

    /// Fraction of the current presentation slide that has elapsed. Drives the
    /// footer HUD so the auto-advance cadence is visible, not just implied.
    pub fn present_progress(&self) -> f32 {
        if !self.presentation {
            return 0.0;
        }
        let secs = self.config.presentation_secs.max(1) as f32;
        (self.present_started.elapsed().as_secs_f32() / secs).clamp(0.0, 1.0)
    }

    /// True while the curve is still growing or the compass is sweeping, so the
    /// event loop can switch to a high frame rate and drop back to a lazy tick
    /// when idle.
    pub fn is_animating(&self) -> bool {
        if !self.config.animations {
            return false;
        }
        let stage_ms = self.stage_changed.elapsed().as_millis() as f32;
        let day_ms = self.day_changed.elapsed().as_millis() as f32;
        let details_running = self.stage == Stage::Details && {
            let period_ms = self.config.details_rotate_secs.max(1) * 1000;
            let phase = (stage_ms as u64 % period_ms) as f32;
            phase < Self::DETAILS_REVEAL_MS
        };
        details_running
            || stage_ms < Self::REVEAL_MS
            || day_ms < Self::DAY_REVEAL_MS
            || (self.compass_started.elapsed().as_millis() as f32) < Self::COMPASS_MS
    }

    pub fn drain(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                BgMsg::CityData { epoch, idx, result } => {
                    if epoch != self.fetch_epoch {
                        // The list moved after this request went out (a `g`
                        // placed the home city at the top), so `idx` no longer
                        // names the city the answer is about.
                        continue;
                    }
                    self.pending_fetches = self.pending_fetches.saturating_sub(1);
                    if idx < self.data.len() {
                        self.loading[idx] = false;
                        let was_empty = self.data[idx].is_none();
                        match result {
                            Ok(data) => {
                                self.errors[idx] = None;
                                api::save_cache_async(data.clone());
                                self.data[idx] = Some(data);
                                // First data for the visible city: replay the
                                // chart growth so the panel fills in instead of
                                // popping from "loading" to final.
                                if idx == self.config.active {
                                    self.compass_started = Instant::now();
                                }
                                if was_empty && idx == self.config.active {
                                    self.stage_changed = Instant::now();
                                }
                            }
                            Err(err) => {
                                self.errors[idx] = Some(err);
                            }
                        }
                    }
                }
                BgMsg::Search(query, result) => {
                    // Typing invalidates the in-flight request. Drop its answer
                    // instead of showing results for a query the user has left.
                    if query != self.search.query.trim() {
                        continue;
                    }
                    self.search.busy = false;
                    match result {
                        Ok(cities) => {
                            self.search.results = cities;
                            self.search.selected = 0;
                            if self.search.results.is_empty() {
                                self.search.error = Some(t(self.lang(), "No matches").to_string());
                            }
                        }
                        Err(err) => self.search.error = Some(err),
                    }
                }
                BgMsg::Geo(result) => match result {
                    Ok(city) => {
                        let name = city.name.clone();
                        self.apply_location(city);
                        if self.config.may_save {
                            let _ = self.config.save();
                        }
                        self.status = Some((
                            format!("{}: {name}", t(self.lang(), "MY LOCATION")),
                            Instant::now(),
                        ));
                    }
                    Err(err) => {
                        self.status = Some((
                            format!("{}: {err}", t(self.lang(), "location failed")),
                            Instant::now(),
                        ));
                    }
                },
            }
        }
    }

    pub fn tick(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        if let Some((_, at)) = &self.status
            && at.elapsed() > Duration::from_secs(6)
        {
            self.status = None;
        }
        if self.presentation
            && self.present_started.elapsed().as_secs() >= self.config.presentation_secs
        {
            // A show should cycle through the real views; DETAILS is a
            // summary page, not a slide, so skip it here.
            self.set_stage(presentation_next(self.stage));
            self.stage_changed = Instant::now();
            self.present_started = Instant::now();
        }
        let refresh_secs = self.config.refresh_minutes * 60;
        if self.pending_fetches == 0
            && self.config.provider != ProviderId::Demo
            && self.last_refresh.elapsed().as_secs() >= refresh_secs
        {
            self.refresh();
        }
    }

    pub fn on_key(&mut self, key: KeyEvent) {
        self.last_input = Instant::now();
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.quit = true;
            return;
        }

        match self.overlay {
            Overlay::Help => {
                if matches!(
                    key.code,
                    KeyCode::Esc | KeyCode::Char('?') | KeyCode::Char('q')
                ) {
                    self.overlay = Overlay::None;
                }
                return;
            }
            Overlay::Settings => {
                self.settings_key(key);
                return;
            }
            Overlay::CityBoard => {
                self.board_key(key);
                return;
            }
            Overlay::Search => {
                self.search_key(key);
                return;
            }
            Overlay::None => {}
        }

        if self.presentation {
            self.presentation = false;
            // Only an explicit stop gets a confirmation; another action should
            // not leave a stale "presentation" message in the footer.
            if key.code == KeyCode::Char('p') {
                self.status = Some((t(self.lang(), "PRESENT OFF").to_string(), Instant::now()));
                return;
            }
        }

        // Alt+digit picks a city; a plain digit picks a stage, matching the
        // twelve tabs across the top of the stage panel.
        if key.modifiers.contains(KeyModifiers::ALT)
            && let KeyCode::Char(c) = key.code
            && c.is_ascii_digit()
        {
            if let Some(digit @ 1..=9) = c.to_digit(10) {
                let idx = digit as usize - 1;
                if idx < self.config.cities.len() {
                    self.config.set_active(idx);
                    let _ = self.config.save();
                    self.after_city_change();
                }
            }
            return;
        }

        match key.code {
            KeyCode::Char('q') => self.quit = true,
            KeyCode::Esc => self.quit = true,
            KeyCode::Char('r') => self.refresh(),
            KeyCode::Char('c') => self.open_search(false),
            KeyCode::Char('m') => self.open_board(),
            KeyCode::Char('s') => {
                self.overlay = Overlay::Settings;
                self.settings_sel = 0;
            }
            KeyCode::Char('l') => {
                self.config.lang = self.config.lang.toggle();
                let _ = self.config.save();
            }
            KeyCode::Char('u') => {
                self.config.units = match self.config.units {
                    Units::Metric => Units::Imperial,
                    Units::Imperial => Units::Metric,
                };
                let _ = self.config.save();
            }
            KeyCode::Char('P') => {
                self.config.provider = self.config.provider.next();
                let _ = self.config.save();
                self.provider_changed();
            }
            KeyCode::Tab if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.set_stage(self.stage.prev())
            }
            KeyCode::Tab => self.set_stage(self.stage.next()),
            KeyCode::BackTab => self.set_stage(self.stage.prev()),
            KeyCode::Char(',') if key.modifiers.contains(KeyModifiers::ALT) => {
                self.config.next_city(-1);
                let _ = self.config.save();
                self.after_city_change();
            }
            KeyCode::Char('.') if key.modifiers.contains(KeyModifiers::ALT) => {
                self.config.next_city(1);
                let _ = self.config.save();
                self.after_city_change();
            }
            KeyCode::Char(',') => self.set_stage(self.stage.prev()),
            KeyCode::Char('.') => self.set_stage(self.stage.next()),
            KeyCode::Char('p') => {
                self.presentation = !self.presentation;
                self.present_started = Instant::now();
                self.stage_changed = Instant::now();
            }
            KeyCode::Left => self.step_day(-1),
            KeyCode::Right => self.step_day(1),
            KeyCode::Char('[') => {
                // Moon phase and the other day-based pages only change when
                // the selected date changes, so an hourly scrubber would move
                // without changing what the page shows.
                if self.day_based() {
                    self.step_day(-1);
                } else {
                    self.adjust_hour(-1);
                }
            }
            KeyCode::Char(']') => {
                if self.day_based() {
                    self.step_day(1);
                } else {
                    self.adjust_hour(1);
                }
            }
            KeyCode::Char('n') => self.back_to_now(),
            // Both keys toggle the numeric stage page; `i` reads as
            // "information" and `v` as "view", and either is easy to reach.
            KeyCode::Char('v') | KeyCode::Char('i') => self.toggle_view(),
            KeyCode::Char('a') => {
                self.config.animations = !self.config.animations;
                let _ = self.config.save();
            }
            KeyCode::Char('d') => {
                self.config.provider = ProviderId::Demo;
                let _ = self.config.save();
                self.provider_changed();
            }
            KeyCode::Char('g') => self.start_geo(),
            KeyCode::Char('?') => self.overlay = Overlay::Help,
            KeyCode::Char(c) => {
                if let Some(stage) = stage_for_digit(c, key.modifiers) {
                    self.set_stage(stage);
                }
            }
            _ => {}
        }
    }

    pub fn set_stage(&mut self, stage: Stage) {
        if self.stage != stage {
            let leaving = self.stage_index();
            self.stage_views[leaving] = self.view;
            self.stage = stage;
            self.view = self.stage_views[self.stage_index()];
            if stage == Stage::Details {
                self.view = View::Chart;
                self.stage_views[self.stage_index()] = View::Chart;
            }
            self.stage_changed = Instant::now();
            self.present_started = Instant::now();
        }
    }

    fn stage_index(&self) -> usize {
        Stage::ALL
            .iter()
            .position(|s| *s == self.stage)
            .unwrap_or(0)
    }

    /// Switch the stage panel between the curve and the numeric table. The
    /// choice is remembered per stage, so leaving WIND in NUMBERS and coming
    /// back lands on the table again.
    pub fn toggle_view(&mut self) {
        if self.stage == Stage::Details {
            return;
        }
        self.view = self.view.toggled();
        let idx = self.stage_index();
        self.stage_views[idx] = self.view;
        self.stage_changed = Instant::now();
    }

    /// Text tables want a wider column than the chart gutter, so the stage
    /// layout has to know which view it is drawing.
    pub fn numbers_view(&self) -> bool {
        self.stage != Stage::Details && self.view == View::Numbers
    }

    /// Label for the `i`/`v` toggle. The direction stage's second page is a
    /// compass, so "NUMBERS" would be the wrong promise there.
    pub fn view_toggle_label(&self) -> &'static str {
        if self.numbers_view() {
            "CURVE"
        } else if self.stage == Stage::Dir {
            "COMPASS"
        } else {
            "NUMBERS"
        }
    }

    /// Name of the page currently occupying the stage body.
    pub fn view_page_label(&self) -> &'static str {
        if self.numbers_view() && self.stage == Stage::Dir {
            "COMPASS"
        } else {
            self.view.label()
        }
    }

    /// Pages whose content is selected by date rather than by hour. `DETAILS`
    /// shows day-level sun/moon data, and `WEEK` is a seven-day chart.
    pub fn day_based(&self) -> bool {
        matches!(self.stage, Stage::Details | Stage::Moon | Stage::Week)
    }

    pub fn step_day(&mut self, delta: i32) {
        let max = self
            .active()
            .map(|d| d.daily.len().saturating_sub(1))
            .unwrap_or(6) as i32;
        let day = (self.selected_day as i32 + delta).clamp(0, max) as usize;
        self.select_day(day);
        self.cursor_now = day == 0;
        if !self.cursor_now {
            self.cursor_hour = 12;
        }
    }

    pub fn adjust_hour(&mut self, delta: i32) {
        if self.cursor_now {
            self.cursor_hour = self.now_hour();
            self.cursor_now = false;
        }
        self.cursor_hour = ((self.cursor_hour as i32 + delta).rem_euclid(24)) as u32;
    }

    pub fn back_to_now(&mut self) {
        self.select_day(0);
        self.cursor_now = true;
        self.cursor_hour = self.now_hour();
        self.stage_changed = Instant::now();
    }

    pub fn refresh(&mut self) {
        if self.pending_fetches > 0 {
            return;
        }
        if self.config.provider == ProviderId::Demo {
            self.fill_demo();
            self.last_refresh = Instant::now();
            return;
        }
        let n = self.config.cities.len();
        self.pending_fetches = n;
        self.loading.fill(true);
        self.last_refresh = Instant::now();
        api::refresh_all(&self.config, self.tx.clone(), self.fetch_epoch);
    }

    fn refresh_one(&mut self, idx: usize) {
        let Some(city) = self.config.cities.get(idx).cloned() else {
            return;
        };
        let tx = self.tx.clone();
        let provider = self.config.provider;
        let air = self.config.air_provider;
        let epoch = self.fetch_epoch;
        if idx < self.loading.len() {
            self.loading[idx] = true;
        }
        self.pending_fetches = self.pending_fetches.saturating_add(1);
        std::thread::spawn(move || {
            let result = api::fetch(&city, provider, air).map_err(|e| format!("{e:#}"));
            let _ = tx.send(BgMsg::CityData { epoch, idx, result });
        });
    }

    fn load_caches(&mut self) {
        for (i, city) in self.config.cities.iter().enumerate() {
            if i >= self.data.len() {
                break;
            }
            if self.config.provider == ProviderId::Demo {
                self.data[i] = Some(self.demo_for(city));
            } else {
                self.data[i] = config::load_cache(city, self.config.provider).map(|mut data| {
                    if self.config.air_provider == AirProvider::Off {
                        strip_air(&mut data);
                    }
                    data
                });
            }
        }
    }

    fn fill_demo(&mut self) {
        self.compass_started = Instant::now();
        for (i, city) in self.config.cities.iter().enumerate() {
            self.data[i] = Some(self.demo_for(city));
            self.errors[i] = None;
            self.loading[i] = false;
        }
        self.pending_fetches = 0;
    }

    /// Demo data is a full snapshot, but it must still obey the air-quality
    /// setting. Otherwise turning AQI off would leave fake readings on screen
    /// while every live provider correctly shows N/A.
    fn demo_for(&self, city: &City) -> WeatherData {
        let mut data = api::demo(city);
        if self.config.air_provider == AirProvider::Off {
            strip_air(&mut data);
        }
        data
    }

    fn provider_changed(&mut self) {
        let n = self.config.cities.len();
        self.data = vec![None; n];
        self.errors = vec![None; n];
        self.loading = vec![false; n];
        self.pending_fetches = 0;
        // The provider defines the shape of the data; an answer from the old
        // one must not be stored as if the new one had produced it.
        self.fetch_epoch = self.fetch_epoch.wrapping_add(1);
        self.stage_changed = Instant::now();
        self.load_caches();
        if self.config.provider == ProviderId::Demo {
            self.fill_demo();
            self.last_refresh = Instant::now();
        } else {
            self.refresh();
        }
    }

    fn after_city_change(&mut self) {
        self.selected_day = 0;
        self.cursor_now = true;
        self.cursor_hour = self.now_hour();
        // Only replay the curve when the new city already has something to
        // show. If it is still loading, the meaningful reveal is the fresh
        // data arriving.
        let has_data = self
            .data
            .get(self.config.active)
            .is_some_and(|d| d.is_some());
        if has_data {
            self.stage_changed = Instant::now();
            self.compass_started = Instant::now();
        }
        if self
            .data
            .get(self.config.active)
            .and_then(|d| d.as_ref())
            .is_none()
        {
            self.refresh_one(self.config.active);
        }
    }

    fn add_city(&mut self, city: City) {
        let from_board = self.search.from_board;
        let idx = self.config.add_city(city);
        self.config.set_active(idx);
        let _ = self.config.save();
        self.data.resize(self.config.cities.len(), None);
        self.errors.resize(self.config.cities.len(), None);
        self.loading.resize(self.config.cities.len(), false);
        if self.config.provider != ProviderId::Demo {
            self.data[idx] = config::load_cache(&self.config.cities[idx], self.config.provider);
        } else {
            self.data[idx] = Some(api::demo(&self.config.cities[idx]));
        }
        self.after_city_change();
        self.search = SearchState::default();
        if from_board {
            // Keep the board open so several cities can be added in a row;
            // the new row is selected and the new city is already active.
            self.board_sel = idx;
            self.overlay = Overlay::CityBoard;
        } else {
            self.overlay = Overlay::None;
        }
    }

    fn open_search(&mut self, from_board: bool) {
        self.search = SearchState {
            from_board,
            ..SearchState::default()
        };
        self.overlay = Overlay::Search;
    }

    fn open_board(&mut self) {
        self.board_sel = self.config.active;
        self.overlay = Overlay::CityBoard;
    }

    fn start_search(&mut self) {
        let query = self.search.query.trim().to_string();
        if query.is_empty() {
            return;
        }
        self.search.busy = true;
        self.search.error = None;
        self.search.results.clear();
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let result = api::geocode(&query).map_err(|e| format!("{e:#}"));
            let _ = tx.send(BgMsg::Search(query, result));
        });
    }

    fn start_geo(&mut self) {
        self.status = Some((t(self.lang(), "loading").to_string(), Instant::now()));
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let city = api::geolocate().map_err(|e| format!("{e:#}"));
            let _ = tx.send(BgMsg::Geo(city));
        });
    }

    /// The lookup landed. The home city becomes the first row and is already
    /// selected, so the dashboard shows the user's own weather. `add_city`
    /// cannot be reused here: it appends instead of moving the row to the
    /// front.
    fn apply_location(&mut self, city: City) {
        let idx = self.config.place_home_city(city);
        self.fetch_epoch = self.fetch_epoch.wrapping_add(1);
        self.data.resize(self.config.cities.len(), None);
        self.errors.resize(self.config.cities.len(), None);
        self.loading.resize(self.config.cities.len(), false);
        // The list moved, so every cached entry now sits under a different
        // index. `refresh` wants the queue empty before it starts; the bulk
        // loader below fills the queue again.
        self.data.fill(None);
        self.errors.fill(None);
        self.loading.fill(false);
        self.pending_fetches = 0;
        self.load_caches();
        self.selected_day = 0;
        self.cursor_now = true;
        self.cursor_hour = self.now_hour();
        self.stage_changed = Instant::now();
        self.compass_started = Instant::now();
        if self.overlay == Overlay::CityBoard {
            self.board_sel = idx;
        }
        if self.config.provider == ProviderId::Demo {
            self.fill_demo();
        } else {
            // Everything is refreshed, not just the home city: the whole list
            // shifted, so every other row lost its data too.
            self.refresh();
        }
    }

    fn search_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                let from_board = self.search.from_board;
                self.search = SearchState::default();
                self.overlay = if from_board {
                    Overlay::CityBoard
                } else {
                    Overlay::None
                };
            }
            KeyCode::Enter => {
                if !self.search.results.is_empty() {
                    if let Some(city) = self.search.results.get(self.search.selected).cloned() {
                        self.add_city(city);
                    }
                } else if !self.search.busy {
                    // Enter on an empty result list submits the query. Ignore
                    // repeats while a request is still in flight.
                    self.start_search();
                }
            }
            KeyCode::Up => {
                self.search.selected = self.search.selected.saturating_sub(1);
            }
            KeyCode::Down => {
                if !self.search.results.is_empty() {
                    self.search.selected =
                        (self.search.selected + 1).min(self.search.results.len() - 1);
                }
            }
            KeyCode::Backspace => {
                self.search.query.pop();
                self.search.results.clear();
                self.search.busy = false;
                self.search.error = None;
            }
            KeyCode::Char(c) if !c.is_control() => {
                self.search.query.push(c);
                self.search.results.clear();
                self.search.busy = false;
                self.search.error = None;
            }
            _ => {}
        }
    }

    fn board_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc | KeyCode::Char('m') => self.overlay = Overlay::None,
            KeyCode::Up => self.board_sel = self.board_sel.saturating_sub(1),
            KeyCode::Down => {
                if !self.config.cities.is_empty() {
                    self.board_sel = (self.board_sel + 1).min(self.config.cities.len() - 1);
                }
            }
            KeyCode::Enter => {
                self.config.set_active(self.board_sel);
                let _ = self.config.save();
                self.after_city_change();
                self.overlay = Overlay::None;
            }
            KeyCode::Char('g') => self.start_geo(),
            KeyCode::Char('a') | KeyCode::Char('c') => self.open_search(true),
            _ => {}
        }
    }

    fn settings_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc | KeyCode::Char('s') => self.overlay = Overlay::None,
            KeyCode::Up => self.settings_sel = self.settings_sel.saturating_sub(1),
            KeyCode::Down => self.settings_sel = (self.settings_sel + 1).min(9),
            KeyCode::Left => self.modify_setting(-1),
            KeyCode::Right | KeyCode::Enter | KeyCode::Char(' ') => self.modify_setting(1),
            _ => {}
        }
    }

    fn modify_setting(&mut self, delta: i32) {
        match self.settings_sel {
            0 => {
                self.config.lang = self.config.lang.toggle();
                let _ = self.config.save();
            }
            1 => {
                self.config.units = match self.config.units {
                    Units::Metric => Units::Imperial,
                    Units::Imperial => Units::Metric,
                };
                let _ = self.config.save();
            }
            2 => {
                self.config.provider = if delta >= 0 {
                    self.config.provider.next()
                } else {
                    self.config.provider.next().next()
                };
                let _ = self.config.save();
                self.provider_changed();
            }
            3 => {
                self.config.air_provider = self.config.air_provider.next();
                let _ = self.config.save();
                if self.config.provider == ProviderId::Demo {
                    // Demo has no network round trip, so update immediately
                    // instead of leaving the old AQI on screen.
                    self.fill_demo();
                } else {
                    self.refresh();
                }
            }
            4 => {
                self.config.animations = !self.config.animations;
                let _ = self.config.save();
            }
            5 => {
                self.config.presentation_secs = match self.config.presentation_secs {
                    n if n < 6 => 8,
                    n if n < 10 => 12,
                    _ => 4,
                };
                let _ = self.config.save();
            }
            6 => {
                self.config.details_rotate_secs = match self.config.details_rotate_secs {
                    n if n < 8 => 10,
                    n if n < 12 => 15,
                    n if n < 20 => 30,
                    n if n < 45 => 60,
                    n if n < 90 => 120,
                    _ => 5,
                };
                self.stage_changed = Instant::now();
                let _ = self.config.save();
            }
            7 => {
                self.config.refresh_minutes = match self.config.refresh_minutes {
                    n if n < 8 => 10,
                    n if n < 20 => 30,
                    _ => 5,
                };
                let _ = self.config.save();
            }
            8 => {
                self.config.ascii = !self.config.ascii;
                let _ = self.config.save();
            }
            _ => {
                self.board_sel = self.config.active;
                self.overlay = Overlay::CityBoard;
            }
        }
    }
}

/// Smooth start and end (sine ease-in-out).
/// Presentation order: ten concrete views, never DETAILS.
fn presentation_next(stage: Stage) -> Stage {
    match stage {
        Stage::Details | Stage::Week => Stage::Temp,
        Stage::Temp => Stage::Rain,
        Stage::Rain => Stage::Wind,
        Stage::Wind => Stage::Dir,
        Stage::Dir => Stage::Moon,
        Stage::Moon => Stage::Sun,
        Stage::Sun => Stage::Air,
        Stage::Air => Stage::Uv,
        Stage::Uv => Stage::Vis,
        Stage::Vis => Stage::Press,
        Stage::Press => Stage::Week,
    }
}

/// Number-row shortcut: `1`–`9`, `0` pick the first ten tabs, and their
/// shifted forms pick the next ten. Terminals disagree about whether Shift+1
/// arrives as `1` with SHIFT or as `!`, so accept both spellings.
fn stage_for_digit(c: char, modifiers: KeyModifiers) -> Option<Stage> {
    let shifted = modifiers.contains(KeyModifiers::SHIFT);
    let slot = match c {
        '0'..='9' => {
            let digit = c as usize - '0' as usize;
            if shifted {
                if digit == 0 { 19 } else { 9 + digit }
            } else if digit == 0 {
                9
            } else {
                digit - 1
            }
        }
        '!' => 10,
        '@' => 11,
        '#' => 12,
        '$' => 13,
        '%' => 14,
        '^' => 15,
        '&' => 16,
        '*' => 17,
        '(' => 18,
        ')' => 19,
        _ => return None,
    };
    Stage::ALL.get(slot).copied()
}

fn ease_out(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    0.5 - 0.5 * (x * std::f32::consts::PI).cos()
}

/// Decelerating cubic, used for the one-shot sweep.
fn ease_out_cubic(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    1.0 - (1.0 - x).powi(3)
}

/// Remove every air-quality field from a snapshot. Used when the user turns
/// the air provider off but a cached or demo snapshot still carries AQI.
fn strip_air(data: &mut WeatherData) {
    data.air = None;
    for day in &mut data.daily {
        day.aqi_max = None;
    }
    for hour in &mut data.hourly {
        hour.aqi = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo_config() -> Config {
        Config {
            provider: ProviderId::Demo,
            ..Config::default()
        }
    }

    #[test]
    fn first_run_puts_the_device_location_at_the_top() {
        let mut app = App::new(demo_config());
        assert!(app.config.needs_location());
        app.selected_day = 3;
        app.cursor_now = false;
        app.cursor_hour = 9;

        let home = City::new("Fuzhou", "CN", 26.0745, 119.2965, "Asia/Shanghai");
        app.apply_location(home);

        assert_eq!(app.config.active, 0);
        assert_eq!(app.active_city().name, "Fuzhou");
        assert!(!app.config.needs_location(), "the lookup runs only once");
        assert_eq!(app.selected_day, 0);
        assert!(app.cursor_now);
        assert_eq!(app.cursor_hour, app.now_hour());
        assert_eq!(app.fetch_epoch, 1, "in-flight answers are invalidated");
    }

    #[test]
    fn automatic_lookup_keeps_every_city_addressable() {
        let mut app = App::new(demo_config());
        let home = City::new("Fuzhou", "CN", 26.0745, 119.2965, "Asia/Shanghai");
        app.apply_location(home);

        assert_eq!(app.config.cities.len(), 5, "one row added, none lost");
        assert_eq!(app.config.cities[0].name, "Fuzhou");
        assert_eq!(app.config.active, 0);
        assert_eq!(app.data.len(), app.config.cities.len());
        assert_eq!(app.errors.len(), app.config.cities.len());
        assert_eq!(app.loading.len(), app.config.cities.len());
        // Demo mode refills synchronously, so the first frame has data.
        assert!(app.active().is_some());
        assert!(app.data.iter().all(|d| d.is_some()));
    }

    #[test]
    fn stale_fetch_answers_do_not_land_on_a_moved_list() {
        let mut app = App::new(demo_config());
        app.data[0] = None;
        app.loading[0] = true;
        app.pending_fetches = 1;
        app.fetch_epoch = 4;

        let city = app.config.cities[0].clone();
        let data = api::fetch(&city, ProviderId::Demo, app.config.air_provider).expect("demo data");
        app.tx
            .send(BgMsg::CityData {
                epoch: 3,
                idx: 0,
                result: Ok(data),
            })
            .expect("receiver alive");
        app.drain();
        assert!(app.data[0].is_none(), "an old answer must not be stored");
        assert_eq!(app.pending_fetches, 1, "nor counted as the new query");
        assert!(app.loading[0]);

        let city = app.config.cities[0].clone();
        let data = api::fetch(&city, ProviderId::Demo, app.config.air_provider).expect("demo data");
        app.tx
            .send(BgMsg::CityData {
                epoch: 4,
                idx: 0,
                result: Ok(data),
            })
            .expect("receiver alive");
        app.drain();
        assert!(app.data[0].is_some());
        assert_eq!(app.pending_fetches, 0);
        assert!(!app.loading[0]);
    }

    #[test]
    fn presentation_cycles_real_views_only() {
        assert_eq!(presentation_next(Stage::Details), Stage::Temp);
        assert_eq!(presentation_next(Stage::Temp), Stage::Rain);
        assert_eq!(presentation_next(Stage::Rain), Stage::Wind);
        assert_eq!(presentation_next(Stage::Wind), Stage::Dir);
        assert_eq!(presentation_next(Stage::Dir), Stage::Moon);
        assert_eq!(presentation_next(Stage::Sun), Stage::Air);
        assert_eq!(presentation_next(Stage::Air), Stage::Uv);
        assert_eq!(presentation_next(Stage::Uv), Stage::Vis);
        assert_eq!(presentation_next(Stage::Vis), Stage::Press);
        assert_eq!(presentation_next(Stage::Press), Stage::Week);
        assert_eq!(presentation_next(Stage::Week), Stage::Temp);
        for stage in Stage::ALL {
            assert_ne!(presentation_next(stage), Stage::Details);
        }
    }

    #[test]
    fn day_based_pages_step_dates_not_hours() {
        let mut app = App::new(Config {
            provider: ProviderId::Demo,
            ..Config::default()
        });
        assert_eq!(app.stage, Stage::Details);
        assert!(app.day_based());
        app.step_day(1);
        assert_eq!(app.selected_day, 1);
        assert!(!app.cursor_now);
        assert_eq!(app.cursor_hour, 12);
        app.step_day(-1);
        assert_eq!(app.selected_day, 0);
        assert!(app.cursor_now);

        app.set_stage(Stage::Moon);
        assert!(app.day_based());
        app.set_stage(Stage::Week);
        assert!(app.day_based());
        app.set_stage(Stage::Temp);
        assert!(!app.day_based());
    }

    #[test]
    fn details_chart_regrows_with_each_rotation() {
        let mut app = App::new(Config {
            provider: ProviderId::Demo,
            details_rotate_secs: 10,
            ..Config::default()
        });
        app.config.animations = true;
        app.compass_started = Instant::now() - Duration::from_secs(5);
        app.day_changed = Instant::now() - Duration::from_secs(5);

        // Just after a rotation boundary the curve is mid-growth even though
        // the stage itself has been open for a long time.
        app.stage_changed = Instant::now() - Duration::from_secs(10) - Duration::from_millis(120);
        assert_eq!(app.details_readout_index(), 1);
        assert!(app.chart_reveal() < 1.0);
        assert!(app.is_animating());

        // Later in the same rotation the curve is complete and the loop idles.
        app.stage_changed = Instant::now() - Duration::from_secs(12);
        assert_eq!(app.chart_reveal(), 1.0);
        assert!(!app.is_animating());
    }

    #[test]
    fn day_change_regrows_the_curve() {
        let mut app = App::new(Config {
            provider: ProviderId::Demo,
            ..Config::default()
        });
        app.config.animations = true;
        app.set_stage(Stage::Temp);
        app.stage_changed = Instant::now() - Duration::from_secs(5);
        app.compass_started = Instant::now() - Duration::from_secs(5);
        app.day_changed = Instant::now();
        assert!(app.chart_reveal() < 1.0);
        assert!(app.is_animating());

        app.day_changed = Instant::now() - Duration::from_millis(App::DAY_REVEAL_MS as u64 + 40);
        assert_eq!(app.chart_reveal(), 1.0);
        assert!(!app.is_animating());
    }

    #[test]
    fn animation_override_freezes_the_curve() {
        let mut app = App::new(Config {
            provider: ProviderId::Demo,
            ..Config::default()
        });
        app.config.animations = false;
        app.anim_override = Some(0.5);
        assert!(app.chart_reveal() > 0.0 && app.chart_reveal() < 1.0);
    }

    #[test]
    fn details_has_no_numeric_page() {
        let mut app = App::new(Config {
            provider: ProviderId::Demo,
            ..Config::default()
        });
        app.set_stage(Stage::Temp);
        app.toggle_view();
        assert!(app.numbers_view());

        app.set_stage(Stage::Details);
        assert!(!app.numbers_view());
        assert_eq!(app.view, View::Chart);
        app.toggle_view();
        assert!(!app.numbers_view());
        assert_eq!(app.view, View::Chart);

        // Other stages keep their per-stage numeric memory.
        app.set_stage(Stage::Temp);
        assert!(app.numbers_view());
    }

    #[test]
    fn brackets_step_days_on_moon_and_hours_on_charts() {
        let mut app = App::new(Config {
            provider: ProviderId::Demo,
            ..Config::default()
        });
        app.set_stage(Stage::Moon);
        let key = |c: char| KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE);
        app.on_key(key(']'));
        assert_eq!(app.selected_day, 1);
        assert_eq!(app.cursor_hour, 12);
        app.on_key(key('['));
        assert_eq!(app.selected_day, 0);

        app.set_stage(Stage::Temp);
        let now = app.now_hour();
        app.on_key(key(']'));
        assert_eq!(app.selected_day, 0);
        assert_eq!(app.cursor_hour, (now + 1) % 24);
    }

    #[test]
    fn number_row_covers_two_banks_of_tabs() {
        let mut app = App::new(Config {
            provider: ProviderId::Demo,
            ..Config::default()
        });
        let key = |c: char, modifiers| KeyEvent::new(KeyCode::Char(c), modifiers);
        app.on_key(key('0', KeyModifiers::NONE));
        assert_eq!(app.stage, Stage::Vis);
        app.on_key(key('9', KeyModifiers::NONE));
        assert_eq!(app.stage, Stage::Uv);
        app.on_key(key('1', KeyModifiers::SHIFT));
        assert_eq!(app.stage, Stage::Press);
        app.on_key(key('2', KeyModifiers::SHIFT));
        assert_eq!(app.stage, Stage::Week);
        // Many terminals deliver Shift+1 as the punctuation the layout puts
        // there, without a separate SHIFT flag. Treat it the same way.
        app.on_key(key('!', KeyModifiers::NONE));
        assert_eq!(app.stage, Stage::Press);
    }

    #[test]
    fn punctuation_and_tab_step_stages_both_ways() {
        let mut app = App::new(Config {
            provider: ProviderId::Demo,
            ..Config::default()
        });
        let key = |c: char| KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE);
        app.on_key(key(','));
        assert_eq!(app.stage, Stage::Week);
        app.on_key(key('.'));
        assert_eq!(app.stage, Stage::Details);
        app.on_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
        assert_eq!(app.stage, Stage::Temp);
        app.on_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::CONTROL));
        assert_eq!(app.stage, Stage::Details);
        app.on_key(KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT));
        assert_eq!(app.stage, Stage::Week);
    }

    #[test]
    fn details_readout_walks_the_tab_order() {
        let mut app = App::new(Config {
            provider: ProviderId::Demo,
            ..Config::default()
        });
        app.config.details_rotate_secs = 15;
        for (index, stage) in Stage::READOUT.iter().enumerate() {
            app.stage_changed = Instant::now() - Duration::from_secs(index as u64 * 15 + 1);
            assert_eq!(app.details_readout_index(), index);
            assert_eq!(app.details_readout_stage(), *stage);
        }
        app.stage_changed = Instant::now() - Duration::from_secs(15 * 11 + 1);
        assert_eq!(app.details_readout_index(), 0);
    }

    #[test]
    fn strip_air_clears_every_aqi_surface() {
        let city = City::new("Beijing", "CN", 39.9042, 116.4074, "Asia/Shanghai");
        let mut data = api::demo(&city);
        assert!(data.air.is_some());
        strip_air(&mut data);
        assert!(data.air.is_none());
        assert!(data.daily.iter().all(|d| d.aqi_max.is_none()));
        assert!(data.hourly.iter().all(|h| h.aqi.is_none()));
    }

    #[test]
    fn adding_from_the_board_returns_to_the_board() {
        let mut app = App::new(Config {
            provider: ProviderId::Demo,
            ..Config::default()
        });
        app.on_key(KeyEvent::new(KeyCode::Char('m'), KeyModifiers::NONE));
        assert_eq!(app.overlay, Overlay::CityBoard);
        app.on_key(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE));
        assert_eq!(app.overlay, Overlay::Search);
        assert!(app.search.from_board);

        let before = app.config.cities.len();
        app.search.results = vec![City::new("Paris", "FR", 48.8566, 2.3522, "Europe/Paris")];
        app.on_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));

        assert_eq!(app.overlay, Overlay::CityBoard);
        assert_eq!(app.config.cities.len(), before + 1);
        assert_eq!(app.board_sel, before);
        assert_eq!(app.config.active, before);
        assert!(app.search.query.is_empty());
        assert!(!app.search.from_board);
    }

    #[test]
    fn cancelling_a_board_search_returns_to_the_board() {
        let mut app = App::new(Config {
            provider: ProviderId::Demo,
            ..Config::default()
        });
        app.on_key(KeyEvent::new(KeyCode::Char('m'), KeyModifiers::NONE));
        app.on_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::NONE));
        assert_eq!(app.overlay, Overlay::Search);
        app.search.query = "Paris".into();
        app.on_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));

        assert_eq!(app.overlay, Overlay::CityBoard);
        assert!(app.search.query.is_empty());
    }

    #[test]
    fn cancelling_a_dashboard_search_closes_it() {
        let mut app = App::new(Config {
            provider: ProviderId::Demo,
            ..Config::default()
        });
        app.on_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::NONE));
        assert_eq!(app.overlay, Overlay::Search);
        assert!(!app.search.from_board);
        app.on_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        assert_eq!(app.overlay, Overlay::None);
    }

    #[test]
    fn typing_clears_a_pending_search_state() {
        let mut app = App::new(Config {
            provider: ProviderId::Demo,
            ..Config::default()
        });
        app.on_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::NONE));
        app.search.busy = true;
        app.search.error = Some("network down".into());
        app.on_key(KeyEvent::new(KeyCode::Char('p'), KeyModifiers::NONE));
        assert!(!app.search.busy);
        assert!(app.search.error.is_none());
        assert_eq!(app.search.query, "p");
    }

    #[test]
    fn stale_search_answers_are_dropped() {
        let mut app = App::new(Config {
            provider: ProviderId::Demo,
            ..Config::default()
        });
        app.on_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::NONE));
        app.search.query = "Paris".into();
        app.search.busy = true;
        app.tx
            .send(BgMsg::Search(
                "Ber".into(),
                Ok(vec![City::new(
                    "Berlin",
                    "DE",
                    52.52,
                    13.405,
                    "Europe/Berlin",
                )]),
            ))
            .expect("send");
        app.drain();
        assert!(app.search.results.is_empty());
        assert!(app.search.busy);

        app.tx
            .send(BgMsg::Search(
                "Paris".into(),
                Ok(vec![City::new(
                    "Paris",
                    "FR",
                    48.8566,
                    2.3522,
                    "Europe/Paris",
                )]),
            ))
            .expect("send");
        app.drain();
        assert_eq!(app.search.results.len(), 1);
        assert!(!app.search.busy);
    }

    #[test]
    fn easing_is_monotonic_and_bounded() {
        let mut last = -1.0;
        for step in 0..=20 {
            let x = step as f32 / 20.0;
            for v in [ease_out(x), ease_out_cubic(x)] {
                assert!((0.0..=1.0).contains(&v), "{v}");
                assert!(v >= last - f32::EPSILON, "{v} < {last}");
                last = v;
            }
            last = -1.0;
        }
        assert_eq!(ease_out(0.0), 0.0);
        assert_eq!(ease_out(1.0), 1.0);
        assert_eq!(ease_out_cubic(0.0), 0.0);
        assert_eq!(ease_out_cubic(1.0), 1.0);
    }
}
