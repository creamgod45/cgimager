//! Validation errors and old input of the previous request, read by every field on its own, as
//! PHP `Field::resolvedError()` / `oldValue()` read `session('errors')` and `getOldInput()`.
//!
//! [`share_form_state`] (registered by [`CgServiceProvider`](crate::CgServiceProvider)) copies what
//! a failed validation flashed into the request's context, so fields rendered anywhere in that
//! request — a handler's builder or a template — find it without being passed the request.

use laravel::context::{self, Context};
use laravel::http::{Next, Request, Response, middleware};
use serde_json::{Map, Value};

const KEY: &str = "cg_component.form_state";
const LOCALE_KEY: &str = "cg_component.locale";
const DEFAULT_BAG: &str = "default";

/// Web middleware: shares the session's flashed `errors` and `_old_input` with the fields, and its
/// `locale` with the components that have labels of their own (FileDrop).
#[middleware]
pub async fn share_form_state(request: Request, next: Next) -> Response {
    if let Ok(session) = request.session() {
        let errors = session.get::<Map<String, Value>>("errors").unwrap_or_default();
        let old = session.get::<Map<String, Value>>("_old_input").unwrap_or_default();
        if !errors.is_empty() || !old.is_empty() {
            context::add_hidden(KEY, serde_json::json!({ "errors": errors, "old": old }));
        }
        if let Some(locale) = session.get::<String>("locale") {
            context::add_hidden(LOCALE_KEY, locale);
        }
    }
    next.run(request).await
}

/// The session's `locale`, which the application's language switch writes.
pub(crate) fn session_locale() -> Option<String> {
    Context::current()?;
    context::get_hidden::<String>(LOCALE_KEY)
}

fn shared() -> Option<Value> {
    Context::current()?;
    context::get_hidden::<Value>(KEY)
}

/// `user[email]` → `user.email`, `tags[]` → `tags`: the dot path Laravel keys errors and old input by.
pub(crate) fn input_path(name: &str) -> String {
    name.replace("[]", "").replace('[', ".").replace(']', "")
}

/// The field's first validation message in `bag` (`None` = the default form).
pub(crate) fn error(name: &str, bag: Option<&str>) -> Option<String> {
    let shared = shared()?;
    shared
        .get("errors")?
        .get(bag.unwrap_or(DEFAULT_BAG))?
        .get(input_path(name))?
        .as_array()?
        .first()?
        .as_str()
        .filter(|message| !message.is_empty())
        .map(str::to_owned)
}

/// What the user submitted for the field before validation sent them back.
pub(crate) fn old(name: &str) -> Option<Value> {
    let shared = shared()?;
    let mut value = shared.get("old")?;
    for segment in input_path(name).split('.') {
        value = match value {
            Value::Object(map) => map.get(segment)?,
            Value::Array(items) => items.get(segment.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    (!value.is_null()).then(|| value.clone())
}

/// Old input as text, for single-value controls.
pub(crate) fn old_text(name: &str) -> Option<String> {
    match old(name)? {
        Value::String(text) => Some(text),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(if flag { "1" } else { "0" }.to_owned()),
        _ => None,
    }
}

/// Old input as a list of texts, for multi-select controls.
pub(crate) fn old_texts(name: &str) -> Option<Vec<String>> {
    match old(name)? {
        Value::Array(items) => Some(
            items
                .iter()
                .filter_map(|item| match item {
                    Value::String(text) => Some(text.clone()),
                    Value::Number(number) => Some(number.to_string()),
                    _ => None,
                })
                .collect(),
        ),
        _ => old_text(name).map(|text| vec![text]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_html_names_to_dot_paths() {
        assert_eq!(input_path("email"), "email");
        assert_eq!(input_path("user[email]"), "user.email");
        assert_eq!(input_path("tags[]"), "tags");
        assert_eq!(input_path("items[0][name]"), "items.0.name");
    }

    #[test]
    fn reads_nothing_outside_a_request() {
        assert_eq!(error("email", None), None);
        assert_eq!(old("email"), None);
    }
}
