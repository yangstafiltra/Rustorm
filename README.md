# RUSTORM

A seven-day weather station for the terminal, written in Rust.

RUSTORM is a full-screen TUI: a large current-conditions panel, a stage for
hour-by-hour charts and a full-page details view, and a seven-day outlook.
Pressing `i` on any stage except `DETAILS` turns it into a standalone numbers
sheet that fills the whole screen; on the wind-direction stage it flips
between the 24-hour direction curve and a braille compass.
It is designed for a 120×40 terminal and remains usable down to 80×24.

Demo data at 120×40:

```
╔══════════════════════════════════════════════════════════════════════════════════════════════════════════════════════╗
║  █▀█ █░█ █▀ ▀█▀ █▀█ █▀█ █▀▄▀█  // WEATHER STATION                                   Beijing, CN  ·  39.90°N 116.41°E ║
║  █▀▄ █▄█ ▄█ ░█░ █▄█ █▀▄ █░▀░█  2026-11-22 · 10:38 +08:00                    PARTLY CLOUDY  ·  ◈ DEMO  ·  EN  ·  Demo ║
╚══════════════════════════════════════════════════════════════════════════════════════════════════════════════════════╝
┌ NOW ─────────────────────┐ ┌ DETAILS ────────────────────────────────────────────────────────────────────────────────┐
│          \  /            │ │  [DETAILS]  TEMP   RAIN   WIND   DIR   MOON   SUN   AIR   UV   VIS   PRESS   WEEK       │
│         .-. .--.         │ │  CURRENT CONDITIONS · SUN 22                                                            │
│          (  (    )       │ │  ▌ AIR & WIND ────────────────────────────    ▌ SKY & LIGHT ────────────────────────────│
│           `--`--'        │ │  ● AQI   50        GOOD                       ● SUN   07:07 → 16:55                     │
│    █    █      ████ ██   │ │  ● PM2.5 14 µg/m³  PM10 21                    ● MOON  WAXING GIBBOUS 93%                │
│    █    █      █    █ █  │ │  ● FEELS 11.9°C    ▲0.3°                      ● UV    1.4       LOW                     │
│    █    █      ████ ██   │ │  ● WIND  16 km/h   FROM E ← · Bft 3           ● VIS   28.0 km                           │
│    █    █      █  █      │ │  ● GUSTS 25 km/h   Bft 3                      ● PRESS 1019 hPa  → STEADY                │
│    █    █  ██  ████      │ │  ▌ READOUT · 24H TEMPERATURE ─────────────────────────────────────────────── 1/11  15s  │
│      PARTLY CLOUDY       │ │  15° ┤                       ⢀⣀⣀⣀⣀⣠⡤⠤⠤⠤⠤⠤⠤◆⠤⠤⠤⠤⠤⠤⠤⠤⠤⠤⠤⢤⣠⣀⣀⣀⣀⣀                           │
│      H 14°   L 3°        │ │   5° ┤  ⢀⣀⣀⣀⣀⣀⣀⣠⠤⣤⡤⢤⣴⡒⠲⠶⠖⠫⠟⠋⠙⠛⠂⠈⠉         ┊               ⠐⠒⠊⠩⠭⠍⢉⣓⡒⢒⣲⠶⠤⣤⡤⢤⣤⣀⣀⣀⣀⣀⣀⣀      │
│      HUM   58%           │ │  -5° ┤⠉⠙⠛⠂⠈⠉⠁⠈⠉⠁⠈⠁                        ┊                               ⠉⠁⠈⠉⠁⠐⠒⠊⠙⠛⠋⠩⠭⠍│
│      WIND  16 km/h       │ │       00h─────────────────06h──────────────────12h─────────────────18h───────────────24h│
│      AIR   50 GOOD       │ │              00    02    04    06    08    10    12    14    16    18    20    22       │
│      UV    1.4 LOW       │ │              1°    2°    5°    8°   10°   12°   12°   10°    8°    5°    2°    1°       │
│      VIS   28.0 km       │ │              *     *     *     *    (c)   (c)   (c)   (c)   (c)   (c)    *     *        │
│      PRESS 1019 hPa      │ │  ● 10:38  11.6°C  FEELS 11.9°C  WIND E 16 km/h                                          │
│  GOOD MORNING  ·  10:38  │ │  00h──────────06h───────●───12h──────────18h────────24h                                 │
└──────────────────────────┘ └─────────────────────────────────────────────────────────────────────────────────────────┘

┌ 7-DAY OUTLOOK ───────────────────────────────────────────────────────────────────────────────────────────────────────┐
│     TODAY      │     MON 23     │     TUE 24     │     WED 25     │     THU 26     │     FRI 27     │     SAT 28     │
│     \  /       │       .--.     │       .--.     │       .--.     │       .--.     │     _ _ _ _ _  │      \   /     │
│    .-. .--.    │    .-(    ).   │    .-(    ).   │    .-(    ).   │    .-(    ).   │      _ _ _ _   │       .-.      │
│     (  (    )  │  (___(____)__) │  (___(____)__) │  (___(____)__) │  (___(____)__) │     _ _ _ _ _  │    --(   )--   │
│      `--`--'   │                │    ' ' ' ' '   │      /_/       │    *  *  *  *  │                │       `-'      │
│ PARTLY CLOUDY  │    OVERCAST    │      RAIN      │  THUNDERSTORM  │      SNOW      │      FOG       │     CLEAR      │
│    HIGH 14°    │    HIGH 10°    │    HIGH 15°    │    HIGH 9°     │    HIGH 4°     │    HIGH 9°     │    HIGH 11°    │
│     LOW 3°     │     LOW 3°     │     LOW 3°     │     LOW 2°     │    LOW -1°     │     LOW 0°     │     LOW 1°     │
│    HUM 58%     │    HUM 58%     │    HUM 58%     │    HUM 58%     │    HUM 58%     │    HUM 58%     │    HUM 58%     │
│    ▁▃▆██▅▂▁    │    ▁▃▆██▅▂▁    │    ▁▃▆██▅▂▁    │    ▁▃▆██▅▂▁    │    ▁▃▆██▅▂▁    │    ▁▃▆██▅▂▁    │    ▁▃▆██▅▂▁    │
│ WIND ← 14 km/h │ WIND ↑ 17 km/h │ WIND ↗ 20 km/h │ WIND → 23 km/h │ WIND ↘ 26 km/h │ WIND ← 29 km/h │ WIND ↙ 32 km/h │
└━━━━━━━━━━━━━━━━──────────────────────────────────────────────────────────────────────────────────────────────────────┘

 [q] quit  [r] refresh  [c] add  [m] board  [s] settings  [l] EN/中  [Tab] slide  [p] present  [?] help   SRC:DEMO
