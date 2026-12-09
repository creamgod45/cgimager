use std::fs;

use laravel::console::{Console, command};

use super::writer::{self, WriteOutcome};
use super::{base_path, relative_display, to_camel_case, to_pascal_case, to_snake_case};
use crate::runtime::linker;

/// Create a Linker component in `src/cg/` and register it in `src/cg/mod.rs`.
#[command("make:linker")]
#[allow(clippy::too_many_arguments)]
pub async fn make_linker(
    /// Component struct name, for example Order or OrderItem.
    name: String,
    /// Frontend camelCase alias (`data-linker`); defaults to camelCase of name.
    #[arg(long)]
    alias: Option<String>,
    /// Generate a stateless Linker component instead of stateful.
    #[arg(long)]
    stateless: bool,
    /// Comma-separated exposed methods (`METHODS`).
    #[arg(long, default_value = "submit")]
    methods: String,
    /// Overwrite an existing file.
    #[arg(long)]
    force: bool,
    /// Show the plan without writing any files.
    #[arg(long)]
    dry_run: bool,
    /// Create the file without registering it in `src/cg/mod.rs`.
    #[arg(long)]
    no_register: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let trimmed = name.trim();
    if trimmed.is_empty()
        || !trimmed.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        || !trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        console.error("名稱不能為空，且只能包含英數、連字號與底線並以字母開頭。");
        return Ok(1);
    }

    let base_name = trimmed.strip_suffix("Linker").unwrap_or(trimmed);
    let struct_name = to_pascal_case(base_name);
    if struct_name.is_empty() {
        console.error("名稱不能是空的。");
        return Ok(1);
    }

    let module = to_snake_case(&struct_name);
    let alias = alias
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map_or_else(|| to_camel_case(&struct_name), str::to_owned);

    if !linker::is_valid_alias(&alias) {
        console.error(format!("別名要用 camelCase（小寫開頭、僅英數）：{alias}"));
        return Ok(1);
    }

    let method_list: Vec<String> = methods
        .split(',')
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .map(str::to_owned)
        .collect();
    if method_list.is_empty() {
        console.error("至少要提供一個公開方法（例如 --methods submit）。");
        return Ok(1);
    }
    for method in &method_list {
        if !linker::is_valid_method(method) {
            console.error(format!("方法名稱不合法（僅英數、字母開頭）：{method}"));
            return Ok(1);
        }
    }

    let base = base_path();
    let file_path = base.join("src/cg").join(format!("{module}.rs"));

    if file_path.exists() && !force {
        console.error(format!(
            "{struct_name} 已經存在（{}）。要覆蓋請加 --force。",
            relative_display(&base, &file_path)
        ));
        return Ok(1);
    }

    let mod_line = format!("mod {module};");
    let use_line = format!("pub use {module}::{struct_name};");
    let register_line = format!("cg_component::runtime::linker::register::<{struct_name}>();");

    if dry_run {
        console.info("--dry-run：什麼都沒寫。實際會做的是：");
        console.line(format!("建立：{}", relative_display(&base, &file_path)));
        console.line(format!(
            "模式：{}（alias = `{alias}`，methods = {}）",
            if stateless { "stateless" } else { "stateful" },
            method_list.join(", ")
        ));
        if !no_register {
            console.line(format!("註冊：{register_line}"));
        }
        return Ok(0);
    }

    if let Some(parent) = file_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(
        &file_path,
        render_component(&struct_name, &alias, stateless, &method_list),
    )?;
    console.success(format!("已建立 {}", relative_display(&base, &file_path)));

    if no_register {
        return Ok(0);
    }

    let mod_path = base.join("src/cg/mod.rs");
    if !mod_path.is_file() {
        console.warn(format!(
            "找不到 {}，請手動註冊：\n  {mod_line}\n  {use_line}\n  {register_line}",
            relative_display(&base, &mod_path)
        ));
        return Ok(0);
    }

    let mut missing = false;
    if writer::insert_before(&mod_path, "// make:linker:mod", &mod_line, &mod_line)? == WriteOutcome::MissingMarker {
        console.warn(format!(
            "在 src/cg/mod.rs 找不到 `// make:linker:mod`，請手動加入：{mod_line}"
        ));
        missing = true;
    }
    if writer::insert_before(&mod_path, "// make:linker:use", &use_line, &use_line)? == WriteOutcome::MissingMarker {
        console.warn(format!(
            "在 src/cg/mod.rs 找不到 `// make:linker:use`，請手動加入：{use_line}"
        ));
        missing = true;
    }

    match writer::insert_before(&mod_path, "// make:linker", &register_line, &register_line)? {
        WriteOutcome::Created => console.info(format!("已註冊別名 `{alias}`（{struct_name}）。")),
        WriteOutcome::Exists => console.info(format!("`{struct_name}` 已經註冊過，沒有動 src/cg/mod.rs。")),
        WriteOutcome::MissingMarker => {
            console.warn(format!(
                "在 src/cg/mod.rs 找不到 `// make:linker` 標記，沒有自動註冊。\n請手動貼進 register()：{register_line}"
            ));
            missing = true;
        }
    }

    if !missing {
        console.note(
            "下一步",
            format!("執行 `{} linker:list --methods` 確認註冊與公開方法。", super::cli()),
        );
    }

    Ok(0)
}

