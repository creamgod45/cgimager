use laravel::console::{Console, command};

use crate::catalog::{self, ComponentCategory};

/// List the explicitly registered CG framework components.
#[command("component:list")]
pub async fn component_list(
    /// Filter by catalog category (e.g. primitive, action, field, data).
    #[arg(long)]
    category: Option<String>,
    /// Search id, label, struct, template function, description, or tags.
    #[arg(long)]
    search: Option<String>,
    /// Emit machine-readable JSON.
    #[arg(long)]
    json: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let resolved_category = match category.as_deref().filter(|value| !value.is_empty()) {
        Some(raw) => match raw.parse::<ComponentCategory>() {
            Ok(cat) => Some(cat),
            Err(message) => {
                console.error(message);
                return Ok(1);
            }
        },
        None => None,
    };

    let mut definitions = match search.as_deref().filter(|value| !value.trim().is_empty()) {
        Some(query) => catalog::search(query),
        None => catalog::all(),
    };

    if let Some(cat) = resolved_category {
        definitions.retain(|def| def.category == cat);
    }

    if json {
        console.line(serde_json::to_string_pretty(&definitions)?);
        return Ok(0);
    }

    let rows: Vec<[String; 7]> = definitions
        .iter()
        .map(|def| {
            [
                def.id.clone(),
                def.label.clone(),
                def.category.as_str().to_owned(),
                def.contract.as_str().to_owned(),
                def.template_fn.clone(),
                def.package.clone(),
                def.since.clone(),
            ]
        })
        .collect();

    console.table(
        ["ID", "Label", "Category", "Contract", "Template", "Package", "Since"],
        rows,
    );
    console.info(format!("{} component(s)", definitions.len()));

    Ok(0)
}
