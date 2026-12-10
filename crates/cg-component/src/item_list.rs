use std::fmt::Write;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{Content, escape, safe_link_url};
use crate::icon::{Icon, IconInput};

#[derive(Clone, Debug)]
pub struct ListItem {
    key: String,
    label: Content,
    description: Option<Content>,
    meta: Option<Content>,
    url: Option<String>,
    icon: Option<Icon>,
    current: bool,
    disabled: bool,
    attributes: Attributes,
}

impl ListItem {
    /// # Panics
    ///
    /// Panics if `key` is invalid.
    #[must_use]
    pub fn new(key: impl Into<String>, label: impl Into<Content>) -> Self {
        let key = key.into();
        let valid = key.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
            && key
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'));
        assert!(valid, "ListItem key 不合法 [{key}]。");
        Self {
            key,
            label: label.into(),
            description: None,
            meta: None,
            url: None,
            icon: None,
            current: false,
            disabled: false,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<Content>) -> Self {
        self.description = Some(description.into());
        self
    }

    #[must_use]
    pub fn meta(mut self, meta: impl Into<Content>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    #[must_use]
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    #[must_use]
    pub fn icon(mut self, icon: impl Into<IconInput>) -> Self {
        self.icon = Some(icon.into().into_icon());
        self
    }

    #[must_use]
    pub const fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub fn attribute(mut self, name: &str, value: impl Into<AttributeValue>) -> Self {
        self.attributes.set(name, value);
        self
    }
}

#[derive(Clone, Debug)]
pub struct ItemList {
    items: Vec<ListItem>,
    ordered: bool,
    start: u32,
    spacing: &'static str,
    divided: bool,
    label: Option<String>,
    attributes: Attributes,
}

impl Default for ItemList {
    fn default() -> Self {
        Self::new()
    }
}

impl ItemList {
    #[must_use]
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            ordered: false,
            start: 1,
            spacing: "md",
            divided: false,
            label: None,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = ListItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    #[must_use]
    pub fn push(mut self, item: ListItem) -> Self {
        self.items.push(item);
        self
    }

    /// # Panics
    ///
    /// Panics if `start == 0`.
    #[must_use]
    pub fn ordered(mut self, ordered: bool, start: u32) -> Self {
        assert!(start >= 1, "ItemList start 必須是正整數。");
        self.ordered = ordered;
        self.start = start;
        self
    }

    /// # Panics
    ///
    /// Panics if `spacing` is unsupported.
    #[must_use]
    pub fn spacing(mut self, spacing: &str) -> Self {
        self.spacing = match spacing {
            "none" => "none",
            "sm" => "sm",
            "md" => "md",
            "lg" => "lg",
            _ => panic!("ItemList spacing 不受支援。"),
        };
        self
    }

    #[must_use]
    pub const fn divided(mut self, divided: bool) -> Self {
        self.divided = divided;
        self
    }

    /// # Panics
    ///
    /// Panics if `label` is empty.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        let label = label.into();
        assert!(!label.trim().is_empty(), "ItemList accessible label 不可為空。");
        self.label = Some(label);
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

impl Component for ItemList {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for ItemList {
    const NAME: &'static str = "ItemList";
    const ROOT: &'static str = "cg-item-list";
    const SLOTS: &'static [crate::Slot] = &[
        ("item", "cg-list-item"),
        ("item-icon", "cg-list-item__icon"),
        ("item-body", "cg-list-item__body"),
        ("item-content", "cg-list-item__content"),
        ("item-label", "cg-list-item__label"),
        ("item-description", "cg-list-item__description"),
        ("item-meta", "cg-list-item__meta"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl ItemList {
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
        assert!(!self.items.is_empty(), "ItemList 至少需要一個 ListItem。");
        assert!(
            self.items.iter().filter(|i| i.current).count() <= 1,
            "ItemList 只能有一個 current ListItem。"
        );
        assert!(
            !self.items.iter().any(|i| i.current && i.disabled),
            "ItemList current ListItem 不可為 disabled。"
        );

        let spacing_cls = format!("cg-item-list--{}", self.spacing);
        let ordered_cls = if self.ordered { "cg-item-list--ordered" } else { "" };
        let divided_cls = if self.divided { "cg-item-list--divided" } else { "" };
        let tag = if self.ordered { "ol" } else { "ul" };

        let _ = write!(
            html,
            "<{tag}{} data-component=\"item-list\"",
            self.attributes.render_except(
                &["cg-item-list", &spacing_cls, ordered_cls, divided_cls],
                &["data-component", "aria-label", "start"]
            )
        );
        if let Some(label) = &self.label {
            let _ = write!(html, " aria-label=\"{}\"", escape(label));
        }
        if self.ordered && self.start != 1 {
            let _ = write!(html, " start=\"{}\"", self.start);
        }
        html.push('>');

        for item in &self.items {
            if let Some(url) = &item.url {
                assert!(safe_link_url(url), "ListItem [{}] URL 不安全。", item.key);
            }
            let cur_cls = if item.current { "is-current" } else { "" };
            let dis_cls = if item.disabled { "is-disabled" } else { "" };
            let _ = write!(
                html,
                "<li{} data-component=\"list-item\" data-item=\"{}\"{}>",
                item.attributes.render_except(
                    &["cg-list-item", cur_cls, dis_cls],
                    &["data-component", "data-item", "aria-disabled"]
                ),
                escape(&item.key),
                if item.disabled { " aria-disabled=\"true\"" } else { "" }
            );

            let is_link = item.url.is_some() && !item.disabled;
            let inner_tag = if is_link { "a" } else { "span" };
            let _ = write!(html, "<{inner_tag} class=\"cg-list-item__content\"");
            if is_link && let Some(url) = &item.url {
                let _ = write!(html, " href=\"{}\"", escape(url));
            }
            if item.current {
                html.push_str(if is_link {
                    " aria-current=\"page\""
                } else {
                    " aria-current=\"true\""
                });
            }
            html.push('>');

            if let Some(icon) = &item.icon {
                html.push_str("<span class=\"cg-list-item__icon\">");
                icon.write_html(html);
                html.push_str("</span>");
            }
            let _ = write!(
                html,
                "<span class=\"cg-list-item__body\"><span class=\"cg-list-item__label\">{}</span>",
                item.label.to_markup()
            );
            if let Some(desc) = &item.description {
                let _ = write!(
                    html,
                    "<span class=\"cg-list-item__description\">{}</span>",
                    desc.to_markup()
                );
            }
            html.push_str("</span>");
            if let Some(meta) = &item.meta {
                let _ = write!(html, "<span class=\"cg-list-item__meta\">{}</span>", meta.to_markup());
            }
            let _ = write!(html, "</{inner_tag}></li>");
        }

        let _ = write!(html, "</{tag}>");
    }
}
