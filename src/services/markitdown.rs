use std::time::Duration;

use laravel::http::client::{self, Attachment};
use serde::Deserialize;

use crate::config::services::MarkItDown;

#[derive(Deserialize)]
struct MarkItDownResponse {
    markdown: String,
}

pub async fn convert_to_markdown(
    config: &MarkItDown,
    bytes: Vec<u8>,
    filename: &str,
    mime_type: &str,
) -> laravel::Result<String> {
    if !config.enabled {
        return Err(laravel::Error::msg("MarkItDown 服務已停用"));
    }

    let endpoint = format!("{}/process_file", config.url.trim_end_matches('/'));
    let attachment = Attachment::from_data(bytes, filename.to_owned()).mime(mime_type.to_owned());

    let response = client::post(&endpoint)
        .accept_json()
        .attach("file", attachment)
        .timeout(Duration::from_secs(config.timeout_secs))
        .await?;

    if !response.successful() {
        return Err(laravel::Error::msg(format!(
            "MarkItDown 轉換失敗 ({}): {}",
            response.status(),
            response.text()
        )));
    }

    let parsed: MarkItDownResponse = response.json()?;
    Ok(parsed.markdown)
}
