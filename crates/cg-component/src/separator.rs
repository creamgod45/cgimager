use std::fmt::Write;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::escape;

#[derive(Clone, Debug)]
pub struct Separator {
    orientation: &'static str,
    label: Option<String>,
    attributes: Attributes,
}

impl Default for Separator {
    fn default() -> Self {
        Self::new()
    }
}

impl Separator {
    #[must_use]
    pub fn new() -> Self {
        Self {
            orientation: "horizontal",
            label: None,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn labeled(label: impl Into<String>) -> Self {
        Self {
            orientation: "horizontal",
            label: Some(label.into()),
            attributes: Attributes::default(),
        }
    }

    /// Sets `"horizontal"` or `"vertical"`.
    ///
    /// # Panics
    ///
    /// Panics for unsupported orientations or vertical separator with a label.
    #[must_use]
    pub fn orientation(mut self, orientation: &str) -> Self {
        self.orientation = match orientation {
            "horizontal" => "horizontal",
            "vertical" => {
                assert!(self.label.is_none(), "垂直 Separator 不支援 label。");
                "vertical"
            }
            _ => panic!("Separator orientation 只接受 horizontal 或 vertical。"),
        };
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

impl Component for Separator {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Separator {
    const NAME: &'static str = "Separator";
    const ROOT: &'static str = "cg-separator";
    const SLOTS: &'static [crate::Slot] = &[("line", "cg-separator__line"), ("label", "cg-separator__label")];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Separator {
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
        if let Some(label) = self.label.as_deref().filter(|l| !l.is_empty()) {
            let _ = write!(
                html,
                "<div{} data-component=\"separator\" role=\"separator\" aria-orientation=\"horizontal\"><span class=\"cg-separator__line\" aria-hidden=\"true\"></span><span class=\"cg-separator__label\">{}</span><span class=\"cg-separator__line\" aria-hidden=\"true\"></span></div>",
                self.attributes.render(&["cg-separator", "cg-separator--labeled"]),
                escape(label)
            );
        } else if self.orientation == "horizontal" {
            let _ = write!(
                html,
                "<hr{} data-component=\"separator\">",
                self.attributes.render(&["cg-separator", "cg-separator--horizontal"])
            );
        } else {
            let _ = write!(
                html,
                "<span{} data-component=\"separator\" role=\"separator\" aria-orientation=\"vertical\"></span>",
                self.attributes.render(&["cg-separator", "cg-separator--vertical"])
            );
        }
    }
}
