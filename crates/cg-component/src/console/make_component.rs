use std::fs;

use laravel::console::{Console, command};

use super::writer::{self, WriteOutcome};
use super::{base_path, relative_display, to_kebab_case, to_pascal_case, to_snake_case};
use crate::catalog::{self, ComponentCategory, ComponentContract};

/// Create a CG component Rust builder and register it explicitly in the catalog.
#[command("make:component")]
#[allow(clippy::too_many_arguments)]
pub async fn make_component(
    /// Component struct name, for example MetricCard.
    name: String,
    /// Component contract: component, field, or action.
    #[arg(long = "type", default_value = "component")]
    kind: String,
    /// Stable Catalog id; defaults to kebab-case struct name.
    #[arg(long)]
    id: Option<String>,
    /// Catalog label; defaults to struct name.
    #[arg(long)]
    label: Option<String>,
    /// Catalog category; inferred for field and action.
    #[arg(long)]
    category: Option<String>,
    /// Replace an existing component source file.
    #[arg(long)]
    force: bool,
    /// Show the plan without writing files.
    #[arg(long)]
    dry_run: bool,
    /// Create the file without editing lib.rs or catalog.rs.
    #[arg(long)]
    no_register: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let spec = match resolve_spec(&name, &kind, id.as_deref(), label.as_deref(), category.as_deref()) {
        Ok(spec) => spec,
        Err(message) => {
            console.error(message);
            return Ok(1);
        }
    };

    let base = base_path();
    let crate_src = base.join("crates/cg-component/src");
    let file_path = crate_src.join(format!("{}.rs", spec.module));

    if !force && file_path.exists() {
        console.error(format!(
            "Component [{}] 已存在（{}）；確認後使用 --force。",
            spec.struct_name,
            relative_display(&base, &file_path)
        ));
        return Ok(1);
    }

    let catalog_snippet = render_catalog_entry(&spec);

    if dry_run {
        console.info("--dry-run：不會寫入任何檔案。");
        console.line(format!("建立：{}", relative_display(&base, &file_path)));
        if no_register {
            console.line("Catalog：略過");
        } else {
            console.line(format!(
                "lib.rs：mod {}; / pub use {}::{};",
                spec.module, spec.module, spec.struct_name
            ));
            console.line(format!("Catalog：\n{catalog_snippet}"));
        }
        return Ok(0);
    }

    if let Some(parent) = file_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&file_path, render_component_source(&spec))?;
    console.success(format!("已建立 {}", relative_display(&base, &file_path)));

    if no_register {
        return Ok(0);
    }

    let mut missing_marker = false;

    let lib_path = crate_src.join("lib.rs");
    if lib_path.is_file() {
        let mod_line = format!("mod {};", spec.module);
        let use_line = format!("pub use {}::{};", spec.module, spec.struct_name);
        if writer::insert_before(&lib_path, "// make:component:mod", &mod_line, &mod_line)?
            == WriteOutcome::MissingMarker
        {
            console.warn(format!(
                "在 {} 找不到 `// make:component:mod` 標記，請手動加入：{mod_line}",
                relative_display(&base, &lib_path)
            ));
            missing_marker = true;
        }
        if writer::insert_before(&lib_path, "// make:component:use", &use_line, &use_line)?
            == WriteOutcome::MissingMarker
        {
            console.warn(format!(
                "在 {} 找不到 `// make:component:use` 標記，請手動加入：{use_line}",
                relative_display(&base, &lib_path)
            ));
            missing_marker = true;
        }
    }

    let catalog_path = crate_src.join("catalog.rs");
    if catalog_path.is_file() {
        let duplicate = format!("id: \"{}\"", spec.id);
        match writer::insert_before(&catalog_path, "// make:component", &catalog_snippet, &duplicate)? {
            WriteOutcome::Created => console.info(format!("已註冊 Catalog id [{}]。", spec.id)),
            WriteOutcome::Exists => console.info(format!("Catalog id [{}] 已存在。", spec.id)),
            WriteOutcome::MissingMarker => {
                console.warn(format!(
                    "在 {} 找不到 `// make:component` 標記，元件已建立但未註冊。",
                    relative_display(&base, &catalog_path)
                ));
                console.line(&catalog_snippet);
                missing_marker = true;
            }
        }
    }

    console.note(
        "下一步",
        format!(
            "1. 在 crates/cg-component/src/jinja.rs 註冊樣板函式 `{}`\n2. 在 crates/cg-component/tests/php_parity.rs 補上 PHP snapshot 比對測試\n3. 執行 `{} component:lint`",
            spec.template_fn,
            super::cli()
        ),
    );

    Ok(u8::from(missing_marker))
}

struct ComponentSpec {
    struct_name: String,
    module: String,
    id: String,
    template_fn: String,
    label: String,
    contract: ComponentContract,
    category: ComponentCategory,
}

