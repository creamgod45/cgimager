//! Shared form field state and wrapper markup, ported from PHP `App\Component\Field\Field`.

use std::fmt::Write;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::button::{LinkerCall, validate_state_key};
use crate::html::{Content, escape, is_valid_html_id, slug};
use crate::label::Label;

/// Shared configuration for every form field component (`TextInput`, `Select`, `Checkbox`, …).
#[derive(Clone, Debug)]
pub struct FieldBase {
    pub name: String,
    pub label: Option<Content>,
    pub field_id: Option<String>,
    pub helper_text: Option<String>,
    pub error_message: Option<String>,
    /// The named form whose errors this field shows (PHP `errorBag`); `None` is the default form.
    pub error_bag: Option<String>,
    pub required: bool,
    pub disabled: bool,
    pub read_only: bool,
    pub attributes: Attributes,
}

impl FieldBase {
    /// Creates a new field base, validating `name` against PHP's `Field::__construct` rule.
    ///
    /// # Panics
    ///
    /// Panics when `name` is not a valid form field name.
    #[must_use]
    pub fn new(name: impl Into<String>, label: Option<Content>) -> Self {
        let name = name.into();
        assert!(is_valid_field_name(&name), "Field name 不合法 [{name}]。");
        Self {
            name,
            label,
            field_id: None,
            helper_text: None,
            error_message: None,
            error_bag: None,
            required: false,
            disabled: false,
            read_only: false,
            attributes: Attributes::default(),
        }
    }

    /// Sets an explicit HTML `id` on the control.
    ///
    /// # Panics
    ///
    /// Panics when `id` is not a valid HTML id.
    pub fn set_id(&mut self, id: impl Into<String>) {
        let id = id.into();
        assert!(is_valid_html_id(&id), "Field id 不合法 [{id}]。");
        self.field_id = Some(id);
    }

    /// Sets `data-state-bind` for client state binding.
    ///
    /// # Panics
    ///
    /// Panics when `key` is not a valid state key.
    pub fn set_state(&mut self, key: &str) {
        if let Err(message) = validate_state_key(key) {
            panic!("{message}");
        }
        self.attributes.set("data-state-bind", key);
    }

    /// Sets a single Linker binding (`data-linker-bind`) on this field.
    ///
    /// # Panics
    ///
    /// Panics when `call` breaks PHP's `@linkerBind` rules.
    pub fn set_linker_call(&mut self, call: LinkerCall) {
        let value = LinkerCall::encode_bindings(&[call]).unwrap_or_else(|message| panic!("{message}"));
        self.attributes.set("data-linker-bind", value);
    }

    /// Sets one or more Linker bindings (`data-linker-bind`, PHP `@linkerBind`) on this field.
    ///
    /// # Panics
    ///
    /// Panics when `bindings` is empty or any entry breaks PHP's `@linkerBind` rules.
    pub fn set_linker_bind(&mut self, bindings: impl IntoIterator<Item = LinkerCall>) {
        let calls: Vec<LinkerCall> = bindings.into_iter().collect();
        let value = LinkerCall::encode_bindings(&calls).unwrap_or_else(|message| panic!("{message}"));
        self.attributes.set("data-linker-bind", value);
    }

    #[must_use]
    pub fn resolved_id(&self) -> String {
        self.field_id
            .clone()
            .unwrap_or_else(|| format!("cg-field-{}", slug(&self.name)))
    }

    #[must_use]
    pub fn helper_id(&self) -> Option<String> {
        self.helper_text
            .as_deref()
            .filter(|text| !text.is_empty())
            .map(|_| format!("{}-help", self.resolved_id()))
    }

    /// The explicit [`error`](Self::error_message), else the validation error the previous
    /// request flashed for this field (PHP `Field::resolvedError`).
    #[must_use]
    pub fn resolved_error(&self) -> Option<String> {
        match self.error_message.as_deref().filter(|text| !text.is_empty()) {
            Some(message) => Some(message.to_owned()),
            None => crate::form_state::error(&self.name, self.error_bag.as_deref()),
        }
    }

    /// The submitted value the previous request flashed for this field (PHP `Field::oldValue`).
    #[must_use]
    pub fn old_text(&self) -> Option<String> {
        crate::form_state::old_text(&self.name)
    }

    /// Like [`old_text`](Self::old_text), for fields that submit several values.
    #[must_use]
    pub fn old_texts(&self) -> Option<Vec<String>> {
        crate::form_state::old_texts(&self.name)
    }

    #[must_use]
    pub fn error_id(&self) -> Option<String> {
        self.resolved_error().map(|_| format!("{}-error", self.resolved_id()))
    }

    #[must_use]
    pub fn described_by(&self) -> Option<String> {
        let mut ids = Vec::new();
        if let Some(id) = self.helper_id() {
            ids.push(id);
        }
        if let Some(id) = self.error_id() {
            ids.push(id);
        }
        if ids.is_empty() { None } else { Some(ids.join(" ")) }
    }

    #[must_use]
    pub fn has_error(&self) -> bool {
        self.resolved_error().is_some()
    }

    /// Writes `<div class="cg-field [has-error]" data-field="...">` and optional `<label>`.
    pub fn write_wrapper_start(&self, html: &mut String, extra_wrapper_class: &str, render_label: bool) {
        html.push_str("<div class=\"cg-field");
        if !extra_wrapper_class.is_empty() {
            html.push(' ');
            html.push_str(extra_wrapper_class);
        }
        if self.has_error() {
            html.push_str(" has-error");
        }
        let _ = write!(html, "\" data-field=\"{}\">", escape(&self.name));

        if render_label && let Some(label) = &self.label {
            Label::new(label.clone())
                .for_id(self.resolved_id())
                .required(self.required)
                .write_html(html);
        }
    }

