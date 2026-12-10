use std::fmt::Write;

use crate::Component;
use crate::IntoLabel;
use crate::attributes::AttributeValue;
use crate::field::{FieldBase, impl_field_methods};
use crate::html::escape;
use crate::label::Label;

#[derive(Clone, Debug)]
pub struct DatePicker {
    field: FieldBase,
    value: Option<String>,
    min: Option<String>,
    max: Option<String>,
    display_format: String,
    week_starts_on: u8,
    initial_month: String,
    placeholder: String,
    clearable: bool,
}

impl_field_methods!(DatePicker);

impl DatePicker {
    #[must_use]
    pub fn new(name: impl Into<String>, label: impl IntoLabel) -> Self {
        let label = label.into_label();
        Self {
            field: FieldBase::new(name, label),
            value: None,
            min: None,
            max: None,
            display_format: "Y-m-d".to_owned(),
            week_starts_on: 0,
            initial_month: String::new(),
            placeholder: "選擇日期".to_owned(),
            clearable: true,
        }
    }

    #[must_use]
    pub fn value(mut self, value: impl Into<String>) -> Self {
        let value = value.into();
        if self.initial_month.is_empty() && value.len() >= 7 {
            self.initial_month = value[..7].to_owned();
        }
        self.value = Some(value);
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
    pub fn display_format(mut self, format: impl Into<String>) -> Self {
        self.display_format = format.into();
        self
    }

    /// Day the calendar week starts on (`0` = Sunday .. `6` = Saturday).
    ///
    /// # Panics
    ///
    /// Panics if `day > 6`.
    #[must_use]
    pub fn week_starts_on(mut self, day: u8) -> Self {
        assert!(day <= 6, "DatePicker weekStartsOn 必須介於 0 到 6。");
        self.week_starts_on = day;
        self
    }

    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    #[must_use]
    pub const fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }
}

impl Component for DatePicker {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for DatePicker {
    const NAME: &'static str = "DatePicker";
    const ROOT: &'static str = "";
    const SLOTS: &'static [crate::Slot] = &[
        ("field", "cg-field"),
        ("label", "cg-field__label"),
        ("required", "cg-field__required"),
        ("control", "cg-field__control"),
        ("help", "cg-field__help"),
        ("error", "cg-field__error"),
        ("control-wrap", "cg-date-picker__control-wrap"),
        ("native", "cg-date-picker__native"),
        ("trigger", "cg-date-picker__trigger"),
        ("clear", "cg-date-picker__clear"),
        ("calendar", "cg-date-picker__calendar"),
        ("header", "cg-date-picker__header"),
        ("grid", "cg-date-picker__grid"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.field.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.field.attributes
    }
}

impl DatePicker {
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
            return self.clone().value(old).write_html(html);
        }

        let id = self.field.resolved_id();
        let described = self.field.described_by();

        let _ = write!(
            html,
            "<div class=\"cg-field{}\" data-field=\"{}\" data-date-picker data-date-picker-format=\"{}\" data-date-picker-week-start=\"{}\" data-date-picker-month=\"{}\" data-date-picker-readonly=\"{}\" data-date-picker-placeholder=\"{}\">",
            if self.field.has_error() { " has-error" } else { "" },
            escape(&self.field.name),
            escape(&self.display_format),
            self.week_starts_on,
            escape(&self.initial_month),
            if self.field.read_only { "true" } else { "false" },
            escape(&self.placeholder)
        );

        if let Some(label) = &self.field.label {
            Label::new(label.clone())
                .for_id(id.clone())
                .required(self.field.required)
                .write_html(html);
        }

        let defaults = [
            ("type", Some(AttributeValue::from("date"))),
            ("id", Some(AttributeValue::from(id.as_str()))),
            ("name", Some(AttributeValue::from(self.field.name.as_str()))),
            ("value", FieldBase::opt_text(self.value.as_deref())),
            ("min", FieldBase::opt_text(self.min.as_deref())),
            ("max", FieldBase::opt_text(self.max.as_deref())),
            ("required", FieldBase::opt_flag(self.field.required)),
            ("disabled", FieldBase::opt_flag(self.field.disabled)),
            ("readonly", FieldBase::opt_flag(self.field.read_only)),
            (
                "aria-invalid",
                self.field.has_error().then(|| AttributeValue::from("true")),
            ),
            ("aria-describedby", FieldBase::opt_text(described.as_deref())),
        ];

        let display = self.value.as_deref().unwrap_or(&self.placeholder);
        let locked = self.field.disabled || self.field.read_only;

        let _ = write!(
            html,
            "<div class=\"cg-date-picker__control-wrap\"><input{} data-component=\"date-picker\" data-date-picker-value><button type=\"button\" class=\"cg-field__control cg-date-picker__trigger\" id=\"{}-trigger\" data-date-picker-trigger aria-haspopup=\"dialog\" aria-expanded=\"false\" aria-controls=\"{}-calendar\"{} hidden><span data-date-picker-display>{}</span><span aria-hidden=\"true\">▾</span></button></div>",
            self.field.attributes.render_with(
                &["cg-field__control", "cg-date-picker__native"],
                &defaults,
                &[
                    "type",
                    "id",
                    "name",
                    "value",
                    "min",
                    "max",
                    "required",
                    "disabled",
                    "readonly",
                    "aria-invalid",
                    "aria-describedby",
                ]
            ),
            escape(&id),
            escape(&id),
            if locked { " disabled" } else { "" },
            escape(display)
        );

        let _ = write!(
            html,
            "<div class=\"cg-date-picker__calendar\" id=\"{}-calendar\" data-date-picker-calendar role=\"dialog\" aria-modal=\"false\" aria-label=\"選擇日期\" hidden><div class=\"cg-date-picker__header\"><button type=\"button\" data-date-picker-previous aria-label=\"上一個月\">‹</button><strong data-date-picker-month-label aria-live=\"polite\"></strong><button type=\"button\" data-date-picker-next aria-label=\"下一個月\">›</button></div><div class=\"cg-date-picker__grid\" data-date-picker-grid role=\"grid\"></div>",
            escape(&id)
        );
        if self.clearable {
            let _ = write!(
                html,
                "<button type=\"button\" class=\"cg-date-picker__clear\" data-date-picker-clear{}>清除日期</button>",
                if locked { " disabled" } else { "" }
            );
        }
        html.push_str("</div>");
        self.field.write_wrapper_end(html);
    }
}
