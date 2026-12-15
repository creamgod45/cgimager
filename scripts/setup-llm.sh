#!/usr/bin/env bash
# Sets up and starts the standard local LLM / OCR / Embedding runtime for cgimager.
# Supports three compute profiles:
#   mac    - Apple Silicon Metal via native uv + mlx-vlm (DeepSeek-OCR-2 + Qwen3-4B + Qwen3-Embedding-0.6B)
#   nvidia - NVIDIA CUDA GPU via Docker Compose (vLLM DeepSeek-OCR-2 + Ollama GPU Qwen3 + Qwen3-Embedding)
#   cpu    - CPU-only via Docker Compose (Ollama CPU Qwen3:1.7b + Qwen3-Embedding + DeepSeek-OCR)
#
# Usage:
#   scripts/setup-llm.sh [--profile auto|mac|nvidia|cpu] [--configure-only] [--no-start] [--no-pull]

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
ENV_FILE="$ROOT/.env"
ENV_EXAMPLE="$ROOT/.env.example"

PROFILE="auto"
CONFIGURE_ONLY=0
NO_START=0
NO_PULL=0

while [[ $# -gt 0 ]]; do
    case "$1" in
        --profile|-p)
            PROFILE="${2:?Missing profile value (auto|mac|nvidia|cpu)}"
            shift 2
            ;;
        --configure-only)
            CONFIGURE_ONLY=1
            NO_START=1
            shift
            ;;
        --no-start)
            NO_START=1
            shift
            ;;
        --no-pull)
            NO_PULL=1
            shift
            ;;
        -h|--help)
            sed -n '2,9p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
            exit 0
            ;;
        *)
            echo "Unknown option: $1 (use --help)" >&2
            exit 2
            ;;
    esac
done

detect_profile() {
    local os arch
    os="$(uname -s)"
    arch="$(uname -m)"
    if [[ "$os" == "Darwin" && "$arch" == "arm64" ]]; then
        echo "mac"
    elif command -v nvidia-smi >/dev/null 2>&1 && nvidia-smi -L >/dev/null 2>&1; then
        echo "nvidia"
    else
        echo "cpu"
    fi
}

if [[ "$PROFILE" == "auto" ]]; then
    PROFILE="$(detect_profile)"
fi

case "$PROFILE" in
    mac|nvidia|cpu) ;;
    *)
        echo "Invalid profile '$PROFILE'. Expected: auto, mac, nvidia, or cpu." >&2
        exit 2
        ;;
esac

echo "==> Selected compute profile: $PROFILE"

if [[ ! -f "$ENV_FILE" && -f "$ENV_EXAMPLE" ]]; then
    cp "$ENV_EXAMPLE" "$ENV_FILE"
    echo "==> Created .env from .env.example"
elif [[ ! -f "$ENV_FILE" ]]; then
    touch "$ENV_FILE"
fi

set_env() {
    local key="$1"
    local val="$2"
    local tmp="${ENV_FILE}.tmp.$$"
    if grep -q "^${key}=" "$ENV_FILE"; then
        awk -v k="$key" -v v="$val" '
            BEGIN { FS="="; OFS="=" }
            $1 == k { print k, v; next }
            { print }
        ' "$ENV_FILE" > "$tmp"
    else
        cat "$ENV_FILE" > "$tmp"
        printf '%s=%s\n' "$key" "$val" >> "$tmp"
    fi
    mv -f "$tmp" "$ENV_FILE"
}

apply_profile_env() {
    case "$PROFILE" in
        mac)
            local mem_gb=16
            if command -v sysctl >/dev/null 2>&1; then
                mem_gb=$(( $(sysctl -n hw.memsize 2>/dev/null || echo 17179869184) / 1073741824 ))
            fi
            local ocr_model="mlx-community/DeepSeek-OCR-2-4bit"
            if (( mem_gb >= 24 )); then
                ocr_model="mlx-community/DeepSeek-OCR-2-8bit"
            fi
            set_env OCR_ENABLED true
            set_env OCR_URL "http://127.0.0.1:8080/v1"
            set_env OCR_MODEL "$ocr_model"
            set_env AI_ASSISTANT_ENABLED true
            set_env AI_ASSISTANT_URL "http://127.0.0.1:8080/v1"
            set_env AI_ASSISTANT_MODEL "mlx-community/Qwen3-4B-4bit"
            set_env AI_EMBEDDING_ENABLED true
            set_env AI_EMBEDDING_URL "http://127.0.0.1:8080/v1"
            set_env AI_EMBEDDING_MODEL "mlx-community/Qwen3-Embedding-0.6B-8bit"
            set_env AI_EMBEDDING_DIMENSIONS "1024"
            ;;
        nvidia)
            set_env OCR_ENABLED true
            set_env OCR_URL "http://127.0.0.1:8080/v1"
            set_env OCR_MODEL "deepseek-ai/DeepSeek-OCR-2"
            set_env AI_ASSISTANT_ENABLED true
            set_env AI_ASSISTANT_URL "http://127.0.0.1:11434/v1"
            set_env AI_ASSISTANT_MODEL "qwen3:4b"
            set_env AI_EMBEDDING_ENABLED true
            set_env AI_EMBEDDING_URL "http://127.0.0.1:11434/v1"
            set_env AI_EMBEDDING_MODEL "qwen3-embedding:0.6b"
            set_env AI_EMBEDDING_DIMENSIONS "1024"
            ;;
        cpu)
            set_env OCR_ENABLED true
            set_env OCR_URL "http://127.0.0.1:11434/v1"
            set_env OCR_MODEL "deepseek-ocr"
            set_env AI_ASSISTANT_ENABLED true
            set_env AI_ASSISTANT_URL "http://127.0.0.1:11434/v1"
            set_env AI_ASSISTANT_MODEL "qwen3:1.7b"
            set_env AI_EMBEDDING_ENABLED true
            set_env AI_EMBEDDING_URL "http://127.0.0.1:11434/v1"
            set_env AI_EMBEDDING_MODEL "qwen3-embedding:0.6b"
            set_env AI_EMBEDDING_DIMENSIONS "1024"
            ;;
    esac
    echo "==> Updated $ENV_FILE for profile '$PROFILE'"
}

