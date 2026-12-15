#!/usr/bin/env bash
# Starts an OpenAI-compatible local DeepSeek-OCR-2 server on Apple Silicon via mlx-vlm.
# Matches .env defaults:
#   OCR_URL=http://127.0.0.1:8080/v1
#   OCR_MODEL=mlx-community/DeepSeek-OCR-2-8bit
#
# Usage:
#   scripts/run-deepseek-ocr.sh [port] [model]

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"

PORT="${1:-8080}"
MODEL="${2:-${OCR_MODEL:-}}"
EMBEDDING_MODEL="${3:-${AI_EMBEDDING_MODEL:-}}"

if [[ -z "$MODEL" && -f "$PROJECT_DIR/.env" ]]; then
    MODEL="$(awk -F= '/^OCR_MODEL=/{sub(/^OCR_MODEL=/, ""); gsub(/^["'\'']|["'\'']$/, ""); print; exit}' "$PROJECT_DIR/.env")"
fi
if [[ -z "$EMBEDDING_MODEL" && -f "$PROJECT_DIR/.env" ]]; then
    EMBEDDING_MODEL="$(awk -F= '/^AI_EMBEDDING_MODEL=/{sub(/^AI_EMBEDDING_MODEL=/, ""); gsub(/^["'\'']|["'\'']$/, ""); print; exit}' "$PROJECT_DIR/.env")"
fi
MODEL="${MODEL:-mlx-community/DeepSeek-OCR-2-8bit}"
EMBEDDING_MODEL="${EMBEDDING_MODEL:-mlx-community/Qwen3-Embedding-0.6B-8bit}"
MAX_NUM_SEQS="${OCR_MAX_NUM_SEQS:-1}"

# mlx-vlm >= 0.8 ships native DeepSeek-OCR-2 and Qwen3-Embedding support; do NOT pass
# --trust-remote-code because DeepSeek's HF repo bundles legacy transformers-4.x PyTorch files.
echo "==> Starting mlx-vlm server on http://127.0.0.1:${PORT}/v1"
echo "==> Pre-loading OCR model:       ${MODEL} (max_num_seqs=${MAX_NUM_SEQS})"
echo "==> Pre-loading Embedding model: ${EMBEDDING_MODEL}"

EXTRA_ARGS=()
if [[ -n "$EMBEDDING_MODEL" ]]; then
    EXTRA_ARGS+=(--embedding-model "$EMBEDDING_MODEL")
fi

if command -v uvx >/dev/null 2>&1; then
    exec uvx --python 3.12 --from mlx-vlm mlx_vlm.server \
        --host 127.0.0.1 \
        --port "$PORT" \
        --model "$MODEL" \
        "${EXTRA_ARGS[@]}" \
        --max-num-seqs "$MAX_NUM_SEQS"
elif command -v mlx_vlm.server >/dev/null 2>&1; then
    exec mlx_vlm.server \
        --host 127.0.0.1 \
        --port "$PORT" \
        --model "$MODEL" \
        "${EXTRA_ARGS[@]}" \
        --max-num-seqs "$MAX_NUM_SEQS"
else
    echo "Please install uv (brew install uv) or mlx-vlm (pip install mlx-vlm) first." >&2
    exit 1
fi
