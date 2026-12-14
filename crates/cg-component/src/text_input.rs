use std::fmt::Write;

use crate::Component;
use crate::IntoLabel;
use crate::attributes::AttributeValue;
use crate::field::{FieldBase, impl_field_methods};

#[derive(Clone, Debug)]
pub struct TextInput {
    field: FieldBase,
    input_type: &'static str,
    value: Option<String>,
    placeholder: Option<String>,
    autocomplete: Option<String>,
    min: Option<String>,
    max: Option<String>,
    step: Option<String>,
    min_length: Option<u32>,
    max_length: Option<u32>,
    input_mode: Option<String>,
}

impl_field_methods!(TextInput);

impl TextInput {
    pub const TYPES: &'static [&'static str] = &[
        "text",
        "email",
        "password",
        "url",
        "tel",
        "search",
        "number",
        "date",
        "time",
        "datetime-local",
        "month",
        "week",
        "color",
        "range",
        "hidden",
    ];

    #[must_use]
    pub fn new(name: impl Into<String>, label: impl IntoLabel) -> Self {
        let label = label.into_label();
        Self {
            field: FieldBase::new(name, label),
            input_type: "text",
            value: None,
            placeholder: None,
            autocomplete: None,
            min: None,
            max: None,
            step: None,
            min_length: None,
            max_length: None,
            input_mode: None,
        }
    }

    /// # Panics
    ///
    /// Panics if `input_type` is not in [`Self::TYPES`].
    #[must_use]
    pub fn input_type(mut self, input_type: &str) -> Self {
        self.input_type = Self::TYPES
            .iter()
            .copied()
            .find(|t| *t == input_type)
            .expect("TextInput type 不受支援。");
        self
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

    #[must_use]
    pub fn autocomplete(mut self, autocomplete: impl Into<String>) -> Self {
        self.autocomplete = Some(autocomplete.into());
        self
    }

    #[must_use]
    pub fn min(mut self, min: impl Into<String>) -> Self {
        self.min = Some(min.into());
        self
    }

    #[must_use]
    pub fn max(mut self, max: impl Into<String>) -> Self {
        self.max = Some(max.into());
        self
    }

    #[must_use]
    pub fn step(mut self, step: impl Into<String>) -> Self {
        self.step = Some(step.into());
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

    #[must_use]
    pub fn input_mode(mut self, mode: impl Into<String>) -> Self {
        self.input_mode = Some(mode.into());
        self
    }
}

impl Component for TextInput {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for TextInput {
    const NAME: &'static str = "TextInput";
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

impl TextInput {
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
        if self.input_type != "password"
            && let Some(old) = self.field.old_text()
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
        let min_len = self.min_length.map(|n| n.to_string());
        let max_len = self.max_length.map(|n| n.to_string());

        let defaults = [
            ("type", Some(AttributeValue::from(self.input_type))),
            ("id", Some(AttributeValue::from(id))),
            ("name", Some(AttributeValue::from(self.field.name.as_str()))),
            ("value", FieldBase::opt_text(self.value.as_deref())),
            ("placeholder", FieldBase::opt_text(self.placeholder.as_deref())),
            ("autocomplete", FieldBase::opt_text(self.autocomplete.as_deref())),
            ("min", FieldBase::opt_text(self.min.as_deref())),
            ("max", FieldBase::opt_text(self.max.as_deref())),
            ("step", FieldBase::opt_text(self.step.as_deref())),
            ("minlength", FieldBase::opt_text(min_len.as_deref())),
            ("maxlength", FieldBase::opt_text(max_len.as_deref())),
            ("inputmode", FieldBase::opt_text(self.input_mode.as_deref())),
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
            "<input{} data-component=\"text-input\">",
            self.field.attributes.render_with(
                &["cg-field__control", "cg-text-input"],
                &defaults,
                &[
                    "type",
                    "id",
                    "name",
                    "value",
                    "required",
                    "disabled",
                    "readonly",
                    "aria-invalid",
                    "aria-describedby",
                ]
            )
        );

        self.field.write_wrapper_end(html);
    }
}
