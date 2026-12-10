use std::fmt::Write;

use crate::Component;
use crate::IntoLabel;
use crate::attributes::AttributeValue;
use crate::field::{FieldBase, impl_field_methods};
use crate::html::escape;

#[derive(Clone, Debug)]
pub struct Rating {
    field: FieldBase,
    max: u8,
    value: Option<u8>,
    show_value: bool,
    clearable: bool,
    clear_label: String,
}

impl_field_methods!(Rating);

impl Rating {
    #[must_use]
    pub fn new(name: impl Into<String>, label: impl IntoLabel) -> Self {
        let label = label.into_label();
        Self {
            field: FieldBase::new(name, label),
            max: 5,
            value: None,
            show_value: true,
            clearable: true,
            clear_label: "清除評分".to_owned(),
        }
    }

    /// # Panics
    ///
    /// Panics if `max` is outside `1..=10`.
    #[must_use]
    pub fn max(mut self, max: u8) -> Self {
        assert!((1..=10).contains(&max), "Rating max 必須介於 1 到 10。");
        self.max = max;
        self
    }

    #[must_use]
    pub const fn value(mut self, value: u8) -> Self {
        self.value = Some(value);
        self
    }

    #[must_use]
    pub const fn show_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }

    #[must_use]
    pub const fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }
}

impl Component for Rating {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Rating {
    const NAME: &'static str = "Rating";
    const ROOT: &'static str = "";
    const SLOTS: &'static [crate::Slot] = &[
        ("field", "cg-field"),
        ("label", "cg-field__label"),
        ("required", "cg-field__required"),
        ("help", "cg-field__help"),
        ("error", "cg-field__error"),
        ("row", "cg-rating__row"),
        ("stars", "cg-rating__stars"),
        ("star", "cg-rating__star"),
        ("input", "cg-rating__input"),
        ("clear", "cg-rating__clear"),
        ("output", "cg-rating__output"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.field.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.field.attributes
    }
}

impl Rating {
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
        if let Some(old) = self.field.old_text().and_then(|old| old.parse::<u8>().ok())
            && self.value != Some(old)
        {
            return Self {
                value: Some(old),
                ..self.clone()
            }
            .write_html(html);
        }

        let id = self.field.resolved_id();
        let described = self.field.described_by();
        let err_cls = if self.field.has_error() { "has-error" } else { "" };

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
            "<fieldset{} data-component=\"rating\" data-field=\"{}\" data-rating data-rating-max=\"{}\"{}{}>",
            self.field.attributes.render_except(
                &["cg-field", "cg-rating-field", err_cls],
                &[
                    "data-component",
                    "id",
                    "name",
                    "value",
                    "required",
                    "disabled",
                    "readonly",
                    "role",
                    "aria-invalid",
                    "aria-describedby",
                    "data-state-bind",
                    "data-linker-bind",
                ]
            ),
            escape(&self.field.name),
            self.max,
            if self.field.read_only {
                " aria-readonly=\"true\""
            } else {
                ""
            },
            if self.field.disabled { " disabled" } else { "" }
        );

        if let Some(label) = &self.field.label {
            let _ = write!(html, "<legend class=\"cg-field__label\">{}", label.to_markup());
            if self.field.required {
                html.push_str("<span class=\"cg-field__required\" aria-hidden=\"true\">*</span>");
            }
            html.push_str("</legend>");
        }

        if self.field.read_only {
            let _ = write!(
                html,
                "<input type=\"hidden\" name=\"{}\" value=\"{}\" data-rating-value{}>",
                escape(&self.field.name),
                self.value.map_or_else(String::new, |v| v.to_string()),
                if self.field.disabled { " disabled" } else { "" }
            );
        }

        html.push_str("<div class=\"cg-rating__row\"><span class=\"cg-rating__stars\">");
        for rating in 1..=self.max {
            let _ = write!(
                html,
                "<input class=\"cg-rating__input\" type=\"radio\" id=\"{}-{rating}\" name=\"{}\" value=\"{rating}\"{}{}{} aria-label=\"{rating} / {}\"",
                escape(&id),
                escape(&self.field.name),
                if self.value == Some(rating) { " checked" } else { "" },
                if self.field.required { " required" } else { "" },
                if self.field.disabled || self.field.read_only {
                    " disabled"
                } else {
                    ""
                },
                self.max
            );
            if self.field.has_error() {
                html.push_str(" aria-invalid=\"true\"");
            }
            if let Some(desc) = &described {
                let _ = write!(html, " aria-describedby=\"{}\"", escape(desc));
            }
            if let Some(sb) = state_binding {
                let _ = write!(html, " data-state-bind=\"{}\"", escape(sb));
            }
            if let Some(lb) = linker_binding {
                let _ = write!(html, " data-linker-bind=\"{}\"", escape(lb));
            }
            let filled = self.value.is_some_and(|v| rating <= v);
            let _ = write!(
                html,
                " data-rating-input><label class=\"cg-rating__star{}\" for=\"{}-{rating}\" aria-hidden=\"true\" data-rating-star=\"{rating}\">★</label>",
                if filled { " is-filled" } else { "" },
                escape(&id)
            );
        }
        html.push_str("</span>");

        if self.show_value {
            let _ = write!(
                html,
                "<output class=\"cg-rating__output\" data-rating-output>{} / {}</output>",
                self.value.unwrap_or(0),
                self.max
            );
        }
        if self.clearable && !self.field.disabled && !self.field.read_only {
            let _ = write!(
                html,
                "<button type=\"button\" class=\"cg-rating__clear\" data-rating-clear aria-label=\"{}\"{}>×</button>",
                escape(&self.clear_label),
                if self.value.is_none() { " hidden" } else { "" }
            );
        }
        html.push_str("</div>");

        if let Some(helper) = self.field.helper_text.as_deref().filter(|t| !t.is_empty())
            && let Some(helper_id) = self.field.helper_id()
        {
            let _ = write!(
                html,
                "<p id=\"{}\" class=\"cg-field__help\">{}</p>",
                escape(&helper_id),
                escape(helper)
            );
        }
        if let Some(error) = self.field.resolved_error()
            && let Some(error_id) = self.field.error_id()
        {
            let _ = write!(
                html,
                "<p id=\"{}\" class=\"cg-field__error\" role=\"alert\">{}</p>",
                escape(&error_id),
                escape(&error)
            );
        }
        html.push_str("</fieldset>");
    }
}
