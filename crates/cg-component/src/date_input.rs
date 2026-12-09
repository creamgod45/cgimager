use std::fmt::Write;

use crate::Component;
use crate::IntoLabel;
use crate::attributes::AttributeValue;
use crate::field::{FieldBase, impl_field_methods};

#[derive(Clone, Debug)]
pub struct DateInput {
    field: FieldBase,
    mode: &'static str,
    value: Option<String>,
    min: Option<String>,
    max: Option<String>,
    step: Option<String>,
    autocomplete: Option<String>,
}

impl_field_methods!(DateInput);

impl DateInput {
    pub const MODES: &'static [&'static str] = &["date", "time", "datetime-local", "month", "week"];

    #[must_use]
    pub fn new(name: impl Into<String>, label: impl IntoLabel) -> Self {
        let label = label.into_label();
        Self {
            field: FieldBase::new(name, label),
            mode: "date",
            value: None,
            min: None,
            max: None,
            step: None,
            autocomplete: None,
        }
    }

    /// # Panics
    ///
    /// Panics if `mode` is not in [`Self::MODES`].
    #[must_use]
    pub fn mode(mut self, mode: &str) -> Self {
        self.mode = Self::MODES
            .iter()
            .copied()
            .find(|m| *m == mode)
            .expect("DateInput mode 不受支援。");
        self
    }

    #[must_use]
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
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
    pub fn autocomplete(mut self, autocomplete: impl Into<String>) -> Self {
        self.autocomplete = Some(autocomplete.into());
        self
    }
}

impl Component for DateInput {
    fn write_html(&self, html: &mut String) {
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
        let defaults = [
            ("type", Some(AttributeValue::from(self.mode))),
            ("id", Some(AttributeValue::from(id))),
            ("name", Some(AttributeValue::from(self.field.name.as_str()))),
            ("value", FieldBase::opt_text(self.value.as_deref())),
            ("min", FieldBase::opt_text(self.min.as_deref())),
            ("max", FieldBase::opt_text(self.max.as_deref())),
            ("step", FieldBase::opt_text(self.step.as_deref())),
            ("autocomplete", FieldBase::opt_text(self.autocomplete.as_deref())),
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
            "<input{} data-component=\"date-input\">",
            self.field.attributes.render_with(
                &["cg-field__control", "cg-date-input"],
                &defaults,
                &[
                    "type",
                    "id",
                    "name",
                    "value",
                    "min",
                    "max",
                    "step",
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
