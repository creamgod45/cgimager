use std::time::Duration;

use laravel::db::{self, Driver, col, values};
use laravel::http::client;
use serde::Deserialize;
use serde_json::json;

use crate::config::services::AiEmbedding;

pub const SOURCE_ARTICLE: &str = "article";
pub const SOURCE_FILE: &str = "file";

const CHUNK_MAX_CHARS: usize = 600;
const CHUNK_OVERLAP_CHARS: usize = 100;
const MAX_CHUNKS_PER_SOURCE: usize = 64;
const EMBED_BATCH_SIZE: usize = 16;

#[derive(Deserialize)]
struct EmbeddingsResponse {
    data: Vec<EmbeddingItem>,
}

#[derive(Deserialize)]
struct EmbeddingItem {
    index: usize,
    embedding: Vec<f32>,
}

#[derive(db::FromRow)]
struct ExistingChunkRow {
    chunk_index: i32,
    content_hash: String,
    model: String,
}

/// Calls an OpenAI-compatible `/embeddings` endpoint (e.g. `mlx_vlm.server`, Ollama, vLLM, OpenAI)
/// in batches and returns L2-normalized vectors in input order.
pub async fn embed_texts(config: &AiEmbedding, texts: &[String]) -> laravel::Result<Vec<Vec<f32>>> {
    if !config.enabled {
        return Err(laravel::Error::msg("AI 向量嵌入服務已停用。"));
    }
    if texts.is_empty() {
        return Ok(Vec::new());
    }

    let endpoint = format!("{}/embeddings", config.url.trim_end_matches('/'));
    let mut all_vectors = Vec::with_capacity(texts.len());

    for batch in texts.chunks(EMBED_BATCH_SIZE) {
        let payload = json!({
            "model": config.model,
            "input": batch,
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
                "向量嵌入失敗 ({}): {}",
                response.status(),
                response.text()
            )));
        }

        let mut parsed: EmbeddingsResponse = response.json()?;
        parsed.data.sort_by_key(|item| item.index);

        if parsed.data.len() != batch.len() {
            return Err(laravel::Error::msg(format!(
                "向量嵌入筆數不符：預期 {} 筆，收到 {} 筆。",
                batch.len(),
                parsed.data.len()
            )));
        }

        for item in parsed.data {
            if config.dimensions > 0 && item.embedding.len() != config.dimensions {
                return Err(laravel::Error::msg(format!(
                    "向量維度不符：設定為 {} 維，模型回傳 {} 維。",
                    config.dimensions,
                    item.embedding.len()
                )));
            }
            all_vectors.push(normalize_l2(item.embedding));
        }
    }

    Ok(all_vectors)
}

/// Convenience helper for embedding a single search query.
pub async fn embed_query(config: &AiEmbedding, query: &str) -> laravel::Result<Vec<f32>> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Err(laravel::Error::msg("查詢文字不可為空。"));
    }
    let mut vectors = embed_texts(config, &[trimmed.to_owned()]).await?;
    vectors.pop().ok_or_else(|| laravel::Error::msg("模型未回傳查詢向量。"))
}

/// Chunks `text`, skips unchanged sources by hash + model, embeds new chunks, and replaces rows in
/// `knowledge_chunks`. Returns the number of newly written chunks (0 when unchanged or disabled).
pub async fn index_source_chunks(
    config: &AiEmbedding,
    source_type: &str,
    source_id: i64,
    user_id: i64,
    text: &str,
) -> laravel::Result<usize> {
    let chunks = chunk_text(text, CHUNK_MAX_CHARS, CHUNK_OVERLAP_CHARS);
    if chunks.is_empty() {
        delete_source_chunks(source_type, source_id).await?;
        return Ok(0);
    }

    if !config.enabled {
        return Ok(0);
    }

    let hashes: Vec<String> = chunks.iter().map(|chunk| chunk_hash(&config.model, chunk)).collect();

    let existing: Vec<ExistingChunkRow> = db::table("knowledge_chunks")
        .select(["chunk_index", "content_hash", "model"])
        .filter(col("source_type").eq(source_type))
        .filter(col("source_id").eq(source_id))
        .order_by(col("chunk_index").asc())
        .get()
        .await?;

    let unchanged = existing.len() == hashes.len()
        && existing.iter().enumerate().all(|(idx, row)| {
            row.chunk_index == idx as i32 && row.model == config.model && row.content_hash == hashes[idx]
        });
    if unchanged {
        return Ok(0);
    }

    let vectors = embed_texts(config, &chunks).await?;
    let driver = db::default_connection()?.driver();
    let now = laravel::now().timestamp();
    let count = chunks.len();

    db::transaction(async |_| {
        db::table("knowledge_chunks")
            .filter(col("source_type").eq(source_type))
            .filter(col("source_id").eq(source_id))
            .delete()
            .await?;

        for ((idx, chunk), (hash, vector)) in chunks
            .iter()
            .enumerate()
            .zip(hashes.iter().zip(vectors.iter()))
        {
            let chunk_index = idx as i32;
            let dimensions = vector.len() as i32;

            match driver {
                Driver::Postgres => {
                    let vec_literal = format_pgvector(vector);
                    let model = config.model.as_str();
                    db::query!(
                        "INSERT INTO knowledge_chunks
                            (source_type, source_id, user_id, chunk_index, content, content_hash, model, dimensions, embedding, created_at, updated_at)
                         VALUES
                            ({source_type}, {source_id}, {user_id}, {chunk_index}, {chunk}, {hash}, {model}, {dimensions}, {vec_literal}::vector, {now}, {now})"
                    )
                    .insert()
                    .await?;
                }
                _ => {
                    let embedding_json = serde_json::to_string(vector)?;
                    db::table("knowledge_chunks")
                        .insert(values! {
                            source_type: source_type,
                            source_id: source_id,
                            user_id: user_id,
                            chunk_index: chunk_index,
                            content: chunk,
                            content_hash: hash,
                            model: config.model.as_str(),
                            dimensions: dimensions,
                            embedding_json: embedding_json,
                            created_at: now,
                            updated_at: now,
                        })
                        .await?;
                }
            }
        }

        Ok(())
    })
    .await?;

    Ok(count)
}

