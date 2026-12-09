use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use laravel::cache;
use laravel::config::cache::StoreConfig;
use laravel::console::{Console, command};
use laravel::prelude::*;
use serde::Serialize;

use super::base_path;
use crate::runtime::{endpoints, linker, render};

#[derive(Serialize)]
struct ActionRow {
    name: String,
    args: Vec<(String, String)>,
    source: &'static str,
    js_implemented: bool,
}

#[derive(Serialize)]
struct HealthCheck {
    label: String,
    passed: bool,
    detail: String,
}

#[derive(Serialize)]
struct ListReport {
    components: Vec<linker::LinkerInfo>,
    fragments: Vec<String>,
    actions: Vec<ActionRow>,
    missing_in_js: Vec<String>,
    missing_in_rust: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    health: Option<Vec<HealthCheck>>,
}

/// List Linker components, render fragments, and actions, and verify Rust/JS action parity.
#[command("linker:list")]
#[allow(clippy::too_many_arguments)]
pub async fn linker_list(
    /// Show every component's exposed `METHODS` and referer allow-list.
    #[arg(long)]
    methods: bool,
    /// Run configuration, endpoint, and cache store health checks.
    #[arg(long)]
    health: bool,
    /// Explicit positive user ID to verify stateless signed URL readiness (requires `--health`).
    #[arg(long)]
    health_user: Option<String>,
    /// Explicitly allow `--health` to probe external cache stores such as Redis.
    #[arg(long)]
    allow_network_cache: bool,
    /// Emit machine-readable JSON.
    #[arg(long)]
    json: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    if (allow_network_cache || health_user.is_some()) && !health {
        console.error("--allow-network-cache 與 --health-user 只能搭配 --health。");
        return Ok(1);
    }

    let components = linker::registered();
    let fragments = render::registered();
    let rust_actions = linker::defined_actions();
    let js_actions = scan_js_actions(&base_path(), console, !json);

    let rust_names: BTreeSet<String> = rust_actions.iter().map(|a| a.name.clone()).collect();
    let js_set: BTreeSet<String> = js_actions.iter().cloned().collect();

    let missing_in_js: Vec<String> = rust_names.difference(&js_set).cloned().collect();
    let missing_in_rust: Vec<String> = js_set.difference(&rust_names).cloned().collect();

    let action_rows: Vec<ActionRow> = rust_actions
        .iter()
        .map(|def| ActionRow {
            name: def.name.clone(),
            args: def.args.clone(),
            source: if def.builtin { "builtin" } else { "app" },
            js_implemented: js_set.contains(&def.name),
        })
        .collect();

    let (health_checks, health_ok) = if health {
        let (checks, ok) = run_health(&components, health_user.as_deref(), allow_network_cache).await;
        (Some(checks), ok)
    } else {
        (None, true)
    };

    let parity_ok = missing_in_js.is_empty() && missing_in_rust.is_empty();

    if json {
        let report = ListReport {
            components,
            fragments,
            actions: action_rows,
            missing_in_js,
            missing_in_rust,
            health: health_checks,
        };
        console.line(serde_json::to_string_pretty(&report)?);
        return Ok(u8::from(!(parity_ok && health_ok)));
    }

    console.info("元件別名表 —— 前端能呼叫哪些 Linker 元件");
    let component_rows: Vec<[String; 5]> = components
        .iter()
        .map(|info| {
            let referer = if info.allows_referer_urls.is_empty() {
                "不設限".to_owned()
            } else {
                info.allows_referer_urls.join(", ")
            };
            [
                info.alias.to_owned(),
                info.type_name.to_owned(),
                info.mode.as_str().to_owned(),
                info.methods.len().to_string(),
                referer,
            ]
        })
        .collect();
    console.table(["別名", "型別", "模式", "可呼叫方法數", "來源白名單"], component_rows);

    if methods {
        console.new_line();
        console.info("公開方法明細");
        for info in &components {
            let referer = if info.allows_referer_urls.is_empty() {
                "*".to_owned()
            } else {
                info.allows_referer_urls.join(", ")
            };
            console.line(format!(
                "  {} [{}] (referer: {}): {}",
                info.alias,
                info.mode.as_str(),
                referer,
                info.methods.join(", ")
            ));
        }
    }

    console.new_line();
    console.info(format!(
        "片段渲染白名單（{}）：{}",
        fragments.len(),
        if fragments.is_empty() {
            "—".to_owned()
        } else {
            fragments.join(", ")
        }
    ));

    console.new_line();
    console.info("動作表 —— 伺服器能叫瀏覽器做什麼");
    let table_rows: Vec<[String; 4]> = action_rows
        .iter()
        .map(|row| {
            let args_text = if row.args.is_empty() {
                "—".to_owned()
            } else {
                row.args
                    .iter()
                    .map(|(k, v)| format!("{k}:{v}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            [
                row.name.clone(),
                args_text,
                row.source.to_owned(),
                if row.js_implemented { "有" } else { "沒有" }.to_owned(),
            ]
        })
        .collect();
    console.table(["動作", "參數", "來源", "JS 實作"], table_rows);

    if parity_ok {
        console.success("Rust 與 JS 的動作表一對一。");
    } else {
        for name in &missing_in_js {
            console.error(format!("{name}：Rust 有定義，但 JS 沒有實作。"));
        }
        for name in &missing_in_rust {
            console.error(format!(
                "{name}：JS 有實作，但 Rust 尚未呼叫 `define_action(\"{name}\", ...)` 登記參數規格。"
            ));
        }
        console.note(
            "修法",
            format!(
                "執行 `{} make:linker-action <name> <key:type…>` 一次補齊兩邊。",
                super::cli()
            ),
        );
    }

    if let Some(checks) = health_checks {
        console.new_line();
        console.info("Linker health —— 系統設定與 cache 檢查");
        let health_rows: Vec<[String; 3]> = checks
            .iter()
            .map(|c| {
                [
                    c.label.clone(),
                    if c.passed { "PASS" } else { "FAIL" }.to_owned(),
                    c.detail.clone(),
                ]
            })
            .collect();
        console.table(["項目", "狀態", "說明"], health_rows);
    }

    Ok(u8::from(!(parity_ok && health_ok)))
}

async fn run_health(
    components: &[linker::LinkerInfo],
    health_user: Option<&str>,
    allow_network_cache: bool,
) -> (Vec<HealthCheck>, bool) {
    use crate::runtime::linker::store;

    let mut checks = Vec::new();
    let mut push = |label: &str, passed: bool, detail: String| {
        checks.push(HealthCheck {
            label: label.to_owned(),
            passed,
            detail,
        });
    };

    push("Stateful idle > 0", store::IDLE > 0, format!("{}s", store::IDLE));
    push(
        "Stateful max lifetime > 0",
        store::MAX_LIFETIME > 0,
        format!("{}s", store::MAX_LIFETIME),
    );
    push(
        "Stateful idle <= max lifetime",
        store::IDLE <= store::MAX_LIFETIME,
        String::new(),
    );
    push(
        "Stateful renew interval < idle",
        store::RENEW_INTERVAL >= 0 && store::RENEW_INTERVAL < store::IDLE,
        format!("{}s", store::RENEW_INTERVAL),
    );

    let app_key = endpoints::app_key();
    let has_key = !app_key.is_empty();
    push(
        "APP_KEY configured",
        has_key,
        if has_key {
            format!("prefix=/{}", endpoints::prefix())
        } else {
            "APP_KEY 為空，端點前綴退回 16 個 0（請執行 laravel key:generate）".to_owned()
        },
    );

    match health_user {
        None => push("Stateless signed URL", true, "SKIP（未提供 --health-user）".to_owned()),
        Some(value) => {
            let valid_id = !value.is_empty() && value.chars().all(|c| c.is_ascii_digit()) && value != "0";
            let stateless_alias = components
                .iter()
                .find(|info| info.mode == linker::LinkerMode::Stateless)
                .map(|info| info.alias);
            if !valid_id {
                push("Stateless signed URL", false, "--health-user 必須是正整數".to_owned());
            } else if let Some(alias) = stateless_alias {
                push("Stateless signed URL", has_key, format!("user #{value}, alias={alias}"));
            } else {
                push(
                    "Stateless signed URL",
                    true,
                    "SKIP（沒有註冊 Stateless 元件）".to_owned(),
                );
            }
        }
    }

    let cache_config = &laravel::config().cache;
    let store_name = cache_config.default.clone();
    let store_cfg = cache_config.stores.get(&store_name);
    let (driver_name, is_external, is_discard) = match store_cfg {
        Some(StoreConfig::Memory) => ("memory", false, false),
        Some(StoreConfig::Database(_)) => ("database", false, false),
        Some(StoreConfig::Redis(_)) => ("redis", true, false),
        Some(StoreConfig::Failover(_)) => ("failover", false, false),
        Some(StoreConfig::Discard) => ("discard", false, true),
        Some(StoreConfig::Custom(_)) => ("custom", true, false),
        Some(_) => ("unknown", true, false),
        None => ("missing", false, true),
    };

    if store_cfg.is_none() {
        push("Cache configuration", false, format!("找不到 store `{store_name}`"));
    } else if is_discard {
        push(
            "Cache store",
            false,
            format!("store={store_name} driver={driver_name}（無法保存 Stateful Linker 狀態）"),
        );
    } else if is_external && !allow_network_cache {
        push(
            "Cache probe",
            false,
            format!("store={store_name} driver={driver_name}（外部連線 store，請確認後加 --allow-network-cache）"),
        );
    } else {
        let probe_key = format!("linker:health:{}", laravel::str::uuid());
        let lock_key = format!("{probe_key}:lock");

        let rw_result = async {
            cache::put(&probe_key, &"ok", 10.seconds()).await?;
            let read: Option<String> = cache::get(&probe_key).await?;
            let _ = cache::forget(&probe_key).await;
            Ok::<bool, laravel::Error>(read.as_deref() == Some("ok"))
        }
        .await;

        match rw_result {
            Ok(true) => push(
                "Cache read/write",
                true,
                format!("store={store_name} driver={driver_name}"),
            ),
            Ok(false) => push("Cache read/write", false, "讀回的值不符".to_owned()),
            Err(error) => push("Cache read/write", false, error.to_string()),
        }

        let lock_result = match cache::lock(&lock_key, 10.seconds()) {
            Ok(lock) => lock.get(async || Ok::<(), laravel::Error>(())).await.map(|_| true),
            Err(error) => Err(error),
        };

        match lock_result {
            Ok(true) => push("Atomic lock", true, String::new()),
            Ok(false) => push("Atomic lock", false, "無法取得鎖".to_owned()),
            Err(error) => push("Atomic lock", false, error.to_string()),
        }
    }

    let all_passed = checks.iter().all(|check| check.passed);
    (checks, all_passed)
}

fn scan_js_actions(base: &Path, console: &mut Console, emit_warnings: bool) -> Vec<String> {
    let mut names = BTreeSet::new();

    let builtin_file = base.join("resources/js/cg/linker/actions.js");
    if let Ok(source) = fs::read_to_string(&builtin_file) {
        let stripped = strip_js_comments(&source);
        for name in extract_call_first_string_arg(&stripped, "register") {
            names.insert(name);
        }
    } else if emit_warnings {
        console.warn("找不到 resources/js/cg/linker/actions.js，跳過內建動作掃描。");
    }

    let js_root = base.join("resources/js");
    if js_root.is_dir() {
        scan_custom_js_dir(&js_root, &js_root.join("cg"), &mut names);
    }

    names.into_iter().collect()
}

fn scan_custom_js_dir(dir: &Path, skip_dir: &Path, names: &mut BTreeSet<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path == skip_dir {
            continue;
        }
        if path.is_dir() {
            scan_custom_js_dir(&path, skip_dir, names);
            continue;
        }
        let ext = path.extension().and_then(|e| e.to_str());
        if !matches!(ext, Some("js" | "mjs" | "ts" | "tsx")) {
            continue;
        }
        if let Ok(source) = fs::read_to_string(&path) {
            let stripped = strip_js_comments(&source);
            for name in extract_call_first_string_arg(&stripped, "registerLinkerAction") {
                names.insert(name);
            }
        }
    }
}

fn strip_js_comments(source: &str) -> String {
    let bytes = source.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    let mut quote: Option<u8> = None;

    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            out.push(b);
            if b == b'\\' && i + 1 < bytes.len() {
                i += 1;
                out.push(bytes[i]);
            } else if b == q {
                quote = None;
            }
            i += 1;
            continue;
        }

        if b == b'\'' || b == b'"' || b == b'`' {
            quote = Some(b);
            out.push(b);
            i += 1;
            continue;
        }

        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }

        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                if bytes[i] == b'\n' {
                    out.push(b'\n');
                }
                i += 1;
            }
            i = (i + 2).min(bytes.len());
            continue;
        }

        out.push(b);
        i += 1;
    }

    String::from_utf8(out).unwrap_or_default()
}

