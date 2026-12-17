use std::{env, net::SocketAddr, path::PathBuf, str::FromStr};

use http::HeaderValue;

pub struct Config {
    pub bind: SocketAddr,
    pub api_key: String,
    pub data_dir: PathBuf,
    pub database_path: PathBuf,
    pub cors_origins: Vec<HeaderValue>,
    pub log_level: String,
    pub log_format: String,
    pub max_concurrent_requests: usize,
    pub request_timeout_secs: u64,
}

impl Config {
    pub fn from_env() -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let bind = value("A20_BIND", "127.0.0.1:8080").parse::<SocketAddr>()?;
        let api_key = env::var("A20_API_KEY")
            .map_err(|_| "A20_API_KEY is required. Generate one with: openssl rand -hex 32")?;
        if api_key.len() < 32 || api_key == "REPLACE_WITH_A_LONG_RANDOM_SECRET" {
            return Err(
                "A20_API_KEY must contain at least 32 characters and must not be the example value"
                    .into(),
            );
        }

        let data_dir = PathBuf::from(value("A20_DATA_DIR", "./data"));
        let database_path = env::var("A20_DATABASE_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|_| data_dir.join("a205f-node.sqlite3"));

        let cors_origins = env::var("A20_CORS_ORIGINS")
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|origin| !origin.is_empty())
            .map(|origin| {
                if origin == "*" {
                    return Err("wildcard CORS origins are not allowed".into());
                }
                HeaderValue::from_str(origin)
                    .map_err(|_| format!("invalid CORS origin: {origin}").into())
            })
            .collect::<Result<Vec<_>, Box<dyn std::error::Error + Send + Sync>>>()?;

        let log_level = value("A20_LOG_LEVEL", "info");
        let log_format = value("A20_LOG_FORMAT", "json");
        if !matches!(log_format.as_str(), "json" | "pretty") {
            return Err("A20_LOG_FORMAT must be either 'json' or 'pretty'".into());
        }

        let max_concurrent_requests =
            parse_bounded("A20_MAX_CONCURRENT_REQUESTS", 64_usize, 1, 512)?;
        let request_timeout_secs = parse_bounded("A20_REQUEST_TIMEOUT_SECS", 15_u64, 1, 120)?;

        Ok(Self {
            bind,
            api_key,
            data_dir,
            database_path,
            cors_origins,
            log_level,
            log_format,
            max_concurrent_requests,
            request_timeout_secs,
        })
    }
}

fn value(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_owned())
}

fn parse_bounded<T>(
    key: &str,
    default: T,
    min: T,
    max: T,
) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
where
    T: FromStr + PartialOrd + Copy + std::fmt::Display,
    T::Err: std::error::Error + Send + Sync + 'static,
{
    let raw = env::var(key).unwrap_or_else(|_| default.to_string());
    let value = raw.parse::<T>()?;
    if value < min || value > max {
        return Err(format!("{key} must be between {min} and {max}").into());
    }
    Ok(value)
}