```

## Features

- The NOW column stacks today's high/low, humidity, wind, AQI, UV, visibility,
  and pressure as seven labelled rows. The live readings use the current
  observation only — no trend, history, or daily peak. At 80×24 the panel
  drops the large art to a one-line icon so all seven rows still fit.
- Current temperature, feels-like, humidity, pressure trend, visibility, UV,
  gusts, Beaufort force, and an artistic wind compass. Its needle is an
  F-shaped wind barb that points at the wind source, sweeps from north on
  startup, leaves a dotted wake as it turns, and grows more crossbars as the
  wind strengthens.
- Seven equal-width daily cards with ASCII/Unicode weather art, high, low,
  humidity, and wind as four labelled rows. The selected card gets an animated
  icon and a marker that slides along the panel border.
- Twelve stages: `DETAILS`, `TEMP`, `RAIN`, `WIND`, `DIR`, `MOON`, `SUN`,
  `AIR`, `UV`, `VIS`, `PRESS`, and `WEEK`. `DETAILS` is the default page: two
  labelled columns group AQI, PM2.5, feels-like, wind and gusts beside sun,
  moon, UV, visibility and pressure. The space below them is a live stage
  preview that rotates every 15 seconds (adjustable in Settings) through the
  same eleven metrics: the full curve and axis, the hourly ribbon with sky
  tags, the cursor readout, and the scrubber from the dedicated stage page.
  Every rotation regrows the preview curve from the left; labels, readouts,
  and the hourly ribbon swap in place.
  `WEEK` swaps in its seven-day curve and daily readout. On short panels the
  preview falls back to an all-day numeric strip, with the cursor hour
  brightened and distant hours fading toward the panel.
- Every stage except `DETAILS` has a second page toggled with `i` or `v`. It
  is standalone and full-screen, not a table under the chart: the header, the
  NOW column, and the outlook give way to one wide sheet. `DIR` turns this
  page into a `COMPASS` with a braille rose, the cursor-hour bearing, and an
  hours-by-direction histogram; other stages show a `DATA` table. Tall panels
  show all 24 hours in one column with a day-summary line; short panels split
  the day into `00–11` and `12–23` blocks so every hour stays visible. Moon
  data becomes a whole-month calendar with rise/set times, and the week view
  lists max, min, mean, range, and the weekly average.
- Every hourly row carries a three-cell ASCII sky tag, so each sampled hour
  says what the weather is doing, not only how warm it gets.
- Smooth hour charts drawn as Catmull-Rom curves converted to cubic Béziers and
  rasterized to braille. A time cursor keeps the chart, readout, and compass in
  sync. UV, visibility, and pressure each get their own curve and axis range.
- A braille lunar disc with a 2×4 dot grid, Lambertian shading, earthshine,
  limb darkening, and shallow maria, drawn entirely in white so the dot
  density carries the phase. `--ascii` falls back to `. : + #`. The
  moon page also shows moonrise, moonset, next full moon, Earth distance, a
  phase dial, and a full-month calendar. `[` / `]` step the selected day on
  day-based pages instead of moving an hourly cursor.