pub async fn delete_source_chunks(source_type: &str, source_id: i64) -> laravel::Result<()> {
    db::table("knowledge_chunks")
        .filter(col("source_type").eq(source_type))
        .filter(col("source_id").eq(source_id))
        .delete()
        .await?;
    Ok(())
}

/// Splits text into overlapping UTF-8 chunks suitable for embedding models, preferring paragraph
/// and line breaks before falling back to fixed character windows.
#[must_use]
pub fn chunk_text(text: &str, max_chars: usize, overlap_chars: usize) -> Vec<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() || max_chars == 0 {
        return Vec::new();
    }

    let overlap = overlap_chars.min(max_chars / 2);
    let mut chunks = Vec::new();
    let mut current = String::new();

    for raw_para in trimmed.split('\n') {
        let para = raw_para.trim();
        if para.is_empty() {
            continue;
        }

        let para_len = para.chars().count();
        let curr_len = current.chars().count();

        if curr_len > 0 && curr_len + 1 + para_len <= max_chars {
            current.push('\n');
            current.push_str(para);
            continue;
        }

        if curr_len > 0 {
            chunks.push(current);
            if chunks.len() >= MAX_CHUNKS_PER_SOURCE {
                return chunks;
            }
            current = tail_chars(chunks.last().expect("just pushed"), overlap);
        }

        if para_len <= max_chars {
            if !current.is_empty() && current.chars().count() + 1 + para_len <= max_chars {
                current.push('\n');
                current.push_str(para);
            } else {
                current = para.to_owned();
            }
            continue;
        }

        // Paragraph itself exceeds max_chars: slice with sliding overlap.
        let chars: Vec<char> = para.chars().collect();
        let step = (max_chars - overlap).max(1);
        let mut start = 0;
        while start < chars.len() {
            let end = (start + max_chars).min(chars.len());
            let slice: String = chars[start..end].iter().collect();
            let slice = slice.trim().to_owned();
            if !slice.is_empty() {
                chunks.push(slice);
                if chunks.len() >= MAX_CHUNKS_PER_SOURCE {
                    return chunks;
                }
            }
            if end == chars.len() {
                break;
            }
            start += step;
        }
        current = String::new();
    }

    if !current.trim().is_empty() && chunks.len() < MAX_CHUNKS_PER_SOURCE {
        chunks.push(current.trim().to_owned());
    }

    chunks
}

fn tail_chars(text: &str, count: usize) -> String {
    if count == 0 {
        return String::new();
    }
    let chars: Vec<char> = text.chars().collect();
    let start = chars.len().saturating_sub(count);
    chars[start..].iter().collect::<String>().trim().to_owned()
}

fn normalize_l2(mut vector: Vec<f32>) -> Vec<f32> {
    let norm = vector.iter().map(|v| (*v as f64) * (*v as f64)).sum::<f64>().sqrt();
    if norm > 0.0 {
        for v in &mut vector {
            *v = ((*v as f64) / norm) as f32;
        }
    }
    vector
}

#[must_use]
pub fn format_pgvector(vector: &[f32]) -> String {
    let mut out = String::with_capacity(vector.len() * 10 + 2);
    out.push('[');
    for (idx, v) in vector.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let clean = if v.is_finite() { *v } else { 0.0 };
        out.push_str(&format!("{clean:.6}"));
    }
    out.push(']');
    out
}

#[must_use]
pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() || a.is_empty() {
        return 0.0;
    }
    let mut dot = 0.0_f64;
    let mut norm_a = 0.0_f64;
    let mut norm_b = 0.0_f64;
    for (&x, &y) in a.iter().zip(b.iter()) {
        let (xf, yf) = (x as f64, y as f64);
        dot += xf * yf;
        norm_a += xf * xf;
        norm_b += yf * yf;
    }
    let denom = norm_a.sqrt() * norm_b.sqrt();
    if denom == 0.0 { 0.0 } else { (dot / denom) as f32 }
}

/// Deterministic 128-bit FNV-1a hash of `(model, content)` to avoid re-embedding unchanged chunks.
#[must_use]
pub fn chunk_hash(model: &str, content: &str) -> String {
    const OFFSET: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
    const PRIME: u128 = 0x0000_0000_0100_0000_0000_0000_0000_013b;
    let mut hash = OFFSET;
    for byte in model.as_bytes().iter().chain([0u8].iter()).chain(content.as_bytes()) {
        hash ^= u128::from(*byte);
        hash = hash.wrapping_mul(PRIME);
    }
    format!("{hash:032x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunks_long_text_with_overlap() {
        let text = "這是一段很長的技術文件內容。".repeat(80);
        let chunks = chunk_text(&text, 300, 60);
        assert!(chunks.len() >= 4);
        assert!(chunks.iter().all(|c| c.chars().count() <= 300));
    }

    #[test]
    fn computes_cosine_similarity_and_pgvector_literal() {
        let a = normalize_l2(vec![1.0, 0.0, 0.0]);
        let b = normalize_l2(vec![1.0, 1.0, 0.0]);
        assert!((cosine_similarity(&a, &a) - 1.0).abs() < 1e-5);
        assert!((cosine_similarity(&a, &b) - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-5);
        assert_eq!(format_pgvector(&[0.5, -0.25]), "[0.500000,-0.250000]");
    }
}
