//! Package CLI commands for `cg-component`, registered via [`crate::CgServiceProvider`].

mod component_lint;
mod component_list;
mod linker_list;
mod make_component;
mod make_file_drop;
mod make_linker;
mod make_linker_action;
mod view_cache;
pub(crate) mod writer;

use std::path::Path;

pub(crate) fn base_path() -> std::path::PathBuf {
    laravel::config().app.base_path.clone()
}

/// How the user ran this command, for the commands that hints tell them to run next: the
/// Laravel CLI under whatever name it was installed as (`laravel`, `laravel-rust`), or
/// `cargo run --`. Shells put the invoked program's path in `_`, and the CLI passes it on.
pub(crate) fn cli() -> String {
    cli_from(std::env::var("_").ok().as_deref())
}

fn cli_from(invoked: Option<&str>) -> String {
    let program = invoked
        .and_then(|path| Path::new(path).file_stem())
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    if program.starts_with("laravel") {
        program.to_owned()
    } else if program == "cargo" {
        "cargo run --".to_owned()
    } else {
        "laravel".to_owned()
    }
}

pub(crate) fn relative_display(base: &Path, path: &Path) -> String {
    path.strip_prefix(base).unwrap_or(path).display().to_string()
}

/// Splits `OrderItem`, `order_item`, or `order-item` into lowercase word tokens.
pub(crate) fn split_words(input: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let chars: Vec<char> = input.chars().collect();

    for (index, &ch) in chars.iter().enumerate() {
        if !ch.is_ascii_alphanumeric() {
            if !current.is_empty() {
                words.push(std::mem::take(&mut current));
            }
            continue;
        }
        let prev_is_lower = index > 0 && chars[index - 1].is_ascii_lowercase();
        let next_is_lower = index + 1 < chars.len() && chars[index + 1].is_ascii_lowercase();
        let prev_is_upper = index > 0 && chars[index - 1].is_ascii_uppercase();
        if ch.is_ascii_uppercase() && !current.is_empty() && (prev_is_lower || (prev_is_upper && next_is_lower)) {
            words.push(std::mem::take(&mut current));
        }
        current.push(ch.to_ascii_lowercase());
    }
    if !current.is_empty() {
        words.push(current);
    }
    words
}

pub(crate) fn to_pascal_case(input: &str) -> String {
    split_words(input)
        .into_iter()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
            }
        })
        .collect()
}

pub(crate) fn to_camel_case(input: &str) -> String {
    let mut words = split_words(input).into_iter();
    let Some(first) = words.next() else {
        return String::new();
    };
    let mut out = first;
    for word in words {
        let mut chars = word.chars();
        if let Some(ch) = chars.next() {
            out.push(ch.to_ascii_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

pub(crate) fn to_snake_case(input: &str) -> String {
    split_words(input).join("_")
}

pub(crate) fn to_kebab_case(input: &str) -> String {
    split_words(input).join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_name_the_cli_the_user_ran() {
        assert_eq!(cli_from(Some("/Users/me/.laravel/bin/laravel-rust")), "laravel-rust");
        assert_eq!(cli_from(Some("/Users/me/.laravel/bin/laravel")), "laravel");
        assert_eq!(cli_from(Some("/Users/me/.cargo/bin/cargo")), "cargo run --");
        assert_eq!(cli_from(Some("/bin/zsh")), "laravel");
        assert_eq!(cli_from(None), "laravel");
    }

    #[test]
    fn converts_identifier_cases() {
        assert_eq!(to_pascal_case("metric-card"), "MetricCard");
        assert_eq!(to_pascal_case("purchase_order"), "PurchaseOrder");
        assert_eq!(to_camel_case("PurchaseOrder"), "purchaseOrder");
        assert_eq!(to_snake_case("MetricCard"), "metric_card");
        assert_eq!(to_kebab_case("MetricCard"), "metric-card");
    }
}
