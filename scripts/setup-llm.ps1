<#
.SYNOPSIS
    Sets up and starts the standard local LLM / OCR / Embedding runtime for cgimager on Windows.
.DESCRIPTION
    Supports NVIDIA CUDA GPU (vLLM + Ollama GPU) and CPU-only (Ollama CPU) compute profiles via Docker Compose,
    updates .env with matching 1024-dim embedding and chat/OCR settings, and pulls the required models.
.EXAMPLE
    .\scripts\setup-llm.ps1
    .\scripts\setup-llm.ps1 -Profile nvidia
    .\scripts\setup-llm.ps1 -Profile cpu -ConfigureOnly
#>

[CmdletBinding()]
param(
    [ValidateSet('auto', 'nvidia', 'cpu')]
    [string]$Profile = 'auto',
    [switch]$ConfigureOnly,
    [switch]$NoStart,
    [switch]$NoPull
)

$ErrorActionPreference = 'Stop'

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$Root = Split-Path -Parent $ScriptDir
$EnvFile = Join-Path $Root '.env'
$EnvExample = Join-Path $Root '.env.example'

function Resolve-ComputeProfile {
    param([string]$Requested)
    if ($Requested -ne 'auto') {
        return $Requested
    }
    $nvidiaSmi = Get-Command 'nvidia-smi' -ErrorAction SilentlyContinue
    if ($nvidiaSmi) {
        try {
            & $nvidiaSmi.Source -L *> $null
            if ($LASTEXITCODE -eq 0) {
                return 'nvidia'
            }
        } catch {
        }
    }
    return 'cpu'
}

function Set-EnvValue {
    param(
        [string]$Path,
        [string]$Key,
        [string]$Value
    )
    $lines = @()
    if (Test-Path $Path) {
        $lines = Get-Content -Path $Path -Encoding UTF8
    }
    $pattern = "^$([regex]::Escape($Key))="
    $updated = $false
    for ($i = 0; $i -lt $lines.Count; $i++) {
        if ($lines[$i] -match $pattern) {
            $lines[$i] = "$Key=$Value"
            $updated = $true
        }
    }
    if (-not $updated) {
        $lines += "$Key=$Value"
    }
    Set-Content -Path $Path -Value $lines -Encoding UTF8
}

function Assert-DockerCompose {
    if (-not (Get-Command 'docker' -ErrorAction SilentlyContinue)) {
        throw "Docker Desktop is required for profile '$ResolvedProfile'. Install Docker Desktop first."
    }
    & docker compose version *> $null
    if ($LASTEXITCODE -ne 0) {
        throw "'docker compose' is required for profile '$ResolvedProfile'."
    }
}

function Wait-ForOllama {
    Write-Host '==> Waiting for cgimager-ollama container...'
    for ($i = 0; $i -lt 30; $i++) {
        & docker exec cgimager-ollama ollama list *> $null
        if ($LASTEXITCODE -eq 0) {
            return
        }
        Start-Sleep -Seconds 2
    }
    throw 'Timed out waiting for cgimager-ollama container.'
}

$ResolvedProfile = Resolve-ComputeProfile -Requested $Profile
Write-Host "==> Selected compute profile: $ResolvedProfile"

if (-not (Test-Path $EnvFile)) {
    if (Test-Path $EnvExample) {
        Copy-Item -Path $EnvExample -Destination $EnvFile
        Write-Host '==> Created .env from .env.example'
    } else {
        New-Item -ItemType File -Path $EnvFile | Out-Null
    }
}

