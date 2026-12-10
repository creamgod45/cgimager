use std::fmt::Write;

use crate::Component;
use crate::IntoLabel;
use crate::attributes::AttributeValue;
use crate::field::{FieldBase, impl_field_methods};
use crate::html::escape;
use crate::label::Label;

#[derive(Clone, Debug)]
pub struct Toggle {
    field: FieldBase,
    value: String,
    unchecked_value: Option<String>,
    checked: bool,
    color: &'static str,
    size: &'static str,
    inline: bool,
}

impl_field_methods!(Toggle);

impl Toggle {
    #[must_use]
    pub fn new(name: impl Into<String>, label: impl IntoLabel) -> Self {
        let label = label.into_label();
        Self {
            field: FieldBase::new(name, label),
            value: "1".to_owned(),
            unchecked_value: Some("0".to_owned()),
            checked: false,
            color: "primary",
            size: "md",
            inline: false,
        }
    }

    #[must_use]
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    #[must_use]
    pub fn unchecked_value(mut self, value: Option<String>) -> Self {
        self.unchecked_value = value;
        self
    }

    #[must_use]
    pub const fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// # Panics
    ///
    /// Panics if `color` is not `primary`, `success`, `warning`, or `danger`.
    #[must_use]
    pub fn color(mut self, color: &str) -> Self {
        self.color = match color {
            "primary" => "primary",
            "success" => "success",
            "warning" => "warning",
            "danger" => "danger",
            _ => panic!("Toggle color 只接受 primary、success、warning 或 danger。"),
        };
        self
    }

    /// # Panics
    ///
    /// Panics if `size` is not `sm`, `md`, or `lg`.
    #[must_use]
    pub fn size(mut self, size: &str) -> Self {
        self.size = match size {
            "sm" => "sm",
            "md" => "md",
            "lg" => "lg",
            _ => panic!("Toggle size 只接受 sm、md 或 lg。"),
        };
        self
    }

    #[must_use]
    pub const fn inline(mut self, inline: bool) -> Self {
        self.inline = inline;
        self
    }
}

impl Component for Toggle {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Toggle {
    const NAME: &'static str = "Toggle";
    const ROOT: &'static str = "";
    const SLOTS: &'static [crate::Slot] = &[
        ("field", "cg-field"),
        ("label", "cg-field__label"),
        ("required", "cg-field__required"),
        ("row", "cg-toggle__row"),
        ("input", "cg-toggle__input"),
        ("track", "cg-toggle__track"),
        ("thumb", "cg-toggle__thumb"),
        ("help", "cg-field__help"),
        ("error", "cg-field__error"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.field.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.field.attributes
    }
}

impl Toggle {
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
        let mut cls = "cg-field cg-toggle-field".to_owned();
        if self.inline {
            cls.push_str(" cg-toggle-field--inline");
        }
        if self.field.has_error() {
            cls.push_str(" has-error");
        }
        let _ = write!(
            html,
            "<div class=\"{cls}\" data-field=\"{}\" data-toggle>",
            escape(&self.field.name)
        );

        if let Some(unchecked) = &self.unchecked_value {
            let _ = write!(
                html,
                "<input type=\"hidden\" name=\"{}\" value=\"{}\"{}>",
                escape(&self.field.name),
                escape(unchecked),
                if self.field.disabled { " disabled" } else { "" }
            );
        }

        let id = self.field.resolved_id();
        let described = self.field.described_by();
        let defaults = [
            ("type", Some(AttributeValue::from("checkbox"))),
            ("id", Some(AttributeValue::from(id.as_str()))),
            ("name", Some(AttributeValue::from(self.field.name.as_str()))),
            ("value", Some(AttributeValue::from(self.value.as_str()))),
            ("checked", FieldBase::opt_flag(self.checked)),
            ("required", FieldBase::opt_flag(self.field.required)),
            ("disabled", FieldBase::opt_flag(self.field.disabled)),
            ("role", Some(AttributeValue::from("switch"))),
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
            "<div class=\"cg-toggle__row\"><input{} data-component=\"toggle\"{}><label class=\"cg-toggle__track cg-toggle__track--{} cg-toggle__track--{}\" for=\"{}\" aria-hidden=\"true\"><span class=\"cg-toggle__thumb\"></span></label>",
            self.field.attributes.render_with(
                &["cg-toggle__input"],
                &defaults,
                &[
                    "type",
                    "id",
                    "name",
                    "value",
                    "checked",
                    "required",
                    "disabled",
                    "readonly",
                    "role",
                    "aria-readonly",
                    "aria-invalid",
                    "aria-describedby",
                ]
            ),
            if self.field.read_only {
                " data-toggle-readonly"
            } else {
                ""
            },
            self.color,
            self.size,
            escape(&id)
        );

        if let Some(label) = &self.field.label {
            Label::new(label.clone())
                .for_id(id)
                .required(self.field.required)
                .write_html(html);
        }
        html.push_str("</div>");
        self.field.write_wrapper_end(html);
    }
}