fn resolve_spec(
    raw_name: &str,
    raw_kind: &str,
    raw_id: Option<&str>,
    raw_label: Option<&str>,
    raw_category: Option<&str>,
) -> Result<ComponentSpec, String> {
    let trimmed = raw_name.trim();
    if !trimmed.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        || !trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err("Component name 只接受英數、連字號與底線，且必須以字母開頭。".to_owned());
    }

    let struct_name = to_pascal_case(trimmed);
    let module = to_snake_case(&struct_name);
    let contract: ComponentContract = raw_kind.parse()?;

    let id = raw_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map_or_else(|| to_kebab_case(&struct_name), str::to_owned);
    if !catalog::is_valid_id(&id) {
        return Err(format!("Component id 不合法 [{id}]。"));
    }

    let label = raw_label
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map_or_else(|| struct_name.clone(), str::to_owned);
    if label.contains('"') || label.chars().any(|c| c.is_control()) {
        return Err("Component label 不可包含雙引號或控制字元。".to_owned());
    }

    let default_category = match contract {
        ComponentContract::Field => ComponentCategory::Field,
        ComponentContract::Action => ComponentCategory::Action,
        ComponentContract::Component => ComponentCategory::Content,
    };
    let category = match raw_category.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => value.parse::<ComponentCategory>()?,
        None => default_category,
    };

    if (contract == ComponentContract::Field && category != ComponentCategory::Field)
        || (contract == ComponentContract::Action && category != ComponentCategory::Action)
    {
        return Err(format!(
            "Component type [{}] 必須使用 {} category。",
            contract.as_str(),
            default_category.as_str()
        ));
    }

    let template_fn = format!("cg_{}", id.replace('-', "_"));

    Ok(ComponentSpec {
        struct_name,
        module,
        id,
        template_fn,
        label,
        contract,
        category,
    })
}

fn render_component_source(spec: &ComponentSpec) -> String {
    let struct_name = &spec.struct_name;
    let id = &spec.id;
    format!(
        r#"//! `{struct_name}` component (id: `{id}`).

use crate::attributes::{{AttributeValue, Attributes}};
use crate::html::Content;
use crate::Component;

#[derive(Clone, Debug)]
pub struct {struct_name} {{
    content: Content,
    attributes: Attributes,
}}

impl {struct_name} {{
    #[must_use]
    pub fn new(content: impl Into<Content>) -> Self {{
        Self {{
            content: content.into(),
            attributes: Attributes::default(),
        }}
    }}

    #[must_use]
    pub fn attr(mut self, name: &str, value: impl Into<AttributeValue>) -> Self {{
        self.attributes.set(name, value);
        self
    }}

    #[must_use]
    pub fn attributes(mut self, attributes: Attributes) -> Self {{
        self.attributes = attributes;
        self
    }}
}}

impl Component for {struct_name} {{
    fn write_html(&self, html: &mut String) {{
        let start = html.len();
        let defaults = ["cg-{id}"];
        let mut attrs = self.attributes.clone();
        attrs.set("data-component", "{id}");

        html.push_str("<div");
        html.push_str(&attrs.render(&defaults));
        html.push_str("><div class=\"cg-{id}__content\">");
        self.content.write_html(html);
        html.push_str("</div></div>");
        crate::slots::apply(self, html, start);
    }}

    fn slot_error(&self) -> Option<String> {{
        crate::slots::unknown(self)
    }}
}}

// Inner layers that take extra classes: `.slot_class("content", "p-4")`.
impl crate::Slotted for {struct_name} {{
    const NAME: &'static str = "{struct_name}";
    const ROOT: &'static str = "cg-{id}";
    const SLOTS: &'static [crate::Slot] = &[("content", "cg-{id}__content")];

    fn slot_attributes(&self) -> &Attributes {{
        &self.attributes
    }}

    fn slot_attributes_mut(&mut self) -> &mut Attributes {{
        &mut self.attributes
    }}
}}

impl {struct_name} {{
    /// Appends classes (usually Tailwind utilities) to one inner layer; `Self::SLOTS` lists them.
    ///
    /// # Panics
    ///
    /// Panics when `slot` isn't one of this component's slots.
    #[must_use]
    pub fn slot_class(self, slot: &str, classes: &str) -> Self {{
        crate::Slotted::slot_class(self, slot, classes)
    }}
}}

#[cfg(test)]
mod tests {{
    use super::*;

    #[test]
    fn renders_default_markup() {{
        let rendered = {struct_name}::new("Hello").render();
        assert!(rendered.as_str().contains("cg-{id}"));
        assert!(rendered.as_str().contains("data-component=\"{id}\""));
    }}

    #[test]
    fn slot_classes_reach_the_content() {{
        let rendered = {struct_name}::new("Hello").slot_class("content", "p-4").render();
        assert!(rendered.as_str().contains("<div class=\"cg-{id}__content p-4\">Hello</div>"));
    }}
}}
"#
    )
}

fn render_catalog_entry(spec: &ComponentSpec) -> String {
    format!(
        "BuiltinSpec {{\n    id: \"{}\",\n    struct_name: \"{}\",\n    module: \"{}\",\n    template_fn: \"{}\",\n    label: \"{}\",\n    category: ComponentCategory::{},\n    contract: ComponentContract::{},\n    description: \"TODO: 補充元件說明。\",\n    tags: &[],\n    since: \"0.1.0\",\n}},",
        spec.id,
        spec.struct_name,
        spec.module,
        spec.template_fn,
        spec.label,
        spec.category.variant_name(),
        spec.contract.variant_name(),
    )
}
