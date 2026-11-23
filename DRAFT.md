# RUSTORM · 终端天气站 · 设计草稿 v0.5

> **Rust + storm**：跑在终端里的七天天气站。
> 目标是一块 120×40 的“气象演播厅”：信息密度高、ASCII 元素多，但不吵；像 PPT 一样会换页、会生长、会呼吸。
> 本版把语言、数据源、城市、设置、时间轴、舞台、数字视图和动效全部纳入设计。

---

## 0. 屏幕草图（120×40）

```text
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

示意图保留概念布局；当前实现以正文、README 和实际渲染为准。演示数据会把 7 种天气图标都展示出来；`TODAY` 卡高亮，AQI 按等级换色，天气图标有分帧小动画。

---

## 1. 信息架构

```
HEADER   4 行   logo · 城市/坐标 · 日期/本地时间 · 天气 · LIVE · 语言 · 数据源
MAIN    20 行   NOW 28 │ STAGE 91（DETAILS 是舞台内的一页）
STRIP   13 行   7 张日卡（16 列 × 7）
FOOTER   1 行   快捷键 · 数据源 · 时钟
```

目标尺寸 **120×40**。降级：

| 尺寸 | 策略 |
|---|---|
| ≥ 112×36 | 完整版：NOW / STAGE 两栏，13 行七日展望；`DETAILS` 页在舞台内铺满宽度 |
| 94×22–111×35 | 紧凑两栏：NOW 22 列、STAGE 自适应；七日展望收为 6 行 |
| 80×22–93×35 | NOW + STAGE 两栏；`DETAILS` 页用两列指标网格 + 轮播预览/数字带；七日展望仍为紧凑表 |
| < 80×22 | 居中提示 `RESIZE TO 80×24`，后台继续刷新 |

所有面板都做宽度裁剪、手动换行和 `unicode-width` 计算；任何尺寸不 panic。

---

## 2. 需求对照

| 要求 | 实现 |
|---|---|
| 7 天天气 | 7 张日卡：日期、ASCII 图标、天气、`HIGH`/`LOW`/`HUM`/`WIND` 四行竖排、sparkline、AQI、月相；`←/→` 选日 |
| NOW 面板 | 高/低、湿度、风、空气、紫外线、能见度、气压七行竖排；新增读数只取当前观测，不混入趋势、历史峰值或日均 |
| 尺寸降级 | 120×40 保留大图标和五行温度；80×24 收成单行图标 + 单行温度，七项读数与问候仍全部可见 |
| 体感温度 | NOW 主读数 + DETAILS 舞台 + 日卡详情；含与实测的差值箭头 |
| 空气质量 | US AQI + 等级 + 10 格条 + PM2.5/PM10；7 日卡显示每日峰值；独立 AQ provider |
| 风力 | km/h + Beaufort 0–12 + 等级名 + 阵风 |
| 风向 | 独立 `DIR` 舞台：24h 风向曲线（0°/360° 北向接缝自动拆分）+ 可切换的盲文罗盘 + 16 方位文字 + 8 向箭头 |
| 能见度 | km + 10 格条，0–30 km 映射 |
| 气压 | hPa + 3 小时变化 + ↑/↓/→ |
| 月相 | 本地计算 8 相位 + 照明度 + 盲文 2×4 点阵月面 + 7 日照明条 |
| 日出日落 | 时间 + 昼夜时间轴 + 当前标记 + 昼/夜时长 |
| 大量 ASCII | logo、天气图标、5×7 方块温度、条、sparkline、braille 曲线、月面、braille 罗盘、边框、雷达加载 |
| 语言切换 | `l` 即时切换 EN / 简体中文；所有标签、帮助、设置、错误信息走 i18n |
| 多数据源 | Open-Meteo / MET Norway / Demo；`s` 设置或 `P` 循环；空气质量单独 provider |
| 设置快捷键 | `s` 打开 Settings overlay，方向键选择，Enter/Space 修改，Esc 关闭 |
| 罗盘 | `DIR` 第二页为盲文罗盘（2×4 点阵、16 刻度、N/E/S/W、指针扫掠）；指针是 F 形风羽，按风向旋转，风速越大横杠越多；`DETAILS` 与日卡保留 8 向箭头 |
| 分时内容 | 根据城市本地时间切换问候、日/夜图标；`DETAILS` 是默认汇总页，只有详情，不提供数字页 |
| 多城市 | 配置城市列表；`,`/`.` 循环；`m` 打开 City Board 同时看多城；`g` 通过 IP 定位把“我的位置”放到第一位，首次启动自动执行一次 |
| Tab 舞台 | `DETAILS / TEMP / RAIN / WIND / DIR / MOON / SUN / AIR / UV / VIS / PRESS / WEEK`；`1–9 / 0` 直达前十张，`Shift+1–9 / 0` 指向第 11–20 张，`,` / `.` 左右切页，Tab 下一个，Ctrl+Tab 上一个 |
| 数字视图 | `i` / `v` 把舞台切成独立的全屏数字页（`DETAILS` 除外）；每个舞台单独记住视图；24 小时全部可见；逐小时行带天气标签 |
| Bézier 曲线 | Catmull-Rom 转 cubic Bézier，采样后栅格化到 braille 2×4 点阵 |
| PPT 感 | 舞台切换、详情轮播和七日切换都只让曲线生长；图标循环、罗盘启动、七日选中下划线滑动、演示自动翻页 |
| 时间游标 | `[`/`]` 逐小时移动，`n` 回到现在；读数、曲线游标、scrubber 同步 |
| 多城市 | 后台并发刷新全部配置城市；City Board 显示各城当前温度/天气/AQI |

---

## 3. 舞台 STAGE

舞台是应用的主角；在 120×40 下约为 91×20，在其他尺寸下自适应。顶部 tabs，下面根据模式渲染：

| Tab | 主图 | 读数和辅助 |
|---|---|---|
| `DETAILS` | 全宽当前详情页：左栏 `AIR & WIND`（AQI/PM2.5/体感/风/阵风），右栏 `SKY & LIGHT`（日出日落/月相/UV/能见度/气压）+ 指标轮播预览 | 默认舞台；预览复用对应舞台的曲线、轴、逐小时带、读数与 scrubber；没有数字页 |
| `READOUT` | 详情页底部按 Tab 顺序轮播各指标（TEMP→RAIN→…→WEEK），默认 15 秒，可在 Settings 调整 | 高面板显示完整舞台预览；矮面板回退为全天数字带，当前小时高亮、远处渐暗 |
| `TEMP` | 24h 温度实线 + 体感虚线 | 游标温度、体感、风 |
| `RAIN` | 24h 降水概率面积 + 降水量 | 概率、mm、云量 |
| `WIND` | 24h 风速曲线 + 阵风虚线 | Bft、阵风、逐小时风向表 |
| `DIR` | 24h 风向曲线（北向接缝拆分）+ N/E/S/W 轴 | `i` 切到盲文罗盘：F 形风羽按风向旋转、横杠随风速增加；游标小时来风、各向小时数直方图 |
| `MOON` | 盲文月面（纯白单色，明暗全靠点密度）+ 月相弧 + 整月月历 | 相位、照明度、月龄、月升月落、下个满月、地月距离 |
| `SUN` | 昼夜弧线 + 日出日落标记 | 白昼长度、当前太阳高度 |
| `AIR` | 24h AQI 曲线 + 等级色带 | AQI、PM2.5、PM10 |
| `UV` | 24h 紫外线曲线 + 动态量程 | 当前 UV、WHO 等级 |
| `VIS` | 24h 能见度曲线 | km/mi、湿度、云量 |
| `PRESS` | 24h 气压曲线 + 自适应纵轴 | hPa/inHg、3 小时趋势 |
| `WEEK` | 7 日均温曲线 + 高低温虚线导轨 | 选中日均温、最高、最低、日较差、周平均 |

**数字视图**：`i` / `v` 把当前舞台整体换成一张独立的全屏页：保留顶栏和快捷键提示，隐藏 NOW 栏与七日展望，把整块正文让给一张全宽数据表。每张舞台独立记忆 `CURVE` / `NUMBERS`；`DIR` 的第二页标题变为 `COMPASS`，显示盲文罗盘、游标小时来风、风速/阵风、主导风向、峰值小时和各向小时数直方图。`DETAILS` 没有数字页，`i` / `v` 在该页不生效。高面板用单列 24 行小时表，并在表下给出一行当日摘要；80×24 等矮面板把 24 小时拆成 `00–11` / `12–23` 两栏，保证每个小时都可见；窄栏放不下单位时，单位改由页目标题提示。逐小时行包含 `TIME · WEATHER · 数值列`，天气列用三格 ASCII 标签（昼晴 `\O/`、夜晴 `*`），条件名在窄栏中主动让位。`MOON` 显示整月月历、月升月落和未来七天；`WEEK` 显示每日 `MAX/MIN/AVG/RANGE` 与周平均。月面在 Unicode 模式下用盲文 2×4 点阵，ASCII 模式退化为 `. : + #`。

