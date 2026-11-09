use chrono::{DateTime, Datelike, Duration, FixedOffset, NaiveDate, TimeZone, Utc};
use std::f64::consts::PI;

use crate::model::City;

pub const SYNODIC_MONTH: f64 = 29.530_588_853;

#[derive(Clone, Copy, Debug)]
pub struct MoonInfo {
    pub fraction: f64,
    pub illumination: f64,
    pub age_days: f64,
    pub waxing: bool,
}

pub fn moon_info(now: chrono::DateTime<Utc>) -> MoonInfo {
    let reference = Utc.with_ymd_and_hms(2000, 1, 6, 18, 14, 0).unwrap();
    let days = (now - reference).num_seconds() as f64 / 86_400.0;
    let mut age = days.rem_euclid(SYNODIC_MONTH);
    if age < 0.0 {
        age += SYNODIC_MONTH;
    }
    let fraction = age / SYNODIC_MONTH;
    let illumination = (1.0 - (2.0 * PI * fraction).cos()) / 2.0;
    MoonInfo {
        fraction,
        illumination,
        age_days: age,
        waxing: fraction < 0.5,
    }
}

/// Days until the next full moon.
pub fn next_full_days(info: &MoonInfo) -> f64 {
    let f = info.fraction.rem_euclid(1.0);
    let target = if f < 0.5 { 0.5 } else { 1.5 };
    (target - f) * SYNODIC_MONTH
}

/// A geocentric lunar position. The distance comes from the two-body lunar
/// orbit; the sun's main perturbations are applied to longitude and latitude,
/// which is accurate enough for a terminal display and for rise/set crossings.
#[derive(Clone, Copy, Debug, Default)]
pub struct MoonPosition {
    pub distance_km: f64,
    pub altitude_deg: f64,
}

fn julian_day(at: DateTime<Utc>) -> f64 {
    at.timestamp() as f64 / 86_400.0 + 2_440_587.5
}

/// Low-precision lunar ephemeris from Schlyter's orbital elements.
/// Returns right ascension, declination in degrees, and distance in km.
fn moon_equatorial(at: DateTime<Utc>) -> (f64, f64, f64) {
    let jd = julian_day(at);
    let d = jd - 2_451_543.5;
    let n = (125.1228 - 0.052_953_808_3 * d).to_radians();
    let i = 5.1454_f64.to_radians();
    let w = (318.0634 + 0.164_357_322_3 * d).to_radians();
    let a = 60.2666_f64;
    let e = 0.054_900_f64;
    let m = (115.3654 + 13.064_992_950_9 * d).to_radians();

    // Kepler's equation, solved by Newton iteration.
    let mut eccentric = m;
    for _ in 0..6 {
        eccentric -= (eccentric - e * eccentric.sin() - m) / (1.0 - e * eccentric.cos());
    }
    let xv = a * (eccentric.cos() - e);
    let yv = a * (1.0 - e * e).sqrt() * eccentric.sin();
    let v = yv.atan2(xv);
    let r = (xv * xv + yv * yv).sqrt();
    let vw = v + w;
    let xh = r * (n.cos() * vw.cos() - n.sin() * vw.sin() * i.cos());
    let yh = r * (n.sin() * vw.cos() + n.cos() * vw.sin() * i.cos());
    let zh = r * vw.sin() * i.sin();

    let mut lon = yh.atan2(xh).to_degrees();
    let mut lat = (zh / r).asin().to_degrees();

    // Main solar perturbations. Without these the moon can be a degree off,
    // which is visible as a tens-of-minutes error in rise/set times.
    let ms = (356.0470 + 0.985_600_258_5 * d).rem_euclid(360.0);
    let ws = 282.9404 + 4.709_35e-5 * d;
    let ls = (ms + ws).rem_euclid(360.0);
    let lm = (m.to_degrees() + w.to_degrees() + n.to_degrees()).rem_euclid(360.0);
    let dd = (lm - ls).to_radians();
    let f = (lm - n.to_degrees()).to_radians();
    let msr = ms.to_radians();
    let mr = m;
    let star = |x: f64| x.sin();

    lon += -1.274 * star(mr - 2.0 * dd) + 0.658 * star(2.0 * dd)
        - 0.186 * star(msr)
        - 0.059 * star(2.0 * mr - 2.0 * dd)
        - 0.057 * star(mr - 2.0 * dd + msr)
        + 0.053 * star(mr + 2.0 * dd)
        + 0.046 * star(2.0 * dd - msr)
        + 0.041 * star(mr - msr)
        - 0.035 * star(dd)
        - 0.031 * star(mr + msr)
        - 0.015 * star(2.0 * f - 2.0 * dd)
        + 0.011 * star(mr - 4.0 * dd);
    lat += -0.173 * star(f - 2.0 * dd)
        - 0.055 * star(mr - f - 2.0 * dd)
        - 0.046 * star(mr + f - 2.0 * dd)
        + 0.033 * star(f + 2.0 * dd)
        + 0.017 * star(2.0 * mr + f);

    let obl = (23.4393 - 3.563e-7 * d).to_radians();
    let lonr = lon.to_radians();
    let latr = lat.to_radians();
    let xe = r * lonr.cos() * latr.cos();
    let ye = r * lonr.sin() * latr.cos();
    let ze = r * latr.sin();
    let xq = xe;
    let yq = ye * obl.cos() - ze * obl.sin();
    let zq = ye * obl.sin() + ze * obl.cos();
    let ra = yq.atan2(xq).to_degrees().rem_euclid(360.0);
    let dec = (zq / r).asin().to_degrees();
    (ra, dec, r * 6378.14)
}

