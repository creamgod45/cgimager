use std::fmt::Write;

use laravel::view::Html;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{Content, escape};

#[derive(Clone, Debug)]
pub struct FieldSet {
    legend: Content,
    description: Option<Content>,
    components: Vec<Html>,
    disabled: bool,
    legend_hidden: bool,
    columns: u8,
    description_id: Option<String>,
    attributes: Attributes,
}

impl FieldSet {
    #[must_use]
    pub fn new(legend: impl Into<Content>) -> Self {
        Self {
            legend: legend.into(),
            description: None,
            components: Vec::new(),
            disabled: false,
            legend_hidden: false,
            columns: 1,
            description_id: None,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn push(mut self, component: impl Component) -> Self {
        self.components.push(component.render());
        self
    }

    #[must_use]
    pub fn push_html(mut self, html: Html) -> Self {
        self.components.push(html);
        self
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<Content>) -> Self {
        self.description = Some(description.into());
        self
    }

    #[must_use]
    pub fn description_id(mut self, id: impl Into<String>) -> Self {
        self.description_id = Some(id.into());
        self
    }

    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub const fn hide_legend(mut self, hidden: bool) -> Self {
        self.legend_hidden = hidden;
        self
    }

    /// # Panics
    ///
    /// Panics if `columns` is outside `1..=4`.
    #[must_use]
    pub fn columns(mut self, columns: u8) -> Self {
        assert!((1..=4).contains(&columns), "FieldSet columns 必須介於 1 到 4。");
        self.columns = columns;
        self
    }

    #[must_use]
    pub fn attributes(mut self, attributes: Attributes) -> Self {
        self.attributes.merge(attributes);
        self
    }

    #[must_use]
    pub fn attribute(mut self, name: &str, value: impl Into<AttributeValue>) -> Self {
        self.attributes.set(name, value);
        self
    }

    #[must_use]
    pub fn class(mut self, classes: &str) -> Self {
        self.attributes.add_classes(classes.split_whitespace());
        self
    }
}

impl Component for FieldSet {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for FieldSet {
    const NAME: &'static str = "FieldSet";
    const ROOT: &'static str = "cg-fieldset";
    const SLOTS: &'static [crate::Slot] = &[
        ("legend", "cg-fieldset__legend"),
        ("description", "cg-fieldset__description"),
        ("content", "cg-fieldset__content"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl FieldSet {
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
        if let Some(text) = self.legend.as_text() {
            assert!(!text.trim().is_empty(), "FieldSet legend 不可為空。");
        }
        assert!(!self.components.is_empty(), "FieldSet 至少需要一個 Component。");

        let cols_cls = format!("cg-fieldset--columns-{}", self.columns);
        let desc_id = self.description.as_ref().map(|_| {
            self.description_id.clone().unwrap_or_else(|| {
                format!(
                    "cg-fieldset-{}-description",
                    &crate::runtime::render::fingerprint(&self.legend.to_markup())[..12]
                )
            })
        });

        let _ = write!(
            html,
            "<fieldset{} data-component=\"field-set\"",
            self.attributes.render_except(
                &["cg-fieldset", &cols_cls],
                &["data-component", "disabled", "aria-describedby"]
            )
        );
        if self.disabled {
            html.push_str(" disabled");
        }
        if let Some(id) = &desc_id {
            let _ = write!(html, " aria-describedby=\"{}\"", escape(id));
        }
        html.push('>');

        let legend_cls = if self.legend_hidden {
            "cg-fieldset__legend cg-visually-hidden"
        } else {
            "cg-fieldset__legend"
        };
        let _ = write!(
            html,
            "<legend class=\"{legend_cls}\">{}</legend>",
            self.legend.to_markup()
        );

        if let (Some(desc), Some(id)) = (&self.description, &desc_id) {
            let _ = write!(
                html,
                "<div id=\"{}\" class=\"cg-fieldset__description\">{}</div>",
                escape(id),
                desc.to_markup()
            );
        }

        html.push_str("<div class=\"cg-fieldset__content\">");
        for item in &self.components {
            html.push_str(item.as_str());
        }
        html.push_str("</div></fieldset>");
    }
}
