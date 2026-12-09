use std::fmt::Write;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::Content;

#[derive(Clone, Debug)]
pub struct VisuallyHidden {
    content: Content,
    tag: &'static str,
    focusable: bool,
    attributes: Attributes,
}

impl VisuallyHidden {
    #[must_use]
    pub fn new(content: impl Into<Content>) -> Self {
        Self {
            content: content.into(),
            tag: "span",
            focusable: false,
            attributes: Attributes::default(),
        }
    }

    /// Sets HTML element tag (`span`, `div`, or `p`).
    ///
    /// # Panics
    ///
    /// Panics for unsupported tags.
    #[must_use]
    pub fn tag(mut self, tag: &str) -> Self {
        self.tag = match tag {
            "span" => "span",
            "div" => "div",
            "p" => "p",
            _ => panic!("VisuallyHidden tag 只接受 span、div 或 p。"),
        };
        self
    }

    #[must_use]
    pub const fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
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

impl Component for VisuallyHidden {
    fn write_html(&self, html: &mut String) {
        if let Some(text) = self.content.as_text() {
            assert!(!text.trim().is_empty(), "VisuallyHidden content 不可為空。");
        }
        let focusable = if self.focusable {
            "cg-visually-hidden--focusable"
        } else {
            ""
        };
        let _ = write!(
            html,
            "<{}{} data-component=\"visually-hidden\">{}</{}>",
            self.tag,
            self.attributes.render(&["cg-visually-hidden", focusable]),
            self.content.to_markup(),
            self.tag
        );
    }
}
