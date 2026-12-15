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

#[derive(Debug, Clone, Section)]
pub struct Ocr {
    #[env("OCR_ENABLED", default = true)]
    pub enabled: bool,
    #[env("OCR_URL", default = "http://127.0.0.1:8080/v1")]
    pub url: String,
    #[env("OCR_MODEL", default = "mlx-community/DeepSeek-OCR-2-4bit")]
    pub model: String,
    #[env("OCR_API_KEY")]
    pub api_key: Option<String>,
    #[env("OCR_PROMPT", default = "<|grounding|>Convert the document to markdown.")]
    pub prompt: String,
    #[env("OCR_MAX_TOKENS", default = 2048)]
    pub max_tokens: u32,
    #[env("OCR_TIMEOUT_SECS", default = 120)]
    pub timeout_secs: u64,
}

#[derive(Debug, Clone, Section)]
pub struct AiAssistant {
    #[env("AI_ASSISTANT_ENABLED", default = true)]
    pub enabled: bool,
    #[env("AI_ASSISTANT_URL", default = "http://127.0.0.1:8080/v1")]
    pub url: String,
    #[env("AI_ASSISTANT_MODEL", default = "mlx-community/Qwen3-4B-4bit")]
    pub model: String,
    #[env("AI_ASSISTANT_API_KEY")]
    pub api_key: Option<String>,
    #[env("AI_ASSISTANT_MAX_TOKENS", default = 1024)]
    pub max_tokens: u32,
    #[env("AI_ASSISTANT_TIMEOUT_SECS", default = 120)]
    pub timeout_secs: u64,
    #[env("AI_ASSISTANT_MAX_SOURCES", default = 6)]
    pub max_sources: u64,
}

#[derive(Debug, Clone, Section)]
pub struct AiEmbedding {
    #[env("AI_EMBEDDING_ENABLED", default = true)]
    pub enabled: bool,
    #[env("AI_EMBEDDING_URL", default = "http://127.0.0.1:8080/v1")]
    pub url: String,
    #[env("AI_EMBEDDING_MODEL", default = "mlx-community/Qwen3-Embedding-0.6B-8bit")]
    pub model: String,
    #[env("AI_EMBEDDING_API_KEY")]
    pub api_key: Option<String>,
    #[env("AI_EMBEDDING_DIMENSIONS", default = 1024)]
    pub dimensions: usize,
    #[env("AI_EMBEDDING_TIMEOUT_SECS", default = 60)]
    pub timeout_secs: u64,
}