require_docker() {
    if ! command -v docker >/dev/null 2>&1; then
        echo "Docker is required for profile '$PROFILE'. Install Docker Engine / Docker Desktop first." >&2
        exit 1
    fi
    if ! docker compose version >/dev/null 2>&1; then
        echo "'docker compose' plugin is required for profile '$PROFILE'." >&2
        exit 1
    fi
}

wait_for_ollama() {
    echo "==> Waiting for Ollama container to accept commands..."
    for _ in $(seq 1 30); do
        if docker exec cgimager-ollama ollama list >/dev/null 2>&1; then
            return 0
        fi
        sleep 2
    done
    echo "Timed out waiting for cgimager-ollama container." >&2
    exit 1
}

apply_profile_env

if (( CONFIGURE_ONLY )); then
    echo "==> Configuration complete (--configure-only)."
    exit 0
fi

case "$PROFILE" in
    mac)
        if ! command -v uvx >/dev/null 2>&1; then
            echo "==> Installing uv (Python 3.12 + mlx-vlm runner)..."
            if command -v brew >/dev/null 2>&1; then
                brew install uv
            else
                curl -LsSf https://astral.sh/uv/install.sh | sh
                export PATH="$HOME/.local/bin:$PATH"
            fi
        fi

        echo "==> Verifying Python 3.12 + mlx-vlm environment..."
        uvx --python 3.12 --from mlx-vlm mlx_vlm.server --help >/dev/null

        if (( NO_START )); then
            echo "==> Ready! Start the Apple Metal AI server with:"
            echo "    $ROOT/scripts/run-deepseek-ocr.sh"
        else
            exec "$ROOT/scripts/run-deepseek-ocr.sh"
        fi
        ;;

    nvidia)
        require_docker
        COMPOSE_FILE="$ROOT/compose-llm-nvidia.yaml"
        if [[ ! -f "$COMPOSE_FILE" ]]; then
            echo "Missing $COMPOSE_FILE" >&2
            exit 1
        fi
        if (( ! NO_START )); then
            echo "==> Starting NVIDIA CUDA stack (vLLM DeepSeek-OCR-2 + Ollama GPU)..."
            docker compose -f "$COMPOSE_FILE" up -d
            if (( ! NO_PULL )); then
                wait_for_ollama
                echo "==> Pulling Ollama models (qwen3:4b, qwen3-embedding:0.6b)..."
                docker exec cgimager-ollama ollama pull qwen3:4b
                docker exec cgimager-ollama ollama pull qwen3-embedding:0.6b
            fi
        fi
        echo "==> NVIDIA AI stack ready:"
        echo "    OCR:       http://127.0.0.1:8080/v1 (deepseek-ai/DeepSeek-OCR-2)"
        echo "    Chat/Emb:  http://127.0.0.1:11434/v1 (qwen3:4b + qwen3-embedding:0.6b)"
        ;;

    cpu)
        require_docker
        COMPOSE_FILE="$ROOT/compose-llm-cpu.yaml"
        if [[ ! -f "$COMPOSE_FILE" ]]; then
            echo "Missing $COMPOSE_FILE" >&2
            exit 1
        fi
        if (( ! NO_START )); then
            echo "==> Starting CPU-only Ollama stack..."
            docker compose -f "$COMPOSE_FILE" up -d
            if (( ! NO_PULL )); then
                wait_for_ollama
                echo "==> Pulling CPU-friendly Ollama models (qwen3:1.7b, qwen3-embedding:0.6b, deepseek-ocr)..."
                docker exec cgimager-ollama ollama pull qwen3:1.7b
                docker exec cgimager-ollama ollama pull qwen3-embedding:0.6b
                docker exec cgimager-ollama ollama pull deepseek-ocr
            fi
        fi
        echo "==> CPU AI stack ready:"
        echo "    Endpoint:  http://127.0.0.1:11434/v1 (qwen3:1.7b + qwen3-embedding:0.6b + deepseek-ocr)"
        ;;
esac
