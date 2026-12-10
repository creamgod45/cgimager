use std::fmt::Write;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{Content, escape, safe_link_url};

#[derive(Clone, Debug)]
pub struct Quote {
    content: Content,
    author: Option<Content>,
    source_title: Option<Content>,
    source_url: Option<String>,
    alignment: &'static str,
    size: &'static str,
    attributes: Attributes,
}

impl Quote {
    #[must_use]
    pub fn new(content: impl Into<Content>) -> Self {
        Self {
            content: content.into(),
            author: None,
            source_title: None,
            source_url: None,
            alignment: "start",
            size: "md",
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn author(mut self, author: impl Into<Content>) -> Self {
        self.author = Some(author.into());
        self
    }

    #[must_use]
    pub fn source(mut self, title: impl Into<Content>, url: Option<&str>) -> Self {
        self.source_title = Some(title.into());
        self.source_url = url.map(str::to_owned);
        self
    }

    /// # Panics
    ///
    /// Panics if `alignment` is not `start`, `center`, or `end`.
    #[must_use]
    pub fn align(mut self, alignment: &str) -> Self {
        self.alignment = match alignment {
            "start" => "start",
            "center" => "center",
            "end" => "end",
            _ => panic!("Quote alignment 只接受 start、center 或 end。"),
        };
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
            _ => panic!("Quote size 只接受 sm、md 或 lg。"),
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

impl Component for Quote {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Quote {
    const NAME: &'static str = "Quote";
    const ROOT: &'static str = "cg-quote";
    const SLOTS: &'static [crate::Slot] = &[
        ("mark", "cg-quote__mark"),
        ("body", "cg-quote__body"),
        ("content", "cg-quote__content"),
        ("caption", "cg-quote__caption"),
        ("author", "cg-quote__author"),
        ("source", "cg-quote__source"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Quote {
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
        if let Some(text) = self.content.as_text() {
            assert!(!text.trim().is_empty(), "Quote content 不可為空。");
        }
        if let Some(url) = &self.source_url {
            assert!(safe_link_url(url), "Quote source URL 不安全。");
            assert!(self.source_title.is_some(), "Quote source URL 需要 source title。");
        }

        let align_cls = format!("cg-quote--{}", self.alignment);
        let size_cls = format!("cg-quote--{}", self.size);
        let _ = write!(
            html,
            "<figure{} data-component=\"quote\"><blockquote class=\"cg-quote__body\"><span class=\"cg-quote__mark\" aria-hidden=\"true\">“</span><div class=\"cg-quote__content\">{}</div></blockquote>",
            self.attributes
                .render_except(&["cg-quote", &align_cls, &size_cls], &["data-component"]),
            self.content.to_markup()
        );

        if self.author.is_some() || self.source_title.is_some() {
            html.push_str("<figcaption class=\"cg-quote__caption\">");
            if let Some(author) = &self.author {
                let _ = write!(html, "<span class=\"cg-quote__author\">{}</span>", author.to_markup());
            }
            if self.author.is_some() && self.source_title.is_some() {
                html.push_str("<span aria-hidden=\"true\"> — </span>");
            }
            if let Some(title) = &self.source_title {
                html.push_str("<cite class=\"cg-quote__source\">");
                if let Some(url) = &self.source_url {
                    let _ = write!(html, "<a href=\"{}\">{}</a>", escape(url), title.to_markup());
                } else {
                    title.write_html(html);
                }
                html.push_str("</cite>");
            }
            html.push_str("</figcaption>");
        }
        html.push_str("</figure>");
    }
}
