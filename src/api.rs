use std::collections::HashMap;
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result, anyhow};
use chrono::{
    DateTime, Duration as ChronoDuration, NaiveDate, NaiveDateTime, TimeZone, Timelike, Utc,
};
use reqwest::blocking::Client;
use serde::Deserialize;
use serde_json::Value;

use crate::astro;
use crate::config;
use crate::model::{
    AirProvider, AirQuality, City, Condition, Current, DayPoint, HourPoint, ProviderId, WeatherData,
};

const FORECAST_URL: &str = "https://api.open-meteo.com/v1/forecast";
const AIR_URL: &str = "https://air-quality-api.open-meteo.com/v1/air-quality";
const GEO_URL: &str = "https://geocoding-api.open-meteo.com/v1/search";
const METNO_URL: &str = "https://api.met.no/weatherapi/locationforecast/2.0/compact";

fn client() -> Result<Client> {
    Client::builder()
        .timeout(Duration::from_secs(15))
        .user_agent("rustorm/0.1 (terminal weather station)")
        .build()
        .context("build http client")
}

pub fn fetch(city: &City, provider: ProviderId, air: AirProvider) -> Result<WeatherData> {
    match provider {
        ProviderId::Demo => Ok(demo(city)),
        ProviderId::OpenMeteo => fetch_open_meteo(city, air),
        ProviderId::MetNo => fetch_metno(city, air),
    }
}

// ---------------------------------------------------------------- Open-Meteo

#[derive(Debug, Deserialize)]
struct OmForecast {
    current: OmCurrent,
    hourly: OmHourly,
    daily: OmDaily,
}

#[derive(Debug, Deserialize)]
struct OmCurrent {
    temperature_2m: Option<f32>,
    relative_humidity_2m: Option<f32>,
    apparent_temperature: Option<f32>,
    precipitation: Option<f32>,
    weather_code: Option<u16>,
    cloud_cover: Option<f32>,
    pressure_msl: Option<f32>,
    wind_speed_10m: Option<f32>,
    wind_direction_10m: Option<f32>,
    wind_gusts_10m: Option<f32>,
    is_day: Option<i32>,
}

#[derive(Debug, Deserialize)]
struct OmHourly {
    time: Vec<String>,
    temperature_2m: Vec<Option<f32>>,
    apparent_temperature: Vec<Option<f32>>,
    precipitation_probability: Vec<Option<f32>>,
    precipitation: Vec<Option<f32>>,
    visibility: Vec<Option<f32>>,
    pressure_msl: Vec<Option<f32>>,
    weather_code: Vec<Option<u16>>,
    wind_speed_10m: Vec<Option<f32>>,
    wind_gusts_10m: Vec<Option<f32>>,
    wind_direction_10m: Vec<Option<f32>>,
    cloud_cover: Vec<Option<f32>>,
    uv_index: Vec<Option<f32>>,
    #[serde(default)]
    relative_humidity_2m: Vec<Option<f32>>,
}

#[derive(Debug, Deserialize)]
struct OmDaily {
    time: Vec<String>,
    weather_code: Vec<Option<u16>>,
    temperature_2m_max: Vec<Option<f32>>,
    temperature_2m_min: Vec<Option<f32>>,
    apparent_temperature_max: Vec<Option<f32>>,
    apparent_temperature_min: Vec<Option<f32>>,
    sunrise: Vec<Option<String>>,
    sunset: Vec<Option<String>>,
    uv_index_max: Vec<Option<f32>>,
    precipitation_sum: Vec<Option<f32>>,
    precipitation_probability_max: Vec<Option<f32>>,
    wind_speed_10m_max: Vec<Option<f32>>,
    wind_direction_10m_dominant: Vec<Option<f32>>,
}

#[derive(Debug, Deserialize)]
struct OmAir {
    current: Option<OmAirCurrent>,
    hourly: OmAirHourly,
}

#[derive(Debug, Deserialize)]
struct OmAirCurrent {
    us_aqi: Option<f32>,
    pm2_5: Option<f32>,
    pm10: Option<f32>,
}

#[derive(Debug, Deserialize)]
struct OmAirHourly {
    time: Vec<String>,
    us_aqi: Vec<Option<f32>>,
    pm2_5: Vec<Option<f32>>,
    pm10: Vec<Option<f32>>,
}

