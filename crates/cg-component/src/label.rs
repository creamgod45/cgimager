use std::fmt::Write;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{Content, escape};

#[derive(Clone, Debug)]
pub struct Label {
    content: Content,
    for_id: Option<String>,
    required: bool,
    visually_hidden: bool,
    attributes: Attributes,
}

impl Label {
    #[must_use]
    pub fn new(content: impl Into<Content>) -> Self {
        Self {
            content: content.into(),
            for_id: None,
            required: false,
            visually_hidden: false,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn for_id(mut self, id: impl Into<String>) -> Self {
        self.for_id = Some(id.into());
        self
    }

    #[must_use]
    pub const fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    #[must_use]
    pub const fn visually_hidden(mut self, hidden: bool) -> Self {
        self.visually_hidden = hidden;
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

impl Component for Label {
    fn write_html(&self, html: &mut String) {
        let hidden = if self.visually_hidden { "cg-visually-hidden" } else { "" };
        html.push_str("<label");
        html.push_str(&self.attributes.render(&["cg-field__label", hidden]));
        if let Some(for_id) = &self.for_id {
            let _ = write!(html, " for=\"{}\"", escape(for_id));
        }
        html.push('>');
        self.content.write_html(html);
        if self.required {
            html.push_str("<span class=\"cg-field__required\" aria-hidden=\"true\">*</span>");
        }
        html.push_str("</label>");
    }
}