/// Extracts the first string literal argument from calls like `callee('ui.toast', ...)`.
fn extract_call_first_string_arg(source: &str, callee: &str) -> Vec<String> {
    let mut found = Vec::new();
    let needle = format!("{callee}(");
    let mut offset = 0;

    while let Some(rel) = source[offset..].find(&needle) {
        let pos = offset + rel;
        let prev = source[..pos].chars().next_back();
        let valid_boundary = !prev.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '$');
        let after_paren = pos + needle.len();
        if valid_boundary {
            let rest = source[after_paren..].trim_start();
            if let Some(quote) = rest.chars().next().filter(|c| *c == '\'' || *c == '"') {
                let inner = &rest[quote.len_utf8()..];
                if let Some(end) = inner.find(quote) {
                    let arg = &inner[..end];
                    if !arg.is_empty() {
                        found.push(arg.to_owned());
                    }
                }
            }
        }
        offset = after_paren;
    }

    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_js_action_names_ignoring_comments() {
        let js = r#"
            // register('commented.out', () => {});
            /* register('block.comment', () => {}); */
            register('dom.scrollTo', (args) => {});
            other.register('ignored.method', () => {});
            registerLinkerAction('app.spinner', (args) => {});
        "#;
        let stripped = strip_js_comments(js);
        assert_eq!(
            extract_call_first_string_arg(&stripped, "register"),
            vec!["dom.scrollTo"]
        );
        assert_eq!(
            extract_call_first_string_arg(&stripped, "registerLinkerAction"),
            vec!["app.spinner"]
        );
    }
}
