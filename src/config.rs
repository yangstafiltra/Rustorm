use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::i18n::Lang;
use crate::model::{AirProvider, City, ProviderId, Units, WeatherData};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub active: usize,
    #[serde(default)]
    pub units: Units,
    #[serde(default)]
    pub lang: Lang,
    #[serde(default)]
    pub provider: ProviderId,
    #[serde(default)]
    pub air_provider: AirProvider,
    #[serde(default = "default_true")]
    pub animations: bool,
    #[serde(default = "default_refresh")]
    pub refresh_minutes: u64,
    #[serde(default = "default_presentation")]
    pub presentation_secs: u64,
    #[serde(default = "default_details_rotation")]
    pub details_rotate_secs: u64,
    #[serde(default)]
    pub ascii: bool,
    /// Whether `g` has already placed the device's own location at the top of
    /// the city list. A fresh install starts false, so the first launch can
    /// resolve it before the first frame without the user hunting for `g`.
    #[serde(default)]
    pub located: bool,
    /// Whether this config came from a file we may safely write back. Set by
    /// `load`; never serialized. A parse error keeps it false so an automatic
    /// location lookup cannot clobber a hand-edited file.
    #[serde(skip)]
    pub may_save: bool,
    #[serde(default = "default_cities")]
    pub cities: Vec<City>,
}

fn default_true() -> bool {
    true
}

fn default_refresh() -> u64 {
    10
}

fn default_presentation() -> u64 {
    8
}

fn default_details_rotation() -> u64 {
    15
}

fn default_cities() -> Vec<City> {
    vec![
        City::new("Beijing", "CN", 39.9042, 116.4074, "Asia/Shanghai"),
        City::new("Shanghai", "CN", 31.2304, 121.4737, "Asia/Shanghai"),
        City::new("Guangzhou", "CN", 23.1291, 113.2644, "Asia/Shanghai"),
        City::new("Chengdu", "CN", 30.5728, 104.0668, "Asia/Shanghai"),
    ]
}

impl Default for Config {
    fn default() -> Self {
        Self {
            active: 0,
            units: Units::Metric,
            lang: Lang::En,
            provider: ProviderId::OpenMeteo,
            air_provider: AirProvider::OpenMeteo,
            animations: true,
            refresh_minutes: 10,
            presentation_secs: 8,
            details_rotate_secs: 15,
            ascii: false,
            located: false,
            may_save: false,
            cities: default_cities(),
        }
    }
}

impl Config {
    pub fn load() -> Self {
        let path = config_path();
        // Only write defaults back when the file is missing or parsed cleanly.
        // Rewriting after a parse error would silently destroy the user's
        // cities and settings because the fallback is a fresh Config.
        let (mut cfg, may_save): (Config, bool) = match fs::read_to_string(&path) {
            Ok(text) => match toml::from_str(&text) {
                Ok(cfg) => (cfg, true),
                Err(err) => {
                    eprintln!(
                        "rustorm: config parse failed ({err}); using defaults for this run (file left untouched)"
                    );
                    (Config::default(), false)
                }
            },
            Err(_) => (Config::default(), true),
        };
        if cfg.cities.is_empty() {
            cfg.cities = default_cities();
        }
        cfg.active = cfg.active.min(cfg.cities.len().saturating_sub(1));
        cfg.refresh_minutes = cfg.refresh_minutes.clamp(1, 120);
        cfg.presentation_secs = cfg.presentation_secs.clamp(2, 60);
        cfg.details_rotate_secs = cfg.details_rotate_secs.clamp(3, 300);
        cfg.may_save = may_save;
        if may_save {
            let _ = cfg.save();
        }
        cfg
    }

    pub fn save(&self) -> Result<()> {
        let path = config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let text = toml::to_string_pretty(&self.disk_copy())?;
        fs::write(&path, text).with_context(|| format!("write {}", path.display()))?;
        Ok(())
    }