if ($ResolvedProfile -eq 'nvidia') {
    Set-EnvValue -Path $EnvFile -Key 'OCR_ENABLED' -Value 'true'
    Set-EnvValue -Path $EnvFile -Key 'OCR_URL' -Value 'http://127.0.0.1:8080/v1'
    Set-EnvValue -Path $EnvFile -Key 'OCR_MODEL' -Value 'deepseek-ai/DeepSeek-OCR-2'
    Set-EnvValue -Path $EnvFile -Key 'AI_ASSISTANT_ENABLED' -Value 'true'
    Set-EnvValue -Path $EnvFile -Key 'AI_ASSISTANT_URL' -Value 'http://127.0.0.1:11434/v1'
    Set-EnvValue -Path $EnvFile -Key 'AI_ASSISTANT_MODEL' -Value 'qwen3:4b'
    Set-EnvValue -Path $EnvFile -Key 'AI_EMBEDDING_ENABLED' -Value 'true'
    Set-EnvValue -Path $EnvFile -Key 'AI_EMBEDDING_URL' -Value 'http://127.0.0.1:11434/v1'
    Set-EnvValue -Path $EnvFile -Key 'AI_EMBEDDING_MODEL' -Value 'qwen3-embedding:0.6b'
    Set-EnvValue -Path $EnvFile -Key 'AI_EMBEDDING_DIMENSIONS' -Value '1024'
} else {
    Set-EnvValue -Path $EnvFile -Key 'OCR_ENABLED' -Value 'true'
    Set-EnvValue -Path $EnvFile -Key 'OCR_URL' -Value 'http://127.0.0.1:11434/v1'
    Set-EnvValue -Path $EnvFile -Key 'OCR_MODEL' -Value 'deepseek-ocr'
    Set-EnvValue -Path $EnvFile -Key 'AI_ASSISTANT_ENABLED' -Value 'true'
    Set-EnvValue -Path $EnvFile -Key 'AI_ASSISTANT_URL' -Value 'http://127.0.0.1:11434/v1'
    Set-EnvValue -Path $EnvFile -Key 'AI_ASSISTANT_MODEL' -Value 'qwen3:1.7b'
    Set-EnvValue -Path $EnvFile -Key 'AI_EMBEDDING_ENABLED' -Value 'true'
    Set-EnvValue -Path $EnvFile -Key 'AI_EMBEDDING_URL' -Value 'http://127.0.0.1:11434/v1'
    Set-EnvValue -Path $EnvFile -Key 'AI_EMBEDDING_MODEL' -Value 'qwen3-embedding:0.6b'
    Set-EnvValue -Path $EnvFile -Key 'AI_EMBEDDING_DIMENSIONS' -Value '1024'
}

Write-Host "==> Updated $EnvFile for profile '$ResolvedProfile'"

if ($ConfigureOnly) {
    Write-Host '==> Configuration complete (-ConfigureOnly).'
    exit 0
}

Assert-DockerCompose

$ComposeFile = Join-Path $Root ("compose-llm-$ResolvedProfile.yaml")
if (-not (Test-Path $ComposeFile)) {
    throw "Missing $ComposeFile"
}

if (-not $NoStart) {
    Write-Host "==> Starting $ResolvedProfile AI stack via $ComposeFile..."
    & docker compose -f $ComposeFile up -d
    if ($LASTEXITCODE -ne 0) {
        throw "docker compose up failed with exit code $LASTEXITCODE"
    }

    if (-not $NoPull) {
        Wait-ForOllama
        if ($ResolvedProfile -eq 'nvidia') {
            Write-Host '==> Pulling Ollama models (qwen3:4b, qwen3-embedding:0.6b)...'
            & docker exec cgimager-ollama ollama pull qwen3:4b
            & docker exec cgimager-ollama ollama pull qwen3-embedding:0.6b
        } else {
            Write-Host '==> Pulling CPU-friendly Ollama models (qwen3:1.7b, qwen3-embedding:0.6b, deepseek-ocr)...'
            & docker exec cgimager-ollama ollama pull qwen3:1.7b
            & docker exec cgimager-ollama ollama pull qwen3-embedding:0.6b
            & docker exec cgimager-ollama ollama pull deepseek-ocr
        }
    }
}

Write-Host "==> $ResolvedProfile AI stack is ready!"
if ($ResolvedProfile -eq 'nvidia') {
    Write-Host '    OCR:      http://127.0.0.1:8080/v1 (deepseek-ai/DeepSeek-OCR-2)'
    Write-Host '    Chat/Emb: http://127.0.0.1:11434/v1 (qwen3:4b + qwen3-embedding:0.6b)'
} else {
    Write-Host '    Endpoint: http://127.0.0.1:11434/v1 (qwen3:1.7b + qwen3-embedding:0.6b + deepseek-ocr)'
}
