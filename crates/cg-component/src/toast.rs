use std::fmt::Write;

use laravel::view::Html;

use crate::Component;
use crate::alert::{Alert, FeedbackType};
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{Content, escape, is_valid_html_id};
use crate::icon::IconInput;

#[derive(Clone, Debug)]
pub struct Toast {
    inner: Alert,
    toast_id: String,
    timeout: u64,
    delay: u64,
}

impl Toast {
    #[must_use]
    pub fn new(message: impl Into<Content>) -> Self {
        let inner = Alert::new(message).dismissible(true, None);
        let toast_id = format!("toast-{}", laravel::str::random(10));
        Self {
            inner,
            toast_id,
            timeout: 6000,
            delay: 0,
        }
    }

    /// # Panics
    ///
    /// Panics if `id` is not a valid HTML ID.
    #[must_use]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        let id = id.into();
        assert!(is_valid_html_id(&id), "Toast id 不合法 [{id}]。");
        self.toast_id = id;
        self
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<Content>) -> Self {
        self.inner = self.inner.title(title);
        self
    }

    #[must_use]
    pub fn feedback_type(mut self, kind: FeedbackType) -> Self {
        self.inner = self.inner.feedback_type(kind);
        self
    }

    #[must_use]
    pub fn success(self) -> Self {
        self.feedback_type(FeedbackType::Success)
    }

    #[must_use]
    pub fn info(self) -> Self {
        self.feedback_type(FeedbackType::Info)
    }

    #[must_use]
    pub fn warning(self) -> Self {
        self.feedback_type(FeedbackType::Warning)
    }

    #[must_use]
    pub fn danger(self) -> Self {
        self.feedback_type(FeedbackType::Danger)
    }

    #[must_use]
    pub fn icon(mut self, icon: impl Into<IconInput>) -> Self {
        self.inner = self.inner.icon(icon);
        self
    }

    #[must_use]
    pub fn without_icon(mut self) -> Self {
        self.inner = self.inner.without_icon();
        self
    }

    #[must_use]
    pub const fn timeout(mut self, milliseconds: u64) -> Self {
        self.timeout = milliseconds;
        self
    }

    #[must_use]
    pub const fn delay(mut self, milliseconds: u64) -> Self {
        self.delay = milliseconds;
        self
    }

    #[must_use]
    pub fn stay(self, closeable: bool) -> Self {
        self.timeout(0).dismissible(closeable, None)
    }

    #[must_use]
    pub fn dismissible(mut self, dismissible: bool, close_label: Option<&str>) -> Self {
        self.inner = self.inner.dismissible(dismissible, close_label);
        self
    }

    #[must_use]
    pub fn push_action(mut self, action: impl Component) -> Self {
        self.inner = self.inner.push_action(action);
        self
    }

    #[must_use]
    pub fn push_action_html(mut self, html: Html) -> Self {
        self.inner = self.inner.push_action_html(html);
        self
    }

    #[must_use]
    pub fn attributes(mut self, attributes: Attributes) -> Self {
        self.inner = self.inner.attributes(attributes);
        self
    }

    #[must_use]
    pub fn attribute(mut self, name: &str, value: impl Into<AttributeValue>) -> Self {
        self.inner = self.inner.attribute(name, value);
        self
    }

    #[must_use]
    pub fn class(mut self, classes: &str) -> Self {
        self.inner = self.inner.class(classes);
        self
    }
}

impl Component for Toast {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Toast {
    const NAME: &'static str = "Toast";
    const ROOT: &'static str = "cg-note";
    const SLOTS: &'static [crate::Slot] = &[
        ("icon", "cg-note-icon"),
        ("body", "cg-note-body"),
        ("title", "cg-note-title"),
        ("message", "cg-note-message"),
        ("actions", "cg-note-actions"),
        ("close", "cg-note-close"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.inner.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.inner.attributes
    }
}

impl Toast {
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
        let type_cls = format!("cg-note--{}", self.inner.feedback_type.as_str());
        let _ = write!(
            html,
            "<div{} data-component=\"toast\" data-notify-static data-notify-id=\"{}\" data-notify-kind=\"toast\" data-notify-timeout=\"{}\" data-notify-delay=\"{}\" role=\"{}\" aria-live=\"{}\" aria-atomic=\"true\">",
            self.inner.attributes.render_except(
                &["cg-note", "cg-note--toast", &type_cls],
                &[
                    "data-component",
                    "data-notify-static",
                    "data-notify-id",
                    "data-notify-kind",
                    "data-notify-timeout",
                    "data-notify-delay",
                    "role",
                    "aria-live",
                    "aria-atomic",
                ]
            ),
            escape(&self.toast_id),
            self.timeout,
            self.delay,
            self.inner.feedback_type.role(),
            self.inner.feedback_type.live()
        );

        if let Some(icon) = self.inner.resolved_icon() {
            html.push_str("<span class=\"cg-note-icon\">");
            icon.write_html(html);
            html.push_str("</span>");
        }

        html.push_str("<div class=\"cg-note-body\">");
        if let Some(title) = self.inner.title.as_ref().filter(|t| !t.is_empty()) {
            let _ = write!(html, "<p class=\"cg-note-title\">{}</p>", title.to_markup());
        }
        let _ = write!(
            html,
            "<div class=\"cg-note-message\">{}</div>",
            self.inner.message.to_markup()
        );
        if !self.inner.actions.is_empty() {
            html.push_str("<div class=\"cg-note-actions\">");
            for action in &self.inner.actions {
                html.push_str(action.as_str());
            }
            html.push_str("</div>");
        }
        html.push_str("</div>");

        if self.inner.dismissible {
            let _ = write!(
                html,
                "<button type=\"button\" class=\"cg-note-close\" data-notify-action=\"dismiss\" aria-label=\"{}\">×</button>",
                escape(&self.inner.close_label)
            );
        }

        html.push_str("</div>");
    }
}
