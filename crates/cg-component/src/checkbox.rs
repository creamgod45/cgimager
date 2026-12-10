use std::fmt::Write;

use crate::Component;
use crate::IntoLabel;
use crate::attributes::AttributeValue;
use crate::field::{FieldBase, impl_field_methods};
use crate::html::escape;
use crate::label::Label;

#[derive(Clone, Debug)]
pub struct Checkbox {
    pub(crate) field: FieldBase,
    pub(crate) value: String,
    pub(crate) unchecked_value: Option<String>,
    pub(crate) checked: bool,
}

impl_field_methods!(Checkbox);

impl Checkbox {
    #[must_use]
    pub fn new(name: impl Into<String>, label: impl IntoLabel) -> Self {
        let label = label.into_label();
        Self {
            field: FieldBase::new(name, label),
            value: "1".to_owned(),
            unchecked_value: Some("0".to_owned()),
            checked: false,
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
}

impl Component for Checkbox {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Checkbox {
    const NAME: &'static str = "Checkbox";
    const ROOT: &'static str = "";
    const SLOTS: &'static [crate::Slot] = &[
        ("field", "cg-field"),
        ("row", "cg-choice-field__row"),
        ("control", "cg-choice-field__control"),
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

impl Checkbox {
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
        self.field.write_wrapper_start(html, "cg-choice-field", false);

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
            (
                "aria-invalid",
                self.field.has_error().then(|| AttributeValue::from("true")),
            ),
            ("aria-describedby", FieldBase::opt_text(described.as_deref())),
        ];

        let _ = write!(
            html,
            "<div class=\"cg-choice-field__row\"><input{} data-component=\"checkbox\">",
            self.field.attributes.render_with(
                &["cg-choice-field__control", "cg-checkbox"],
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
                    "aria-invalid",
                    "aria-describedby",
                ]
            )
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