fn fetch_open_meteo(city: &City, air: AirProvider) -> Result<WeatherData> {
    let cl = client()?;
    let (forecast, air_data) = thread::scope(|scope| {
        let fc = {
            let cl = cl.clone();
            let city = city.clone();
            scope.spawn(move || fetch_om_forecast(&cl, &city))
        };
        let aq = {
            let cl = cl.clone();
            let city = city.clone();
            scope.spawn(move || match air {
                AirProvider::OpenMeteo => fetch_om_air(&cl, &city).map(Some),
                AirProvider::Off => Ok(None),
            })
        };
        (
            fc.join().expect("forecast thread"),
            aq.join().expect("air thread"),
        )
    });

    let mut data = forecast?;
    if let Some(aq) = air_data? {
        merge_air(&mut data, &aq);
    }
    Ok(data)
}

fn fetch_om_forecast(cl: &Client, city: &City) -> Result<WeatherData> {
    let current_fields = [
        "temperature_2m",
        "relative_humidity_2m",
        "apparent_temperature",
        "precipitation",
        "weather_code",
        "cloud_cover",
        "pressure_msl",
        "wind_speed_10m",
        "wind_direction_10m",
        "wind_gusts_10m",
        "is_day",
    ]
    .join(",");
    let hourly_fields = [
        "temperature_2m",
        "apparent_temperature",
        "precipitation_probability",
        "precipitation",
        "visibility",
        "pressure_msl",
        "weather_code",
        "wind_speed_10m",
        "wind_gusts_10m",
        "wind_direction_10m",
        "cloud_cover",
        "uv_index",
        "relative_humidity_2m",
    ]
    .join(",");
    let daily_fields = [
        "weather_code",
        "temperature_2m_max",
        "temperature_2m_min",
        "apparent_temperature_max",
        "apparent_temperature_min",
        "sunrise",
        "sunset",
        "uv_index_max",
        "precipitation_sum",
        "precipitation_probability_max",
        "wind_speed_10m_max",
        "wind_direction_10m_dominant",
    ]
    .join(",");

    let raw: OmForecast = cl
        .get(FORECAST_URL)
        .query(&[
            ("latitude", format!("{:.4}", city.latitude)),
            ("longitude", format!("{:.4}", city.longitude)),
            ("current", current_fields),
            ("hourly", hourly_fields),
            ("daily", daily_fields),
            ("timezone", "auto".to_string()),
            ("forecast_days", "7".to_string()),
        ])
        .send()
        .context("Open-Meteo forecast request")?
        .error_for_status()
        .context("Open-Meteo forecast status")?
        .json()
        .context("Open-Meteo forecast JSON")?;

    let mut hourly = Vec::with_capacity(raw.hourly.time.len());
    for i in 0..raw.hourly.time.len() {
        let Some(time) = parse_local(&raw.hourly.time[i], city) else {
            continue;
        };
        hourly.push(HourPoint {
            time,
            temp: f32_at(&raw.hourly.temperature_2m, i),
            feels: f32_at(&raw.hourly.apparent_temperature, i),
            precip_prob: f32_at(&raw.hourly.precipitation_probability, i),
            precip: f32_at(&raw.hourly.precipitation, i),
            wind_speed: f32_at(&raw.hourly.wind_speed_10m, i),
            wind_dir: f32_at(&raw.hourly.wind_direction_10m, i),
            gust: f32_at(&raw.hourly.wind_gusts_10m, i),
            code: u16_at(&raw.hourly.weather_code, i),
            aqi: None,
            // Open-Meteo reports visibility in metres; the rest of the app is
            // in kilometres.
            visibility: f32_at(&raw.hourly.visibility, i) / 1000.0,
            pressure: f32_at(&raw.hourly.pressure_msl, i),
            cloud: f32_at(&raw.hourly.cloud_cover, i),
            uv: f32_at(&raw.hourly.uv_index, i),
            humidity: f32_at(&raw.hourly.relative_humidity_2m, i),
        });
    }

    let now = city.local_now();
    // The most recent hourly row, not the nearest one. After :30 the nearest
    // row is the *next* hour's forecast, which would report tomorrow's values
    // as current conditions.
    let latest = latest_hour(&hourly, now.naive_local()).cloned();
    let mut current = Current {
        temp: raw.current.temperature_2m.unwrap_or(0.0),
        feels: raw.current.apparent_temperature.unwrap_or(0.0),
        humidity: raw.current.relative_humidity_2m.unwrap_or(0.0),
        precipitation: raw.current.precipitation.unwrap_or(0.0),
        code: raw.current.weather_code.unwrap_or(0),
        cloud: raw.current.cloud_cover.unwrap_or(0.0),
        pressure: raw.current.pressure_msl.unwrap_or(0.0),
        wind_speed: raw.current.wind_speed_10m.unwrap_or(0.0),
        wind_dir: raw.current.wind_direction_10m.unwrap_or(0.0),
        gust: raw.current.wind_gusts_10m.unwrap_or(0.0),
        is_day: raw.current.is_day.unwrap_or(1) == 1,
        visibility: 24.0,
        uv: 0.0,
    };
    if let Some(h) = latest {
        // The `current` block is the most recent observation, so keep it as the
        // primary source. Only fill in what it does not carry (visibility, UV)
        // from the completed hour.
        current.visibility = h.visibility;
        current.uv = h.uv;
    }

    let mut daily = Vec::with_capacity(raw.daily.time.len());
    for i in 0..raw.daily.time.len() {
        let Some(date) = parse_date(&raw.daily.time[i]) else {
            continue;
        };
        daily.push(DayPoint {
            date,
            code: u16_at(&raw.daily.weather_code, i),
            tmax: f32_at(&raw.daily.temperature_2m_max, i),
            tmin: f32_at(&raw.daily.temperature_2m_min, i),
            feels_max: f32_at(&raw.daily.apparent_temperature_max, i),
            feels_min: f32_at(&raw.daily.apparent_temperature_min, i),
            sunrise: raw
                .daily
                .sunrise
                .get(i)
                .and_then(|s| s.as_ref())
                .and_then(|s| clock(s)),
            sunset: raw
                .daily
                .sunset
                .get(i)
                .and_then(|s| s.as_ref())
                .and_then(|s| clock(s)),
            uv_max: f32_at(&raw.daily.uv_index_max, i),
            precip_sum: f32_at(&raw.daily.precipitation_sum, i),
            precip_prob: f32_at(&raw.daily.precipitation_probability_max, i),
            wind_max: f32_at(&raw.daily.wind_speed_10m_max, i),
            wind_dir: f32_at(&raw.daily.wind_direction_10m_dominant, i),
            aqi_max: None,
        });
    }

    Ok(WeatherData {
        city: city.clone(),
        provider: ProviderId::OpenMeteo,
        fetched_at: Utc::now(),
        current,
        hourly,
        daily,
        air: None,
    })
}

