//! Error handling: Result, ?, custom error enums, From conversions.
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
pub enum ConfigError {
    Missing(String),
    BadNumber { key: String, source: ParseIntError },
    OutOfRange(u32),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Missing(k) => write!(f, "missing key: {k}"),
            ConfigError::BadNumber { key, .. } => write!(f, "{key} is not a number"),
            ConfigError::OutOfRange(n) => write!(f, "{n} is out of range"),
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ConfigError::BadNumber { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Parse "key=value" lines and return the `workers` setting.
pub fn workers(config: &str) -> Result<u32, ConfigError> {
    let raw = config
        .lines()
        .filter_map(|l| l.split_once('='))
        .find(|(k, _)| k.trim() == "workers")
        .map(|(_, v)| v.trim())
        .ok_or_else(|| ConfigError::Missing("workers".into()))?;

    let n: u32 = raw
        .parse()
        .map_err(|e| ConfigError::BadNumber { key: "workers".into(), source: e })?;

    if !(1..=64).contains(&n) {
        return Err(ConfigError::OutOfRange(n));
    }
    Ok(n)
}

/// `?` converts errors with From. Box<dyn Error> accepts any error type.
pub fn sum_numbers(text: &str) -> Result<i64, Box<dyn std::error::Error>> {
    let mut total = 0;
    for part in text.split(',') {
        total += part.trim().parse::<i64>()?;
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    #[test]
    fn results() {
        assert_eq!(workers("name=x\nworkers = 8"), Ok(8));
        assert_eq!(workers("name=x"), Err(ConfigError::Missing("workers".into())));
        assert_eq!(workers("workers=500"), Err(ConfigError::OutOfRange(500)));
        let err = workers("workers=abc").unwrap_err();
        assert_eq!(err.to_string(), "workers is not a number");
        assert!(err.source().is_some());
    }

    #[test]
    fn boxed_errors() {
        assert_eq!(sum_numbers("1, 2, 3").unwrap(), 6);
        assert!(sum_numbers("1, x").is_err());
    }
}
