use std::fmt::Write;

use crate::Component;
use crate::IntoLabel;
use crate::attributes::AttributeValue;
use crate::field::{FieldBase, impl_field_methods};
use crate::html::escape;
use crate::label::Label;

#[derive(Clone, Debug)]
pub struct ColorPicker {
    field: FieldBase,
    value: String,
    presets: Vec<String>,
    show_text: bool,
    uppercase: bool,
}

impl_field_methods!(ColorPicker);

impl ColorPicker {
    #[must_use]
    pub fn new(name: impl Into<String>, label: impl IntoLabel) -> Self {
        let label = label.into_label();
        Self {
            field: FieldBase::new(name, label),
            value: "#4f46e5".to_owned(),
            presets: Vec::new(),
            show_text: true,
            uppercase: false,
        }
    }

    /// # Panics
    ///
    /// Panics if `hex` is not `#RRGGBB`.
    #[must_use]
    pub fn value(mut self, hex: &str) -> Self {
        assert!(is_hex_color(hex), "ColorPicker 色碼必須是 #RRGGBB 格式 [{hex}]。");
        self.value = hex.to_owned();
        self
    }

    /// # Panics
    ///
    /// Panics if any preset is not `#RRGGBB`.
    #[must_use]
    pub fn presets(mut self, presets: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let list: Vec<String> = presets.into_iter().map(Into::into).collect();
        for color in &list {
            assert!(
                is_hex_color(color),
                "ColorPicker preset 必須是 #RRGGBB 格式 [{color}]。"
            );
        }
        self.presets = list;
        self
    }

    #[must_use]
    pub const fn show_text(mut self, show: bool) -> Self {
        self.show_text = show;
        self
    }

    #[must_use]
    pub const fn uppercase(mut self, uppercase: bool) -> Self {
        self.uppercase = uppercase;
        self
    }
}

fn is_hex_color(value: &str) -> bool {
    value.len() == 7 && value.starts_with('#') && value[1..].chars().all(|c| c.is_ascii_hexdigit())
}

impl Component for ColorPicker {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for ColorPicker {
    const NAME: &'static str = "ColorPicker";
    const ROOT: &'static str = "";
    const SLOTS: &'static [crate::Slot] = &[
        ("field", "cg-field"),
        ("label", "cg-field__label"),
        ("required", "cg-field__required"),
        ("control", "cg-field__control"),
        ("help", "cg-field__help"),
        ("error", "cg-field__error"),
        ("row", "cg-color-picker__row"),
        ("control", "cg-color-picker__control"),
        ("text", "cg-color-picker__text"),
        ("presets", "cg-color-picker__presets"),
        ("preset", "cg-color-picker__preset"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.field.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.field.attributes
    }
}

impl ColorPicker {
    /// Appends classes (usually Tailwind utilities) to one inner layer; `Self::SLOTS` lists them.
    ///
    /// # Panics
    ///
    /// Panics when `slot` isn't one of this component's slots.
    #[must_use]
    pub fn slot_class(self, slot: &str, classes: &str) -> Self {
        crate::Slotted::slot_class(self, slot, classes)
    }

    fn write_layers(&self, html: &mut String) {
        // PHP `oldValue()`: after a failed validation, show what the user submitted.
        if let Some(old) = self.field.old_text().filter(|old| is_hex_color(old))
            && old != self.value
        {
            return Self {
                value: old,
                ..self.clone()
            }
            .write_html(html);
        }

        let id = self.field.resolved_id();
        let described = self.field.described_by();
        let formatted_value = if self.uppercase {
            self.value.to_ascii_uppercase()
        } else {
            self.value.to_ascii_lowercase()
        };

        let state_binding = self.field.attributes.get("data-state-bind").and_then(|v| match v {
            AttributeValue::Text(t) => Some(t.as_str()),
            AttributeValue::Flag(_) => None,
        });
        let linker_binding = self.field.attributes.get("data-linker-bind").and_then(|v| match v {
            AttributeValue::Text(t) => Some(t.as_str()),
            AttributeValue::Flag(_) => None,
        });

        let _ = write!(
            html,
            "<div class=\"cg-field{}\" data-field=\"{}\" data-color-picker data-color-uppercase=\"{}\">",
            if self.field.has_error() { " has-error" } else { "" },
            escape(&self.field.name),
            if self.uppercase { "true" } else { "false" }
        );

        if let Some(label) = &self.field.label {
            Label::new(label.clone())
                .for_id(id.clone())
                .required(self.field.required)
                .write_html(html);
        }

        let locked = self.field.disabled || self.field.read_only;
        let defaults = [
            ("type", Some(AttributeValue::from("color"))),
            ("id", Some(AttributeValue::from(id.as_str()))),
            ("value", Some(AttributeValue::from(formatted_value.as_str()))),
            ("required", FieldBase::opt_flag(self.field.required)),
            ("disabled", FieldBase::opt_flag(locked)),
            (
                "aria-readonly",
                self.field.read_only.then(|| AttributeValue::from("true")),
            ),
            (
                "aria-invalid",
                self.field.has_error().then(|| AttributeValue::from("true")),
            ),
            ("aria-describedby", FieldBase::opt_text(described.as_deref())),
        ];

        let _ = write!(
            html,
            "<div class=\"cg-color-picker__row\"><input{} data-component=\"color-picker\" data-color-control><input type=\"hidden\" name=\"{}\" value=\"{}\" data-color-value{}",
            self.field.attributes.render_with(
                &["cg-color-picker__control"],
                &defaults,
                &[
                    "type",
                    "id",
                    "name",
                    "value",
                    "required",
                    "disabled",
                    "readonly",
                    "aria-readonly",
                    "aria-invalid",
                    "aria-describedby",
                    "data-state-bind",
                    "data-linker-bind",
                ]
            ),
            escape(&self.field.name),
            escape(&formatted_value),
            if self.field.disabled { " disabled" } else { "" }
        );
        if let Some(sb) = state_binding {
            let _ = write!(html, " data-state-bind=\"{}\"", escape(sb));
        }
        if let Some(lb) = linker_binding {
            let _ = write!(html, " data-linker-bind=\"{}\"", escape(lb));
        }
        html.push('>');

        if self.show_text {
            let _ = write!(
                html,
                "<input type=\"text\" class=\"cg-field__control cg-color-picker__text\" value=\"{}\" inputmode=\"text\" autocomplete=\"off\" aria-label=\"色碼\" pattern=\"#[0-9A-Fa-f]{{6}}\" maxlength=\"7\"{}{} data-color-text>",
                escape(&formatted_value),
                if self.field.disabled { " disabled" } else { "" },
                if self.field.read_only { " readonly" } else { "" }
            );
        }
        html.push_str("</div>");

        if !self.presets.is_empty() {
            html.push_str("<div class=\"cg-color-picker__presets\" aria-label=\"預設色彩\">");
            for preset in &self.presets {
                let selected = preset.eq_ignore_ascii_case(&formatted_value);
                let _ = write!(
                    html,
                    "<button type=\"button\" class=\"cg-color-picker__preset{}\" style=\"--cg-preset-color: {}\" data-color-preset=\"{}\" aria-label=\"使用色彩 {}\"{}></button>",
                    if selected { " is-selected" } else { "" },
                    escape(preset),
                    escape(preset),
                    escape(preset),
                    if locked { " disabled" } else { "" }
                );
            }
            html.push_str("</div>");
        }

        self.field.write_wrapper_end(html);
    }
}
