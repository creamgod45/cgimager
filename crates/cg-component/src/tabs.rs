use std::fmt::Write;

use laravel::view::Html;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{Content, escape};
use crate::icon::{Icon, IconInput};

#[derive(Clone, Debug)]
pub struct Tab {
    key: String,
    label: Content,
    icon: Option<Icon>,
    content: Html,
    disabled: bool,
    attributes: Attributes,
}

impl Tab {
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
        assert!(valid, "Tab key 不合法 [{key}]。");
        Self {
            key,
            label: label.into(),
            icon: None,
            content: Html::raw(content.into().to_markup().into_owned()),
            disabled: false,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn icon(mut self, icon: impl Into<IconInput>) -> Self {
        self.icon = Some(icon.into().into_icon());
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
pub struct Tabs {
    tabs: Vec<Tab>,
    active_tab: Option<String>,
    orientation: &'static str,
    activation: &'static str,
    label: String,
    state_key: String,
    scope: Option<String>,
    attributes: Attributes,
}

impl Default for Tabs {
    fn default() -> Self {
        Self::new()
    }
}

impl Tabs {
    #[must_use]
    pub fn new() -> Self {
        Self {
            tabs: Vec::new(),
            active_tab: None,
            orientation: "horizontal",
            activation: "automatic",
            label: "頁籤".to_owned(),
            state_key: "activeTab".to_owned(),
            scope: None,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn tabs(mut self, tabs: impl IntoIterator<Item = Tab>) -> Self {
        self.tabs = tabs.into_iter().collect();
        self
    }

    #[must_use]
    pub fn push(mut self, tab: Tab) -> Self {
        self.tabs.push(tab);
        self
    }

    #[must_use]
    pub fn active(mut self, key: impl Into<String>) -> Self {
        self.active_tab = Some(key.into());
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
            _ => panic!("Tabs orientation 只接受 horizontal 或 vertical。"),
        };
        self
    }

    /// # Panics
    ///
    /// Panics if `activation` is not `automatic` or `manual`.
    #[must_use]
    pub fn activation(mut self, activation: &str) -> Self {
        self.activation = match activation {
            "automatic" => "automatic",
            "manual" => "manual",
            _ => panic!("Tabs activation 只接受 automatic 或 manual。"),
        };
        self
    }

    /// # Panics
    ///
    /// Panics if `label` is empty.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        let label = label.into();
        assert!(!label.trim().is_empty(), "Tabs accessible label 不可為空。");
        self.label = label;
        self
    }

    #[must_use]
    pub fn state_key(mut self, key: impl Into<String>) -> Self {
        self.state_key = key.into();
        self
    }

    #[must_use]
    pub fn scope(mut self, scope: impl Into<String>) -> Self {
        self.scope = Some(scope.into());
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

impl Component for Tabs {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Tabs {
    const NAME: &'static str = "Tabs";
    const ROOT: &'static str = "cg-tabs";
    const SLOTS: &'static [crate::Slot] = &[
        ("list", "cg-tabs__list"),
        ("tab", "cg-tabs__tab"),
        ("panels", "cg-tabs__panels"),
        ("panel", "cg-tabs__panel"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Tabs {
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
        let active = self
            .active_tab
            .as_deref()
            .or_else(|| self.tabs.iter().find(|t| !t.disabled).map(|t| t.key.as_str()));

        if let Some(active_key) = active {
            let found = self
                .tabs
                .iter()
                .find(|t| t.key == active_key)
                .unwrap_or_else(|| panic!("Tabs active key [{active_key}] 不存在。"));
            assert!(
                !found.disabled,
                "Tabs active key [{active_key}] 不可指向 disabled tab。"
            );
        }

        let seed = self.tabs.iter().map(|t| t.key.as_str()).collect::<Vec<_>>().join(",");
        let scope = self
            .scope
            .clone()
            .unwrap_or_else(|| format!("tabs-{}", &crate::runtime::render::fingerprint(&seed)[..12]));
        let dom_id = format!("cg-tabs-{scope}");
        let orient_cls = format!("cg-tabs--{}", self.orientation);

        let mut attrs = self.attributes.clone();
        attrs.set("data-render-blade-object", scope.as_str());
        attrs.set("data-render-allow", "state:read state:write");

        let _ = write!(
            html,
            "<div{} id=\"{}\" data-component=\"tabs\" data-tabs=\"{}\" data-tabs-active=\"{}\" data-tabs-activation=\"{}\"><div class=\"cg-tabs__list\" role=\"tablist\" aria-label=\"{}\" aria-orientation=\"{}\">",
            attrs.render_except(
                &["cg-tabs", &orient_cls],
                &[
                    "id",
                    "data-component",
                    "data-tabs",
                    "data-tabs-active",
                    "data-tabs-activation"
                ]
            ),
            escape(&dom_id),
            escape(&self.state_key),
            escape(active.unwrap_or_default()),
            self.activation,
            escape(&self.label),
            self.orientation
        );

        for tab in &self.tabs {
            let selected = Some(tab.key.as_str()) == active;
            let tab_id = format!("{dom_id}-tab-{}", tab.key);
            let panel_id = format!("{dom_id}-panel-{}", tab.key);
            let _ = write!(
                html,
                "<button type=\"button\" class=\"cg-tabs__tab{}\" id=\"{}\" role=\"tab\" data-tab-value=\"{}\" aria-controls=\"{}\" aria-selected=\"{}\" tabindex=\"{}\"{}>",
                if selected { " is-active" } else { "" },
                escape(&tab_id),
                escape(&tab.key),
                escape(&panel_id),
                if selected { "true" } else { "false" },
                if selected { "0" } else { "-1" },
                if tab.disabled { " disabled" } else { "" }
            );
            if let Some(icon) = &tab.icon {
                icon.write_html(html);
            }
            let _ = write!(html, "<span>{}</span></button>", tab.label.to_markup());
        }

        html.push_str("</div><div class=\"cg-tabs__panels\">");
        for tab in &self.tabs {
            let selected = Some(tab.key.as_str()) == active;
            let tab_id = format!("{dom_id}-tab-{}", tab.key);
            let panel_id = format!("{dom_id}-panel-{}", tab.key);
            let _ = write!(
                html,
                "<section{} id=\"{}\" role=\"tabpanel\" data-tab-panel=\"{}\" aria-labelledby=\"{}\" tabindex=\"0\"{}>{}</section>",
                tab.attributes.render_except(
                    &["cg-tabs__panel"],
                    &["id", "role", "data-tab-panel", "aria-labelledby", "tabindex", "hidden"]
                ),
                escape(&panel_id),
                escape(&tab.key),
                escape(&tab_id),
                if selected { "" } else { " hidden" },
                tab.content.as_str()
            );
        }
        html.push_str("</div></div>");
    }
}