fn fetch_om_air(cl: &Client, city: &City) -> Result<OmAir> {
    cl.get(AIR_URL)
        .query(&[
            ("latitude", format!("{:.4}", city.latitude)),
            ("longitude", format!("{:.4}", city.longitude)),
            ("current", "us_aqi,pm2_5,pm10".to_string()),
            ("hourly", "us_aqi,pm2_5,pm10".to_string()),
            ("timezone", "auto".to_string()),
            ("forecast_days", "7".to_string()),
        ])
        .send()
        .context("Open-Meteo air request")?
        .error_for_status()
        .context("Open-Meteo air status")?
        .json()
        .context("Open-Meteo air JSON")
}

fn merge_air(data: &mut WeatherData, air: &OmAir) {
    // Key by the *wall-clock hour in the city* rather than a formatted UTC
    // string. Open-Meteo returns local ISO stamps but no offset, and the two
    // endpoints can differ by a minute; matching on (date, hour) prevents
    // silently dropping AQI points when the labels do not line up exactly.
    let mut by_hour: HashMap<(NaiveDate, u32), (f32, f32, f32)> = HashMap::new();
    for i in 0..air.hourly.time.len() {
        let Some(stamp) = NaiveDateTime::parse_from_str(&air.hourly.time[i], "%Y-%m-%dT%H:%M").ok()
        else {
            continue;
        };
        let aqi = air.hourly.us_aqi.get(i).and_then(|v| *v);
        if let Some(aqi) = aqi {
            let pm25 = air.hourly.pm2_5.get(i).and_then(|v| *v).unwrap_or(0.0);
            let pm10 = air.hourly.pm10.get(i).and_then(|v| *v).unwrap_or(0.0);
            by_hour.insert((stamp.date(), stamp.hour()), (aqi, pm25, pm10));
        }
    }
    for h in &mut data.hourly {
        if let Some((aqi, _, _)) = by_hour.get(&(h.time.date_naive(), h.time.hour())) {
            h.aqi = Some(*aqi);
        }
    }

    // Anchor the headline AQI to the hourly row closest to local "now", so the
    // NOW page, the DETAILS page, and the AIR chart all agree on one hour.
    let now = data.city.local_now();
    let anchor = data
        .hourly
        .iter()
        .filter(|h| h.aqi.is_some())
        .min_by_key(|h| {
            (h.time.naive_local() - now.naive_local())
                .num_minutes()
                .unsigned_abs()
        });

    let quality = match (air.current.as_ref(), anchor) {
        (Some(c), _) if c.us_aqi.is_some() => Some(AirQuality {
            us_aqi: c.us_aqi.unwrap_or(0.0),
            pm25: c.pm2_5.unwrap_or(0.0),
            pm10: c.pm10.unwrap_or(0.0),
        }),
        (_, Some(h)) => {
            let (aqi, pm25, pm10) = by_hour
                .get(&(h.time.date_naive(), h.time.hour()))
                .copied()
                .unwrap_or((0.0, 0.0, 0.0));
            Some(AirQuality {
                us_aqi: aqi,
                pm25,
                pm10,
            })
        }
        // A successful but empty response must not read as clean air.
        _ => None,
    };
    data.air = quality;

    // Per-day peak AQI is what the forecast strip and the AIR stage read.
    for day in &mut data.daily {
        let mut peak: Option<f32> = None;
        for h in &data.hourly {
            if h.time.date_naive() == day.date
                && let Some(v) = h.aqi
            {
                peak = Some(peak.map_or(v, |p| p.max(v)));
            }
        }
        day.aqi_max = peak;
    }
}

