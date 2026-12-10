use std::fmt::Write;

use crate::Component;
use crate::IntoLabel;
use crate::attributes::{AttributeValue, Attributes};
use crate::field::{FieldBase, impl_field_methods};
use crate::html::escape;

#[derive(Clone, Debug)]
pub struct ComboboxOption {
    pub value: String,
    pub label: String,
    pub description: Option<String>,
    pub keywords: Vec<String>,
    pub disabled: bool,
    pub attributes: Attributes,
}

impl ComboboxOption {
    #[must_use]
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            keywords: Vec::new(),
            disabled: false,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    #[must_use]
    pub fn keywords(mut self, keywords: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.keywords = keywords.into_iter().map(Into::into).collect();
        self
    }

    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[derive(Clone, Debug)]
pub struct Combobox {
    field: FieldBase,
    options: Vec<ComboboxOption>,
    selected: String,
    placeholder: Option<String>,
    autocomplete: String,
    clearable: bool,
    clear_label: String,
    empty_message: String,
}

impl_field_methods!(Combobox);

impl Combobox {
    #[must_use]
    pub fn new(name: impl Into<String>, label: impl IntoLabel) -> Self {
        let label = label.into_label();
        Self {
            field: FieldBase::new(name, label),
            options: Vec::new(),
            selected: String::new(),
            placeholder: None,
            autocomplete: "off".to_owned(),
            clearable: true,
            clear_label: "清除選項".to_owned(),
            empty_message: "沒有符合的選項".to_owned(),
        }
    }

    #[must_use]
    pub fn options(mut self, options: impl IntoIterator<Item = ComboboxOption>) -> Self {
        self.options = options.into_iter().collect();
        self
    }

    #[must_use]
    pub fn push_option(mut self, option: ComboboxOption) -> Self {
        self.options.push(option);
        self
    }

    #[must_use]
    pub fn selected(mut self, value: impl Into<String>) -> Self {
        self.selected = value.into();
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
    pub fn empty_message(mut self, message: impl Into<String>) -> Self {
        self.empty_message = message.into();
        self
    }
}

impl Component for Combobox {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Combobox {
    const NAME: &'static str = "Combobox";
    const ROOT: &'static str = "";
    const SLOTS: &'static [crate::Slot] = &[
        ("field", "cg-field"),
        ("label", "cg-field__label"),
        ("required", "cg-field__required"),
        ("control", "cg-field__control"),
        ("help", "cg-field__help"),
        ("error", "cg-field__error"),
        ("control-wrap", "cg-combobox__control-wrap"),
        ("indicator", "cg-combobox__indicator"),
        ("clear", "cg-combobox__clear"),
        ("listbox", "cg-combobox__listbox"),
        ("option", "cg-combobox__option"),
        ("option-label", "cg-combobox__option-label"),
        ("option-description", "cg-combobox__option-description"),
        ("empty", "cg-combobox__empty"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.field.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.field.attributes
    }
}

impl Combobox {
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
        let listbox_id = format!("{id}-listbox");
        let described = self.field.described_by();
        let selected_label = self
            .options
            .iter()
            .find(|o| o.value == self.selected)
            .map_or("", |o| o.label.as_str());

        let state_binding = self.field.attributes.get("data-state-bind").and_then(|v| match v {
            AttributeValue::Text(t) => Some(t.as_str()),
            AttributeValue::Flag(_) => None,
        });
        let linker_binding = self.field.attributes.get("data-linker-bind").and_then(|v| match v {
            AttributeValue::Text(t) => Some(t.as_str()),
            AttributeValue::Flag(_) => None,
        });

        let defaults = [
            ("type", Some(AttributeValue::from("text"))),
            ("id", Some(AttributeValue::from(id.as_str()))),
            ("value", Some(AttributeValue::from(selected_label))),
            ("placeholder", FieldBase::opt_text(self.placeholder.as_deref())),
            ("autocomplete", Some(AttributeValue::from(self.autocomplete.as_str()))),
            ("required", FieldBase::opt_flag(self.field.required)),
            ("disabled", FieldBase::opt_flag(self.field.disabled)),
            ("readonly", FieldBase::opt_flag(self.field.read_only)),
            ("role", Some(AttributeValue::from("combobox"))),
            ("aria-autocomplete", Some(AttributeValue::from("list"))),
            ("aria-haspopup", Some(AttributeValue::from("listbox"))),
            ("aria-expanded", Some(AttributeValue::from("false"))),
            ("aria-controls", Some(AttributeValue::from(listbox_id.as_str()))),
            (
                "aria-invalid",
                self.field.has_error().then(|| AttributeValue::from("true")),
            ),
            ("aria-describedby", FieldBase::opt_text(described.as_deref())),
        ];

