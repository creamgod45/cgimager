use std::fmt::Write;

use crate::Component;
use crate::IntoLabel;
use crate::attributes::AttributeValue;
use crate::field::{FieldBase, impl_field_methods};
use crate::html::{Content, escape};
use crate::label::Label;

#[derive(Clone, Debug)]
pub struct RichTextEditor {
    field: FieldBase,
    value: Content,
    placeholder: Option<String>,
    height: &'static str,
    max_length: Option<u32>,
    tools: Vec<(String, String)>,
}

impl_field_methods!(RichTextEditor);

impl RichTextEditor {
    #[must_use]
    pub fn new(name: impl Into<String>, label: impl IntoLabel) -> Self {
        let label = label.into_label();
        Self {
            field: FieldBase::new(name, label),
            value: Content::from(""),
            placeholder: None,
            height: "md",
            max_length: None,
            tools: vec![
                ("bold".to_owned(), "粗體".to_owned()),
                ("italic".to_owned(), "斜體".to_owned()),
                ("underline".to_owned(), "底線".to_owned()),
                ("insertUnorderedList".to_owned(), "項目符號".to_owned()),
                ("insertOrderedList".to_owned(), "編號清單".to_owned()),
            ],
        }
    }

    #[must_use]
    pub fn value(mut self, value: impl Into<Content>) -> Self {
        self.value = value.into();
        self
    }

    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// # Panics
    ///
    /// Panics if `height` is not `sm`, `md`, or `lg`.
    #[must_use]
    pub fn height(mut self, height: &str) -> Self {
        self.height = match height {
            "sm" => "sm",
            "md" => "md",
            "lg" => "lg",
            _ => panic!("RichTextEditor height 只接受 sm、md 或 lg。"),
        };
        self
    }

    #[must_use]
    pub const fn max_length(mut self, max: u32) -> Self {
        self.max_length = Some(max);
        self
    }

    #[must_use]
    pub fn tools(mut self, tools: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>) -> Self {
        self.tools = tools.into_iter().map(|(n, l)| (n.into(), l.into())).collect();
        self
    }
}

impl Component for RichTextEditor {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for RichTextEditor {
    const NAME: &'static str = "RichTextEditor";
    const ROOT: &'static str = "";
    const SLOTS: &'static [crate::Slot] = &[
        ("field", "cg-field"),
        ("label", "cg-field__label"),
        ("required", "cg-field__required"),
        ("help", "cg-field__help"),
        ("error", "cg-field__error"),
        ("toolbar", "cg-rich-text-editor__toolbar"),
        ("tool", "cg-rich-text-editor__tool"),
        ("content", "cg-rich-text-editor__content"),
        ("count", "cg-rich-text-editor__count"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.field.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.field.attributes
    }
}

impl RichTextEditor {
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
        let id = self.field.resolved_id();
        let described = self.field.described_by();

        let state_binding = self.field.attributes.get("data-state-bind").and_then(|v| match v {
            AttributeValue::Text(t) => Some(t.as_str()),
            AttributeValue::Flag(_) => None,
        });
        let linker_binding = self.field.attributes.get("data-linker-bind").and_then(|v| match v {
            AttributeValue::Text(t) => Some(t.as_str()),
            AttributeValue::Flag(_) => None,
        });

        let _ = write!(
            html,
            "<div class=\"cg-field{}\" data-field=\"{}\" data-rich-text-editor data-rich-text-readonly=\"{}\" data-rich-text-server-invalid=\"{}\"",
            if self.field.has_error() { " has-error" } else { "" },
            escape(&self.field.name),
            if self.field.read_only { "true" } else { "false" },
            if self.field.has_error() { "true" } else { "false" }
        );
        if let Some(max) = self.max_length {
            let _ = write!(html, " data-rich-text-maxlength=\"{max}\"");
        }
        html.push('>');

        if let Some(label) = &self.field.label {
            Label::new(label.clone())
                .for_id(id.clone())
                .required(self.field.required)
                .write_html(html);
        }

        let _ = write!(
            html,
            "<div class=\"cg-rich-text-editor cg-rich-text-editor--{}\">",
            self.height
        );

        if !self.tools.is_empty() && !self.field.disabled && !self.field.read_only {
            html.push_str("<div class=\"cg-rich-text-editor__toolbar\" role=\"toolbar\" aria-label=\"文字格式\">");
            for (cmd, label) in &self.tools {
                let _ = write!(
                    html,
                    "<button type=\"button\" class=\"cg-rich-text-editor__tool\" data-rich-text-command=\"{}\" aria-label=\"{}\" title=\"{}\">{}</button>",
                    escape(cmd),
                    escape(label),
                    escape(label),
                    escape(label)
                );
            }
            html.push_str("</div>");
        }

        let editable = !self.field.disabled && !self.field.read_only;
        let defaults = [
            ("id", Some(AttributeValue::from(id.as_str()))),
            ("role", Some(AttributeValue::from("textbox"))),
            (
                "contenteditable",
                Some(AttributeValue::from(if editable { "true" } else { "false" })),
            ),
            (
                "tabindex",
                Some(AttributeValue::from(if self.field.disabled { "-1" } else { "0" })),
            ),
            ("aria-multiline", Some(AttributeValue::from("true"))),
            (
                "aria-required",
                self.field.required.then(|| AttributeValue::from("true")),
            ),
            (
                "aria-readonly",
                self.field.read_only.then(|| AttributeValue::from("true")),
            ),
            (
                "aria-disabled",
                self.field.disabled.then(|| AttributeValue::from("true")),
            ),
            (
                "aria-invalid",
                self.field.has_error().then(|| AttributeValue::from("true")),
            ),
            ("aria-describedby", FieldBase::opt_text(described.as_deref())),
            ("data-placeholder", FieldBase::opt_text(self.placeholder.as_deref())),
        ];

        let rendered_value = self.value.to_markup();
        let _ = write!(
            html,
            "<div{} data-component=\"rich-text-editor\" data-rich-text-content>{rendered_value}</div><textarea class=\"cg-visually-hidden\" name=\"{}\" tabindex=\"-1\" aria-hidden=\"true\" data-rich-text-value{}{}{}",
            self.field.attributes.render_with(
                &["cg-rich-text-editor__content"],
                &defaults,
                &[
                    "id",
                    "role",
                    "contenteditable",
                    "tabindex",
                    "aria-multiline",
                    "aria-required",
                    "aria-readonly",
                    "aria-disabled",
                    "aria-invalid",
                    "aria-describedby",
                    "data-state-bind",
                    "data-linker-bind",
                ]
            ),
            escape(&self.field.name),
            if self.field.required { " required" } else { "" },
            if self.field.disabled { " disabled" } else { "" },
            if self.field.read_only { " readonly" } else { "" }
        );
        if let Some(sb) = state_binding {
            let _ = write!(html, " data-state-bind=\"{}\"", escape(sb));
        }
        if let Some(lb) = linker_binding {
            let _ = write!(html, " data-linker-bind=\"{}\"", escape(lb));
        }
        let _ = write!(html, ">{}</textarea></div>", escape(&rendered_value));

        if self.max_length.is_some() {
            html.push_str("<div class=\"cg-rich-text-editor__count\" data-rich-text-count aria-live=\"polite\"></div>");
        }
        self.field.write_wrapper_end(html);
    }
}