// ---------------------------------------------------------------- MET Norway

fn fetch_metno(city: &City, air: AirProvider) -> Result<WeatherData> {
    let cl = client()?;
    let (met, air_data) = thread::scope(|scope| {
        let m = {
            let cl = cl.clone();
            let city = city.clone();
            scope.spawn(move || fetch_metno_raw(&cl, &city))
        };
        let a = {
            let cl = cl.clone();
            let city = city.clone();
            scope.spawn(move || match air {
                AirProvider::OpenMeteo => fetch_om_air(&cl, &city).map(Some),
                AirProvider::Off => Ok(None),
            })
        };
        (
            m.join().expect("met.no thread"),
            a.join().expect("air thread"),
        )
    });

    let mut data = met?;
    if let Some(air) = air_data? {
        merge_air(&mut data, &air);
    }
    Ok(data)
}

fn fetch_metno_raw(cl: &Client, city: &City) -> Result<WeatherData> {
    let value: Value = cl
        .get(METNO_URL)
        .query(&[
            ("lat", format!("{:.4}", city.latitude)),
            ("lon", format!("{:.4}", city.longitude)),
        ])
        .send()
        .context("MET Norway request")?
        .error_for_status()
        .context("MET Norway status")?
        .json()
        .context("MET Norway JSON")?;

    let series = value["properties"]["timeseries"]
        .as_array()
        .ok_or_else(|| anyhow!("MET Norway: missing timeseries"))?;

    let mut hourly = Vec::new();
    for entry in series {
        let Some(t) = entry["time"].as_str() else {
            continue;
        };
        let naive = NaiveDateTime::parse_from_str(t, "%Y-%m-%dT%H:%M:%SZ").ok();
        let Some(naive) = naive else { continue };
        let time = Utc
            .from_utc_datetime(&naive)
            .with_timezone(&city.tz())
            .fixed_offset();
        let details = &entry["data"]["instant"]["details"];

        let temp = details["air_temperature"].as_f64().unwrap_or(0.0) as f32;
        let humidity = details["relative_humidity"].as_f64().unwrap_or(0.0) as f32;
        let wind_ms = details["wind_speed"].as_f64().unwrap_or(0.0) as f32;
        let wind = wind_ms * 3.6;
        let gust = details["wind_speed_of_gust"]
            .as_f64()
            .map(|v| v as f32 * 3.6)
            .unwrap_or(wind * 1.6);
        let dir = details["wind_from_direction"].as_f64().unwrap_or(0.0) as f32;
        let pressure = details["air_pressure_at_sea_level"]
            .as_f64()
            .unwrap_or(1013.0) as f32;
        let cloud = details["cloud_area_fraction"].as_f64().unwrap_or(0.0) as f32;
        let symbol = entry["data"]["next_1_hours"]["summary"]["symbol_code"]
            .as_str()
            .or_else(|| entry["data"]["next_6_hours"]["summary"]["symbol_code"].as_str())
            .unwrap_or("cloudy");
        let code = symbol_to_code(symbol);
        let precip = entry["data"]["next_1_hours"]["details"]["precipitation_amount"]
            .as_f64()
            .map(|v| v as f32)
            .or_else(|| {
                entry["data"]["next_6_hours"]["details"]["precipitation_amount"]
                    .as_f64()
                    .map(|v| v as f32 / 6.0)
            })
            .unwrap_or(0.0);
        let visibility = estimate_visibility(code, humidity);

        hourly.push(HourPoint {
            time,
            temp,
            feels: feels_like(temp, humidity, wind),
            precip_prob: if precip > 0.2 {
                80.0
            } else if precip > 0.0 {
                45.0
            } else {
                8.0
            },
            precip,
            wind_speed: wind,
            wind_dir: dir,
            gust,
            code,
            aqi: None,
            visibility,
            pressure,
            cloud,
            uv: 0.0,
            humidity,
        });
    }

    let first = hourly.first().cloned().unwrap_or_default();
    // MET Norway timestamps are UTC; the local hour and the solar elevation
    // are what decide whether the night icon is correct.
    let now = city.local_now();
    let local_hour = now.hour() as f64 + now.minute() as f64 / 60.0;
    let is_day = astro::solar_elevation(now.date_naive(), city, local_hour) > 0.0;
    let current = Current {
        temp: first.temp,
        feels: first.feels,
        humidity: first.humidity,
        precipitation: first.precip,
        code: first.code,
        cloud: first.cloud,
        pressure: first.pressure,
        wind_speed: first.wind_speed,
        wind_dir: first.wind_dir,
        gust: first.gust,
        is_day,
        visibility: first.visibility,
        uv: 0.0,
    };

    let today = city.local_now().date_naive();
    let mut daily = Vec::new();
    for offset in 0..7 {
        let date = today + ChronoDuration::days(offset);
        let day_hours: Vec<&HourPoint> = hourly
            .iter()
            .filter(|h| h.time.date_naive() == date)
            .collect();
        let sun = astro::sun_times(date, city);
        if day_hours.is_empty() {
            daily.push(DayPoint {
                date,
                sunrise: sun.sunrise,
                sunset: sun.sunset,
                ..Default::default()
            });
            continue;
        }
        let tmax = day_hours.iter().map(|h| h.temp).fold(f32::MIN, f32::max);
        let tmin = day_hours.iter().map(|h| h.temp).fold(f32::MAX, f32::min);
        let feels_max = day_hours.iter().map(|h| h.feels).fold(f32::MIN, f32::max);
        let feels_min = day_hours.iter().map(|h| h.feels).fold(f32::MAX, f32::min);
        let wind_max = day_hours
            .iter()
            .map(|h| h.wind_speed)
            .fold(0.0_f32, f32::max);
        let precip_sum = day_hours.iter().map(|h| h.precip).sum();
        let precip_prob = day_hours
            .iter()
            .map(|h| h.precip_prob)
            .fold(0.0_f32, f32::max);
        let noon = day_hours
            .iter()
            .min_by_key(|h| h.time.hour().abs_diff(12))
            .unwrap();
        daily.push(DayPoint {
            date,
            code: noon.code,
            tmax,
            tmin,
            feels_max,
            feels_min,
            sunrise: sun.sunrise,
            sunset: sun.sunset,
            uv_max: 0.0,
            precip_sum,
            precip_prob,
            wind_max,
            wind_dir: noon.wind_dir,
            aqi_max: None,
        });
    }

    Ok(WeatherData {
        city: city.clone(),
        provider: ProviderId::MetNo,
        fetched_at: Utc::now(),
        current,
        hourly,
        daily,
        air: None,
    })
}