/// Moon position for a city: geocentric altitude and distance. Altitude is
/// what the rise/set search uses, so it is kept separate from the phase model.
pub fn moon_position(at: DateTime<Utc>, city: &City) -> MoonPosition {
    let (ra, dec, distance_km) = moon_equatorial(at);
    let jd = julian_day(at);
    let gmst = (280.460_618_37 + 360.985_647_366_29 * (jd - 2_451_545.0)).rem_euclid(360.0);
    let lst = (gmst + city.longitude).rem_euclid(360.0);
    let hour_angle = (lst - ra).to_radians();
    let lat = city.latitude.to_radians();
    let dec = dec.to_radians();
    let altitude = (lat.sin() * dec.sin() + lat.cos() * dec.cos() * hour_angle.cos())
        .clamp(-1.0, 1.0)
        .asin()
        .to_degrees();
    MoonPosition {
        distance_km,
        altitude_deg: altitude,
    }
}

/// Local moonrise and moonset for one calendar day. Crossings are found in
/// ten-minute steps and linearly interpolated to the nearest minute.
pub fn moon_rise_set(date: NaiveDate, city: &City) -> (Option<String>, Option<String>) {
    let Some(midnight) = date.and_hms_opt(0, 0, 0) else {
        return (None, None);
    };
    let horizon = 0.125_f64;
    let mut previous: Option<(f64, f64)> = None;
    let mut rise = None;
    let mut set = None;
    for step in 0..=144 {
        let minute = (step * 10) as f64;
        let local_naive = midnight + Duration::minutes(minute as i64);
        let local = city.local_datetime(local_naive);
        let at = local.with_timezone(&Utc);
        let altitude = moon_position(at, city).altitude_deg;
        if let Some((prev_minute, prev_alt)) = previous {
            let crossing = || {
                if (altitude - prev_alt).abs() < 1e-9 {
                    minute
                } else {
                    prev_minute
                        + (horizon - prev_alt) / (altitude - prev_alt) * (minute - prev_minute)
                }
            };
            if prev_alt < horizon && altitude >= horizon && rise.is_none() {
                rise = Some(format_minutes(crossing()));
            }
            if prev_alt >= horizon && altitude < horizon && set.is_none() {
                set = Some(format_minutes(crossing()));
            }
        }
        previous = Some((minute, altitude));
    }
    (rise, set)
}

