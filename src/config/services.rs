use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct ClickHouse {
    #[env("CLICKHOUSE_ENABLED", default = true)]
    pub enabled: bool,
    #[env("CLICKHOUSE_URL", default = "http://127.0.0.1:8123")]
    pub url: String,
    #[env("CLICKHOUSE_DATABASE", default = "biometrics")]
    pub database: String,
    #[env("CLICKHOUSE_USER", default = "biometrics")]
    pub user: String,
    #[env("CLICKHOUSE_PASSWORD", default = "biometrics")]
    pub password: String,
}

#[derive(Debug, Clone, Section)]
pub struct MarkItDown {
    #[env("MARKITDOWN_ENABLED", default = true)]
    pub enabled: bool,
    #[env("MARKITDOWN_URL", default = "http://127.0.0.1:8490")]
    pub url: String,
    #[env("MARKITDOWN_TIMEOUT_SECS", default = 60)]
    pub timeout_secs: u64,
}
