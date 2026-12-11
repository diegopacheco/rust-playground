use std::fmt;
use std::path::PathBuf;

pub const DEFAULT_PORT: u16 = 8090;
pub const DEFAULT_REPORTS_DIR: &str = "../reports";

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub port: u16,
    pub reports_dir: PathBuf,
}

#[derive(Debug, PartialEq)]
pub enum ConfigError {
    Invalid(&'static str),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Invalid(name) => write!(f, "invalid value for {name}"),
        }
    }
}

impl std::error::Error for ConfigError {}

impl Config {
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let port = match lookup("PORT") {
            Some(raw) => raw.parse().map_err(|_| ConfigError::Invalid("PORT"))?,
            None => DEFAULT_PORT,
        };
        let reports_dir =
            lookup("REPORTS_DIR").map_or_else(|| PathBuf::from(DEFAULT_REPORTS_DIR), PathBuf::from);
        Ok(Self { port, reports_dir })
    }

    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |name| {
            pairs
                .iter()
                .find(|(k, _)| *k == name)
                .map(|(_, v)| (*v).to_string())
        }
    }

    #[test]
    fn missing_env_falls_back_to_the_ports_env_defaults_so_a_bare_run_still_starts() {
        assert_eq!(
            Config::from_lookup(env(&[])),
            Ok(Config {
                port: 8090,
                reports_dir: PathBuf::from("../reports")
            })
        );
    }

    #[test]
    fn env_values_override_defaults_so_scripts_control_port_and_report_folder() {
        assert_eq!(
            Config::from_lookup(env(&[("PORT", "9100"), ("REPORTS_DIR", "/data/reports")])),
            Ok(Config {
                port: 9100,
                reports_dir: PathBuf::from("/data/reports")
            })
        );
    }

    #[test]
    fn a_port_that_is_not_a_number_stops_startup_instead_of_binding_a_random_port() {
        assert_eq!(
            Config::from_lookup(env(&[("PORT", "eighty")])),
            Err(ConfigError::Invalid("PORT"))
        );
    }
}
