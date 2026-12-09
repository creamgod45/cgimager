use laravel::console::{Console, command};

use super::{base_path, relative_display};
use crate::view_cache::{self as cache, ViewCacheConfig};

/// Compile the CG component calls of all views into the component view cache.
#[command("view:cache")]
pub async fn view_cache(console: &mut Console) -> laravel::Result<u8> {
    if !laravel::config().section::<ViewCacheConfig>().enabled {
        console.warn("CG_VIEW_CACHE=false，元件快取已關閉，略過編譯。");
        return Ok(0);
    }
    let base = base_path();
    let file = cache::path(&base);
    let report = cache::compile(
        &laravel::config().app.resource_path("views"),
        &file,
        crate::jinja::add_functions,
    )?;

    console.table(
        ["Templates", "Component calls", "Cached markups"],
        [[
            report.templates.to_string(),
            report.calls.to_string(),
            report.cached.to_string(),
        ]],
    );
    console.success(format!("元件快取已編譯：{}", relative_display(&base, &file)));
    Ok(0)
}

/// Clear the compiled CG component view cache.
#[command("view:clear")]
pub async fn view_clear(console: &mut Console) -> laravel::Result<u8> {
    let base = base_path();
    let file = cache::path(&base);
    if cache::clear(&file)? {
        console.success(format!("元件快取已清除：{}", relative_display(&base, &file)));
    } else {
        console.info("沒有已編譯的元件快取。");
    }
    Ok(0)
}
