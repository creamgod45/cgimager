use std::fmt::Write;

use crate::Component;
use crate::IntoLabel;
use crate::attributes::AttributeValue;
use crate::field::{FieldBase, impl_field_methods};
use crate::html::escape;
use crate::label::Label;
use crate::progress_bar::format_number;

#[derive(Clone, Debug)]
pub struct Slider {
    field: FieldBase,
    min: f64,
    max: f64,
    step: f64,
    value: f64,
    show_value: bool,
    prefix: String,
    suffix: String,
}

impl_field_methods!(Slider);

impl Slider {
    #[must_use]
    pub fn new(name: impl Into<String>, label: impl IntoLabel) -> Self {
        let label = label.into_label();
        Self {
            field: FieldBase::new(name, label),
            min: 0.0,
            max: 100.0,
            step: 1.0,
            value: 0.0,
            show_value: true,
            prefix: String::new(),
            suffix: String::new(),
        }
    }

    /// # Panics
    ///
    /// Panics if `min >= max` or non-finite.
    #[must_use]
    pub fn range(mut self, min: f64, max: f64) -> Self {
        assert!(
            min.is_finite() && max.is_finite() && min < max,
            "Slider min 必須小於 max。"
        );
        self.min = min;
        self.max = max;
        if self.value < min || self.value > max {
            self.value = min;
        }
        self
    }

    /// # Panics
    ///
    /// Panics if `step <= 0`.
    #[must_use]
    pub fn step(mut self, step: f64) -> Self {
        assert!(step.is_finite() && step > 0.0, "Slider step 必須大於 0。");
        self.step = step;
        self
    }

    #[must_use]
    pub const fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }

    #[must_use]
    pub const fn show_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }

    #[must_use]
    pub fn unit(mut self, suffix: impl Into<String>, prefix: impl Into<String>) -> Self {
        self.suffix = suffix.into();
        self.prefix = prefix.into();
        self
    }
}

impl Component for Slider {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Slider {
    const NAME: &'static str = "Slider";
    const ROOT: &'static str = "";
    const SLOTS: &'static [crate::Slot] = &[
        ("field", "cg-field"),
        ("label", "cg-field__label"),
        ("required", "cg-field__required"),
        ("help", "cg-field__help"),
        ("error", "cg-field__error"),
        ("heading", "cg-slider__heading"),
        ("output", "cg-slider__output"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.field.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.field.attributes
    }
}

impl Slider {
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
        if let Some(old) = self.field.old_text().and_then(|old| old.parse::<f64>().ok())
            && old.is_finite()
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
        let clamped = self.value.clamp(self.min, self.max);
        let progress = (clamped - self.min) / (self.max - self.min) * 100.0;

        let min_s = format_number(self.min);
        let max_s = format_number(self.max);
        let step_s = format_number(self.step);
        let val_s = format_number(clamped);
        let value_text = format!("{}{val_s}{}", self.prefix, self.suffix);
        let style = format!("--cg-slider-progress: {}%", format_number(progress));

        let _ = write!(
            html,
            "<div class=\"cg-field{}\" data-field=\"{}\" data-slider><div class=\"cg-slider__heading\">",
            if self.field.has_error() { " has-error" } else { "" },
            escape(&self.field.name)
        );
        if let Some(label) = &self.field.label {
            Label::new(label.clone())
                .for_id(id.clone())
                .required(self.field.required)
                .write_html(html);
        }
        if self.show_value {
            let _ = write!(
                html,
                "<output class=\"cg-slider__output\" for=\"{}\" data-slider-output data-prefix=\"{}\" data-suffix=\"{}\">{}</output>",
                escape(&id),
                escape(&self.prefix),
                escape(&self.suffix),
                escape(&value_text)
            );
        }
        html.push_str("</div>");

        let defaults = [
            ("type", Some(AttributeValue::from("range"))),
            ("id", Some(AttributeValue::from(id.as_str()))),
            ("name", Some(AttributeValue::from(self.field.name.as_str()))),
            ("min", Some(AttributeValue::from(min_s.as_str()))),
            ("max", Some(AttributeValue::from(max_s.as_str()))),
            ("step", Some(AttributeValue::from(step_s.as_str()))),
            ("value", Some(AttributeValue::from(val_s.as_str()))),
            ("required", FieldBase::opt_flag(self.field.required)),
            ("disabled", FieldBase::opt_flag(self.field.disabled)),
            (
                "aria-readonly",
                self.field.read_only.then(|| AttributeValue::from("true")),
            ),
            ("aria-valuetext", Some(AttributeValue::from(value_text.as_str()))),
            (
                "aria-invalid",
                self.field.has_error().then(|| AttributeValue::from("true")),
            ),
            ("aria-describedby", FieldBase::opt_text(described.as_deref())),
            ("style", Some(AttributeValue::from(style.as_str()))),
        ];

        let _ = write!(
            html,
            "<input{} data-component=\"slider\" data-slider-prefix=\"{}\" data-slider-suffix=\"{}\"{}>",
            self.field.attributes.render_with(
                &["cg-slider"],
                &defaults,
                &[
                    "type",
                    "id",
                    "name",
                    "min",
                    "max",
                    "step",
                    "value",
                    "required",
                    "disabled",
                    "readonly",
                    "aria-readonly",
                    "aria-valuetext",
                    "aria-invalid",
                    "aria-describedby",
                    "style",
                ]
            ),
            escape(&self.prefix),
            escape(&self.suffix),
            if self.field.read_only {
                " data-slider-readonly"
            } else {
                ""
            }
        );

        self.field.write_wrapper_end(html);
    }
}