/// Local clock time of the next full moon after the given date.
pub fn next_full_at(date: NaiveDate, city: &City) -> Option<DateTime<FixedOffset>> {
    let noon = city.local_datetime(date.and_hms_opt(12, 0, 0)?);
    let info = moon_info(noon.with_timezone(&Utc));
    let days = next_full_days(&info);
    Some(noon + Duration::seconds((days * 86_400.0).round() as i64))
}

/// Moon distance at local noon on the selected date.
pub fn moon_distance_km(date: NaiveDate, city: &City) -> f64 {
    let Some(naive) = date.and_hms_opt(12, 0, 0) else {
        return 0.0;
    };
    let at = city.local_datetime(naive).with_timezone(&Utc);
    moon_position(at, city).distance_km
}

pub fn moon_name_key(fraction: f64) -> &'static str {
    let f = fraction.rem_euclid(1.0);
    if !(0.03..0.97).contains(&f) {
        "NEW MOON"
    } else if f < 0.22 {
        "WAXING CRESCENT"
    } else if f < 0.28 {
        "FIRST QUARTER"
    } else if f < 0.47 {
        "WAXING GIBBOUS"
    } else if f < 0.53 {
        "FULL MOON"
    } else if f < 0.72 {
        "WANING GIBBOUS"
    } else if f < 0.78 {
        "LAST QUARTER"
    } else {
        "WANING CRESCENT"
    }
}

#[derive(Clone, Debug, Default)]
pub struct SunTimes {
    pub sunrise: Option<String>,
    pub sunset: Option<String>,
    pub day_minutes: u32,
    pub polar_day: bool,
    pub polar_night: bool,
}

/// Solar declination and equation of time for one day.
#[derive(Clone, Copy, Debug)]
pub struct SolarParams {
    /// Declination, radians.
    pub decl: f64,
    /// Equation of time, minutes.
    pub eqtime: f64,
}

/// NOAA's low-precision solar model. Accurate to a fraction of a degree,
/// which is far more than a terminal chart can show.
pub fn solar_params(date: NaiveDate) -> SolarParams {
    let n = date.ordinal() as f64;
    let gamma = 2.0 * PI / 365.0 * (n - 1.0);
    let eqtime = 229.18
        * (0.000_075 + 0.001_868 * gamma.cos()
            - 0.032_077 * gamma.sin()
            - 0.014_615 * (2.0 * gamma).cos()
            - 0.040_849 * (2.0 * gamma).sin());
    let decl = 0.006_918 - 0.399_912 * gamma.cos() + 0.070_257 * gamma.sin()
        - 0.006_758 * (2.0 * gamma).cos()
        + 0.000_907 * (2.0 * gamma).sin()
        - 0.002_697 * (3.0 * gamma).cos()
        + 0.001_480 * (3.0 * gamma).sin();
    SolarParams { decl, eqtime }
}

/// Solar elevation above the horizon, in degrees, at a local clock hour.
/// Negative values are below the horizon, so the daily trace is a sine arc
/// crossing zero at sunrise and sunset.
pub fn solar_elevation(date: NaiveDate, city: &City, hour: f64) -> f64 {
    let p = solar_params(date);
    let offset_minutes = city.offset_for(date).local_minus_utc() as f64 / 60.0;
    let true_solar_minutes = hour * 60.0 + p.eqtime + 4.0 * city.longitude - offset_minutes;
    let hour_angle = (true_solar_minutes / 4.0 - 180.0).to_radians();
    let lat = city.latitude.to_radians();
    let sin_elevation = lat.sin() * p.decl.sin() + lat.cos() * p.decl.cos() * hour_angle.cos();
    sin_elevation.clamp(-1.0, 1.0).asin().to_degrees()
}

