use std::time::Duration;

use laravel::http::client;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::config::services::Ocr;

#[derive(Deserialize)]
struct ChatCompletionResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Deserialize)]
struct ChatChoice {
    message: ChatMessage,
}

#[derive(Deserialize)]
struct ChatMessage {
    content: Value,
}

/// Calls an OpenAI-compatible vision/OCR server (DeepSeek-OCR-2 on MLX `mlx_vlm.server`, vLLM,
/// Ollama, or cloud Vision API) to convert an image into clean Markdown text.
pub async fn extract_markdown(config: &Ocr, bytes: &[u8], mime_type: &str) -> laravel::Result<String> {
    if !config.enabled {
        return Err(laravel::Error::msg("OCR 服務已停用"));
    }

    let endpoint = format!("{}/chat/completions", config.url.trim_end_matches('/'));
    let mime = if mime_type.trim().is_empty() {
        "image/png"
    } else {
        mime_type.trim()
    };
    let data_url = format!("data:{mime};base64,{}", encode_base64(bytes));

    let payload = json!({
        "model": config.model,
        "temperature": 0.0,
        "max_tokens": config.max_tokens,
        "messages": [
            {
                "role": "user",
                "content": [
                    {
                        "type": "image_url",
                        "image_url": { "url": data_url }
                    },
                    {
                        "type": "text",
                        "text": config.prompt
                    }
                ]
            }
        ]
    });

    let mut request = client::post(&endpoint)
        .accept_json()
        .timeout(Duration::from_secs(config.timeout_secs))
        .json(payload);

    if let Some(key) = config.api_key.as_deref().map(str::trim).filter(|k| !k.is_empty()) {
        request = request.token(key);
    }

    let response = request.await?;
    if !response.successful() {
        return Err(laravel::Error::msg(format!(
            "OCR 轉換失敗 ({}): {}",
            response.status(),
            response.text()
        )));
    }

    let parsed: ChatCompletionResponse = response.json()?;
    let raw = parsed
        .choices
        .into_iter()
        .next()
        .map(|choice| extract_message_text(&choice.message.content))
        .unwrap_or_default();

    Ok(strip_grounding_tags(&raw))
}

fn extract_message_text(content: &Value) -> String {
    match content {
        Value::String(text) => text.clone(),
        Value::Array(parts) => parts
            .iter()
            .filter_map(|part| part.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

/// Removes DeepSeek-OCR grounding markup (`<|ref|>...<|/ref|>`, `<|det|>[[...]]<|/det|>`,
/// `<|grounding|>`) so stored Markdown and PostgreSQL fulltext search stay clean.
#[must_use]
pub fn strip_grounding_tags(raw: &str) -> String {
    let mut text = strip_tag_block(raw, "<|det|>", "<|/det|>");
    text = strip_tag_block(&text, "<|ref|>", "<|/ref|>");
    text.replace("<|grounding|>", "").trim().to_owned()
}

fn strip_tag_block(input: &str, open: &str, close: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find(open) {
        out.push_str(&rest[..start]);
        let after_open = &rest[start + open.len()..];
        if let Some(end) = after_open.find(close) {
            rest = &after_open[end + close.len()..];
        } else {
            rest = "";
            break;
        }
    }
    out.push_str(rest);
    out
}

fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = if chunk.len() > 1 { u32::from(chunk[1]) } else { 0 };
        let b2 = if chunk.len() > 2 { u32::from(chunk[2]) } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;

        out.push(TABLE[((triple >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3f) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((triple >> 6) & 0x3f) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(triple & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_rfc4648_base64() {
        assert_eq!(encode_base64(b""), "");
        assert_eq!(encode_base64(b"f"), "Zg==");
        assert_eq!(encode_base64(b"fo"), "Zm8=");
        assert_eq!(encode_base64(b"foo"), "Zm9v");
        assert_eq!(encode_base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn strips_deepseek_ocr_grounding_tags() {
        let raw = "<|ref|>title<|/ref|><|det|>[[10, 20, 300, 80]]<|/det|>\n# 會議紀錄\n<|ref|>text<|/ref|><|det|>[[10, 90, 500, 200]]<|/det|>\n量子演算法審查通過";
        assert_eq!(strip_grounding_tags(raw), "# 會議紀錄\n\n量子演算法審查通過");
    }
}