**详情预览**：`DETAILS` 两列指标下方默认嵌入一整页舞台预览，而不是另起一套简化读数。默认 15 秒换一个指标，标题行显示 `▌ READOUT · 指标标题 · 序号/总数 · 倒计时`；每次换页只让预览里的曲线重新从左向右生长，标题、读数和数字带就地切换。正文复用对应舞台的曲线、纵轴、逐小时数字带（三行时带天气标签）、游标读数与 scrubber，`MOON` / `WEEK` 直接调用各自的紧凑页面。绘制高度按剩余空间分配：优先保证曲线至少 2 行，再依次加入读数、scrubber 和小时带；120×40 下预览恰好填满面板，不留空行。面板高度不足 5 行时回退为全天数字带：把该指标整天的小时值铺成一行（`WEEK` 铺七日），游标所在小时用强调色加粗，离它越远的列越暗，形成 btop 式明暗梯度。`Settings` 中可把间隔改为 5/10/15/30/60/120 秒。

**Bézier 管线**：

1. 24 个 hourly 点映射到绘图区坐标。
2. Catmull-Rom 切线转 cubic Bézier 控制点。
3. 每段采样 64 次，写入 2× 宽、4× 高的布尔画布。
4. 按 2×4 合成 braille 字符；第二层（体感/阵风）用虚线样式避让。
5. 时间游标画 `┊` 和 `◆`；当前值处画高亮节点。
6. 动画期间按 `elapsed` 截断采样比例，形成“曲线生长”。

