use laravel::view::Html;

use crate::Component;
use crate::alert::{Alert, FeedbackType};
use crate::attributes::{AttributeValue, Attributes};
use crate::html::Content;
use crate::icon::IconInput;

#[derive(Clone, Debug)]
pub struct Callout(Alert);

impl Callout {
    #[must_use]
    pub fn new(message: impl Into<Content>) -> Self {
        Self(Alert::new(message))
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<Content>) -> Self {
        self.0 = self.0.title(title);
        self
    }

    #[must_use]
    pub fn feedback_type(mut self, kind: FeedbackType) -> Self {
        self.0 = self.0.feedback_type(kind);
        self
    }

    #[must_use]
    pub fn success(mut self) -> Self {
        self.0 = self.0.success();
        self
    }

    #[must_use]
    pub fn info(mut self) -> Self {
        self.0 = self.0.info();
        self
    }

    #[must_use]
    pub fn warning(mut self) -> Self {
        self.0 = self.0.warning();
        self
    }

    #[must_use]
    pub fn danger(mut self) -> Self {
        self.0 = self.0.danger();
        self
    }

    #[must_use]
    pub fn icon(mut self, icon: impl Into<IconInput>) -> Self {
        self.0 = self.0.icon(icon);
        self
    }

    #[must_use]
    pub fn without_icon(mut self) -> Self {
        self.0 = self.0.without_icon();
        self
    }

    #[must_use]
    pub fn push_action(mut self, action: impl Component) -> Self {
        self.0 = self.0.push_action(action);
        self
    }

    #[must_use]
    pub fn push_action_html(mut self, html: Html) -> Self {
        self.0 = self.0.push_action_html(html);
        self
    }

    #[must_use]
    pub fn dismissible(mut self, dismissible: bool, close_label: Option<&str>) -> Self {
        self.0 = self.0.dismissible(dismissible, close_label);
        self
    }

    #[must_use]
    pub fn visibility_state(mut self, key: &str) -> Self {
        self.0 = self.0.visibility_state(key);
        self
    }

    #[must_use]
    pub fn attributes(mut self, attributes: Attributes) -> Self {
        self.0 = self.0.attributes(attributes);
        self
    }

    #[must_use]
    pub fn attribute(mut self, name: &str, value: impl Into<AttributeValue>) -> Self {
        self.0 = self.0.attribute(name, value);
        self
    }

    #[must_use]
    pub fn class(mut self, classes: &str) -> Self {
        self.0 = self.0.class(classes);
        self
    }
}

impl Component for Callout {
    fn write_html(&self, html: &mut String) {
        self.0.write_feedback(html, "aside", "callout");
    }
}
