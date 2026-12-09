use std::fmt::Write;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{Content, escape};

#[derive(Clone, Debug)]
pub struct Heading {
    content: Content,
    level: u8,
    size: Option<String>,
    description: Option<String>,
    attributes: Attributes,
}

impl Heading {
    pub const SIZES: &'static [&'static str] = &["xs", "sm", "md", "lg", "xl", "2xl"];

    #[must_use]
    pub fn new(content: impl Into<Content>) -> Self {
        Self {
            content: content.into(),
            level: 2,
            size: None,
            description: None,
            attributes: Attributes::default(),
        }
    }

    /// Heading level 1..=6.
    ///
    /// # Panics
    ///
    /// Panics if `level` is outside `1..=6`.
    #[must_use]
    pub fn level(mut self, level: u8) -> Self {
        assert!((1..=6).contains(&level), "Heading level 必須介於 1 到 6。");
        self.level = level;
        self
    }

    /// Explicit visual size (`xs`, `sm`, `md`, `lg`, `xl`, `2xl`).
    ///
    /// # Panics
    ///
    /// Panics if `size` is not in [`Self::SIZES`].
    #[must_use]
    pub fn size(mut self, size: &str) -> Self {
        assert!(
            Self::SIZES.contains(&size),
            "Heading size 可用：{}。",
            Self::SIZES.join(", ")
        );
        self.size = Some(size.to_owned());
        self
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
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

    fn resolved_size(&self) -> &str {
        self.size.as_deref().unwrap_or(match self.level {
            1 => "2xl",
            2 => "xl",
            3 => "lg",
            4 => "md",
            5 => "sm",
            _ => "xs",
        })
    }
}

impl Component for Heading {
    fn write_html(&self, html: &mut String) {
        let size_class = format!("cg-heading--{}", self.resolved_size());
        html.push_str("<header class=\"cg-heading-group\" data-component=\"heading-group\">");
        let _ = write!(
            html,
            "<h{}{} data-component=\"heading\">{}</h{}>",
            self.level,
            self.attributes.render(&["cg-heading", &size_class]),
            self.content.to_markup(),
            self.level
        );
        if let Some(description) = self.description.as_deref().filter(|d| !d.is_empty()) {
            let _ = write!(html, "<p class=\"cg-heading__description\">{}</p>", escape(description));
        }
        html.push_str("</header>");
    }
}
