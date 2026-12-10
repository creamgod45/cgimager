use std::fmt::Write;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{Content, escape, safe_link_url};
use crate::icon::{Icon, IconInput};

#[derive(Clone, Debug)]
pub struct BreadcrumbItem {
    key: String,
    label: Content,
    url: Option<String>,
    icon: Option<Icon>,
    current: bool,
    attributes: Attributes,
}

impl BreadcrumbItem {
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
        assert!(valid, "BreadcrumbItem key 不合法 [{key}]。");
        Self {
            key,
            label: label.into(),
            url: None,
            icon: None,
            current: false,
            attributes: Attributes::default(),
        }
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
    pub fn attribute(mut self, name: &str, value: impl Into<AttributeValue>) -> Self {
        self.attributes.set(name, value);
        self
    }
}

#[derive(Clone, Debug)]
pub struct Breadcrumbs {
    items: Vec<BreadcrumbItem>,
    label: String,
    separator: Content,
    attributes: Attributes,
}

impl Default for Breadcrumbs {
    fn default() -> Self {
        Self::new()
    }
}

impl Breadcrumbs {
    #[must_use]
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            label: "麵包屑導覽".to_owned(),
            separator: Content::from("/"),
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = BreadcrumbItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    #[must_use]
    pub fn push(mut self, item: BreadcrumbItem) -> Self {
        self.items.push(item);
        self
    }

    /// # Panics
    ///
    /// Panics if `label` is empty.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        let label = label.into();
        assert!(!label.trim().is_empty(), "Breadcrumbs accessible label 不可為空。");
        self.label = label;
        self
    }

    #[must_use]
    pub fn separator(mut self, separator: impl Into<Content>) -> Self {
        self.separator = separator.into();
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

impl Component for Breadcrumbs {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Breadcrumbs {
    const NAME: &'static str = "Breadcrumbs";
    const ROOT: &'static str = "cg-breadcrumbs";
    const SLOTS: &'static [crate::Slot] = &[
        ("list", "cg-breadcrumbs__list"),
        ("item", "cg-breadcrumbs__item"),
        ("link", "cg-breadcrumbs__link"),
        ("current", "cg-breadcrumbs__current"),
        ("separator", "cg-breadcrumbs__separator"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Breadcrumbs {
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
        assert!(!self.items.is_empty(), "Breadcrumbs 至少需要一個 BreadcrumbItem。");

        let explicit_current: Vec<usize> = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(i, item)| item.current.then_some(i))
            .collect();
        assert!(explicit_current.len() <= 1, "Breadcrumbs 只能有一個 current item。");
        let last = self.items.len() - 1;
        if let Some(&idx) = explicit_current.first() {
            assert!(idx == last, "Breadcrumbs current item 必須是最後一項。");
        }

        let _ = write!(
            html,
            "<nav{} data-component=\"breadcrumbs\" aria-label=\"{}\"><ol class=\"cg-breadcrumbs__list\">",
            self.attributes
                .render_except(&["cg-breadcrumbs"], &["data-component", "aria-label"]),
            escape(&self.label)
        );

        for (index, item) in self.items.iter().enumerate() {
            if let Some(url) = &item.url {
                assert!(safe_link_url(url), "BreadcrumbItem [{}] URL 不安全。", item.key);
            }
            let is_current = item.current || index == last;
            let _ = write!(html, "<li{}>", item.attributes.render(&["cg-breadcrumbs__item"]));
            if index > 0 {
                let _ = write!(
                    html,
                    "<span class=\"cg-breadcrumbs__separator\" aria-hidden=\"true\">{}</span>",
                    self.separator.to_markup()
                );
            }
            if is_current || item.url.is_none() {
                html.push_str("<span class=\"cg-breadcrumbs__current\"");
                if is_current {
                    html.push_str(" aria-current=\"page\"");
                }
                html.push('>');
                if let Some(icon) = &item.icon {
                    icon.write_html(html);
                }
                let _ = write!(html, "<span>{}</span></span>", item.label.to_markup());
            } else if let Some(url) = &item.url {
                let _ = write!(html, "<a class=\"cg-breadcrumbs__link\" href=\"{}\">", escape(url));
                if let Some(icon) = &item.icon {
                    icon.write_html(html);
                }
                let _ = write!(html, "<span>{}</span></a>", item.label.to_markup());
            }
            html.push_str("</li>");
        }

        html.push_str("</ol></nav>");
    }
}
