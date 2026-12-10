use std::fmt::Write;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::button::{LinkerCall, assert_state_key};
use crate::html::{Content, escape, safe_link_url};
use crate::icon::{Icon, IconInput};
use crate::options::{Color, IconPosition, Size, Variant};

#[derive(Clone, Debug)]
pub enum Download {
    None,
    Default,
    Filename(String),
}

#[derive(Clone, Debug)]
pub struct Link {
    label: Content,
    url: String,
    color: Color,
    size: Size,
    variant: Variant,
    icon: Option<Icon>,
    icon_position: IconPosition,
    disabled: bool,
    icon_only: bool,
    accessible_label: Option<String>,
    target: String,
    rel: Vec<String>,
    download: Download,
    attributes: Attributes,
}

impl Link {
    pub const TARGETS: &'static [&'static str] = &["_self", "_blank", "_parent", "_top"];

    #[must_use]
    pub fn new(label: impl Into<Content>, url: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            url: url.into(),
            color: Color::Primary,
            size: Size::Md,
            variant: Variant::Solid,
            icon: None,
            icon_position: IconPosition::Before,
            disabled: false,
            icon_only: false,
            accessible_label: None,
            target: "_self".to_owned(),
            rel: Vec::new(),
            download: Download::None,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    #[must_use]
    pub const fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub const fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    #[must_use]
    pub fn icon(mut self, icon: impl Into<IconInput>) -> Self {
        self.icon = Some(icon.into().into_icon());
        self
    }

    #[must_use]
    pub const fn icon_position(mut self, position: IconPosition) -> Self {
        self.icon_position = position;
        self
    }

    #[must_use]
    pub fn icon_only(mut self, accessible_label: Option<&str>) -> Self {
        self.icon_only = true;
        self.accessible_label = accessible_label.map(str::to_owned);
        self
    }

    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// # Panics
    ///
    /// Panics if `target` is not in [`Self::TARGETS`].
    #[must_use]
    pub fn target(mut self, target: &str) -> Self {
        assert!(Self::TARGETS.contains(&target), "Link target 不合法。");
        self.target = target.to_owned();
        self
    }

    #[must_use]
    pub fn new_tab(mut self, new_tab: bool) -> Self {
        self.target = if new_tab { "_blank" } else { "_self" }.to_owned();
        self
    }

    /// # Panics
    ///
    /// Panics if any relation token is invalid.
    #[must_use]
    pub fn rel(mut self, relations: &str) -> Self {
        for token in relations.split_whitespace() {
            let valid = token.chars().next().is_some_and(|c| c.is_ascii_lowercase())
                && token
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
            assert!(valid, "Link rel token 不合法 [{token}]。");
            if !self.rel.iter().any(|r| r == token) {
                self.rel.push(token.to_owned());
            }
        }
        self
    }

    #[must_use]
    pub fn download(mut self, filename: Option<&str>) -> Self {
        self.download = match filename {
            Some(name) => Download::Filename(name.to_owned()),
            None => Download::Default,
        };
        self
    }

    /// Sets a client state key when clicked (`data-state-set="key=<json>"`), as PHP's `stateSet`.
    ///
    /// # Panics
    ///
    /// Panics if `key` is invalid.
    #[must_use]
    pub fn state_set(self, key: &str, value: impl Into<serde_json::Value>) -> Self {
        assert_state_key(key);
        let encoded = format!("{key}={}", value.into());
        self.attribute("data-state-set", encoded)
    }

    /// Toggles a boolean client state key when clicked.
    ///
    /// # Panics
    ///
    /// Panics if `key` is invalid.
    #[must_use]
    pub fn state_toggle(self, key: &str) -> Self {
        assert_state_key(key);
        self.attribute("data-state-toggle", key)
    }

    #[must_use]
    pub fn opens_modal(self, key: &str) -> Self {
        self.state_set(key, true)
    }

    #[must_use]
    pub fn closes_modal(self, key: &str) -> Self {
        self.state_set(key, false)
    }

    /// Calls a method on the nearest Linker host when clicked, as PHP's `linkerCall`.
    ///
    /// # Panics
    ///
    /// Panics when the call breaks PHP's `@linkerBind` rules.
    #[must_use]
    pub fn linker_call(self, call: impl Into<LinkerCall>) -> Self {
        let value = call
            .into()
            .attribute_value()
            .unwrap_or_else(|message| panic!("{message}"));
        self.attribute("data-linker-bind", value)
    }

    /// Binds one or more Linker calls on this link (`data-linker-bind`, PHP `@linkerBind`).
    ///
    /// # Panics
    ///
    /// Panics when the list is empty or any binding breaks PHP's `@linkerBind` rules.
    #[must_use]
    pub fn linker_bind(self, bindings: impl IntoIterator<Item = impl Into<LinkerCall>>) -> Self {
        let calls: Vec<LinkerCall> = bindings.into_iter().map(Into::into).collect();
        let value = LinkerCall::encode_bindings(&calls).unwrap_or_else(|message| panic!("{message}"));
        self.attribute("data-linker-bind", value)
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

    fn resolved_accessible_label(&self) -> Option<&str> {
        self.accessible_label
            .as_deref()
            .or_else(|| self.label.as_text())
            .filter(|label| !label.trim().is_empty())
    }
}

impl Component for Link {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Link {
    const NAME: &'static str = "Link";
    const ROOT: &'static str = "cg-link";
    const SLOTS: &'static [crate::Slot] = &[("label", "cg-action__label"), ("icon", "cg-icon")];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Link {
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
        assert!(
            safe_link_url(&self.url),
            "Link url 只接受安全的相對、http、https、mailto 或 tel 網址。"
        );
        if self.icon_only {
            assert!(self.icon.is_some(), "iconOnly Action 必須設定 icon。");
            assert!(
                self.resolved_accessible_label().is_some(),
                "iconOnly Action 需要純文字 accessible label。"
            );
        }

        let variant = format!("cg-action--{}", self.variant);
        let color = format!("cg-action--{}", self.color);
        let size = format!("cg-action--{}", self.size);
        let icon_only = if self.icon_only { "cg-action--icon-only" } else { "" };
        let disabled_cls = if self.disabled { "is-disabled" } else { "" };
        let classes = ["cg-action", "cg-link", &variant, &color, &size, icon_only, disabled_cls];

        if self.disabled {
            html.push_str("<span");
            html.push_str(
                &self
                    .attributes
                    .render_except(&classes, &["data-linker-bind", "data-state-set", "data-state-toggle"]),
            );
            html.push_str(" data-component=\"link\" role=\"link\" aria-disabled=\"true\" tabindex=\"-1\"");
            if self.icon_only {
                let _ = write!(
                    html,
                    " aria-label=\"{}\"",
                    escape(self.resolved_accessible_label().unwrap_or_default())
                );
            }
            html.push('>');
        } else {
            let mut rel = self.rel.clone();
            if self.target == "_blank" {
                for token in ["noopener", "noreferrer"] {
                    if !rel.iter().any(|r| r == token) {
                        rel.push(token.to_owned());
                    }
                }
            }
            let download_attr = match &self.download {
                Download::None => None,
                Download::Default => Some(AttributeValue::Flag(true)),
                Download::Filename(name) => Some(AttributeValue::Text(name.clone())),
            };
            html.push_str("<a");
            html.push_str(
                &self
                    .attributes
                    .render_with(&classes, &[("download", download_attr)], &[]),
            );
            let _ = write!(
                html,
                " data-component=\"link\" href=\"{}\" target=\"{}\"",
                escape(&self.url),
                escape(&self.target)
            );
            if !rel.is_empty() {
                let _ = write!(html, " rel=\"{}\"", escape(&rel.join(" ")));
            }
            if self.icon_only {
                let _ = write!(
                    html,
                    " aria-label=\"{}\"",
                    escape(self.resolved_accessible_label().unwrap_or_default())
                );
            }
            html.push('>');
        }

        if let Some(icon) = self
            .icon
            .as_ref()
            .filter(|_| self.icon_position == IconPosition::Before)
        {
            icon.write_html(html);
        }
        let label_cls = if self.icon_only {
            "cg-action__label cg-visually-hidden"
        } else {
            "cg-action__label"
        };
        let _ = write!(html, "<span class=\"{label_cls}\">{}</span>", self.label.to_markup());
        if let Some(icon) = self.icon.as_ref().filter(|_| self.icon_position == IconPosition::After) {
            icon.write_html(html);
        }

        html.push_str(if self.disabled { "</span>" } else { "</a>" });
    }
}