    /// The form written to disk. Demo is fake data, so it is never persisted:
    /// a one-off `--demo` run or an in-app `d` press would otherwise silently
    /// turn every later launch into a fake-data session.
    fn disk_copy(&self) -> Config {
        let mut snapshot = self.clone();
        if snapshot.provider == ProviderId::Demo {
            snapshot.provider = ProviderId::OpenMeteo;
        }
        snapshot
    }

    pub fn active_city(&self) -> &City {
        &self.cities[self.active.min(self.cities.len() - 1)]
    }

    pub fn set_active(&mut self, idx: usize) {
        if !self.cities.is_empty() {
            self.active = idx % self.cities.len();
        }
    }

    pub fn next_city(&mut self, delta: isize) {
        if self.cities.is_empty() {
            return;
        }
        let len = self.cities.len() as isize;
        self.active = ((self.active as isize + delta).rem_euclid(len)) as usize;
    }

    /// Find a saved city by name or "Name, CC". Used by `--city` so an
    /// offline launch can still select a city that is already configured.
    pub fn find_city(&self, needle: &str) -> Option<usize> {
        let needle = needle.trim();
        if needle.is_empty() {
            return None;
        }
        self.cities.iter().position(|c| {
            c.name.eq_ignore_ascii_case(needle)
                || c.label().eq_ignore_ascii_case(needle)
                || format!("{} {}", c.name, c.country).eq_ignore_ascii_case(needle)
        })
    }

    /// Index of an already saved city, matched by coordinates. Geocoding can
    /// return the same place under a localized name, so the name is not a safe
    /// identity key.
    pub fn city_index(&self, city: &City) -> Option<usize> {
        self.cities.iter().position(|c| {
            (c.latitude - city.latitude).abs() < 0.001
                && (c.longitude - city.longitude).abs() < 0.001
        })
    }

    pub fn has_city(&self, city: &City) -> bool {
        self.city_index(city).is_some()
    }

    pub fn add_city(&mut self, city: City) -> usize {
        if let Some(pos) = self.city_index(&city) {
            return pos;
        }
        self.cities.push(city);
        self.cities.len() - 1
    }

    /// True when `g` has never resolved the device's own location.
    pub fn needs_location(&self) -> bool {
        !self.located
    }

    /// Put the device's own location first and make it active. A city that is
    /// already in the list is moved rather than duplicated, so a repeated `g`
    /// cannot leave two "MY LOCATION" rows behind.
    pub fn place_home_city(&mut self, city: City) -> usize {
        let idx = match self.city_index(&city) {
            Some(pos) => {
                self.cities.remove(pos);
                0
            }
            None => 0,
        };
        self.cities.insert(idx, city);
        self.located = true;
        self.active = idx;
        idx
    }
}

pub fn config_path() -> PathBuf {
    project_dirs()
        .map(|d| d.config_dir().join("config.toml"))
        .unwrap_or_else(|| PathBuf::from(".rustorm/config.toml"))
}

pub fn cache_dir() -> PathBuf {
    project_dirs()
        .map(|d| d.cache_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from(".rustorm/cache"))
}

fn project_dirs() -> Option<ProjectDirs> {
    ProjectDirs::from("", "", "rustorm")
}

pub fn cache_path(city: &City, provider: ProviderId) -> PathBuf {
    cache_dir().join(format!("last-{}-{}.json", city.slug(), provider.key()))
}