        let _ = write!(
            html,
            "<div class=\"cg-combobox\" data-combobox{}><div class=\"cg-combobox__control-wrap\"><input{} data-component=\"combobox\" data-combobox-input>",
            if self.field.read_only {
                " data-combobox-readonly=\"true\""
            } else {
                ""
            },
            self.field.attributes.render_with(
                &["cg-field__control", "cg-combobox__control"],
                &defaults,
                &[
                    "type",
                    "id",
                    "name",
                    "value",
                    "required",
                    "disabled",
                    "readonly",
                    "role",
                    "aria-autocomplete",
                    "aria-haspopup",
                    "aria-expanded",
                    "aria-controls",
                    "aria-activedescendant",
                    "aria-invalid",
                    "aria-describedby",
                    "data-state-bind",
                    "data-linker-bind",
                ]
            )
        );

        if self.clearable && !self.field.disabled && !self.field.read_only {
            let _ = write!(
                html,
                "<button type=\"button\" class=\"cg-combobox__clear\" data-combobox-clear aria-label=\"{}\"{}>×</button>",
                escape(&self.clear_label),
                if self.selected.is_empty() { " hidden" } else { "" }
            );
        }
        html.push_str("<span class=\"cg-combobox__indicator\" aria-hidden=\"true\">⌄</span></div>");

        let _ = write!(
            html,
            "<input type=\"hidden\" name=\"{}\" value=\"{}\" data-combobox-value{}",
            escape(&self.field.name),
            escape(&self.selected),
            if self.field.disabled { " disabled" } else { "" }
        );
        if let Some(sb) = state_binding {
            let _ = write!(html, " data-state-bind=\"{}\"", escape(sb));
        }
        if let Some(lb) = linker_binding {
            let _ = write!(html, " data-linker-bind=\"{}\"", escape(lb));
        }
        let _ = write!(
            html,
            "><div class=\"cg-combobox__listbox\" id=\"{}\" role=\"listbox\" data-combobox-listbox hidden>",
            escape(&listbox_id)
        );

        for opt in &self.options {
            let is_selected = opt.value == self.selected;
            let opt_id = format!(
                "{listbox_id}-{}",
                &crate::runtime::render::fingerprint(&opt.value)[..12]
            );
            let mut search_parts = vec![opt.label.as_str()];
            if let Some(desc) = &opt.description {
                search_parts.push(desc.as_str());
            }
            for kw in &opt.keywords {
                search_parts.push(kw.as_str());
            }
            let sel_cls = if is_selected { "is-selected" } else { "" };
            let _ = write!(
                html,
                "<div{} id=\"{}\" role=\"option\" aria-selected=\"{}\"{} data-combobox-value=\"{}\" data-combobox-label=\"{}\" data-combobox-search=\"{}\"><span class=\"cg-combobox__option-label\">{}</span>",
                opt.attributes.render_except(
                    &["cg-combobox__option", sel_cls],
                    &["id", "role", "aria-selected", "aria-disabled"]
                ),
                escape(&opt_id),
                if is_selected { "true" } else { "false" },
                if opt.disabled { " aria-disabled=\"true\"" } else { "" },
                escape(&opt.value),
                escape(&opt.label),
                escape(&search_parts.join(" ")),
                escape(&opt.label)
            );
            if let Some(desc) = &opt.description {
                let _ = write!(
                    html,
                    "<span class=\"cg-combobox__option-description\">{}</span>",
                    escape(desc)
                );
            }
            html.push_str("</div>");
        }

        let _ = write!(
            html,
            "<div class=\"cg-combobox__empty\" data-combobox-empty hidden>{}</div></div></div>",
            escape(&self.empty_message)
        );
        self.field.write_wrapper_end(html);
    }
}