**PPT 动效**：

- 切换 tab：只让曲线从左到右生长（900ms，ease-out）；tabs、标题、面板边框和读数不做滑入/擦除，避免整块图表一起动。
- 详情轮播：只让预览里的曲线重新生长（420ms）；标题、读数、数字带和 scrubber 就地切换，不擦屏。
- 七日切换：选中条沿面板底边滑动 260ms，同时舞台曲线重新生长（340ms）；非曲线页面直接更新内容。
- 城市切换：数据就绪后只重放曲线生长，不做整屏扫过。
- NOW 天气图标：按墙钟 750ms/帧循环 4 个相位；七日卡中选中的图标以 360ms/帧循环，其余静止。
- 罗盘：启动时 F 形风羽从北顺时针扫掠 1100ms，经过的方位留下点状尾迹后消失并定格；风羽始终指向来风方向，横杠数随 Beaufort 增加（2–6 根）。
- 演示模式 `p`：默认每 8 秒切换一个真实舞台（跳过 `DETAILS`，`TEMP→RAIN→WIND→DIR→MOON→SUN→AIR→UV→VIS→PRESS→WEEK` 循环）。底部按键栏换成演示 HUD：左侧 `▶ PRESENT`，右侧随 8 秒节拍填充的进度条与 `[p] STOP`；任意键退出，按 `p` 退出时提示 `PRESENT OFF`。空间不足时页脚先让位给瞬态状态，再裁掉低优先级提示。
- 加载：4 帧雷达扫描 + `ACQUIRING SATELLITE`。
- 无动画开关 `a` / Settings：所有动效立即跳到终态；图标与罗盘也停止。

---

## 4. 多城市

配置示例：

```toml
active = 0
units = "metric"
lang = "en"
provider = "open-meteo"
air_provider = "open-meteo"
animations = true
refresh_minutes = 10
details_rotate_secs = 15

[[cities]]
name = "Beijing"
country = "CN"
latitude = 39.9042
longitude = 116.4074
timezone = "Asia/Shanghai"

[[cities]]
name = "Shanghai"
country = "CN"
latitude = 31.2304
longitude = 121.4737
timezone = "Asia/Shanghai"
```