fn symbol_to_code(sym: &str) -> u16 {
    let s = sym.to_ascii_lowercase();
    if s.contains("thunder") {
        95
    } else if s.contains("sleet") || s.contains("freezing") {
        66
    } else if s.contains("snowshowers") {
        85
    } else if s.contains("snow") {
        73
    } else if s.contains("heavyrain") {
        65
    } else if s.contains("rainshowers") {
        81
    } else if s.contains("lightrain") {
        61
    } else if s.contains("rain") {
        63
    } else if s.contains("drizzle") {
        51
    } else if s.contains("fog") {
        45
    } else if s.contains("cloudy") && !s.contains("partly") && !s.contains("fair") {
        3
    } else if s.contains("partly") {
        2
    } else if s.contains("fair") {
        1
    } else if s.contains("clear") {
        0
    } else {
        3
    }
}

fn estimate_visibility(code: u16, humidity: f32) -> f32 {
    match Condition::from_code(code) {
        Condition::Fog => 0.4,
        Condition::Thunder => 6.0,
        Condition::Rain | Condition::Showers => 10.0,
        Condition::Snow => 5.0,
        Condition::Drizzle | Condition::FreezingRain => 8.0,
        _ if humidity > 90.0 => 12.0,
        _ => 28.0,
    }
}

