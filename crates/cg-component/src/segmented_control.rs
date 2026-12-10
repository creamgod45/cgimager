use std::fmt::Write;

use crate::Component;
use crate::IntoLabel;
use crate::attributes::AttributeValue;
use crate::field::{FieldBase, impl_field_methods};
use crate::html::{Content, escape};

#[derive(Clone, Debug)]
pub struct SegmentedOption {
    pub value: String,
    pub label: Content,
    pub disabled: bool,
}

impl SegmentedOption {
    #[must_use]
    pub fn new(value: impl Into<String>, label: impl Into<Content>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
        }
    }

    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[derive(Clone, Debug)]
pub struct SegmentedControl {
    field: FieldBase,
    options: Vec<SegmentedOption>,
    selected: Option<String>,
    size: &'static str,
    block: bool,
}

impl_field_methods!(SegmentedControl);

impl SegmentedControl {
    #[must_use]
    pub fn new(name: impl Into<String>, label: impl IntoLabel) -> Self {
        let label = label.into_label();
        Self {
            field: FieldBase::new(name, label),
            options: Vec::new(),
            selected: None,
            size: "md",
            block: false,
        }
    }

    #[must_use]
    pub fn options(mut self, options: impl IntoIterator<Item = (impl Into<String>, impl Into<Content>)>) -> Self {
        self.options = options.into_iter().map(|(v, l)| SegmentedOption::new(v, l)).collect();
        self
    }

    #[must_use]
    pub fn push_option(mut self, option: SegmentedOption) -> Self {
        self.options.push(option);
        self
    }

    #[must_use]
    pub fn selected(mut self, value: impl Into<String>) -> Self {
        self.selected = Some(value.into());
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
            _ => panic!("SegmentedControl size 只接受 sm、md 或 lg。"),
        };
        self
    }

    #[must_use]
    pub const fn block(mut self, block: bool) -> Self {
        self.block = block;
        self
    }
}

impl Component for SegmentedControl {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for SegmentedControl {
    const NAME: &'static str = "SegmentedControl";
    const ROOT: &'static str = "";
    const SLOTS: &'static [crate::Slot] = &[
        ("field", "cg-field"),
        ("legend", "cg-segmented-control__legend"),
        ("group", "cg-segmented-control__group"),
        ("option", "cg-segmented-control__option"),
        ("input", "cg-segmented-control__input"),
        ("label", "cg-segmented-control__label"),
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

impl SegmentedControl {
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
            && self.selected.as_deref() != Some(old.as_str())
        {
            return Self {
                selected: Some(old),
                ..self.clone()
            }
            .write_html(html);
        }

        let id = self.field.resolved_id();
        let described = self.field.described_by();

        let mut cls = "cg-field cg-segmented-control".to_owned();
        if self.block {
            cls.push_str(" cg-segmented-control--block");
        }
        if self.field.has_error() {
            cls.push_str(" has-error");
        }
        let _ = write!(
            html,
            "<fieldset class=\"{cls}\" data-field=\"{}\" data-component=\"segmented-control\"",
            escape(&self.field.name)
        );
        if self.field.disabled {
            html.push_str(" disabled");
        }
        if let Some(desc) = &described {
            let _ = write!(html, " aria-describedby=\"{}\"", escape(desc));
        }
        html.push_str("><legend class=\"cg-segmented-control__legend\">");
        match &self.field.label {
            Some(label) => label.write_html(html),
            None => html.push_str(&escape(&self.field.name)),
        }
        if self.field.required {
            html.push_str("<span aria-hidden=\"true\"> *</span>");
        }
        let _ = write!(
            html,
            "</legend><div class=\"cg-segmented-control__group cg-segmented-control__group--{}\">",
            self.size
        );

        for (index, option) in self.options.iter().enumerate() {
            let option_id = format!("{id}-{index}");
            let is_selected = self.selected.as_deref() == Some(option.value.as_str());
            let defaults = [
                ("type", Some(AttributeValue::from("radio"))),
                ("id", Some(AttributeValue::from(option_id.as_str()))),
                ("name", Some(AttributeValue::from(self.field.name.as_str()))),
                ("value", Some(AttributeValue::from(option.value.as_str()))),
                ("checked", FieldBase::opt_flag(is_selected)),
                ("required", FieldBase::opt_flag(self.field.required)),
                ("disabled", FieldBase::opt_flag(self.field.disabled || option.disabled)),
                (
                    "aria-invalid",
                    self.field.has_error().then(|| AttributeValue::from("true")),
                ),
            ];
            let _ = write!(
                html,
                "<div class=\"cg-segmented-control__option\"><input{} data-segmented-option><label for=\"{}\" class=\"cg-segmented-control__label\">{}</label></div>",
                self.field.attributes.render_with(
                    &["cg-segmented-control__input"],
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
                    ]
                ),
                escape(&option_id),
                option.label.to_markup()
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