/// Local clock time of solar noon, in minutes after midnight.
pub fn solar_noon(date: NaiveDate, city: &City) -> f64 {
    let p = solar_params(date);
    let offset_minutes = city.offset_for(date).local_minus_utc() as f64 / 60.0;
    normalize_minutes(720.0 - 4.0 * city.longitude - p.eqtime + offset_minutes)
}

pub fn sun_times(date: NaiveDate, city: &City) -> SunTimes {
    let offset_minutes = city.offset_for(date).local_minus_utc() / 60;
    let lat = city.latitude.to_radians();
    let lon = city.longitude;
    let SolarParams { decl, eqtime } = solar_params(date);

    let zenith = 90.833_f64.to_radians();
    let cos_ha = (zenith.cos() / (lat.cos() * decl.cos())) - lat.tan() * decl.tan();

    if cos_ha > 1.0 {
        return SunTimes {
            day_minutes: 0,
            polar_night: true,
            ..Default::default()
        };
    }
    if cos_ha < -1.0 {
        return SunTimes {
            day_minutes: 24 * 60,
            polar_day: true,
            ..Default::default()
        };
    }

    let ha = cos_ha.acos().to_degrees();
    let sunrise_utc = 720.0 - 4.0 * (lon + ha) - eqtime;
    let sunset_utc = 720.0 - 4.0 * (lon - ha) - eqtime;

    let sunrise_local = normalize_minutes(sunrise_utc + offset_minutes as f64);
    let sunset_local = normalize_minutes(sunset_utc + offset_minutes as f64);
    let day_minutes = ((sunset_local - sunrise_local).rem_euclid(1440.0)) as u32;

    SunTimes {
        sunrise: Some(format_minutes(sunrise_local)),
        sunset: Some(format_minutes(sunset_local)),
        day_minutes,
        polar_day: false,
        polar_night: false,
    }
}

pub fn normalize_minutes(m: f64) -> f64 {
    m.rem_euclid(1440.0)
}

pub fn format_minutes(m: f64) -> String {
    let total = (m.round() as i64).rem_euclid(1440);
    format!("{:02}:{:02}", total / 60, total % 60)
}