pub fn load_cache(city: &City, provider: ProviderId) -> Option<WeatherData> {
    let path = cache_path(city, provider);
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn save_cache(data: &WeatherData) -> Result<()> {
    let dir = cache_dir();
    fs::create_dir_all(&dir)?;
    let path = cache_path(&data.city, data.provider);
    let json = serde_json::to_string(data)?;
    fs::write(path, json)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_provider_is_never_persisted() {
        let cfg = Config {
            provider: ProviderId::Demo,
            ..Config::default()
        };
        assert_eq!(cfg.disk_copy().provider, ProviderId::OpenMeteo);
        assert_eq!(cfg.provider, ProviderId::Demo, "in-memory stays demo");

        let cfg = Config {
            provider: ProviderId::MetNo,
            ..Config::default()
        };
        assert_eq!(cfg.disk_copy().provider, ProviderId::MetNo);
    }

    #[test]
    fn defaults_are_beijing_first_and_open_meteo() {
        let cfg = Config::default();
        assert_eq!(cfg.cities.len(), 4);
        assert_eq!(cfg.cities[0].name, "Beijing");
        assert_eq!(cfg.provider, ProviderId::OpenMeteo);
        assert_eq!(cfg.air_provider, AirProvider::OpenMeteo);
        assert_eq!(cfg.lang, Lang::En);
        assert_eq!(cfg.units, Units::Metric);
        assert_eq!(cfg.details_rotate_secs, 15);
        assert!(cfg.animations);
    }

    #[test]
    fn saved_city_can_be_found_without_geocoding() {
        let cfg = Config::default();
        assert_eq!(cfg.find_city("Beijing"), Some(0));
        assert_eq!(cfg.find_city("beijing, cn"), Some(0));
        assert_eq!(cfg.find_city("BEIJING CN"), Some(0));
        assert_eq!(cfg.find_city("Atlantis"), None);
        assert_eq!(cfg.find_city("   "), None);
    }

    #[test]
    fn duplicate_city_is_reused() {
        let mut cfg = Config::default();
        let before = cfg.cities.len();
        let idx = cfg.add_city(City::new(
            "Beijing",
            "CN",
            39.9042,
            116.4074,
            "Asia/Shanghai",
        ));
        assert_eq!(idx, 0);
        assert_eq!(cfg.cities.len(), before);
    }

    #[test]
    fn home_city_is_placed_first_once() {
        let mut cfg = Config::default();
        assert!(cfg.needs_location(), "a fresh install has never located");

        let home = City::new("Fuzhou", "CN", 26.0745, 119.2965, "Asia/Shanghai");
        let idx = cfg.place_home_city(home.clone());
        assert_eq!(idx, 0);
        assert_eq!(cfg.active, 0);
        assert_eq!(cfg.cities[0].name, "Fuzhou");
        assert!(cfg.located);
        assert!(!cfg.needs_location());

        // A second lookup only moves the row: names are not identity, so the
        // same coordinates must not be added twice.
        let before = cfg.cities.len();
        let idx = cfg.place_home_city(City::new(
            "Fuzhou City",
            "CN",
            26.0745,
            119.2965,
            "Asia/Shanghai",
        ));
        assert_eq!(idx, 0);
        assert_eq!(cfg.cities.len(), before);
        assert_eq!(cfg.cities[0].name, "Fuzhou City");
    }

    #[test]
    fn located_flag_survives_a_save_but_save_capability_does_not() {
        let cfg = Config {
            located: true,
            may_save: true,
            ..Config::default()
        };
        let text = toml::to_string_pretty(&cfg.disk_copy()).expect("serialize config");
        assert!(text.contains("located = true"), "the flag must persist");
        assert!(
            !text.contains("may_save"),
            "runtime capability is not config"
        );
    }

    #[test]
    fn located_flag_defaults_to_false_for_older_configs() {
        let toml = "active = 2\nunits = \"metric\"\nlang = \"en\"\n";
        let cfg: Config = toml::from_str(toml).expect("legacy config still parses");
        assert!(!cfg.located, "upgrading should still trigger the lookup");
    }

    #[test]
    fn saved_city_is_matched_by_coordinates() {
        let cfg = Config::default();
        let renamed = City::new("Peking", "CN", 39.9042, 116.4074, "Asia/Shanghai");
        assert_eq!(cfg.city_index(&renamed), Some(0));
        assert!(cfg.has_city(&renamed));
        assert!(!cfg.has_city(&City::new("Paris", "FR", 48.85, 2.35, "Europe/Paris")));
    }

    #[test]
    fn city_cycle_wraps_both_ways() {
        let mut cfg = Config::default();
        cfg.set_active(0);
        cfg.next_city(-1);
        assert_eq!(cfg.active, cfg.cities.len() - 1);
        cfg.next_city(1);
        assert_eq!(cfg.active, 0);
        cfg.set_active(99);
        assert_eq!(cfg.active, 3);
    }
}
