use std::fmt::Write;

use crate::Component;
use crate::IntoLabel;
use crate::attributes::AttributeValue;
use crate::field::{FieldBase, impl_field_methods};
use crate::html::escape;
use crate::icon::Icon;
use crate::options::IconSize;

#[derive(Clone, Debug)]
pub struct SearchInput {
    field: FieldBase,
    value: Option<String>,
    placeholder: Option<String>,
    autocomplete: Option<String>,
    min_length: Option<u32>,
    max_length: Option<u32>,
    input_mode: Option<String>,
    clearable: bool,
    clear_label: String,
    submit_label: Option<String>,
}

impl_field_methods!(SearchInput);

impl SearchInput {
    #[must_use]
    pub fn new(name: impl Into<String>, label: impl IntoLabel) -> Self {
        let label = label.into_label();
        Self {
            field: FieldBase::new(name, label),
            value: None,
            placeholder: None,
            autocomplete: None,
            min_length: None,
            max_length: None,
            input_mode: None,
            clearable: true,
            clear_label: "清除搜尋".to_owned(),
            submit_label: None,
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

    #[must_use]
    pub const fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    #[must_use]
    pub fn submit_label(mut self, label: impl Into<String>) -> Self {
        self.submit_label = Some(label.into());
        self
    }
}

impl Component for SearchInput {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for SearchInput {
    const NAME: &'static str = "SearchInput";
    const ROOT: &'static str = "";
    const SLOTS: &'static [crate::Slot] = &[
        ("field", "cg-field"),
        ("label", "cg-field__label"),
        ("required", "cg-field__required"),
        ("control", "cg-field__control"),
        ("help", "cg-field__help"),
        ("error", "cg-field__error"),
        ("field", "cg-search-input__field"),
        ("icon", "cg-search-input__icon"),
        ("clear", "cg-search-input__clear"),
        ("submit", "cg-search-input__submit"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.field.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.field.attributes
    }
}

impl SearchInput {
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
        self.field.write_wrapper_start(html, "", true);

        let id = self.field.resolved_id();
        let described = self.field.described_by();
        let min_len = self.min_length.map(|n| n.to_string());
        let max_len = self.max_length.map(|n| n.to_string());

        let defaults = [
            ("type", Some(AttributeValue::from("search"))),
            ("id", Some(AttributeValue::from(id))),
            ("name", Some(AttributeValue::from(self.field.name.as_str()))),
            ("value", FieldBase::opt_text(self.value.as_deref())),
            ("placeholder", FieldBase::opt_text(self.placeholder.as_deref())),
            ("autocomplete", FieldBase::opt_text(self.autocomplete.as_deref())),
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

        html.push_str("<div class=\"cg-search-input\" data-search-input><div class=\"cg-search-input__field\"><span class=\"cg-search-input__icon\" aria-hidden=\"true\">");
        Icon::new("search").size(IconSize::Sm).write_html(html);
        let _ = write!(
            html,
            "</span><input{} data-component=\"search-input\">",
            self.field.attributes.render_with(
                &["cg-field__control", "cg-search-input__control"],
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

        if self.clearable && !self.field.disabled && !self.field.read_only {
            let blank = self.value.as_deref().is_none_or(|v| v.trim().is_empty());
            let _ = write!(
                html,
                "<button type=\"button\" class=\"cg-search-input__clear\" data-search-clear aria-label=\"{}\"{}>×</button>",
                escape(&self.clear_label),
                if blank { " hidden" } else { "" }
            );
        }
        html.push_str("</div>");

        if let Some(submit) = &self.submit_label {
            let _ = write!(
                html,
                "<button type=\"submit\" class=\"cg-search-input__submit\"{}>",
                if self.field.disabled { " disabled" } else { "" }
            );
            Icon::new("search").size(IconSize::Sm).write_html(html);
            let _ = write!(html, "<span>{}</span></button>", escape(submit));
        }
        html.push_str("</div>");

        self.field.write_wrapper_end(html);
    }
}
