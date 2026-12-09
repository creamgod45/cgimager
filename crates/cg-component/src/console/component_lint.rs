use laravel::console::{Console, command};

use super::base_path;
use crate::catalog;

/// Audit Component Catalog coverage, contracts, source files, and template functions.
#[command("component:lint")]
pub async fn component_lint(
    /// Emit machine-readable JSON.
    #[arg(long)]
    json: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let report = catalog::audit(&base_path());

    if json {
        console.line(serde_json::to_string_pretty(&report)?);
    } else {
        for error in &report.errors {
            console.error(error);
        }
        for warning in &report.warnings {
            console.warn(warning);
        }

        console.table(
            ["Registered", "Discovered", "Errors", "Warnings"],
            [[
                report.stats.registered.to_string(),
                report.stats.discovered.to_string(),
                report.stats.errors.to_string(),
                report.stats.warnings.to_string(),
            ]],
        );

        if report.errors.is_empty() && report.warnings.is_empty() {
            console.success("Component Catalog 稽核通過。");
        }
    }

    Ok(u8::from(!report.errors.is_empty()))
}