- 启动时读取配置；空配置写入北京、上海、广州、成都四个默认城市。
- 首次交互启动（新装，或旧配置里还没有 `located` 标记）在第一帧之前自动做一次 IP 定位：成功则把定位城市放到列表第 1 位并设为当前城市，所以打开就是自己的天气。`--city`、`--demo`、`--provider demo` 不触发自动定位。
- 定位只自动尝试一次：失败也写入 `located = true`，以后启动直接用内置城市，不再等待网络；手动 `g` 仍可随时重试。定位成功后，以后启动保留用户最后选择的城市，定位城市留在第 1 位。
- `Alt+,` / `Alt+.` 切换 active 城市；切换时若缓存缺失立即拉取。
- `m` 打开 **CITY BOARD**：每城一行，显示天气图标、温度/体感、风、AQI、本地时间；`↑/↓` 选择，Enter 切换。
- 城市板内按 `a` 或 `c` 打开 **ADD CITY** overlay（主界面 `c` 也直接打开）。输入查询后 Enter 调用 Open-Meteo geocoding，最多列出 5 条结果，含坐标与时区；`↑/↓` 选择，Enter 添加并切过去。已保存城市按坐标匹配并标 `✓`（ASCII 为 `+`），选中已保存城市只会切换，不会重复添加。
- 从城市板打开时，Esc 和添加成功后都回到城市板，新行自动选中，方便连续添加；从主界面打开时则回到仪表盘。输入会清掉上一次的 loading/错误状态，迟到的旧查询结果直接丢弃。
- `g` 调用 IP 定位（`ipwho.is`，无 key），成功后把 `MY LOCATION` 移到城市列表第 1 位并切过去；已在列表中的同坐标城市只移动、不重复添加；失败给出可读错误，不改动列表。
- 每个城市一个 fetch 线程并发请求（同城 forecast + AQ 再用 `thread::scope` 并行），结果通过 `mpsc` 回主线程；UI 永不阻塞。
- 城市名用 `unicode-width` 对齐，CJK 不破版。

---

## 5. 数据源

### Provider 抽象

`ProviderId` 枚举由 `api::fetch(city, provider, air)` 分发；三种内置 provider 共享 `WeatherData` 模型。缓存键包含 provider，因此切换数据源不会把两家的快照混在一起。

| Provider | 用途 | Key | 说明 |
|---|---|---|---|
| `open-meteo` | 默认 | 否 | forecast + air-quality + geocoding；字段最全 |
| `met-no` | 备选 | 否 | MET Norway compact；当前/逐时/符号；日出日落本地算 |
| `demo` | 离线 | 否 | 确定性合成数据，覆盖全部天气类型 |
空气质量独立设置：`open-meteo` / `off`。`off` 时不再请求 AQI，当前详情显示 `AQI — OFF`，AIR 舞台显示关闭提示，缓存和 demo 快照里的 AQI 也会被剥除，不伪造数据。

### Open-Meteo 请求

```text
current=temperature_2m,relative_humidity_2m,apparent_temperature,is_day,
        precipitation,weather_code,cloud_cover,pressure_msl,
        wind_speed_10m,wind_direction_10m,wind_gusts_10m
hourly=temperature_2m,apparent_temperature,precipitation_probability,
       precipitation,visibility,pressure_msl,weather_code,
       wind_speed_10m,wind_gusts_10m,wind_direction_10m,cloud_cover,uv_index
daily=weather_code,temperature_2m_max,temperature_2m_min,
      apparent_temperature_max,apparent_temperature_min,sunrise,sunset,
      uv_index_max,precipitation_sum,precipitation_probability_max,
      wind_speed_10m_max,wind_direction_10m_dominant
timezone=auto&forecast_days=7
```

### 规则

- 当前能见度取最近一小时 `visibility`；气压用 `pressure_msl`。
- 气压趋势 = 当前 − 3 小时前；> +1 hPa 上升，< −1 hPa 下降，其余稳定。
- 每日 AQI 取当天 hourly 峰值；当前 AQI 用 current。
- 月相本地算：参考新月 2000-01-06 18:14 UTC，朔望月 29.530588853 天；照明度 `(1 − cos(2π·phase))/2`。
- 日出日落优先 provider；缺失时用本地太阳算法（NOAA 简化式）。
- 7 天从城市本地“今天”开始；日期/时间随时区。
- 请求超时 15s；forecast 与 AQ 并行。失败不会自动重试，`r` 可手动重试。
- 每 10 分钟自动刷新；`r` 手动；刷新在后台线程，不阻塞 UI。
- 缓存 `~/.cache/rustorm/last-<city>-<provider>.json`（按城市 + provider 键），启动先显示缓存；超过两个刷新周期标 `STALE`。
- 失败保留旧数据并显示可读错误；无缓存时显示 `OFFLINE` / `RETRY`，不崩溃。
- 署名：`DATA: OPEN-METEO · CC BY 4.0` / `MET NORWAY · CC BY 4.0`。

