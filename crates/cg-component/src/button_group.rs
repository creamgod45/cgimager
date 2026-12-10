use std::fmt::Write;

use laravel::view::Html;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::escape;

#[derive(Clone, Debug)]
pub struct ButtonGroup {
    actions: Vec<Html>,
    orientation: &'static str,
    attached: bool,
    label: Option<String>,
    attributes: Attributes,
}

impl Default for ButtonGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl ButtonGroup {
    #[must_use]
    pub fn new() -> Self {
        Self {
            actions: Vec::new(),
            orientation: "horizontal",
            attached: true,
            label: None,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn push(mut self, action: impl Component) -> Self {
        self.actions.push(action.render());
        self
    }

    #[must_use]
    pub fn push_html(mut self, html: Html) -> Self {
        self.actions.push(html);
        self
    }

    /// # Panics
    ///
    /// Panics if `orientation` is not `horizontal` or `vertical`.
    #[must_use]
    pub fn orientation(mut self, orientation: &str) -> Self {
        self.orientation = match orientation {
            "horizontal" => "horizontal",
            "vertical" => "vertical",
            _ => panic!("ButtonGroup orientation 只接受 horizontal 或 vertical。"),
        };
        self
    }

    #[must_use]
    pub const fn attached(mut self, attached: bool) -> Self {
        self.attached = attached;
        self
    }

    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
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

impl Component for ButtonGroup {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for ButtonGroup {
    const NAME: &'static str = "ButtonGroup";
    const ROOT: &'static str = "cg-button-group";
    const SLOTS: &'static [crate::Slot] = &[("button", "cg-action")];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl ButtonGroup {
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
        let orient = format!("cg-button-group--{}", self.orientation);
        let attached = if self.attached { "cg-button-group--attached" } else { "" };

        html.push_str("<div");
        html.push_str(&self.attributes.render(&["cg-button-group", &orient, attached]));
        html.push_str(" data-component=\"button-group\" role=\"group\"");
        if let Some(label) = &self.label {
            let _ = write!(html, " aria-label=\"{}\"", escape(label));
        }
        html.push('>');
        for action in &self.actions {
            html.push_str(action.as_str());
        }
        html.push_str("</div>");
    }
}
