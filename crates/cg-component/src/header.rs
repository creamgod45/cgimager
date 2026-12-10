use std::fmt::Write;

use laravel::view::Html;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{Content, escape, safe_link_url};

#[derive(Clone, Debug)]
pub struct Header {
    brand: Option<Content>,
    brand_url: Option<String>,
    content: Vec<Html>,
    actions: Vec<Html>,
    variant: &'static str,
    sticky: bool,
    bordered: bool,
    compact: bool,
    attributes: Attributes,
}

impl Default for Header {
    fn default() -> Self {
        Self::new()
    }
}

impl Header {
    #[must_use]
    pub fn new() -> Self {
        Self {
            brand: None,
            brand_url: None,
            content: Vec::new(),
            actions: Vec::new(),
            variant: "default",
            sticky: false,
            bordered: true,
            compact: false,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn brand(mut self, brand: impl Into<Content>, url: Option<&str>) -> Self {
        self.brand = Some(brand.into());
        self.brand_url = url.map(str::to_owned);
        self
    }

    #[must_use]
    pub fn push(mut self, component: impl Component) -> Self {
        self.content.push(component.render());
        self
    }

    #[must_use]
    pub fn push_action(mut self, action: impl Component) -> Self {
        self.actions.push(action.render());
        self
    }

    /// # Panics
    ///
    /// Panics if `variant` is not `default`, `transparent`, or `dark`.
    #[must_use]
    pub fn variant(mut self, variant: &str) -> Self {
        self.variant = match variant {
            "default" => "default",
            "transparent" => "transparent",
            "dark" => "dark",
            _ => panic!("Header variant 不受支援。"),
        };
        self
    }

    #[must_use]
    pub const fn sticky(mut self, sticky: bool) -> Self {
        self.sticky = sticky;
        self
    }

    #[must_use]
    pub const fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    #[must_use]
    pub const fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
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

impl Component for Header {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Header {
    const NAME: &'static str = "Header";
    const ROOT: &'static str = "cg-header";
    const SLOTS: &'static [crate::Slot] = &[
        ("inner", "cg-header__inner"),
        ("brand", "cg-header__brand"),
        ("content", "cg-header__content"),
        ("actions", "cg-header__actions"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Header {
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
        if let Some(brand) = &self.brand
            && let Some(text) = brand.as_text()
        {
            assert!(!text.trim().is_empty(), "Header brand 不可為空字串。");
        }
        if let Some(url) = &self.brand_url {
            assert!(safe_link_url(url), "Header brand URL 不安全。");
            assert!(self.brand.is_some(), "Header brand URL 需要 brand。");
        }

        let variant_cls = format!("cg-header--{}", self.variant);
        let sticky_cls = if self.sticky { "cg-header--sticky" } else { "" };
        let bordered_cls = if self.bordered { "cg-header--bordered" } else { "" };
        let compact_cls = if self.compact { "cg-header--compact" } else { "" };

        let _ = write!(
            html,
            "<header{} data-component=\"header\"><div class=\"cg-header__inner\">",
            self.attributes.render_except(
                &["cg-header", &variant_cls, sticky_cls, bordered_cls, compact_cls],
                &["data-component"]
            )
        );

        if let Some(brand) = &self.brand {
            if let Some(url) = &self.brand_url {
                let _ = write!(
                    html,
                    "<a class=\"cg-header__brand\" href=\"{}\">{}</a>",
                    escape(url),
                    brand.to_markup()
                );
            } else {
                let _ = write!(html, "<div class=\"cg-header__brand\">{}</div>", brand.to_markup());
            }
        }
        if !self.content.is_empty() {
            html.push_str("<div class=\"cg-header__content\">");
            for item in &self.content {
                html.push_str(item.as_str());
            }
            html.push_str("</div>");
        }
        if !self.actions.is_empty() {
            html.push_str("<div class=\"cg-header__actions\">");
            for action in &self.actions {
                html.push_str(action.as_str());
            }
            html.push_str("</div>");
        }
        html.push_str("</div></header>");
    }
}