fn feels_like(temp: f32, humidity: f32, wind: f32) -> f32 {
    // Lightweight apparent-temperature approximation, good enough for display.
    let wind_chill =
        13.12 + 0.6215 * temp - 11.37 * wind.powf(0.16) + 0.3965 * temp * wind.powf(0.16);
    let humid_effect = (humidity - 50.0) * 0.035;
    if temp <= 10.0 {
        wind_chill
    } else {
        temp + humid_effect
    }
}

// ---------------------------------------------------------------- Demo

pub fn demo(city: &City) -> WeatherData {
    let now = city.local_now();
    let today = now.date_naive();
    let codes = [2, 3, 61, 95, 71, 45, 0];
    let bias = ((city.latitude - 30.0) * -0.25 + (city.longitude - 110.0) * 0.06) as f32;
    let tmaxs = [16.0, 12.0, 17.0, 11.0, 6.0, 11.0, 13.0].map(|v| v + bias);
    let tmins = [5.0, 5.0, 5.0, 4.0, 1.0, 2.0, 3.0].map(|v| v + bias);
    let aqis = [48.0, 55.0, 38.0, 31.0, 28.0, 35.0, 30.0];
    let dirs = [90.0, 180.0, 225.0, 270.0, 315.0, 90.0, 45.0];

    let mut hourly = Vec::with_capacity(7 * 24);
    for d in 0..7usize {
        let date = today + ChronoDuration::days(d as i64);
        for h in 0..24u32 {
            let Some(naive) = date.and_hms_opt(h, 0, 0) else {
                continue;
            };
            let time = city.local_datetime(naive);
            let phase = ((h as f32 - 5.0) / 24.0) * std::f32::consts::TAU;
            let mean = (tmaxs[d] + tmins[d]) / 2.0;
            let amp = (tmaxs[d] - tmins[d]) / 2.0;
            let temp = mean + amp * phase.sin() + bias;
            let code = if !(7..=18).contains(&h) {
                match codes[d] {
                    2 => 1,
                    _ => codes[d],
                }
            } else {
                codes[d]
            };
            let wet = Condition::from_code(code).is_wet();
            let wind = 6.0 + ((d as u32 * 7 + h) % 18) as f32;
            let aqi = aqis[d] + ((h as f32 - 12.0) * 0.8).abs();
            hourly.push(HourPoint {
                time,
                temp,
                feels: feels_like(temp, 58.0, wind),
                precip_prob: if wet { 70.0 + (h % 20) as f32 } else { 8.0 },
                precip: if wet { 0.8 + (h % 5) as f32 * 0.3 } else { 0.0 },
                wind_speed: wind + d as f32 * 2.0,
                wind_dir: dirs[d],
                gust: wind + 9.0,
                code,
                aqi: Some(aqi),
                visibility: estimate_visibility(code, 58.0),
                pressure: 1019.0 + d as f32 - (h as f32 / 24.0),
                cloud: if wet { 92.0 } else { 24.0 + (d * 8) as f32 },
                uv: if (7..18).contains(&h) {
                    ((h as f32 - 7.0) / 11.0 * 5.0).clamp(0.0, 5.0)
                } else {
                    0.0
                },
                humidity: 58.0 + ((h as f32 - 12.0) * 0.6),
            });
        }
    }

    let current_hour = now.hour();
    let current = {
        let h = hourly
            .iter()
            .find(|h| h.time.date_naive() == today && h.time.hour() == current_hour)
            .cloned()
            .unwrap_or_default();
        Current {
            temp: h.temp,
            feels: h.feels,
            humidity: 58.0,
            precipitation: h.precip,
            code: h.code,
            cloud: h.cloud,
            pressure: h.pressure,
            wind_speed: h.wind_speed,
            wind_dir: h.wind_dir,
            gust: h.gust,
            is_day: (7..18).contains(&current_hour),
            visibility: h.visibility,
            uv: h.uv,
        }
    };

    let mut daily = Vec::new();
    for d in 0..7usize {
        let date = today + ChronoDuration::days(d as i64);
        let sun = astro::sun_times(date, city);
        let peak = hourly
            .iter()
            .filter(|h| h.time.date_naive() == date)
            .filter_map(|h| h.aqi)
            .fold(None, |acc: Option<f32>, v| {
                Some(acc.map_or(v, |a| a.max(v)))
            });
        daily.push(DayPoint {
            date,
            code: codes[d],
            tmax: tmaxs[d],
            tmin: tmins[d],
            feels_max: tmaxs[d] - 1.0,
            feels_min: tmins[d] - 2.0,
            sunrise: sun.sunrise,
            sunset: sun.sunset,
            uv_max: 4.0,
            precip_sum: if Condition::from_code(codes[d]).is_wet() {
                8.0
            } else {
                0.0
            },
            precip_prob: if Condition::from_code(codes[d]).is_wet() {
                75.0
            } else {
                10.0
            },
            wind_max: 14.0 + d as f32 * 3.0,
            wind_dir: dirs[d],
            aqi_max: peak,
        });
    }

    let current_aqi = hourly
        .iter()
        .find(|h| h.time.date_naive() == today && h.time.hour() == current_hour)
        .and_then(|h| h.aqi)
        .unwrap_or(aqis[0]);
    let air = Some(AirQuality {
        us_aqi: current_aqi,
        pm25: 14.0,
        pm10: 21.0,
    });

    WeatherData {
        city: city.clone(),
        provider: ProviderId::Demo,
        fetched_at: Utc::now(),
        current,
        hourly,
        daily,
        air,
    }
}