- Wind is two first-class views: 24-hour speed/gust curves with Beaufort
  force, and a separate `DIR` stage whose 24-hour direction curve wraps cleanly
  across north. `i` switches that stage to a braille compass with a sweeping
  F-shaped wind barb, cardinal labels, and an hours-by-direction histogram.
  The barb's crossbars multiply with the Beaufort band, so a gale reads as a
  denser comb than a breeze.
- Animated weather art: four-phase clear/cloud/fog loops, the NOW icon ticking
  continuously, and the selected seven-day icon animating in place.
- Presentation mode with timed stage changes and an auto-advance loop that
  skips `DETAILS`. The footer becomes a show HUD: `▶ PRESENT`, a progress bar
  that fills with each slide's timer, and `[p] STOP`. Stage switches, city
  switches, and forecast-day changes animate only the curve; selecting another
  day also slides the seven-day marker.
- Runtime language switch between English and Simplified Chinese.
- Multiple cities with independent time zones, a city board, an add-city
  search that marks cities you already saved, and one-shot IP-based
  geolocation on first launch.
- Configurable weather and air-quality providers, units, refresh interval,
  presentation speed, and details-readout rotation; animations can be toggled.
- Cached data per city/provider. If a refresh fails, the last snapshot stays on
  screen and is marked stale.
- Plain ASCII mode for terminals or fonts without box-drawing/braille glyphs.
- A fixed GitHub-dark blue-grey palette: quiet `#30363d` borders,
  `#58a6ff` accents, `#c9d1d9` text, and semantic AQI colors. It paints only
  foreground colors and leaves the terminal's own background untouched. The
  palette no longer shifts with the time of day, so the dashboard stays
  consistent from dawn to night.

## Install and run

Rust 1.88 or newer is required (the crate uses the 2024 edition and let-chains).

```sh
cargo build --release
./target/release/rustorm
```

For a first run without network access:

```sh
./target/release/rustorm --demo
```

On the first interactive launch, RUSTORM resolves your approximate location
through ipwho.is before the first frame and puts that city in the first slot,
so the opening page is your own weather. The lookup is one-shot: if it fails,
the failure is remembered and later launches start immediately with the
built-in cities (`g` still retries manually). After a successful lookup, later
launches keep whichever city you selected last; the located city stays at the
top of the list. `--city`, `--demo`, and `--provider demo` runs skip the
automatic lookup.

Recommended terminal size is 120×40. 80×24 is supported, and the NOW column
narrows below 94 columns wide without dropping any of its seven readings.
Resize at any time; the UI reflows.

### Command-line options

```text
--city <CITY>          Start with a city (geocoded if not already saved)
--demo                 Use deterministic offline data
--ascii                Replace decorative glyphs with plain ASCII
--units <UNITS>        metric | imperial
--lang <LANG>          en | zh
--no-anim              Disable animations
--provider <PROVIDER>  open-meteo | met-no | demo
```

`--city` is saved to the config. The other switches (`--demo`, `--units`,
`--lang`, `--provider`, `--ascii`, `--no-anim`) apply to the current run only,
so a one-off experiment cannot change your defaults; use the in-app settings to
make a change permanent. Demo data is never persisted as the provider, so a
`--demo` run cannot make later launches fake.

