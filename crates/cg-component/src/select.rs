use std::fmt::Write;

use crate::Component;
use crate::IntoLabel;
use crate::attributes::AttributeValue;
use crate::field::{FieldBase, impl_field_methods};
use crate::html::escape;

#[derive(Clone, Debug)]
pub enum SelectOption {
    Option {
        value: String,
        label: String,
    },
    Group {
        label: String,
        options: Vec<(String, String)>,
    },
}

impl SelectOption {
    #[must_use]
    pub fn item(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self::Option {
            value: value.into(),
            label: label.into(),
        }
    }

    #[must_use]
    pub fn group(
        label: impl Into<String>,
        options: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>,
    ) -> Self {
        Self::Group {
            label: label.into(),
            options: options.into_iter().map(|(v, l)| (v.into(), l.into())).collect(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Select {
    field: FieldBase,
    options: Vec<SelectOption>,
    selected: Vec<String>,
    placeholder: Option<String>,
    multiple: bool,
}

impl_field_methods!(Select);

impl Select {
    #[must_use]
    pub fn new(name: impl Into<String>, label: impl IntoLabel) -> Self {
        let label = label.into_label();
        Self {
            field: FieldBase::new(name, label),
            options: Vec::new(),
            selected: Vec::new(),
            placeholder: None,
            multiple: false,
        }
    }

    #[must_use]
    pub fn options(mut self, options: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>) -> Self {
        self.options = options.into_iter().map(|(v, l)| SelectOption::item(v, l)).collect();
        self
    }

    #[must_use]
    pub fn push_option(mut self, option: SelectOption) -> Self {
        self.options.push(option);
        self
    }

    #[must_use]
    pub fn selected(mut self, value: impl Into<String>) -> Self {
        self.selected = vec![value.into()];
        self
    }

    #[must_use]
    pub fn selected_many(mut self, values: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.selected = values.into_iter().map(Into::into).collect();
        self
    }

    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    #[must_use]
    pub const fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }
}

impl Component for Select {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Select {
    const NAME: &'static str = "Select";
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

impl Select {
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
        if let Some(old) = self.field.old_texts()
            && old != self.selected
        {
            return Self {
                selected: old,
                ..self.clone()
            }
            .write_html(html);
        }

        self.field.write_wrapper_start(html, "", true);

        let id = self.field.resolved_id();
        let described = self.field.described_by();
        let html_name = if self.multiple && !self.field.name.ends_with("[]") {
            format!("{}[]", self.field.name)
        } else {
            self.field.name.clone()
        };

        let defaults = [
            ("id", Some(AttributeValue::from(id))),
            ("name", Some(AttributeValue::from(html_name))),
            ("multiple", FieldBase::opt_flag(self.multiple)),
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
            "<select{} data-component=\"select\">",
            self.field.attributes.render_with(
                &["cg-field__control", "cg-select"],
                &defaults,
                &[
                    "id",
                    "name",
                    "multiple",
                    "required",
                    "disabled",
                    "readonly",
                    "aria-invalid",
                    "aria-describedby",
                ]
            )
        );

        if let Some(placeholder) = &self.placeholder
            && !self.multiple
        {
            let _ = write!(
                html,
                "<option value=\"\"{}{}>{}</option>",
                if self.selected.iter().any(String::is_empty) {
                    " selected"
                } else {
                    ""
                },
                if self.field.required { " disabled" } else { "" },
                escape(placeholder)
            );
        }

        for option in &self.options {
            match option {
                SelectOption::Option { value, label } => {
                    let _ = write!(
                        html,
                        "<option value=\"{}\"{}>{}</option>",
                        escape(value),
                        if self.selected.contains(value) { " selected" } else { "" },
                        escape(label)
                    );
                }
                SelectOption::Group { label, options } => {
                    let _ = write!(html, "<optgroup label=\"{}\">", escape(label));
                    for (value, opt_label) in options {
                        let _ = write!(
                            html,
                            "<option value=\"{}\"{}>{}</option>",
                            escape(value),
                            if self.selected.contains(value) { " selected" } else { "" },
                            escape(opt_label)
                        );
                    }
                    html.push_str("</optgroup>");
                }
            }
        }

        html.push_str("</select>");
        self.field.write_wrapper_end(html);
    }
}