// ---------------------------------------------------------------- geocoding

#[derive(Debug, Deserialize)]
struct GeoResponse {
    results: Option<Vec<GeoResult>>,
}

#[derive(Debug, Deserialize)]
struct GeoResult {
    name: String,
    #[serde(default)]
    country_code: String,
    latitude: f64,
    longitude: f64,
    #[serde(default)]
    timezone: Option<String>,
    #[serde(default)]
    admin1: Option<String>,
}

pub fn geocode(query: &str) -> Result<Vec<City>> {
    let cl = client()?;
    let response: GeoResponse = cl
        .get(GEO_URL)
        .query(&[
            ("name", query.to_string()),
            ("count", "5".to_string()),
            ("language", "en".to_string()),
            ("format", "json".to_string()),
        ])
        .send()
        .context("geocoding request")?
        .error_for_status()
        .context("geocoding status")?
        .json()
        .context("geocoding JSON")?;

    let mut cities = Vec::new();
    for item in response.results.unwrap_or_default() {
        let mut city = City::new(
            &item.name,
            &item.country_code,
            item.latitude,
            item.longitude,
            item.timezone.as_deref().unwrap_or("UTC"),
        );
        city.admin = item.admin1.unwrap_or_default();
        cities.push(city);
    }
    Ok(cities)
}

pub fn geolocate() -> Result<City> {
    let cl = client()?;
    let value: Value = cl
        .get("https://ipwho.is/")
        .send()
        .context("geolocation request")?
        .error_for_status()
        .context("geolocation status")?
        .json()
        .context("geolocation JSON")?;

    if value["success"].as_bool() == Some(false) {
        return Err(anyhow!("geolocation unavailable"));
    }
    let city_name = value["city"].as_str().unwrap_or("My Location");
    let country = value["country_code"].as_str().unwrap_or("");
    let lat = value["latitude"]
        .as_f64()
        .ok_or_else(|| anyhow!("geolocation: missing latitude"))?;
    let lon = value["longitude"]
        .as_f64()
        .ok_or_else(|| anyhow!("geolocation: missing longitude"))?;
    let tz = value["timezone"]["id"].as_str().unwrap_or("UTC");
    let mut city = City::new(city_name, country, lat, lon, tz);
    city.admin = "MY LOCATION".to_string();
    Ok(city)
}