pub fn greeting_key(hour: u32) -> &'static str {
    match hour {
        5..=11 => "GOOD MORNING",
        12..=17 => "GOOD AFTERNOON",
        18..=22 => "GOOD EVENING",
        _ => "GOOD NIGHT",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn new_moon_reference_is_dark() {
        let reference = Utc.with_ymd_and_hms(2000, 1, 6, 18, 14, 0).unwrap();
        let moon = moon_info(reference);
        assert!(moon.illumination < 0.01, "{:?}", moon);
        assert_eq!(moon_name_key(moon.fraction), "NEW MOON");
    }

    #[test]
    fn early_november_2026_is_near_last_quarter() {
        let at = Utc.with_ymd_and_hms(2026, 11, 2, 12, 0, 0).unwrap();
        let moon = moon_info(at);
        assert!((0.35..0.65).contains(&moon.illumination), "{:?}", moon);
        assert!(!moon.waxing);
    }

    #[test]
    fn beijing_sunrise_and_sunset_are_plausible() {
        let city = City::new("Beijing", "CN", 39.9042, 116.4074, "Asia/Shanghai");
        let date = NaiveDate::from_ymd_opt(2026, 11, 3).unwrap();
        let sun = sun_times(date, &city);
        assert!(!sun.polar_day && !sun.polar_night);
        assert!(
            (580..=700).contains(&sun.day_minutes),
            "{}",
            sun.day_minutes
        );
        let rise = sun.sunrise.unwrap();
        let set = sun.sunset.unwrap();
        assert!(rise.starts_with("06:") || rise.starts_with("07:"), "{rise}");
        assert!(set.starts_with("17:"), "{set}");
    }

    #[test]
    fn polar_day_and_night_are_detected() {
        let tromso = City::new("Tromso", "NO", 69.6492, 18.9553, "Europe/Oslo");
        let summer = NaiveDate::from_ymd_opt(2026, 6, 21).unwrap();
        let winter = NaiveDate::from_ymd_opt(2026, 12, 21).unwrap();
        assert!(sun_times(summer, &tromso).polar_day);
        assert!(sun_times(winter, &tromso).polar_night);
    }

    #[test]
    fn greetings_change_through_the_day() {
        assert_eq!(greeting_key(3), "GOOD NIGHT");
        assert_eq!(greeting_key(8), "GOOD MORNING");
        assert_eq!(greeting_key(14), "GOOD AFTERNOON");
        assert_eq!(greeting_key(21), "GOOD EVENING");
    }

    #[test]
    fn solar_elevation_is_a_sine_arc() {
        let city = City::new("Beijing", "CN", 39.9042, 116.4074, "Asia/Shanghai");
        let date = NaiveDate::from_ymd_opt(2026, 11, 4).unwrap();
        let noon = solar_noon(date, &city) / 60.0;
        let peak = solar_elevation(date, &city, noon);
        assert!(peak > 25.0 && peak < 40.0, "peak {peak}");
        assert!(solar_elevation(date, &city, 0.0) < -10.0);
        assert!(solar_elevation(date, &city, 23.0) < 0.0);
        // Monotonic climb to the peak, symmetric decline after it.
        assert!(solar_elevation(date, &city, noon - 3.0) < peak);
        assert!(solar_elevation(date, &city, noon + 3.0) < peak);
        assert!(
            (solar_elevation(date, &city, noon - 2.0) - solar_elevation(date, &city, noon + 2.0))
                .abs()
                < 1.5
        );
        // Crossing the horizon roughly matches sunrise and sunset.
        let sun = sun_times(date, &city);
        let rise = sun.sunrise.unwrap();
        let hour = rise[..2].parse::<f64>().unwrap() + rise[3..].parse::<f64>().unwrap() / 60.0;
        assert!(solar_elevation(date, &city, hour).abs() < 1.5);
    }

    #[test]
    fn next_phase_gaps_stay_within_one_lunation() {
        let at = Utc.with_ymd_and_hms(2026, 11, 3, 12, 0, 0).unwrap();
        let moon = moon_info(at);
        let full = next_full_days(&moon);
        assert!(full > 0.0 && full < SYNODIC_MONTH);
        assert!(full > 1.0, "full {full}");
    }

    #[test]
    fn moon_rise_set_and_distance_are_physical() {
        let city = City::new("Fuzhou", "CN", 26.0745, 119.2965, "Asia/Shanghai");
        let date = NaiveDate::from_ymd_opt(2026, 11, 6).unwrap();
        let (rise, set) = moon_rise_set(date, &city);
        let rise = rise.expect("moonrise");
        let set = set.expect("moonset");
        for stamp in [&rise, &set] {
            let (hour, minute) = stamp.split_once(':').expect("HH:MM");
            assert!((0..24).contains(&hour.parse::<u32>().unwrap()), "{stamp}");
            assert!((0..60).contains(&minute.parse::<u32>().unwrap()), "{stamp}");
        }
        assert_ne!(rise, set);
        let distance = moon_distance_km(date, &city);
        assert!(
            (356_000.0..=407_000.0).contains(&distance),
            "distance {distance}"
        );
    }

    #[test]
    fn next_full_is_ahead_within_a_lunation() {
        let city = City::new("Fuzhou", "CN", 26.0745, 119.2965, "Asia/Shanghai");
        let date = NaiveDate::from_ymd_opt(2026, 11, 6).unwrap();
        let full = next_full_at(date, &city).expect("next full");
        assert!(full.date_naive() > date);
        assert!((full.date_naive() - date).num_days() < 31);
    }
}
