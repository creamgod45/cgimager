use std::fmt::Write;
use std::str::FromStr;

use laravel::view::Html;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{Content, escape};
use crate::icon::{Icon, IconInput};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeedbackType {
    Success,
    Info,
    Warning,
    Danger,
}

impl FeedbackType {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Danger => "danger",
        }
    }

    #[must_use]
    pub const fn default_icon(self) -> &'static str {
        match self {
            Self::Success => "check",
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Danger => "x",
        }
    }

    #[must_use]
    pub const fn role(self) -> &'static str {
        match self {
            Self::Danger => "alert",
            _ => "status",
        }
    }

    #[must_use]
    pub const fn live(self) -> &'static str {
        match self {
            Self::Danger => "assertive",
            _ => "polite",
        }
    }
}

impl FromStr for FeedbackType {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "success" => Ok(Self::Success),
            "info" => Ok(Self::Info),
            "warning" => Ok(Self::Warning),
            "danger" => Ok(Self::Danger),
            _ => Err("Alert type 只接受 success、info、warning 或 danger。".to_owned()),
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) enum FeedbackIcon {
    Auto,
    None,
    Custom(Icon),
}

#[derive(Clone, Debug)]
pub struct Alert {
    pub(crate) message: Content,
    pub(crate) title: Option<Content>,
    pub(crate) feedback_type: FeedbackType,
    pub(crate) icon: FeedbackIcon,
    pub(crate) actions: Vec<Html>,
    pub(crate) dismissible: bool,
    pub(crate) close_label: String,
    pub(crate) visibility_state_key: String,
    pub(crate) scope: Option<String>,
    pub(crate) attributes: Attributes,
}

impl Alert {
    #[must_use]
    pub fn new(message: impl Into<Content>) -> Self {
        Self {
            message: message.into(),
            title: None,
            feedback_type: FeedbackType::Info,
            icon: FeedbackIcon::Auto,
            actions: Vec::new(),
            dismissible: false,
            close_label: "關閉通知".to_owned(),
            visibility_state_key: "visible".to_owned(),
            scope: None,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<Content>) -> Self {
        self.title = Some(title.into());
        self
    }

    #[must_use]
    pub const fn feedback_type(mut self, kind: FeedbackType) -> Self {
        self.feedback_type = kind;
        self
    }

    #[must_use]
    pub const fn success(self) -> Self {
        self.feedback_type(FeedbackType::Success)
    }

    #[must_use]
    pub const fn info(self) -> Self {
        self.feedback_type(FeedbackType::Info)
    }

    #[must_use]
    pub const fn warning(self) -> Self {
        self.feedback_type(FeedbackType::Warning)
    }

    #[must_use]
    pub const fn danger(self) -> Self {
        self.feedback_type(FeedbackType::Danger)
    }

    #[must_use]
    pub fn icon(mut self, icon: impl Into<IconInput>) -> Self {
        self.icon = FeedbackIcon::Custom(icon.into().into_icon());
        self
    }

    #[must_use]
    pub fn without_icon(mut self) -> Self {
        self.icon = FeedbackIcon::None;
        self
    }

    #[must_use]
    pub fn push_action(mut self, action: impl Component) -> Self {
        self.actions.push(action.render());
        self
    }

    #[must_use]
    pub fn push_action_html(mut self, html: Html) -> Self {
        self.actions.push(html);
        self
    }

    /// # Panics
    ///
    /// Panics if `dismissible` is true and `close_label` is empty.
    #[must_use]
    pub fn dismissible(mut self, dismissible: bool, close_label: Option<&str>) -> Self {
        let label = close_label.unwrap_or("關閉通知");
        assert!(!dismissible || !label.trim().is_empty(), "Alert close label 不可為空。");
        self.dismissible = dismissible;
        self.close_label = label.to_owned();
        self
    }

    /// # Panics
    ///
    /// Panics if `key` is invalid.
    #[must_use]
    pub fn visibility_state(mut self, key: &str) -> Self {
        let valid = key.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
            && key
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'));
        assert!(valid, "Alert visibility state key 不合法 [{key}]。");
        self.visibility_state_key = key.to_owned();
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

    pub(crate) fn resolved_icon(&self) -> Option<Icon> {
        match &self.icon {
            FeedbackIcon::Auto => Some(Icon::new(self.feedback_type.default_icon())),
            FeedbackIcon::None => None,
            FeedbackIcon::Custom(icon) => Some(icon.clone()),
        }
    }

    pub(crate) fn write_feedback(&self, html: &mut String, tag: &str, kind: &str) {
        let kind_cls = format!("cg-{kind}");
        let type_cls = format!("cg-feedback--{}", self.feedback_type.as_str());
        let mut attrs = self.attributes.clone();
        if self.dismissible {
            let scope = self.scope.clone().unwrap_or_else(|| {
                format!(
                    "{kind}-{}",
                    &crate::runtime::render::fingerprint(&self.message.to_markup())[..12]
                )
            });
            attrs.set("data-render-blade-object", scope);
            attrs.set("data-render-allow", "state:read state:write");
            attrs.set("data-state-init", format!("{}=true", self.visibility_state_key));
        }

        let _ = write!(
            html,
            "<{tag}{} data-component=\"{kind}\" role=\"{}\" aria-live=\"{}\" aria-atomic=\"true\"",
            attrs.render_except(
                &["cg-feedback", &kind_cls, &type_cls],
                &["data-component", "role", "aria-live", "aria-atomic", "data-state-show"]
            ),
            self.feedback_type.role(),
            self.feedback_type.live()
        );
        if self.dismissible {
            let _ = write!(html, " data-state-show=\"{}\"", escape(&self.visibility_state_key));
        }
        html.push('>');

        if let Some(icon) = self.resolved_icon() {
            html.push_str("<span class=\"cg-feedback__icon\">");
            icon.write_html(html);
            html.push_str("</span>");
        }

        html.push_str("<div class=\"cg-feedback__body\">");
        if let Some(title) = self.title.as_ref().filter(|t| !t.is_empty()) {
            let _ = write!(html, "<p class=\"cg-feedback__title\">{}</p>", title.to_markup());
        }
        let _ = write!(
            html,
            "<div class=\"cg-feedback__message\">{}</div>",
            self.message.to_markup()
        );
        if !self.actions.is_empty() {
            html.push_str("<div class=\"cg-feedback__actions\">");
            for action in &self.actions {
                html.push_str(action.as_str());
            }
            html.push_str("</div>");
        }
        html.push_str("</div>");

        if self.dismissible {
            let _ = write!(
                html,
                "<button type=\"button\" class=\"cg-feedback__close\" data-state-set=\"{}=false\" aria-label=\"{}\">×</button>",
                escape(&self.visibility_state_key),
                escape(&self.close_label)
            );
        }

        let _ = write!(html, "</{tag}>");
    }
}

impl Component for Alert {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Alert {
    const NAME: &'static str = "Alert";
    const ROOT: &'static str = "cg-feedback";
    const SLOTS: &'static [crate::Slot] = &[
        ("icon", "cg-feedback__icon"),
        ("body", "cg-feedback__body"),
        ("title", "cg-feedback__title"),
        ("message", "cg-feedback__message"),
        ("actions", "cg-feedback__actions"),
        ("close", "cg-feedback__close"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Alert {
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
        self.write_feedback(html, "div", "alert");
    }
}