    /// Writes optional helper text, error message, and closing `</div>`.
    pub fn write_wrapper_end(&self, html: &mut String) {
        if let Some(helper) = self.helper_text.as_deref().filter(|t| !t.is_empty())
            && let Some(helper_id) = self.helper_id()
        {
            let _ = write!(
                html,
                "<p id=\"{}\" class=\"cg-field__help\">{}</p>",
                escape(&helper_id),
                escape(helper)
            );
        }
        if let Some(error) = self.resolved_error()
            && let Some(error_id) = self.error_id()
        {
            let _ = write!(
                html,
                "<p id=\"{}\" class=\"cg-field__error\" role=\"alert\">{}</p>",
                escape(&error_id),
                escape(&error)
            );
        }
        html.push_str("</div>");
    }

    /// Convenience helper for optional text attribute values.
    #[must_use]
    pub fn opt_text(value: Option<&str>) -> Option<AttributeValue> {
        value.map(AttributeValue::from)
    }

    /// Convenience helper for boolean flag attribute values (`false` omitted).
    #[must_use]
    pub const fn opt_flag(value: bool) -> Option<AttributeValue> {
        if value { Some(AttributeValue::Flag(true)) } else { None }
    }
}

/// Validates `^[A-Za-z_][A-Za-z0-9_.-]*(?:\[[A-Za-z0-9_.-]*\])*$`.
#[must_use]
pub fn is_valid_field_name(name: &str) -> bool {
    let mut rest = name;
    let first_end = rest.find('[').unwrap_or(rest.len());
    let head = &rest[..first_end];
    let mut head_chars = head.chars();
    let valid_head = head_chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && head_chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'));
    if !valid_head {
        return false;
    }
    rest = &rest[first_end..];
    while !rest.is_empty() {
        let Some(after_open) = rest.strip_prefix('[') else {
            return false;
        };
        let Some((inner, after_close)) = after_open.split_once(']') else {
            return false;
        };
        if !inner
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
        {
            return false;
        }
        rest = after_close;
    }
    true
}

/// Generates the standard `FieldBase` builder methods (`id`, `label`, `helper_text`, `error`,
/// `required`, `disabled`, `read_only`, `state`, `attributes`, `attribute`, `class`) on a field struct.
macro_rules! impl_field_methods {
    ($struct:ty) => {
        impl $struct {
            #[must_use]
            pub fn id(mut self, id: impl Into<String>) -> Self {
                self.field.set_id(id);
                self
            }

            #[must_use]
            pub fn label(mut self, label: impl Into<$crate::html::Content>) -> Self {
                self.field.label = Some(label.into());
                self
            }

            #[must_use]
            pub fn helper_text(mut self, text: impl Into<String>) -> Self {
                self.field.helper_text = Some(text.into());
                self
            }

            #[must_use]
            pub fn error(mut self, message: impl Into<String>) -> Self {
                self.field.error_message = Some(message.into());
                self
            }

            /// Show the errors of the named form `bag` instead of the default form.
            #[must_use]
            pub fn error_bag(mut self, bag: impl Into<String>) -> Self {
                self.field.error_bag = Some(bag.into());
                self
            }

            #[must_use]
            pub const fn required(mut self, required: bool) -> Self {
                self.field.required = required;
                self
            }

            #[must_use]
            pub const fn disabled(mut self, disabled: bool) -> Self {
                self.field.disabled = disabled;
                self
            }

            #[must_use]
            pub const fn read_only(mut self, read_only: bool) -> Self {
                self.field.read_only = read_only;
                self
            }

            #[must_use]
            pub fn state(mut self, key: &str) -> Self {
                self.field.set_state(key);
                self
            }

            /// Calls a Linker method when this field triggers (defaults to `change` in `linker.js`).
            ///
            /// # Panics
            ///
            /// Panics when the call breaks PHP's `@linkerBind` rules.
            #[must_use]
            pub fn linker_call(mut self, call: impl Into<$crate::LinkerCall>) -> Self {
                self.field.set_linker_call(call.into());
                self
            }

            /// Binds one or more Linker calls on this field (`data-linker-bind`, PHP `@linkerBind`).
            ///
            /// # Panics
            ///
            /// Panics when the list is empty or any binding breaks PHP's `@linkerBind` rules.
            #[must_use]
            pub fn linker_bind(mut self, bindings: impl IntoIterator<Item = impl Into<$crate::LinkerCall>>) -> Self {
                self.field.set_linker_bind(bindings.into_iter().map(Into::into));
                self
            }

            #[must_use]
            pub fn attributes(mut self, attributes: $crate::attributes::Attributes) -> Self {
                self.field.attributes.merge(attributes);
                self
            }

            #[must_use]
            pub fn attribute(mut self, name: &str, value: impl Into<$crate::attributes::AttributeValue>) -> Self {
                self.field.attributes.set(name, value);
                self
            }

            #[must_use]
            pub fn class(mut self, classes: &str) -> Self {
                self.field.attributes.add_classes(classes.split_whitespace());
                self
            }
        }
    };
}

pub(crate) use impl_field_methods;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_field_names() {
        assert!(is_valid_field_name("email"));
        assert!(is_valid_field_name("user[email]"));
        assert!(is_valid_field_name("items[]"));
        assert!(!is_valid_field_name("1abc"));
        assert!(!is_valid_field_name("bad name"));
        assert!(!is_valid_field_name("bad[unclosed"));
    }
}
