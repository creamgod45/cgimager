use std::fmt::Write;

use laravel::view::Html;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::Content;

#[derive(Clone, Debug)]
pub struct Footer {
    columns: Vec<Html>,
    actions: Vec<Html>,
    copyright: Option<Content>,
    variant: &'static str,
    bordered: bool,
    attributes: Attributes,
}

impl Default for Footer {
    fn default() -> Self {
        Self::new()
    }
}

impl Footer {
    #[must_use]
    pub fn new() -> Self {
        Self {
            columns: Vec::new(),
            actions: Vec::new(),
            copyright: None,
            variant: "default",
            bordered: true,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn push(mut self, column: impl Component) -> Self {
        self.columns.push(column.render());
        self
    }

    #[must_use]
    pub fn push_action(mut self, action: impl Component) -> Self {
        self.actions.push(action.render());
        self
    }

    #[must_use]
    pub fn copyright(mut self, copyright: impl Into<Content>) -> Self {
        self.copyright = Some(copyright.into());
        self
    }

    /// # Panics
    ///
    /// Panics if `variant` is not `default`, `muted`, or `dark`.
    #[must_use]
    pub fn variant(mut self, variant: &str) -> Self {
        self.variant = match variant {
            "default" => "default",
            "muted" => "muted",
            "dark" => "dark",
            _ => panic!("Footer variant 不受支援。"),
        };
        self
    }

    #[must_use]
    pub const fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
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

impl Component for Footer {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Footer {
    const NAME: &'static str = "Footer";
    const ROOT: &'static str = "cg-footer";
    const SLOTS: &'static [crate::Slot] = &[
        ("columns", "cg-footer__columns"),
        ("actions", "cg-footer__actions"),
        ("bottom", "cg-footer__bottom"),
        ("copyright", "cg-footer__copyright"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Footer {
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
        if let Some(copy) = &self.copyright
            && let Some(text) = copy.as_text()
        {
            assert!(!text.trim().is_empty(), "Footer copyright 不可為空字串。");
        }
        let variant_cls = format!("cg-footer--{}", self.variant);
        let bordered_cls = if self.bordered { "cg-footer--bordered" } else { "" };

        let _ = write!(
            html,
            "<footer{} data-component=\"footer\">",
            self.attributes
                .render_except(&["cg-footer", &variant_cls, bordered_cls], &["data-component"])
        );
        if !self.columns.is_empty() {
            html.push_str("<div class=\"cg-footer__columns\">");
            for col in &self.columns {
                html.push_str(col.as_str());
            }
            html.push_str("</div>");
        }
        if self.copyright.is_some() || !self.actions.is_empty() {
            html.push_str("<div class=\"cg-footer__bottom\">");
            if let Some(copy) = &self.copyright {
                let _ = write!(html, "<div class=\"cg-footer__copyright\">{}</div>", copy.to_markup());
            }
            if !self.actions.is_empty() {
                html.push_str("<div class=\"cg-footer__actions\">");
                for action in &self.actions {
                    html.push_str(action.as_str());
                }
                html.push_str("</div>");
            }
            html.push_str("</div>");
        }
        html.push_str("</footer>");
    }
}
