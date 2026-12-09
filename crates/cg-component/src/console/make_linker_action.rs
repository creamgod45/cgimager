use laravel::console::{Console, command};

use super::writer::{self, WriteOutcome};
use super::{base_path, relative_display, to_snake_case};
use crate::runtime::linker::{ACTION_TYPES, is_valid_action_name, is_valid_action_type, is_valid_arg_name};

/// Scaffold a named Linker action on both the Rust (`src/cg/actions.rs`) and JS (`resources/js/cg-linker-actions.js`) sides.
#[command("make:linker-action")]
pub async fn make_linker_action(
    /// Action name in `namespace.action` format, for example `app.spinner`.
    name: String,
    /// Argument specs as `key:type` (append `?` for optional), e.g. `target:string` `on:bool?`.
    args: Vec<String>,
    /// Show the plan without writing any files.
    #[arg(long)]
    dry_run: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let name = name.trim();
    if !is_valid_action_name(name) {
        console.error(format!(
            "動作名稱要用 namespace.action 形式（小寫命名空間 + 點）：{name}"
        ));
        return Ok(1);
    }

    let parsed_args = match parse_args(&args) {
        Ok(parsed) => parsed,
        Err(message) => {
            console.error(message);
            return Ok(1);
        }
    };

    let rust_register = render_rust_register(name, &parsed_args);
    let rust_helper = render_rust_helper(name, &parsed_args);
    let js_snippet = render_js_action(name, &parsed_args);

    let base = base_path();
    let rust_path = base.join("src/cg/actions.rs");
    let js_path = base.join("resources/js/cg-linker-actions.js");

    if dry_run {
        console.info("--dry-run：什麼都沒寫。實際會做的是：");
        console.line(format!(
            "Rust 規格 ({})：{rust_register}",
            relative_display(&base, &rust_path)
        ));
        console.new_line();
        console.line(&rust_helper);
        console.new_line();
        console.line(format!("JS 實作 ({})：", relative_display(&base, &js_path)));
        console.line(&js_snippet);
        return Ok(0);
    }

    let mut failed = false;

    if !rust_path.is_file() {
        console.error(format!("找不到 Rust 動作檔：{}", relative_display(&base, &rust_path)));
        failed = true;
    } else {
        let reg_outcome = writer::insert_before(
            &rust_path,
            "// make:linker-action:register",
            &rust_register,
            &format!("define_action(\"{name}\""),
        )?;
        let helper_outcome = writer::insert_before(
            &rust_path,
            "// make:linker-action",
            &rust_helper,
            &format!("Action::new(\"{name}\""),
        )?;

        report_outcome(
            console,
            "Rust 參數規格",
            &relative_display(&base, &rust_path),
            reg_outcome,
            &rust_register,
        );
        report_outcome(
            console,
            "Rust 輔助函式",
            &relative_display(&base, &rust_path),
            helper_outcome,
            &rust_helper,
        );
        if reg_outcome == WriteOutcome::MissingMarker || helper_outcome == WriteOutcome::MissingMarker {
            failed = true;
        }
    }

    if !js_path.is_file() {
        console.error(format!("找不到 JS 動作檔：{}", relative_display(&base, &js_path)));
        failed = true;
    } else {
        let js_outcome = writer::insert_before(
            &js_path,
            "// make:linker-action",
            &js_snippet,
            &format!("registerLinkerAction('{name}'"),
        )?;
        report_outcome(
            console,
            "JS 實作",
            &relative_display(&base, &js_path),
            js_outcome,
            &js_snippet,
        );
        if js_outcome == WriteOutcome::MissingMarker {
            failed = true;
        }
    }

    if failed {
        console.warn(format!(
            "兩邊要一對一。補上標記或手動貼上後，用 `{} linker:list` 確認。",
            super::cli()
        ));
        return Ok(1);
    }

    console.note(
        "下一步",
        format!(
            "把 TODO 補完，然後執行 `{} linker:list` 驗證 Rust 與 JS 一對一。",
            super::cli()
        ),
    );
    Ok(0)
}

