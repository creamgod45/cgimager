use std::fmt::Write;

use laravel::view::Html;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::Content;

#[derive(Clone, Debug)]
pub struct Hero {
    title: Content,
    eyebrow: Option<Content>,
    description: Option<Content>,
    body: Vec<Html>,
    media: Option<Html>,
    actions: Vec<Html>,
    heading_level: u8,
    alignment: &'static str,
    size: &'static str,
    tone: &'static str,
    attributes: Attributes,
}

impl Hero {
    #[must_use]
    pub fn new(title: impl Into<Content>) -> Self {
        Self {
            title: title.into(),
            eyebrow: None,
            description: None,
            body: Vec::new(),
            media: None,
            actions: Vec::new(),
            heading_level: 1,
            alignment: "start",
            size: "md",
            tone: "default",
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn eyebrow(mut self, eyebrow: impl Into<Content>) -> Self {
        self.eyebrow = Some(eyebrow.into());
        self
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<Content>) -> Self {
        self.description = Some(description.into());
        self
    }

    #[must_use]
    pub fn push(mut self, component: impl Component) -> Self {
        self.body.push(component.render());
        self
    }

    #[must_use]
    pub fn media(mut self, media: impl Component) -> Self {
        self.media = Some(media.render());
        self
    }

    #[must_use]
    pub fn push_action(mut self, action: impl Component) -> Self {
        self.actions.push(action.render());
        self
    }

    /// # Panics
    ///
    /// Panics if `level` is outside `1..=3`.
    #[must_use]
    pub fn heading_level(mut self, level: u8) -> Self {
        assert!((1..=3).contains(&level), "Hero headingLevel 必須介於 1 到 3。");
        self.heading_level = level;
        self
    }

    /// # Panics
    ///
    /// Panics if `alignment` is not `start` or `center`.
    #[must_use]
    pub fn align(mut self, alignment: &str) -> Self {
        self.alignment = match alignment {
            "start" => "start",
            "center" => "center",
            _ => panic!("Hero alignment 只接受 start 或 center。"),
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
            _ => panic!("Hero size 只接受 sm、md 或 lg。"),
        };
        self
    }

    /// # Panics
    ///
    /// Panics if `tone` is unsupported.
    #[must_use]
    pub fn tone(mut self, tone: &str) -> Self {
        self.tone = match tone {
            "default" => "default",
            "muted" => "muted",
            "primary" => "primary",
            "dark" => "dark",
            _ => panic!("Hero tone 不受支援。"),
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

impl Component for Hero {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Hero {
    const NAME: &'static str = "Hero";
    const ROOT: &'static str = "cg-hero";
    const SLOTS: &'static [crate::Slot] = &[
        ("body", "cg-hero__body"),
        ("content", "cg-hero__content"),
        ("eyebrow", "cg-hero__eyebrow"),
        ("title", "cg-hero__title"),
        ("description", "cg-hero__description"),
        ("actions", "cg-hero__actions"),
        ("media", "cg-hero__media"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Hero {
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
        if let Some(text) = self.title.as_text() {
            assert!(!text.trim().is_empty(), "Hero title 不可為空。");
        }
        let align_cls = format!("cg-hero--{}", self.alignment);
        let size_cls = format!("cg-hero--{}", self.size);
        let tone_cls = format!("cg-hero--{}", self.tone);
        let media_cls = if self.media.is_some() {
            "cg-hero--with-media"
        } else {
            ""
        };

        let _ = write!(
            html,
            "<section{} data-component=\"hero\"><div class=\"cg-hero__content\">",
            self.attributes.render_except(
                &["cg-hero", &align_cls, &size_cls, &tone_cls, media_cls],
                &["data-component"]
            )
        );
        if let Some(eyebrow) = &self.eyebrow {
            let _ = write!(html, "<div class=\"cg-hero__eyebrow\">{}</div>", eyebrow.to_markup());
        }
        let _ = write!(
            html,
            "<h{} class=\"cg-hero__title\">{}</h{}>",
            self.heading_level,
            self.title.to_markup(),
            self.heading_level
        );
        if let Some(desc) = &self.description {
            let _ = write!(html, "<div class=\"cg-hero__description\">{}</div>", desc.to_markup());
        }
        if !self.body.is_empty() {
            html.push_str("<div class=\"cg-hero__body\">");
            for item in &self.body {
                html.push_str(item.as_str());
            }
            html.push_str("</div>");
        }
        if !self.actions.is_empty() {
            html.push_str("<div class=\"cg-hero__actions\">");
            for action in &self.actions {
                html.push_str(action.as_str());
            }
            html.push_str("</div>");
        }
        html.push_str("</div>");
        if let Some(media) = &self.media {
            let _ = write!(html, "<div class=\"cg-hero__media\">{}</div>", media.as_str());
        }
        html.push_str("</section>");
    }
}
