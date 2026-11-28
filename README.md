# RUSTORM

**EN:** A seven-day weather station for the terminal, written in Rust.

**中文:** 用 Rust 编写的终端七日气象站。

[Jump to English](#english) · [跳到中文](#中文)

---

## English

RUSTORM is a full-screen TUI: a large current-conditions panel, a stage for
hour-by-hour charts and a full-page details view, and a seven-day outlook.
Pressing `i` on any stage except `DETAILS` turns it into a standalone numbers
sheet that fills the whole screen; on the wind-direction stage it flips
between the 24-hour direction curve and a braille compass.
It is designed for a 120×40 terminal and remains usable down to 80×24.

### Demo at 120×40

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

### Features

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
  density carries the phase. `--ascii` falls back to `. : + #`. The moon page
  also shows moonrise, moonset, next full moon, Earth distance, a phase dial,
  and a full-month calendar. `[` / `]` step the selected day on day-based pages
  instead of moving an hourly cursor.
- Wind is two first-class views: 24-hour speed/gust curves with Beaufort force,
  and a separate `DIR` stage whose 24-hour direction curve wraps cleanly across
  north. `i` switches that stage to a braille compass with a sweeping F-shaped
  wind barb, cardinal labels, and an hours-by-direction histogram. The barb's
  crossbars multiply with the Beaufort band, so a gale reads as a denser comb
  than a breeze.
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
- A fixed GitHub-dark blue-grey palette: quiet `#30363d` borders, `#58a6ff`
  accents, `#c9d1d9` text, and semantic AQI colors. It paints only foreground
  colors and leaves the terminal's own background untouched. The palette no
  longer shifts with the time of day, so the dashboard stays consistent from
  dawn to night.

### Install and run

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

#### Command-line options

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

### Keys

| Key | Action |
| --- | --- |
| `q` / `Esc` / `Ctrl-C` | Quit |
| `r` | Refresh all cities |
| `c` | Add city (search) |
| `m` | City board (`a` or `c` inside also opens the add-city search) |
| `,` / `.` | Previous / next stage |
| `Tab` / `Ctrl+Tab` | Next / previous stage (reaches `VIS`, `PRESS`, `WEEK`) |
| `1`–`9` / `0` | Jump to the first ten stages (`DETAILS` … `VIS`) |
| `-` / `=` | Jump to the last two stages (`PRESS`, `WEEK`) |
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

In overlays: `↑`/`↓` select, `Enter` confirm, `Esc` close. The add-city screen
searches Open-Meteo's geocoder as soon as you press `Enter`, lists five matches
with coordinates and time zones, and marks cities already in your board with
`✓` (`+` in ASCII mode). Selecting a saved city simply switches to it;
selecting a new one adds it. Opened from the board, the screen returns there so
several cities can be added in a row.

### Data and providers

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

### Configuration and cache

Paths follow the platform config/cache directories:

- Linux: `~/.config/rustorm/config.toml`, `~/.cache/rustorm/`
- macOS: `~/Library/Application Support/rustorm/`, `~/Library/Caches/rustorm/`
- Windows: `%APPDATA%\rustorm\`, `%LOCALAPPDATA%\rustorm\cache\`

The config is TOML. Cached snapshots are JSON keyed by city slug and provider.
Delete the cache directory to force a cold start.

### Development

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

### License

Apache-2.0. Copyright BlockEffect contributors. See [LICENSE](LICENSE).

---

## 中文

RUSTORM 是全屏终端界面：大幅的「此刻」面板、逐小时曲线舞台、全屏详情数据页，
以及七日展望。除「详情」外，在任何舞台按 `i` 都会把当前舞台变成铺满整屏的独立
数据页；在「风向」舞台上，这个键在 24 小时风向曲线和盲文罗盘之间切换。
界面按 120×40 终端设计，最小可降到 80×24 仍然可用。

### 演示画面（120×40）

```
╔══════════════════════════════════════════════════════════════════════════════════════════════════════════════════════╗
║  █▀█ █░█ █▀ ▀█▀ █▀█ █▀█ █▀▄▀█  // 气象站                                            Beijing, CN  ·  39.90°N 116.41°E ║
║  █▀▄ █▄█ ▄█ ░█░ █▄█ █▀▄ █░▀░█  2026-11-28 · 23:49 +08:00                             晴  ·  ◈ 演示  ·  中文  ·  Demo ║
╚══════════════════════════════════════════════════════════════════════════════════════════════════════════════════════╝
┌ 此刻 ────────────────────┐ ┌ 详情 ───────────────────────────────────────────────────────────────────────────────────┐
│             .--.         │ │  [详情]  温度   降水   风   风向   月相   日照   空气   紫外线   能见度   气压   周曲线 │
│            /    \        │ │  当前天气 · 周六 28                                                                     │
│            \    /        │ │  ▌ 空气与风 ──────────────────────────────    ▌ 天空与光 ───────────────────────────────│
│             `--'         │ │  ● 空气  57        良                         ● 日出日落 07:13 → 16:52                  │
│   ████      ████ ██      │ │  ● PM2.5 14 µg/m³  PM10 21                    ● 月相  亏凸月 83%                        │
│   █  █      █  █ █ █     │ │  ● 体感  -2.6°C    ▼3.4°                      ● 紫外线 0.0       低                     │
│   █  █      ████ ██      │ │  ● 风    11 km/h   来自 E ← · Bft 2           ● 能见度 28.0 km                          │
│   █  █      █  █         │ │  ● 阵风  20 km/h   Bft 2                      ● 气压  1018 hPa  → 稳定                  │
│   ████  ██  ████         │ │  ▌ 读数 · 24小时温度 ─────────────────────────────────────────────────────── 1/11  15s  │
│     晴 · 体感 -2.6°C     │ │  15° ┤                       ⢀⣀⣀⣀⣀⣠⡤⠤⠤⠤⠤⠤⠤⠤⠤⠤⠤⠤⠤⠤⠤⠤⠤⠤⠤⢤⣠⣀⣀⣀⣀⣀                         ┊ │
│     高 14°   低 1°       │ │   5° ┤  ⢀⣀⣀⣀⣀⣀⣀⣠⠤⣤⡤⢤⣴⡒⠲⠶⠖⠫⠟⠋⠙⠛⠂⠈⠉                         ⠐⠒⠊⠩⠭⠍⢉⣓⡒⢒⣲⠶⠤⣤⡤⢤⣤⣀⣀⣀⣀⣀⣀⣀    ◆ │
│     湿度   58%           │ │  -5° ┤⠉⠙⠛⠂⠈⠉⠁⠈⠉⠁⠈⠁                                                        ⠉⠁⠈⠉⠁⠐⠒⠊⠙⠛⠋⠩┊⠍│
│     风     11 km/h       │ │       00h─────────────────06h──────────────────12h─────────────────18h───────────────24h│
│     空气   57 良         │ │              00    02    04    06    08    10    12    14    16    18    20    22       │
│     紫外线 0.0 低        │ │              1°    2°    5°    8°   10°   12°   12°   10°    8°    5°    2°    1°       │
│     能见度 28.0 km       │ │              *     *     *     *    (c)   (c)   (c)   (c)   (c)   (c)    *     *        │
│     气压   1018 hPa      │ │  ● 23:49  0.8°C  体感 -2.6°C  风 E 11 km/h                                              │
│     夜深了  ·  23:49     │ │  00h──────────06h───────────12h──────────18h───────●24h                                 │
└──────────────────────────┘ └─────────────────────────────────────────────────────────────────────────────────────────┘

┌ 七日展望 ────────────────────────────────────────────────────────────────────────────────────────────────────────────┐
│      今天      │    周日 29     │    周一 30     │    周二 01     │    周三 02     │    周四 03     │    周五 04     │
│     \  /       │       .--.     │       .--.     │       .--.     │       .--.     │     _ _ _ _ _  │      \   /     │
│    .-. .--.    │    .-(    ).   │    .-(    ).   │    .-(    ).   │    .-(    ).   │      _ _ _ _   │       .-.      │
│     (  (    )  │  (___(____)__) │  (___(____)__) │  (___(____)__) │  (___(____)__) │     _ _ _ _ _  │    --(   )--   │
│      `--`--'   │                │    ' ' ' ' '   │      /_/       │    *  *  *  *  │                │       `-'      │
│      多云      │       阴       │      降水      │      雷暴      │       雪       │       雾       │       晴       │
│     高 14°     │     高 10°     │     高 15°     │     高 9°      │     高 4°      │     高 9°      │     高 11°     │
│     低 3°      │     低 3°      │     低 3°      │     低 2°      │     低 -1°     │     低 0°      │     低 1°      │
│    湿度 58%    │    湿度 58%    │    湿度 58%    │    湿度 58%    │    湿度 58%    │    湿度 58%    │    湿度 58%    │
│    ▁▃▆██▅▂▁    │    ▁▃▆██▅▂▁    │    ▁▃▆██▅▂▁    │    ▁▃▆██▅▂▁    │    ▁▃▆██▅▂▁    │    ▁▃▆██▅▂▁    │    ▁▃▆██▅▂▁    │
│  风 ← 14 km/h  │  风 ↑ 17 km/h  │  风 ↗ 20 km/h  │  风 → 23 km/h  │  风 ↘ 26 km/h  │  风 ← 29 km/h  │  风 ↙ 32 km/h  │
└━━━━━━━━━━━━━━━━──────────────────────────────────────────────────────────────────────────────────────────────────────┘

 [q] 退出  [r] 刷新  [c] 添加  [m] 城市板  [s] 设置  [l] EN/中  [Tab] 切页  [p] 演示  [?] 帮助   SRC:DEMO
```

### 功能特性

- 「此刻」栏把今天的最高/最低温、湿度、风、空气质量、紫外线、能见度和气压
  排成七行带标签的读数。实时数值只取当前观测，不含趋势、历史或当日峰值。
  在 80×24 下面板会把大图标收成一行图标，七行读数依然完整。
- 当前温度、体感温度、湿度、气压趋势、能见度、紫外线、阵风和蒲福风级，
  还有艺术化的风向罗盘：指针是一根 F 形风羽，指向来风方向，启动时从正北
  扫过，转向时留下点状尾迹，风力越大横杠越多。
- 七张等宽日卡，含 ASCII/Unicode 天气画，以及最高温、最低温、湿度和风四行
  带标签的数据。选中的卡片有动画图标，还有沿面板边框滑动的标记。
- 十二个舞台：`DETAILS`（详情）、`TEMP`（温度）、`RAIN`（降水）、`WIND`（风）、
  `DIR`（风向）、`MOON`（月相）、`SUN`（日照）、`AIR`（空气）、`UV`（紫外线）、
  `VIS`（能见度）、`PRESS`（气压）和 `WEEK`（周曲线）。「详情」是默认页：两列
  带标签的数据把空气质量、PM2.5、体感、风与阵风，和日照、月相、紫外线、
  能见度、气压并排放在一起。下方是实时舞台预览，每 15 秒（可在设置中调整）
  轮播同一个舞台的完整曲线与坐标轴、带天气标签的小时带、游标读数和进度条。
  每次轮播曲线都从左侧重新生长，标签、读数和小时带原地替换。
  「周曲线」显示的是七日温度曲线和每日读数。面板较矮时预览会退回全天数字
  带：游标所在小时高亮，越远的小时越淡。
- 除「详情」外每个舞台都有第二页，用 `i` 或 `v` 切换。它是独立的数据整页，
  不是图表下方的表格：页头、「此刻」栏和七日展望都会让位给一张宽表。
  「风向」舞台把这一页变成 `COMPASS`（罗盘）：盲文方位玫瑰、游标小时方位和
  各方向小时数直方图；其他舞台则显示 `DATA`（数据）表。高面板把 24 小时排成
  一列并附一行当日汇总；矮面板把一天拆成 `00–11` 和 `12–23` 两段，保证每小时
  都可见。月相数据变成带月出月落时间的整月月历，周视图则列出最高、最低、
  平均、温差和周平均温度。
- 每个小时行都带三格 ASCII 天气标签，让每个采样小时不仅显示温度，还说明
  天气正在做什么。
- 平滑的逐小时曲线：Catmull-Rom 转三次贝塞尔后栅格化为盲文点阵。时间游标
  让曲线、读数和罗盘保持同步。紫外线、能见度和气压各有独立的曲线和量程。
- 盲文月面采用 2×4 点阵、朗伯光照、地照、临边昏暗和浅色月海，全部用白色
  绘制，相位完全靠点的密度表达。`--ascii` 回退为 `. : + #`。月相页还显示
  月出、月落、下次满月、地月距离、相位刻度盘和整月月历。在按天翻页的页面上，
  `[` / `]` 步进日期而不是移动小时游标。
- 风是两类一级视图：带蒲福风级的 24 小时风速/阵风曲线，以及独立的「风向」
  舞台——它的 24 小时风向曲线跨正北接缝平滑衔接。按 `i` 切到盲文罗盘，带
  扫掠的 F 形风羽、方位标签和各方向小时数直方图。风羽横杠随蒲福等级增加，
  大风看起来比微风更密。
- 天气画带动画：晴/云/雾各四帧循环，「此刻」图标持续跳动，选中的七日卡片
  图标原地动画。
- 演示模式按计时切换舞台并自动轮播（跳过「详情」）。页脚变成演出 HUD：
  `▶ PRESENT`、随每个舞台计时填充的进度条，以及 `[p] STOP`。舞台切换、
  城市切换和预报日切换只让曲线生长；换日时七日标记还会滑动。
- 可在运行时切换英文和简体中文。
- 多城市、独立时区、城市板、会标记已添加城市的搜索添加功能，以及首次
  启动时的一次性 IP 定位。
- 天气与空气质量数据源、单位、刷新间隔、演示速度、详情轮播间隔均可配置，
  动画可开关。
- 按城市/数据源分别缓存数据。刷新失败时保留最后一次快照并标记为「缓存」。
- 纯 ASCII 模式，供缺少制表符/盲文字形的终端或字体使用。
- 固定的 GitHub 暗蓝灰配色：安静的 `#30363d` 边框、`#58a6ff` 强调色、
  `#c9d1d9` 正文和语义化的 AQI 颜色。只设置前景色，不改终端自身背景。
  配色不再随时间变化，从清晨到深夜保持一致。

### 安装与运行

需要 Rust 1.88 或更新版本（crate 使用 2024 edition 和 let-chains）。

```sh
cargo build --release
./target/release/rustorm
```

首次运行且没有网络时：

```sh
./target/release/rustorm --demo
```

第一次以交互方式启动时，RUSTORM 会在第一帧之前通过 ipwho.is 解析你的大致
位置，并把该城市放到第一位，这样打开就是本地天气。定位只做一次：如果失败，
失败结果会被记住，以后启动直接用内置城市列表立即进入（`g` 仍可手动重试）。
定位成功后，后续启动保留你上次选择的城市，定位到的城市始终留在列表顶端。
`--city`、`--demo` 和 `--provider demo` 启动会跳过自动定位。

推荐终端尺寸为 120×40；支持 80×24，宽度低于 94 列时「此刻」栏会收窄，
但七行读数一项都不会丢。随时可以调整窗口大小，界面会自动重排。

#### 命令行选项

```text
--city <CITY>          以指定城市启动（未保存过则先地理编码）
--demo                 使用确定性的离线数据
--ascii                用纯 ASCII 替换装饰性字形
--units <UNITS>        metric | imperial（公制 | 英制）
--lang <LANG>          en | zh
--no-anim              关闭动画
--provider <PROVIDER>  open-meteo | met-no | demo
```

`--city` 会写入配置文件；其他开关（`--demo`、`--units`、`--lang`、
`--provider`、`--ascii`、`--no-anim`）只对本次启动生效，一次性的试验不会
改变默认设置；要永久修改请用应用内的设置界面。演示数据不会被保存为
provider，所以 `--demo` 启动不会让后续启动变成假数据。

如果抓取失败且没有缓存快照，页头显示 `OFFLINE`（离线），面板显示原因和
`[r] RETRY`（重试）；有上一次的快照时仍会留在屏幕上。

### 按键

| 按键 | 操作 |
| --- | --- |
| `q` / `Esc` / `Ctrl-C` | 退出 |
| `r` | 刷新所有城市 |
| `c` | 添加城市（搜索） |
| `m` | 城市板（在其中按 `a` 或 `c` 也会打开添加城市搜索） |
| `,` / `.` | 上一个 / 下一个舞台 |
| `Tab` / `Ctrl+Tab` | 下一个 / 上一个舞台（可到达「能见度」「气压」「周曲线」） |
| `1`–`9` / `0` | 直接跳到前十个舞台（`DETAILS` … `VIS`） |
| `-` / `=` | 直接跳到后两个舞台（`PRESS`、`WEEK`） |
| `Alt+,` / `Alt+.` | 上一个 / 下一个已保存城市 |
| `Alt+1`–`Alt+7` | 跳到第 N 个已保存城市 |
| `g` | 通过 IP 定位并把该城市移到第一位 |
| `s` | 设置 |
| `l` | 切换英文 / 中文 |
| `u` | 切换公制 / 英制 |
| `P` | 轮换天气数据源 |
| `←` / `→` | 上一天 / 下一天 |
| `[` / `]` | 移动小时游标；在「详情」「月相」「周曲线」上步进日期 |
| `n` | 回到现在 |
| `i` / `v` | 切换全屏曲线 / 数据页（「详情」除外）；「风向」上是曲线 / 罗盘 |
| `p` | 演示模式 |
| `a` | 开关动画（城市板内为添加城市） |
| `d` | 切换到演示数据 |
| `?` | 帮助 |
| `Ctrl-C` | 从任意界面退出 |

在浮层中：`↑`/`↓` 选择，`Enter` 确认，`Esc` 关闭。添加城市界面在你按
`Enter` 后立即搜索 Open-Meteo 的地理编码器，列出五条带坐标和时区的结果，
并用 `✓`（ASCII 模式下为 `+`）标记已保存的城市。选中已保存的城市就是切换
过去，选中新城市则添加它。从城市板打开时，添加完会返回城市板，方便连续
添加多个城市。

### 数据与服务商

| 来源 | 用途 | 署名 |
| --- | --- | --- |
| [Open-Meteo](https://open-meteo.com/) | 预报、空气质量、地理编码 | CC BY 4.0 |
| [MET Norway](https://api.met.no/) | 预报 | CC BY 4.0 |
| [ipwho.is](https://ipwho.is/) | 可选 IP 定位 | 免费 API |
| Demo（演示） | 离线确定性数据 | 本地生成 |

默认预报数据源是 Open-Meteo；空气质量数据源可以单独设为 Open-Meteo 或关闭。
AQI 使用美国 EPA 标准；模型数值可能与当地机构发布的不同。

RUSTORM 只把所选城市的坐标（以及首次启动或按 `g` 时的 IP）发给这些服务。
它没有遥测，也没有账号系统。

### 配置与缓存

路径遵循各平台的配置/缓存目录：

- Linux：`~/.config/rustorm/config.toml`、`~/.cache/rustorm/`
- macOS：`~/Library/Application Support/rustorm/`、`~/Library/Caches/rustorm/`
- Windows：`%APPDATA%\rustorm\`、`%LOCALAPPDATA%\rustorm\cache\`

配置格式是 TOML。缓存快照是 JSON，以城市 slug 和数据源为键。删除缓存目录
即可强制冷启动。

### 开发

```sh
cargo fmt --check
cargo clippy -- -D warnings
cargo test
```

隐藏的无头渲染器便于检查布局：

```sh
cargo run --quiet -- --demo --dump --stage temp --width 120 --height 40
cargo run --quiet -- --demo --dump --stage week --view numbers --width 120 --height 40
cargo run --quiet -- --demo --dump --stage moon --width 80 --height 24 --lang zh
cargo run --quiet -- --demo --dump --stage dir --view numbers --width 120 --height 40
cargo run --quiet -- --demo --dump --stage press --view numbers --width 120 --height 40
cargo run --quiet -- --demo --dump --overlay help --width 80 --height 24
cargo run --quiet -- --demo --dump --day 3 --reveal 0.5 --width 120 --height 40
```

### 许可证

Apache-2.0。版权归 BlockEffect contributors 所有。参见 [LICENSE](LICENSE)。
