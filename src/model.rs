use chrono::{DateTime, Datelike, FixedOffset, NaiveDate, Offset, TimeZone, Timelike, Utc};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Units {
    #[default]
    Metric,
    Imperial,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum ProviderId {
    #[default]
    OpenMeteo,
    MetNo,
    Demo,
}

impl ProviderId {
    pub fn label(self) -> &'static str {
        match self {
            ProviderId::OpenMeteo => "Open-Meteo",
            ProviderId::MetNo => "MET Norway",
            ProviderId::Demo => "Demo",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            ProviderId::OpenMeteo => "open-meteo",
            ProviderId::MetNo => "met-no",
            ProviderId::Demo => "demo",
        }
    }

    pub fn next(self) -> Self {
        match self {
            ProviderId::OpenMeteo => ProviderId::MetNo,
            ProviderId::MetNo => ProviderId::Demo,
            ProviderId::Demo => ProviderId::OpenMeteo,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum AirProvider {
    #[default]
    OpenMeteo,
    Off,
}

impl AirProvider {
    pub fn next(self) -> Self {
        match self {
            AirProvider::OpenMeteo => AirProvider::Off,
            AirProvider::Off => AirProvider::OpenMeteo,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct City {
    pub name: String,
    #[serde(default)]
    pub country: String,
    pub latitude: f64,
    pub longitude: f64,
    pub timezone: String,
    #[serde(default)]
    pub admin: String,
}

impl City {
    pub fn new(name: &str, country: &str, lat: f64, lon: f64, tz: &str) -> Self {
        Self {
            name: name.to_string(),
            country: country.to_string(),
            latitude: lat,
            longitude: lon,
            timezone: tz.to_string(),
            admin: String::new(),
        }
    }

    pub fn tz(&self) -> Tz {
        self.timezone.parse().unwrap_or(chrono_tz::UTC)
    }

    pub fn local_now(&self) -> DateTime<FixedOffset> {
        Utc::now().with_timezone(&self.tz()).fixed_offset()
    }

    pub fn offset_for(&self, date: NaiveDate) -> FixedOffset {
        let naive = date.and_hms_opt(12, 0, 0).unwrap_or_default();
        self.tz().offset_from_utc_datetime(&naive).fix()
    }

    pub fn local_datetime(&self, naive: chrono::NaiveDateTime) -> DateTime<FixedOffset> {
        let tz = self.tz();
        match tz.from_local_datetime(&naive) {
            chrono::LocalResult::Single(dt) => dt.fixed_offset(),
            chrono::LocalResult::Ambiguous(a, _) => a.fixed_offset(),
            chrono::LocalResult::None => {
                let utc = Utc.from_utc_datetime(&naive);
                utc.with_timezone(&tz).fixed_offset()
            }
        }
    }

    pub fn label(&self) -> String {
        if self.country.is_empty() {
            self.name.clone()
        } else {
            format!("{}, {}", self.name, self.country)
        }
    }

    pub fn coords(&self) -> String {
        let ns = if self.latitude >= 0.0 { 'N' } else { 'S' };
        let ew = if self.longitude >= 0.0 { 'E' } else { 'W' };
        format!(
            "{:.2}°{} {:.2}°{}",
            self.latitude.abs(),
            ns,
            self.longitude.abs(),
            ew
        )
    }

    pub fn slug(&self) -> String {
        self.name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .trim_matches('-')
            .to_lowercase()
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AirQuality {
    pub us_aqi: f32,
    pub pm25: f32,
    pub pm10: f32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Current {
    pub temp: f32,
    pub feels: f32,
    pub humidity: f32,
    pub precipitation: f32,
    pub code: u16,
    pub cloud: f32,
    pub pressure: f32,
    pub wind_speed: f32,
    pub wind_dir: f32,
    pub gust: f32,
    pub is_day: bool,
    pub visibility: f32,
    pub uv: f32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct HourPoint {
    pub time: DateTime<FixedOffset>,
    pub temp: f32,
    pub feels: f32,
    pub precip_prob: f32,
    pub precip: f32,
    pub wind_speed: f32,
    pub wind_dir: f32,
    pub gust: f32,
    pub code: u16,
    pub aqi: Option<f32>,
    pub visibility: f32,
    pub pressure: f32,
    pub cloud: f32,
    pub uv: f32,
    #[serde(default)]
    pub humidity: f32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DayPoint {
    pub date: NaiveDate,
    pub code: u16,
    pub tmax: f32,
    pub tmin: f32,
    pub feels_max: f32,
    pub feels_min: f32,
    pub sunrise: Option<String>,
    pub sunset: Option<String>,
    pub uv_max: f32,
    pub precip_sum: f32,
    pub precip_prob: f32,
    pub wind_max: f32,
    pub wind_dir: f32,
    pub aqi_max: Option<f32>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WeatherData {
    pub city: City,
    pub provider: ProviderId,
    pub fetched_at: DateTime<Utc>,
    pub current: Current,
    pub hourly: Vec<HourPoint>,
    pub daily: Vec<DayPoint>,
    pub air: Option<AirQuality>,
}

impl WeatherData {
    pub fn hour(&self, day: usize, hour: u32) -> Option<&HourPoint> {
        let d = self.daily.get(day)?;
        self.hourly
            .iter()
            .find(|h| h.time.date_naive() == d.date && h.time.hour() == hour)
            .or_else(|| {
                self.hourly
                    .iter()
                    .filter(|h| h.time.date_naive() == d.date)
                    .min_by_key(|h| h.time.hour().abs_diff(hour))
            })
    }

    pub fn aqi_for_day(&self, day: usize) -> Option<f32> {
        self.daily.get(day).and_then(|d| d.aqi_max)
    }

    pub fn stale_minutes(&self) -> i64 {
        (Utc::now() - self.fetched_at).num_minutes()
    }

    /// Hourly rows that belong to one forecast day, in provider order.
    pub fn day_hours(&self, day: usize) -> impl Iterator<Item = &HourPoint> {
        let date = self.daily.get(day).map(|d| d.date);
        self.hourly
            .iter()
            .filter(move |h| Some(h.time.date_naive()) == date)
    }

    /// Daily mean temperature, used by the seven-day temperature curve.
    pub fn mean_temp_for_day(&self, day: usize) -> Option<f32> {
        let mut sum = 0.0;
        let mut count = 0usize;
        for hour in self.day_hours(day) {
            if hour.temp.is_finite() {
                sum += hour.temp;
                count += 1;
            }
        }
        (count > 0).then_some(sum / count as f32)
    }

    /// Average humidity for a day, shown as its own labelled row in the
    /// seven-day cards.
    pub fn humidity_for_day(&self, day: usize) -> Option<f32> {
        let mut sum = 0.0;
        let mut count = 0usize;
        for hour in self.day_hours(day) {
            if hour.humidity.is_finite() {
                sum += hour.humidity;
                count += 1;
            }
        }
        (count > 0).then_some(sum / count as f32)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Condition {
    Clear,
    Partly,
    Overcast,
    Fog,
    Drizzle,
    Rain,
    FreezingRain,
    Snow,
    Showers,
    Thunder,
    Unknown,
}

impl Condition {
    pub fn from_code(code: u16) -> Self {
        match code {
            // WMO 1 is "mainly clear" (up to ~25% cloud); only 2 is the real
            // "partly cloudy" bucket.
            0 | 1 => Condition::Clear,
            2 => Condition::Partly,
            3 => Condition::Overcast,
            45 | 48 => Condition::Fog,
            51 | 53 | 55 => Condition::Drizzle,
            56 | 57 => Condition::FreezingRain,
            61 | 63 | 65 => Condition::Rain,
            66 | 67 => Condition::FreezingRain,
            71 | 73 | 75 | 77 => Condition::Snow,
            80..=82 => Condition::Showers,
            85 | 86 => Condition::Snow,
            95 | 96 | 99 => Condition::Thunder,
            _ => Condition::Unknown,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Condition::Clear => "CLEAR",
            Condition::Partly => "PARTLY CLOUDY",
            Condition::Overcast => "OVERCAST",
            Condition::Fog => "FOG",
            Condition::Drizzle => "DRIZZLE",
            Condition::Rain => "RAIN",
            Condition::FreezingRain => "FREEZING RAIN",
            Condition::Snow => "SNOW",
            Condition::Showers => "SHOWERS",
            Condition::Thunder => "THUNDERSTORM",
            Condition::Unknown => "UNKNOWN",
        }
    }

    /// Compact label for dense tables, where "PARTLY CLOUDY" would push the
    /// numeric columns off the panel. Translated through the same `t()` table.
    pub fn short_key(self) -> &'static str {
        match self {
            Condition::Clear => "CLR",
            Condition::Partly => "PTLY",
            Condition::Overcast => "OVC",
            Condition::Fog => "FOG",
            Condition::Drizzle => "DRZL",
            Condition::Rain => "RAIN",
            Condition::FreezingRain => "FRZR",
            Condition::Snow => "SNOW",
            Condition::Showers => "SHWR",
            Condition::Thunder => "TSTM",
            Condition::Unknown => "UNK",
        }
    }

    pub fn is_wet(self) -> bool {
        matches!(
            self,
            Condition::Drizzle
                | Condition::Rain
                | Condition::FreezingRain
                | Condition::Showers
                | Condition::Thunder
                | Condition::Snow
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AqiCategory {
    Good,
    Moderate,
    Sensitive,
    Unhealthy,
    VeryUnhealthy,
    Hazardous,
    Unknown,
}

impl AqiCategory {
    pub fn from_aqi(aqi: Option<f32>) -> Self {
        match aqi {
            None => AqiCategory::Unknown,
            Some(v) if v <= 50.0 => AqiCategory::Good,
            Some(v) if v <= 100.0 => AqiCategory::Moderate,
            Some(v) if v <= 150.0 => AqiCategory::Sensitive,
            Some(v) if v <= 200.0 => AqiCategory::Unhealthy,
            Some(v) if v <= 300.0 => AqiCategory::VeryUnhealthy,
            Some(_) => AqiCategory::Hazardous,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            AqiCategory::Good => "GOOD",
            AqiCategory::Moderate => "MODERATE",
            AqiCategory::Sensitive => "SENSITIVE",
            AqiCategory::Unhealthy => "UNHEALTHY",
            AqiCategory::VeryUnhealthy => "VERY UNHEALTHY",
            AqiCategory::Hazardous => "HAZARDOUS",
            AqiCategory::Unknown => "N/A",
        }
    }
}

pub fn beaufort(kmh: f32) -> u8 {
    match kmh {
        v if v < 1.0 => 0,
        v if v < 6.0 => 1,
        v if v < 12.0 => 2,
        v if v < 20.0 => 3,
        v if v < 29.0 => 4,
        v if v < 39.0 => 5,
        v if v < 50.0 => 6,
        v if v < 62.0 => 7,
        v if v < 75.0 => 8,
        v if v < 89.0 => 9,
        v if v < 103.0 => 10,
        v if v < 118.0 => 11,
        _ => 12,
    }
}

pub fn dir16(deg: f32) -> &'static str {
    const NAMES: [&str; 16] = [
        "N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW",
        "NW", "NNW",
    ];
    let idx = (((deg % 360.0 + 360.0) % 360.0) / 22.5).round() as usize % 16;
    NAMES[idx]
}

/// Arrow showing where the wind is going (opposite of the meteorological "from").
pub fn wind_arrow(deg: f32) -> char {
    let idx = ((((deg % 360.0 + 360.0) % 360.0) + 180.0) / 45.0).round() as usize % 8;
    ['↑', '↗', '→', '↘', '↓', '↙', '←', '↖'][idx]
}

pub fn temp(v: f32, units: Units) -> String {
    match units {
        Units::Metric => format!("{v:.1}°C"),
        Units::Imperial => format!("{:.1}°F", v * 9.0 / 5.0 + 32.0),
    }
}

pub fn temp_short(v: f32, units: Units) -> String {
    // Format first, then fix the "-0" float artifact, so rounding never shows "-0°".
    let text = match units {
        Units::Metric => format!("{v:.0}°"),
        Units::Imperial => format!("{:.0}°", v * 9.0 / 5.0 + 32.0),
    };
    text.strip_prefix("-0°")
        .map_or(text.clone(), |_| "0°".to_string())
}

pub fn wind(v: f32, units: Units) -> String {
    match units {
        Units::Metric => format!("{v:.0} km/h"),
        Units::Imperial => format!("{:.0} mph", v * 0.621_371),
    }
}

pub fn visibility(v: f32, units: Units) -> String {
    match units {
        Units::Metric => format!("{v:.1} km"),
        Units::Imperial => format!("{:.1} mi", v * 0.621_371),
    }
}

pub fn pressure(v: f32, units: Units) -> String {
    match units {
        Units::Metric => format!("{v:.0} hPa"),
        Units::Imperial => format!("{:.2} inHg", v * 0.029_53),
    }
}

pub fn weekday_key(date: NaiveDate) -> &'static str {
    match date.weekday() {
        chrono::Weekday::Mon => "MONDAY",
        chrono::Weekday::Tue => "TUESDAY",
        chrono::Weekday::Wed => "WEDNESDAY",
        chrono::Weekday::Thu => "THURSDAY",
        chrono::Weekday::Fri => "FRIDAY",
        chrono::Weekday::Sat => "SATURDAY",
        chrono::Weekday::Sun => "SUNDAY",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beaufort_scales() {
        assert_eq!(beaufort(0.0), 0);
        assert_eq!(beaufort(5.9), 1);
        assert_eq!(beaufort(12.0), 3);
        assert_eq!(beaufort(49.9), 6);
        assert_eq!(beaufort(118.0), 12);
    }

    #[test]
    fn compass_names_wrap() {
        assert_eq!(dir16(0.0), "N");
        assert_eq!(dir16(359.9), "N");
        assert_eq!(dir16(90.0), "E");
        assert_eq!(dir16(225.0), "SW");
        assert_eq!(dir16(-90.0), "W");
    }

    #[test]
    fn wind_arrows_show_destination() {
        assert_eq!(wind_arrow(0.0), '↓');
        assert_eq!(wind_arrow(90.0), '←');
        assert_eq!(wind_arrow(180.0), '↑');
        assert_eq!(wind_arrow(270.0), '→');
    }

    #[test]
    fn aqi_categories_follow_epa_breakpoints() {
        assert_eq!(AqiCategory::from_aqi(None), AqiCategory::Unknown);
        assert_eq!(AqiCategory::from_aqi(Some(50.0)), AqiCategory::Good);
        assert_eq!(AqiCategory::from_aqi(Some(51.0)), AqiCategory::Moderate);
        assert_eq!(AqiCategory::from_aqi(Some(150.0)), AqiCategory::Sensitive);
        assert_eq!(
            AqiCategory::from_aqi(Some(201.0)),
            AqiCategory::VeryUnhealthy
        );
        assert_eq!(AqiCategory::from_aqi(Some(500.0)), AqiCategory::Hazardous);
    }

    #[test]
    fn wmo_codes_map_to_conditions() {
        assert_eq!(Condition::from_code(0), Condition::Clear);
        assert_eq!(Condition::from_code(1), Condition::Clear);
        assert_eq!(Condition::from_code(2), Condition::Partly);
        assert_eq!(Condition::from_code(45), Condition::Fog);
        assert_eq!(Condition::from_code(65), Condition::Rain);
        assert_eq!(Condition::from_code(75), Condition::Snow);
        assert_eq!(Condition::from_code(95), Condition::Thunder);
        assert_eq!(Condition::from_code(1234), Condition::Unknown);
        assert!(Condition::from_code(61).is_wet());
        assert!(!Condition::from_code(0).is_wet());
    }

    #[test]
    fn temp_short_avoids_negative_zero() {
        assert_eq!(temp_short(-0.2, Units::Metric), "0°");
        assert_eq!(temp_short(0.0, Units::Metric), "0°");
        assert_eq!(temp_short(-3.4, Units::Metric), "-3°");
        assert_eq!(temp_short(-17.8, Units::Imperial), "0°");
        assert_eq!(temp_short(-20.0, Units::Imperial), "-4°");
    }

    #[test]
    fn unit_formatting_is_stable() {
        assert_eq!(temp(0.0, Units::Metric), "0.0°C");
        assert_eq!(temp(0.0, Units::Imperial), "32.0°F");
        assert_eq!(wind(10.0, Units::Metric), "10 km/h");
        assert!(visibility(10.0, Units::Imperial).ends_with("mi"));
        assert!(pressure(1013.0, Units::Metric).contains("hPa"));
    }

    #[test]
    fn city_labels_and_slugs() {
        let city = City::new("Beijing", "CN", 39.9, 116.4, "Asia/Shanghai");
        assert_eq!(city.label(), "Beijing, CN");
        assert_eq!(city.slug(), "beijing");
        assert!(city.coords().contains("39.90°N"));
        assert_eq!(city.tz(), chrono_tz::Asia::Shanghai);
    }
}
