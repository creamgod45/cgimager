use std::fmt::Write;

use laravel::view::Html;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{Content, escape, safe_link_url, safe_media_url};

#[derive(Clone, Debug)]
pub struct Card {
    key: Option<String>,
    title: Option<Content>,
    description: Option<Content>,
    url: Option<String>,
    image: Option<String>,
    color: &'static str,
    heading_level: u8,
    collapsible: bool,
    collapsed: bool,
    body: Vec<Html>,
    actions: Vec<Html>,
    attributes: Attributes,
}

impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}

impl Card {
    #[must_use]
    pub fn new() -> Self {
        Self {
            key: None,
            title: None,
            description: None,
            url: None,
            image: None,
            color: "default",
            heading_level: 3,
            collapsible: false,
            collapsed: false,
            body: Vec::new(),
            actions: Vec::new(),
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn titled(title: impl Into<Content>) -> Self {
        Self::new().title(title)
    }

    #[must_use]
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<Content>) -> Self {
        self.title = Some(title.into());
        self
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<Content>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// # Panics
    ///
    /// Panics if `url` is not a safe link URL.
    #[must_use]
    pub fn url(mut self, url: impl Into<String>) -> Self {
        let url = url.into();
        assert!(
            safe_link_url(&url),
            "Card url 只接受相對網址或 http、https、mailto、tel。"
        );
        self.url = Some(url);
        self
    }

    /// # Panics
    ///
    /// Panics if `image` is not a safe media URL.
    #[must_use]
    pub fn image(mut self, image: impl Into<String>) -> Self {
        let image = image.into();
        assert!(
            safe_media_url(&image),
            "Card image 只接受安全的相對、http 或 https 網址。"
        );
        self.image = Some(image);
        self
    }

    /// # Panics
    ///
    /// Panics if `color` is unsupported.
    #[must_use]
    pub fn color(mut self, color: &str) -> Self {
        self.color = match color {
            "default" => "default",
            "primary" => "primary",
            "success" => "success",
            "warning" => "warning",
            "danger" => "danger",
            "info" => "info",
            _ => panic!("Card color 不支援 [{color}]；可用：default, primary, success, warning, danger, info。"),
        };
        self
    }

    /// # Panics
    ///
    /// Panics if `level` is outside `2..=6`.
    #[must_use]
    pub fn heading_level(mut self, level: u8) -> Self {
        assert!((2..=6).contains(&level), "Card headingLevel 必須介於 2 到 6。");
        self.heading_level = level;
        self
    }

    #[must_use]
    pub fn push(mut self, component: impl Component) -> Self {
        self.body.push(component.render());
        self
    }

    #[must_use]
    pub fn body(mut self, content: impl Into<Content>) -> Self {
        self.body.push(Html::raw(content.into().to_markup().into_owned()));
        self
    }

    #[must_use]
    pub fn push_action(mut self, action: impl Component) -> Self {
        self.actions.push(action.render());
        self
    }

    #[must_use]
    pub fn collapsible(mut self, collapsed: bool) -> Self {
        self.collapsible = true;
        self.collapsed = collapsed;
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

impl Component for Card {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Card {
    const NAME: &'static str = "Card";
    const ROOT: &'static str = "cg-card";
    const SLOTS: &'static [crate::Slot] = &[
        ("image", "cg-card__image"),
        ("header", "cg-card__header"),
        ("heading", "cg-card__heading"),
        ("title", "cg-card__title"),
        ("description", "cg-card__description"),
        ("toggle", "cg-card__toggle"),
        ("content", "cg-card__content"),
        ("actions", "cg-card__actions"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Card {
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
        let color_cls = format!("cg-card--{}", self.color);
        let mut attrs = self.attributes.clone();
        let resolved_key = self.key.clone().or_else(|| {
            self.collapsible.then(|| {
                let seed = self
                    .title
                    .as_ref()
                    .map_or_else(String::new, |t| t.to_markup().into_owned());
                format!("card-{}", &crate::runtime::render::fingerprint(&seed)[..10])
            })
        });

        if self.collapsible
            && let Some(ref key) = resolved_key
        {
            attrs.set("data-render-blade-object", key.as_str());
            attrs.set("data-render-allow", "state:read state:write");
            attrs.set(
                "data-state-init",
                format!("collapsed={}", if self.collapsed { "true" } else { "false" }),
            );
        }

        let _ = write!(
            html,
            "<article{} data-component=\"card\"",
            attrs.render(&["cg-card", &color_cls])
        );
        if let Some(key) = &resolved_key {
            let _ = write!(html, " data-component-key=\"{}\"", escape(key));
        }
        html.push('>');

        if let Some(image) = &self.image {
            let _ = write!(
                html,
                "<img class=\"cg-card__image\" src=\"{}\" alt=\"\" loading=\"lazy\">",
                escape(image)
            );
        }

        html.push_str("<div class=\"cg-card__header\"><div class=\"cg-card__heading\">");
        if let Some(title) = self.title.as_ref().filter(|t| !t.is_empty()) {
            let _ = write!(html, "<h{} class=\"cg-card__title\">", self.heading_level);
            if let Some(url) = &self.url {
                let _ = write!(html, "<a href=\"{}\">{}</a>", escape(url), title.to_markup());
            } else {
                title.write_html(html);
            }
            let _ = write!(html, "</h{}>", self.heading_level);
        }
        if let Some(desc) = self.description.as_ref().filter(|d| !d.is_empty()) {
            let _ = write!(html, "<div class=\"cg-card__description\">{}</div>", desc.to_markup());
        }
        html.push_str("</div>");

        if self.collapsible {
            html.push_str("<button type=\"button\" class=\"cg-card__toggle\" data-state-toggle=\"collapsed\" aria-label=\"切換內容\">⌄</button>");
        }
        html.push_str("</div>");

        html.push_str("<div class=\"cg-card__content\"");
        if self.collapsible {
            html.push_str(" data-state-show=\"!collapsed\"");
        }
        html.push('>');
        for item in &self.body {
            html.push_str(item.as_str());
        }
        html.push_str("</div>");

        if !self.actions.is_empty() {
            html.push_str(
                "<footer class=\"cg-card__actions\"><div class=\"cg-schema cg-schema--actions\" role=\"group\" data-schema=\"actions\">",
            );
            for action in &self.actions {
                html.push_str(action.as_str());
            }
            html.push_str("</div></footer>");
        }

        html.push_str("</article>");
    }
}
