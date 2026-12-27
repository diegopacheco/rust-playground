use std::fmt;
use std::time::Duration;

pub const USAGE: &str = "usage: apache-iggy-poc <command>

  produce [count]    send orders to Iggy, 12 by default
  consume [worker]   join the consumer group and read orders until none arrive for 5 seconds
  help               show this text";

#[derive(Debug, PartialEq)]
pub enum ConfigError {
    Missing(&'static str),
    InvalidCount(String),
    UnknownCommand(String),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(name) => write!(f, "{name} is not set"),
            Self::InvalidCount(raw) => write!(f, "count must be a positive number, got {raw}"),
            Self::UnknownCommand(raw) => write!(f, "unknown command {raw}"),
        }
    }
}

impl std::error::Error for ConfigError {}

pub struct Config {
    pub url: String,
    pub stream: String,
    pub topic: String,
    pub group: String,
    pub idle: Duration,
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let url = std::env::var("IGGY_URL").map_err(|_| ConfigError::Missing("IGGY_URL"))?;
        Ok(Self {
            url,
            stream: "shop".to_owned(),
            topic: "orders".to_owned(),
            group: "billing".to_owned(),
            idle: Duration::from_secs(5),
        })
    }
}

#[derive(Debug, PartialEq)]
pub enum Command {
    Produce { count: u64 },
    Consume { worker: String },
    Help,
}

impl Command {
    pub fn parse(mut args: impl Iterator<Item = String>) -> Result<Self, ConfigError> {
        let command = args.next();
        let value = args.next();
        match command.as_deref() {
            Some("produce") => Ok(Self::Produce {
                count: value.map_or(Ok(12), |raw| parse_count(&raw))?,
            }),
            Some("consume") => Ok(Self::Consume {
                worker: value.unwrap_or_else(|| "worker-1".to_owned()),
            }),
            None | Some("help" | "--help" | "-h") => Ok(Self::Help),
            Some(other) => Err(ConfigError::UnknownCommand(other.to_owned())),
        }
    }
}

fn parse_count(raw: &str) -> Result<u64, ConfigError> {
    raw.parse()
        .ok()
        .filter(|count| *count > 0)
        .ok_or_else(|| ConfigError::InvalidCount(raw.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Command, ConfigError> {
        Command::parse(args.iter().map(|arg| (*arg).to_owned()))
    }

    #[test]
    fn a_count_that_sends_nothing_is_refused_so_a_typo_never_looks_like_success() {
        for raw in ["0", "-1", "ten"] {
            assert_eq!(
                parse(&["produce", raw]),
                Err(ConfigError::InvalidCount(raw.to_owned()))
            );
        }
    }

    #[test]
    fn a_misspelled_command_is_refused_instead_of_showing_help_with_exit_zero() {
        assert_eq!(
            parse(&["prodce"]),
            Err(ConfigError::UnknownCommand("prodce".to_owned()))
        );
    }
}