---

## 6. 语言 i18n

- `Lang::En` / `Lang::Zh`，`l` 即时切换并写回配置。
- 字典集中在 `i18n.rs`，`t(lang, key)` 返回 `&'static str`；带参数用 `format!` 包装。
- 首批翻译覆盖：面板标题、天气名、风向、AQI 等级、设置项、帮助、错误、城市板、时间问候。
- 中文宽度：面板标题和日卡标签按 `unicode-width` 计算；7 日卡在中文下把 `PARTLY` 缩成 `多云`。
- 日期格式：EN `TUE 03` / ZH `周二 03`；时间统一 `HH:MM`。
- `--lang en|zh` 可覆盖配置。

---

## 7. 设置 Settings

`s` 打开居中 overlay（74×20，按终端尺寸裁剪），列表式：

```
SETTINGS
  Language            EN / 简体中文
  Units               Metric / Imperial
  Weather provider    Open-Meteo / MET Norway / Demo
  Air quality         Open-Meteo / Off
  Animations          On / Off
  Presentation speed  4s / 8s / 12s
  Details rotation    5 / 10 / 15 / 30 / 60 / 120 s
  Refresh interval    5 / 10 / 30 min
  ASCII mode          On / Off
  Manage cities…      → City Board
```

- `↑/↓` 选择，`←/→` 或 Enter 改值，`Esc` 关闭；修改立即生效并写配置。
- 所有内置 provider 都不需要 key；设置修改立即生效并写配置。
- `?` 帮助 overlay：快捷键表、单位说明、数据署名、AQI 图例。

---

## 8. 配色与主题

固定 GitHub 暗蓝灰主题，不再随时间变化。只设置前景色，不绘制终端背景或面板底色，保留终端自身的背景（包括透明/毛玻璃效果）：

| 用途 | 颜色 |
|---|---|
| 边框 | `#30363D` |
| 主强调 | `#58A6FF` primer blue |
| 次强调 | `#39C5CF` |
| 温度/太阳 | `#E3B341` 琥珀 |
| 高温 | `#DB6D28` 橙 |
| 正文 | `#C9D1D9` |
| 弱化 | `#8B949E` |
| AQI 优 | `#3FB950` |
| AQI 良 | `#D29922` |
| 敏感 | `#DB6D28` |
| 不健康 | `#F85149` |
| 非常不健康 | `#BC8CFF` |
| 危险 | `#B62324` |

面板、overlay 和整屏都不写入背景色；边框与文字直接落在终端底色上。时间只影响问候语和昼夜图标，不再改变配色。

`--ascii` 把方块/盲文/箭头替换为 `+ - | # * . : ^ v < >` 等；braille 曲线退化为 `*` 点阵；月面退化为 `. : + #` 四阶字符。

---

## 9. 交互总表

| 键 | 功能 |
|---|---|
| `q` / `Esc` | 关闭 overlay；主界面退出 |
| `r` | 刷新当前城市 + 城市板 |
| `c` | 添加城市（Open-Meteo geocoding，输入 → 5 条结果 → Enter；已保存城市标 `✓`） |
| `m` | City Board（板内 `a` / `c` 也可打开添加城市） |
| `,` / `.` | 上一页 / 下一页舞台 |
| `Alt+,` / `Alt+.` | 上一城 / 下一城 |
| `g` | IP 定位并把“我的位置”放到第一位 |
| `s` | Settings |
| `l` | EN / 简体中文 |
| `u` | Metric / Imperial |
| `P` | 循环 weather provider |
| `Tab` / `Ctrl+Tab` | 下一张 / 上一张舞台（Shift+Tab 也向后） |
| `p` | 演示模式（自动翻页） |
| `←/→` | 选择日期 |
| `[` / `]` | 时间游标 ±1h；`DETAILS` / `MOON` / `WEEK` 上改选日期 |
| `n` | 回到现在 |
| `a` | 动画开关（城市板内为添加城市） |
| `d` | Demo 数据 |
| `?` | 帮助 |
| `1..9` / `0` | 直接切前十个舞台（`DETAILS` … `VIS`） |
| `Shift+1..9` / `Shift+0` | 第 11–20 个舞台（`PRESS`、`WEEK`） |
| `Alt+1..7` | 直接切已保存城市 |
| `i` / `v` | 当前舞台曲线 / 全屏数据页切换（`DETAILS` 不生效；按舞台记忆；`DIR` 为曲线 / 罗盘） |

