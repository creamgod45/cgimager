use std::collections::HashSet;
use std::fmt::Write;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{Content, escape, safe_link_url};
use crate::icon::{Icon, IconInput};

#[derive(Clone, Debug)]
pub struct NavigationItem {
    key: String,
    label: Content,
    url: Option<String>,
    description: Option<String>,
    badge: Option<Content>,
    icon: Option<Icon>,
    children: Vec<Self>,
    current: bool,
    disabled: bool,
    expanded: bool,
    attributes: Attributes,
}

impl NavigationItem {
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
        assert!(valid, "NavigationItem key 不合法 [{key}]。");
        Self {
            key,
            label: label.into(),
            url: None,
            description: None,
            badge: None,
            icon: None,
            children: Vec::new(),
            current: false,
            disabled: false,
            expanded: false,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    #[must_use]
    pub fn badge(mut self, badge: impl Into<Content>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    #[must_use]
    pub fn icon(mut self, icon: impl Into<IconInput>) -> Self {
        self.icon = Some(icon.into().into_icon());
        self
    }

    #[must_use]
    pub fn push(mut self, child: Self) -> Self {
        self.children.push(child);
        self
    }

    #[must_use]
    pub fn children(mut self, children: impl IntoIterator<Item = Self>) -> Self {
        self.children = children.into_iter().collect();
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
    pub const fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    #[must_use]
    pub fn attribute(mut self, name: &str, value: impl Into<AttributeValue>) -> Self {
        self.attributes.set(name, value);
        self
    }
}

#[derive(Clone, Debug)]
pub struct Navigation {
    items: Vec<NavigationItem>,
    label: String,
    orientation: &'static str,
    single: bool,
    group_name: Option<String>,
    attributes: Attributes,
}

impl Default for Navigation {
    fn default() -> Self {
        Self::new()
    }
}

impl Navigation {
    #[must_use]
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            label: "主要導覽".to_owned(),
            orientation: "vertical",
            single: false,
            group_name: None,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = NavigationItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    #[must_use]
    pub fn push(mut self, item: NavigationItem) -> Self {
        self.items.push(item);
        self
    }

    /// # Panics
    ///
    /// Panics if `label` is empty.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        let label = label.into();
        assert!(!label.trim().is_empty(), "Navigation accessible label 不可為空。");
        self.label = label;
        self
    }

    /// # Panics
    ///
    /// Panics if `orientation` is not `horizontal` or `vertical`.
    #[must_use]
    pub fn orientation(mut self, orientation: &str) -> Self {
        self.orientation = match orientation {
            "horizontal" => "horizontal",
            "vertical" => "vertical",
            _ => panic!("Navigation orientation 只接受 horizontal 或 vertical。"),
        };
        self
    }

    #[must_use]
    pub const fn single(mut self, single: bool) -> Self {
        self.single = single;
        self
    }

    #[must_use]
    pub fn group_name(mut self, name: impl Into<String>) -> Self {
        self.group_name = Some(name.into());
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

fn validate_tree(items: &[NavigationItem], seen: &mut HashSet<String>, current_count: &mut usize) -> bool {
    let mut contains_current = false;
    for item in items {
        assert!(
            seen.insert(item.key.clone()),
            "Navigation 全樹有重複 item key [{}]。",
            item.key
        );
        if let Some(url) = &item.url {
            assert!(safe_link_url(url), "NavigationItem [{}] URL 不安全。", item.key);
        }
        let child_has_current = validate_tree(&item.children, seen, current_count);
        if !item.children.is_empty() {
            assert!(
                item.url.is_none(),
                "Navigation branch [{}] 不可同時設定 URL。",
                item.key
            );
            assert!(!item.current, "Navigation branch [{}] 不可設為 current。", item.key);
            assert!(!item.disabled, "Navigation branch [{}] 不可設為 disabled。", item.key);
        }
        if item.current {
            assert!(
                !item.disabled,
                "Navigation disabled item [{}] 不可設為 current。",
                item.key
            );
            *current_count += 1;
            contains_current = true;
        }
        if child_has_current {
            contains_current = true;
        }
    }
    contains_current
}

fn subtree_has_current(item: &NavigationItem) -> bool {
    item.current || item.children.iter().any(subtree_has_current)
}

fn write_items(html: &mut String, items: &[NavigationItem], level: usize, single: bool, group_name: Option<&str>) {
    let _ = write!(
        html,
        "<ul class=\"cg-navigation__list\" data-navigation-level=\"{level}\">"
    );
    for item in items {
        let cur_cls = if item.current { "is-current" } else { "" };
        let dis_cls = if item.disabled { "is-disabled" } else { "" };
        let _ = write!(
            html,
            "<li{} data-navigation-item=\"{}\">",
            item.attributes
                .render_except(&["cg-navigation__item", cur_cls, dis_cls], &["data-navigation-item"]),
            escape(&item.key)
        );

        if !item.children.is_empty() {
            html.push_str("<details class=\"cg-navigation__branch\"");
            if single
                && level == 1
                && let Some(name) = group_name
            {
                let _ = write!(html, " name=\"{}\"", escape(name));
            }
            if item.expanded || subtree_has_current(item) {
                html.push_str(" open");
            }
            html.push_str("><summary class=\"cg-navigation__summary\">");
            write_item_body(html, item);
            html.push_str("<span class=\"cg-navigation__indicator\" aria-hidden=\"true\">›</span></summary>");
            write_items(html, &item.children, level + 1, single, group_name);
            html.push_str("</details>");
        } else {
            let is_link = item.url.is_some() && !item.disabled;
            let tag = if is_link { "a" } else { "span" };
            let _ = write!(html, "<{tag} class=\"cg-navigation__link\"");
            if is_link && let Some(url) = &item.url {
                let _ = write!(html, " href=\"{}\"", escape(url));
            }
            if item.current {
                html.push_str(" aria-current=\"page\"");
            }
            if item.disabled {
                html.push_str(" aria-disabled=\"true\"");
            }
            html.push('>');
            write_item_body(html, item);
            let _ = write!(html, "</{tag}>");
        }

        html.push_str("</li>");
    }
    html.push_str("</ul>");
}

fn write_item_body(html: &mut String, item: &NavigationItem) {
    if let Some(icon) = &item.icon {
        icon.write_html(html);
    }
    let _ = write!(
        html,
        "<span class=\"cg-navigation__text\"><span class=\"cg-navigation__label\">{}</span>",
        item.label.to_markup()
    );
    if let Some(desc) = &item.description {
        let _ = write!(
            html,
            "<span class=\"cg-navigation__description\">{}</span>",
            escape(desc)
        );
    }
    html.push_str("</span>");
    if let Some(badge) = &item.badge {
        let _ = write!(
            html,
            "<span class=\"cg-navigation__badge\">{}</span>",
            badge.to_markup()
        );
    }
}

impl Component for Navigation {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Navigation {
    const NAME: &'static str = "Navigation";
    const ROOT: &'static str = "cg-navigation";
    const SLOTS: &'static [crate::Slot] = &[
        ("list", "cg-navigation__list"),
        ("item", "cg-navigation__item"),
        ("link", "cg-navigation__link"),
        ("branch", "cg-navigation__branch"),
        ("summary", "cg-navigation__summary"),
        ("indicator", "cg-navigation__indicator"),
        ("text", "cg-navigation__text"),
        ("label", "cg-navigation__label"),
        ("description", "cg-navigation__description"),
        ("badge", "cg-navigation__badge"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Navigation {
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
        let mut seen = HashSet::new();
        let mut current_count = 0;
        validate_tree(&self.items, &mut seen, &mut current_count);
        assert!(current_count <= 1, "Navigation 只能有一個 current item。");

        let orient = format!("cg-navigation--{}", self.orientation);
        let group = if self.single {
            Some(
                self.group_name
                    .clone()
                    .unwrap_or_else(|| format!("cg-nav-{}", &crate::runtime::render::fingerprint(&self.label)[..12])),
            )
        } else {
            None
        };

        let _ = write!(
            html,
            "<nav{} data-component=\"navigation\" aria-label=\"{}\">",
            self.attributes
                .render_except(&["cg-navigation", &orient], &["data-component", "aria-label"]),
            escape(&self.label)
        );
        write_items(html, &self.items, 1, self.single, group.as_deref());
        html.push_str("</nav>");
    }
}