If a fetch fails and no cached snapshot exists, the header shows `OFFLINE`, the
panels show the reason and `[r] RETRY`, and the last good snapshot stays on
screen when one is available.

## Keys

| Key | Action |
| --- | --- |
| `q` / `Esc` / `Ctrl-C` | Quit |
| `r` | Refresh all cities |
| `c` | Add city (search) |
| `m` | City board (`a` or `c` inside also opens the add-city search) |
| `,` / `.` | Previous / next stage |
| `Tab` / `Ctrl+Tab` | Next / previous stage (reaches `VIS`, `PRESS`, `WEEK`) |
| `1`–`9` / `0` | Jump to the first ten stages (`DETAILS` … `VIS`) |
| `Shift+1`–`Shift+9` / `Shift+0` | Jump to stages 11–20 (`PRESS`, `WEEK`) |
| `Alt+,` / `Alt+.` | Previous / next saved city |
| `Alt+1`–`Alt+7` | Jump to a saved city |
| `g` | Geolocate by IP and move that city to the first slot |
| `s` | Settings |
| `l` | Toggle English / 中文 |
| `u` | Toggle metric / imperial |
| `P` | Cycle weather provider |
| `←` / `→` | Previous / next day |
| `[` / `]` | Move the hour cursor; step the day on `DETAILS`, `MOON`, and `WEEK` |
| `n` | Back to now |
| `i` / `v` | Toggle the full-screen curve / data page (except on `DETAILS`); on `DIR`, curve / compass |
| `p` | Presentation mode |
| `a` | Toggle animations (inside the city board: add a city) |
| `d` | Switch to demo data |
| `?` | Help |
| `Ctrl-C` | Quit from anywhere |

In overlays: `↑`/`↓` select, `Enter` confirm, `Esc` close. The add-city
screen searches Open-Meteo's geocoder as soon as you press `Enter`, lists five
matches with coordinates and time zones, and marks cities already in your
board with `✓` (`+` in ASCII mode). Selecting a saved city simply switches to
it; selecting a new one adds it. Opened from the board, the screen returns
there so several cities can be added in a row.

## Data and providers

| Source | Used for | Credit |
| --- | --- | --- |
| [Open-Meteo](https://open-meteo.com/) | Forecast, air quality, geocoding | CC BY 4.0 |
| [MET Norway](https://api.met.no/) | Forecast | CC BY 4.0 |
| [ipwho.is](https://ipwho.is/) | Optional IP geolocation | Free API |
| Demo | Offline deterministic data | Generated locally |

The default forecast provider is Open-Meteo; the air-quality provider can be
set to Open-Meteo or turned off independently. AQI is shown on the US EPA
scale. Model values can differ from local agency bulletins.

RUSTORM sends only the selected city coordinates (and, on the first launch or
when you press `g`, your IP) to these services. It has no telemetry and no
account system.

## Configuration and cache

Paths follow the platform config/cache directories:

- Linux: `~/.config/rustorm/config.toml`, `~/.cache/rustorm/`
- macOS: `~/Library/Application Support/rustorm/`, `~/Library/Caches/rustorm/`
- Windows: `%APPDATA%\rustorm\`, `%LOCALAPPDATA%\rustorm\cache\`

The config is TOML. Cached snapshots are JSON keyed by city slug and provider.
Delete the cache directory to force a cold start.

## Development

```sh
cargo fmt --check
cargo clippy -- -D warnings
cargo test
```

A hidden headless renderer is useful for layout checks:

```sh
cargo run --quiet -- --demo --dump --stage temp --width 120 --height 40
cargo run --quiet -- --demo --dump --stage week --view numbers --width 120 --height 40
cargo run --quiet -- --demo --dump --stage moon --width 80 --height 24 --lang zh
cargo run --quiet -- --demo --dump --stage dir --view numbers --width 120 --height 40
cargo run --quiet -- --demo --dump --stage press --view numbers --width 120 --height 40
cargo run --quiet -- --demo --dump --overlay help --width 80 --height 24
cargo run --quiet -- --demo --dump --day 3 --reveal 0.5 --width 120 --height 40
```

## License

Apache-2.0. Copyright BlockEffect contributors. See [LICENSE](LICENSE).