// ---------------------------------------------------------------- merging

pub fn refresh_all(
    config: &crate::config::Config,
    tx: std::sync::mpsc::Sender<crate::app::BgMsg>,
    epoch: u64,
) {
    for (idx, city) in config.cities.iter().enumerate() {
        let tx = tx.clone();
        let city = city.clone();
        let provider = config.provider;
        let air = config.air_provider;
        std::thread::spawn(move || {
            let result = fetch(&city, provider, air).map_err(|e| format!("{e:#}"));
            let _ = tx.send(crate::app::BgMsg::CityData { epoch, idx, result });
        });
    }
}

pub fn save_cache_async(data: WeatherData) {
    std::thread::spawn(move || {
        let _ = config::save_cache(&data);
    });
}

// ---------------------------------------------------------------- helpers

fn parse_local(s: &str, city: &City) -> Option<DateTime<chrono::FixedOffset>> {
    let naive = NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M").ok()?;
    Some(city.local_datetime(naive))
}

fn parse_date(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()
}

fn clock(s: &str) -> Option<String> {
    let naive = NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M").ok()?;
    Some(naive.format("%H:%M").to_string())
}

/// The newest row at or before `naive`, falling back to the first row. Using
/// this instead of "nearest" keeps a :45 timestamp from reading the next
/// hour's forecast as if it were an observation.
fn latest_hour(hourly: &[HourPoint], naive: NaiveDateTime) -> Option<&HourPoint> {
    hourly
        .iter()
        .filter(|h| h.time.naive_local() <= naive)
        .max_by_key(|h| h.time.naive_local())
        .or_else(|| hourly.first())
}

fn f32_at(v: &[Option<f32>], i: usize) -> f32 {
    v.get(i).and_then(|x| *x).unwrap_or(0.0)
}

fn u16_at(v: &[Option<u16>], i: usize) -> u16 {
    v.get(i).and_then(|x| *x).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_is_complete_for_seven_days() {
        let city = City::new("Beijing", "CN", 39.9042, 116.4074, "Asia/Shanghai");
        let data = demo(&city);
        assert_eq!(data.provider, ProviderId::Demo);
        assert_eq!(data.daily.len(), 7);
        assert_eq!(data.hourly.len(), 7 * 24);
        assert!(data.air.is_some());
        assert!(data.daily.iter().all(|d| d.aqi_max.is_some()));
        assert!(data.hourly.iter().all(|h| h.temp.is_finite()));
    }

    #[test]
    fn latest_hour_never_looks_ahead() {
        let city = City::new("Beijing", "CN", 39.9042, 116.4074, "Asia/Shanghai");
        let mut data = demo(&city);
        data.hourly.truncate(48);
        // 23:45 sits closer to the next midnight row than to 23:00, but current
        // conditions must never come from the future.
        let now = data.hourly[23].time.naive_local() + chrono::Duration::minutes(45);
        let picked = latest_hour(&data.hourly, now).unwrap();
        assert_eq!(
            picked.time.naive_local(),
            data.hourly[23].time.naive_local()
        );

        // Before the first row, fall back to it rather than returning nothing.
        let early = data.hourly[0].time.naive_local() - chrono::Duration::hours(2);
        assert_eq!(
            latest_hour(&data.hourly, early).unwrap().time.naive_local(),
            data.hourly[0].time.naive_local()
        );
    }

    #[test]
    fn metno_symbols_map_to_wmo() {
        assert_eq!(symbol_to_code("clearsky_day"), 0);
        assert_eq!(symbol_to_code("partlycloudy_night"), 2);
        assert_eq!(symbol_to_code("cloudy"), 3);
        assert_eq!(symbol_to_code("lightrain"), 61);
        assert_eq!(symbol_to_code("heavyrain"), 65);
        assert_eq!(symbol_to_code("snow"), 73);
        assert_eq!(symbol_to_code("thunderstorm"), 95);
    }

    #[test]
    fn apparent_temperature_is_finite() {
        for (t, rh, wind) in [(-10.0, 40.0, 20.0), (0.0, 80.0, 5.0), (30.0, 70.0, 2.0)] {
            assert!(feels_like(t, rh, wind).is_finite());
        }
    }
}
