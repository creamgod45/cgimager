use std::fmt::Write;

use laravel::view::Html;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{Content, escape};
use crate::icon::{Icon, IconInput};

#[derive(Clone, Debug)]
pub struct AccordionItem {
    key: String,
    label: Content,
    icon: Option<Icon>,
    content: Html,
    open: bool,
    attributes: Attributes,
}

impl AccordionItem {
    /// # Panics
    ///
    /// Panics if `key` is invalid.
    #[must_use]
    pub fn new(key: impl Into<String>, label: impl Into<Content>, content: impl Into<Content>) -> Self {
        let key = key.into();
        let valid = key.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
            && key
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'));
        assert!(valid, "AccordionItem key 不合法 [{key}]。");
        Self {
            key,
            label: label.into(),
            icon: None,
            content: Html::raw(content.into().to_markup().into_owned()),
            open: false,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn icon(mut self, icon: impl Into<IconInput>) -> Self {
        self.icon = Some(icon.into().into_icon());
        self
    }

    #[must_use]
    pub const fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    #[must_use]
    pub fn attribute(mut self, name: &str, value: impl Into<AttributeValue>) -> Self {
        self.attributes.set(name, value);
        self
    }
}

#[derive(Clone, Debug)]
pub struct Accordion {
    items: Vec<AccordionItem>,
    single: bool,
    label: Option<String>,
    group_name: Option<String>,
    attributes: Attributes,
}

impl Default for Accordion {
    fn default() -> Self {
        Self::new()
    }
}

impl Accordion {
    #[must_use]
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            single: false,
            label: None,
            group_name: None,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = AccordionItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    #[must_use]
    pub fn push(mut self, item: AccordionItem) -> Self {
        self.items.push(item);
        self
    }

    #[must_use]
    pub const fn single(mut self, single: bool) -> Self {
        self.single = single;
        self
    }

    /// # Panics
    ///
    /// Panics if `label` is empty.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        let label = label.into();
        assert!(!label.trim().is_empty(), "Accordion accessible label 不可為空。");
        self.label = Some(label);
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

impl Component for Accordion {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Accordion {
    const NAME: &'static str = "Accordion";
    const ROOT: &'static str = "cg-accordion";
    const SLOTS: &'static [crate::Slot] = &[
        ("item", "cg-accordion__item"),
        ("summary", "cg-accordion__summary"),
        ("label", "cg-accordion__label"),
        ("indicator", "cg-accordion__indicator"),
        ("content", "cg-accordion__content"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Accordion {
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
        let seed = self.items.iter().map(|i| i.key.as_str()).collect::<Vec<_>>().join(",");
        let group_name = self
            .group_name
            .clone()
            .unwrap_or_else(|| format!("cg-accordion-{}", &crate::runtime::render::fingerprint(&seed)[..12]));

        let _ = write!(
            html,
            "<div{} data-component=\"accordion\"",
            self.attributes
                .render_except(&["cg-accordion"], &["data-component", "role", "aria-label"])
        );
        if let Some(label) = &self.label {
            let _ = write!(html, " role=\"group\" aria-label=\"{}\"", escape(label));
        }
        html.push('>');

        let mut has_open = false;
        for item in &self.items {
            let is_open = item.open && (!self.single || !has_open);
            has_open = has_open || is_open;
            let item_id = format!("{group_name}-{}", item.key);

            let _ = write!(
                html,
                "<details{} id=\"{}\" data-accordion-item=\"{}\"",
                item.attributes
                    .render_except(&["cg-accordion__item"], &["id", "name", "open", "data-accordion-item"]),
                escape(&item_id),
                escape(&item.key)
            );
            if self.single {
                let _ = write!(html, " name=\"{}\"", escape(&group_name));
            }
            if is_open {
                html.push_str(" open");
            }
            let _ = write!(
                html,
                "><summary class=\"cg-accordion__summary\" id=\"{}-summary\" aria-controls=\"{}-content\"><span class=\"cg-accordion__label\">",
                escape(&item_id),
                escape(&item_id)
            );
            if let Some(icon) = &item.icon {
                icon.write_html(html);
            }
            let _ = write!(
                html,
                "<span>{}</span></span><span class=\"cg-accordion__indicator\" aria-hidden=\"true\">⌄</span></summary><div class=\"cg-accordion__content\" id=\"{}-content\" role=\"region\" aria-labelledby=\"{}-summary\">{}</div></details>",
                item.label.to_markup(),
                escape(&item_id),
                escape(&item_id),
                item.content.as_str()
            );
        }
        html.push_str("</div>");
    }
}
