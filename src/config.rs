use std::env;
use std::net::SocketAddr;

#[derive(Debug, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub code_length: usize,
    pub max_url_length: usize,
    pub base_url: String,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            host: env::var("APP_HOST").unwrap_or_else(|_| "127.0.0.1".into()),
            port: env::var("APP_PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(3000),
            code_length: env::var("APP_CODE_LENGTH")
                .ok()
                .and_then(|v| v.parse().ok())
                .filter(|n| (4..=16).contains(n))
                .unwrap_or(7),
            max_url_length: env::var("APP_MAX_URL_LENGTH")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(2048),
            base_url: env::var("APP_BASE_URL").unwrap_or_else(|_| "http://localhost:3000".into()),
        }
    }

    pub fn bind_address(&self) -> SocketAddr {
        format!("{}:{}", self.host, self.port)
            .parse()
            .expect("invalid bind address")
    }
}