fn parse_args(raw_args: &[String]) -> Result<Vec<(String, String)>, String> {
    let mut out = Vec::with_capacity(raw_args.len());
    for raw in raw_args {
        let Some((key, kind)) = raw.split_once(':') else {
            return Err(format!("參數要寫成 key:type，收到：{raw}"));
        };
        let key = key.trim();
        let kind = kind.trim();
        if !is_valid_arg_name(key) {
            return Err(format!("參數名不合法：{key}"));
        }
        if !is_valid_action_type(kind) {
            return Err(format!(
                "不認得的型別 {kind}（可用：{}，後面加 ? 代表可省略）",
                ACTION_TYPES.join(" ")
            ));
        }
        out.push((key.to_owned(), kind.to_owned()));
    }
    Ok(out)
}

fn render_rust_register(name: &str, args: &[(String, String)]) -> String {
    if args.is_empty() {
        return format!("define_action(\"{name}\", &[]);");
    }
    let spec = args
        .iter()
        .map(|(k, v)| format!("(\"{k}\", \"{v}\")"))
        .collect::<Vec<_>>()
        .join(", ");
    format!("define_action(\"{name}\", &[{spec}]);")
}

fn render_rust_helper(name: &str, args: &[(String, String)]) -> String {
    let fn_name = to_snake_case(&name.replace('.', "_"));
    let params = args
        .iter()
        .map(|(key, kind)| format!("{}: {}", to_snake_case(key), rust_param_type(kind)))
        .collect::<Vec<_>>()
        .join(", ");

    let mut body_lines = vec!["let mut payload = serde_json::Map::new();".to_owned()];
    for (key, kind) in args {
        let var = to_snake_case(key);
        if kind.ends_with('?') {
            body_lines.push(format!(
                "if let Some(value) = {var} {{\n        payload.insert(\"{key}\".into(), serde_json::json!(value));\n    }}"
            ));
        } else {
            body_lines.push(format!("payload.insert(\"{key}\".into(), serde_json::json!({var}));"));
        }
    }
    body_lines.push(format!(
        "Action::new(\"{name}\", serde_json::Value::Object(payload)).expect(\"{name} arguments\")"
    ));

    let body = body_lines
        .into_iter()
        .map(|line| format!("    {line}"))
        .collect::<Vec<_>>()
        .join("\n");

    format!("#[must_use]\npub fn {fn_name}({params}) -> Action {{\n{body}\n}}\n")
}

fn rust_param_type(kind: &str) -> &'static str {
    let optional = kind.ends_with('?');
    let base = kind.trim_end_matches('?');
    match (base, optional) {
        ("string", false) => "&str",
        ("string", true) => "Option<&str>",
        ("int", false) => "i64",
        ("int", true) => "Option<i64>",
        ("number", false) => "f64",
        ("number", true) => "Option<f64>",
        ("bool", false) => "bool",
        ("bool", true) => "Option<bool>",
        (_, false) => "serde_json::Value",
        (_, true) => "Option<serde_json::Value>",
    }
}

fn render_js_action(name: &str, args: &[(String, String)]) -> String {
    let spec = if args.is_empty() {
        "none".to_owned()
    } else {
        args.iter()
            .map(|(k, v)| format!("{k}:{v}"))
            .collect::<Vec<_>>()
            .join(", ")
    };

    format!(
        "// args: {spec}\nregisterLinkerAction('{name}', (args, context) => {{\n    // TODO: 實作 {name}\n    void args;\n    void context;\n}});\n"
    )
}

fn report_outcome(console: &mut Console, label: &str, relative: &str, outcome: WriteOutcome, snippet: &str) {
    match outcome {
        WriteOutcome::Created => console.info(format!("{label}：已寫入 {relative}")),
        WriteOutcome::Exists => console.info(format!("{label}：{relative}（已經有了，沒有動）")),
        WriteOutcome::MissingMarker => {
            console.warn(format!("{label}：在 {relative} 找不到標記，沒有自動寫入。"));
            console.line(snippet);
        }
    }
}
