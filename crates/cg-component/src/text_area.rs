use std::fmt::Write;

use crate::Component;
use crate::IntoLabel;
use crate::attributes::AttributeValue;
use crate::field::{FieldBase, impl_field_methods};
use crate::html::escape;

#[derive(Clone, Debug)]
pub struct TextArea {
    field: FieldBase,
    value: Option<String>,
    placeholder: Option<String>,
    rows: u32,
    min_length: Option<u32>,
    max_length: Option<u32>,
}

impl_field_methods!(TextArea);

impl TextArea {
    #[must_use]
    pub fn new(name: impl Into<String>, label: impl IntoLabel) -> Self {
        let label = label.into_label();
        Self {
            field: FieldBase::new(name, label),
            value: None,
            placeholder: None,
            rows: 4,
            min_length: None,
            max_length: None,
        }
    }

    #[must_use]
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// # Panics
    ///
    /// Panics if `rows == 0`.
    #[must_use]
    pub fn rows(mut self, rows: u32) -> Self {
        assert!(rows >= 1, "TextArea rows 必須是正整數。");
        self.rows = rows;
        self
    }

    #[must_use]
    pub const fn min_length(mut self, length: u32) -> Self {
        self.min_length = Some(length);
        self
    }

    #[must_use]
    pub const fn max_length(mut self, length: u32) -> Self {
        self.max_length = Some(length);
        self
    }
}

impl Component for TextArea {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for TextArea {
    const NAME: &'static str = "TextArea";
    const ROOT: &'static str = "";
    const SLOTS: &'static [crate::Slot] = &[
        ("field", "cg-field"),
        ("label", "cg-field__label"),
        ("required", "cg-field__required"),
        ("control", "cg-field__control"),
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

impl TextArea {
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
        if let Some(old) = self.field.old_text()
            && self.value.as_deref() != Some(old.as_str())
        {
            return Self {
                value: Some(old),
                ..self.clone()
            }
            .write_html(html);
        }

        self.field.write_wrapper_start(html, "", true);

        let id = self.field.resolved_id();
        let described = self.field.described_by();
        let rows = self.rows.to_string();
        let min_len = self.min_length.map(|n| n.to_string());
        let max_len = self.max_length.map(|n| n.to_string());

        let defaults = [
            ("id", Some(AttributeValue::from(id))),
            ("name", Some(AttributeValue::from(self.field.name.as_str()))),
            ("placeholder", FieldBase::opt_text(self.placeholder.as_deref())),
            ("rows", Some(AttributeValue::from(rows))),
            ("minlength", FieldBase::opt_text(min_len.as_deref())),
            ("maxlength", FieldBase::opt_text(max_len.as_deref())),
            ("required", FieldBase::opt_flag(self.field.required)),
            ("disabled", FieldBase::opt_flag(self.field.disabled)),
            ("readonly", FieldBase::opt_flag(self.field.read_only)),
            (
                "aria-invalid",
                self.field.has_error().then(|| AttributeValue::from("true")),
            ),
            ("aria-describedby", FieldBase::opt_text(described.as_deref())),
        ];

        let _ = write!(
            html,
            "<textarea{} data-component=\"text-area\">{}</textarea>",
            self.field.attributes.render_with(
                &["cg-field__control", "cg-text-area"],
                &defaults,
                &[
                    "id",
                    "name",
                    "required",
                    "disabled",
                    "readonly",
                    "aria-invalid",
                    "aria-describedby"
                ]
            ),
            escape(self.value.as_deref().unwrap_or_default())
        );

        self.field.write_wrapper_end(html);
    }
}