---

## 10. 技术方案

- Rust 2024 edition。
- `ratatui` + `crossterm`：布局、样式、键盘、鼠标预留。
- `reqwest` blocking + rustls：不引入 tokio；forecast/AQ 用 `std::thread::scope` 并行。
- `serde` / `serde_json`：API 与缓存。
- `chrono` + `chrono-tz`：城市时区、日期、日出日落。
- `clap`：`--city`、`--demo`、`--ascii`、`--units`、`--lang`、`--no-anim`。
- `toml` + `directories`：配置/缓存路径。
- `unicode-width`：CJK 对齐。
- `anyhow`：错误上下文。

**线程模型**：UI 主线程 + 每城市一个 fetch 线程（同城 forecast/AQ 内部再并行）。`mpsc` 回传 `BgMsg::CityData { idx, result }`；事件循环在动画时 60fps、空闲时 10fps 轮询；没有 async runtime。

**文件结构**：

```text
Rustorm/
├── Cargo.toml
├── README.md
├── DRAFT.md
└── src/
    ├── main.rs          # CLI、终端、panic hook
    ├── app.rs           # 状态机、事件循环、overlay、动画
    ├── config.rs        # 配置、城市、路径
    ├── model.rs         # 领域模型、单位、AQI、Beaufort、罗盘
    ├── api.rs           # Open-Meteo / MET Norway / geocode / IP 定位 / demo
    ├── astro.rs         # 月相、太阳时间、昼夜
    ├── i18n.rs          # EN / 中文
    ├── theme.rs         # 固定 GitHub 暗色主题 + 颜色
    ├── art.rs           # logo、天气图标、方块字、月面、盲文罗盘
    ├── chart.rs         # Catmull-Rom → Bézier → braille
    └── ui.rs            # 布局、stage、overlay
```

---

## 11. 验收

- [x] 120×40 完整版不溢出；112×36、94×28、80×24 有可用降级
- [x] 7 天每天有图标、天气、最高/最低、风、AQI、月相
- [x] 体感、AQI、风力、独立风向页、盲文罗盘、能见度、气压、月相、日出日落全部可见
- [x] `Tab` 十二个舞台都能渲染；风向曲线跨北接缝正确；盲文罗盘可切换；七日卡片等宽铺满
- [x] `1–9 / 0` 与 `Shift+1–9 / 0` 覆盖两排舞台；`,` / `.`、Tab / Ctrl+Tab 双向切页
- [x] DETAILS 底部嵌入完整舞台预览（曲线/轴/小时带/读数/scrubber），矮面板回退数字带；15 秒轮播，间隔可在 Settings 调整
- [x] 详情轮播与七日切换只让曲线重新生长，不做擦屏；罗盘指针为 F 形风羽，横杠随风速增加
- [x] 固定 GitHub 暗蓝灰主题；只设置前景色，不绘制终端/面板背景；不随时间变色
- [x] `l` 中英切换即时生效；设置、帮助、错误均有翻译
- [x] Open-Meteo / MET Norway / Demo 可切换；AQ 可关闭
- [x] 多城市循环、City Board、IP 定位可用；城市名不破版
- [x] 分时内容：问候、昼夜图标；DETAILS 默认页且不提供数字页
- [x] 演示模式自动翻页；动画可关；无动画时终态正确
- [x] 断网/超时/无结果有明确提示，不崩溃；缓存可回退
- [x] 月相页含月升月落、下个满月、地月距离、相位盘与整月月历
- [x] 数字视图是独立全屏页；按舞台记忆；24 小时全部可见；逐小时行带天气标签；周表含周平均
- [x] 月面使用盲文 2×4 点阵；`--ascii` 有可用降级
- [x] `--demo` 离线完整；`--ascii` 可读
- [x] `cargo fmt` / `clippy -D warnings` / `test` 通过

## 12. 里程碑

1. **M1 数据层**：骨架、模型、config、Open-Meteo、demo、缓存、单元测试。
2. **M2 视觉层**：主题、art、两栏、7 日卡、Bézier 舞台。
3. **M3 交互层**：i18n、设置、城市、Tab、游标、演示、动画。
4. **M4 收尾**：MET Norway、IP 定位、错误态、README、测试、release。