fn render_component(struct_name: &str, alias: &str, stateless: bool, methods: &[String]) -> String {
    let methods_literal = methods
        .iter()
        .map(|m| format!("\"{m}\""))
        .collect::<Vec<_>>()
        .join(", ");

    let arms = methods
        .iter()
        .map(|m| {
            format!(
                "            \"{m}\" => {{\n                // TODO: 驗證 _args 並執行業務邏輯\n                Ok(LinkerResponse::ok().then(Action::toast(\"success\", \"已完成 {m}\")))\n            }}"
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    if stateless {
        format!(
            r#"//! Stateless Linker component `{struct_name}` (`data-linker="{alias}"`).

use cg_component::runtime::linker::{{
    Action, Args, LinkerComponent, LinkerContext, LinkerMode, LinkerResponse,
}};
use serde::{{Deserialize, Serialize}};

#[derive(Default, Serialize, Deserialize)]
pub struct {struct_name};

impl LinkerComponent for {struct_name} {{
    const ALIAS: &'static str = "{alias}";
    const MODE: LinkerMode = LinkerMode::Stateless;
    const METHODS: &'static [&'static str] = &[{methods_literal}];

    async fn call(
        &mut self,
        _context: &LinkerContext,
        method: &str,
        _args: Args,
    ) -> laravel::Result<LinkerResponse> {{
        match method {{
{arms}
            _ => unreachable!("METHODS lists every exposed method"),
        }}
    }}
}}
"#
        )
    } else {
        format!(
            r#"//! Stateful Linker component `{struct_name}` (`data-linker="{alias}"`).

use cg_component::runtime::linker::{{Action, Args, LinkerComponent, LinkerContext, LinkerResponse}};
use serde::{{Deserialize, Serialize}};

#[derive(Default, Serialize, Deserialize)]
pub struct {struct_name} {{
    // TODO: 定義需要保存在伺服器的狀態欄位
}}

impl LinkerComponent for {struct_name} {{
    const ALIAS: &'static str = "{alias}";
    const METHODS: &'static [&'static str] = &[{methods_literal}];

    async fn mount(&mut self, _context: &LinkerContext, _params: &Args) -> laravel::Result<()> {{
        Ok(())
    }}

    async fn call(
        &mut self,
        _context: &LinkerContext,
        method: &str,
        _args: Args,
    ) -> laravel::Result<LinkerResponse> {{
        match method {{
{arms}
            _ => unreachable!("METHODS lists every exposed method"),
        }}
    }}
}}
"#
        )
    }
}
