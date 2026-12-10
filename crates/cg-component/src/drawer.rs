use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::button::Button;
use crate::html::Content;
use crate::modal::Modal;

#[derive(Clone, Debug)]
pub struct Drawer(Modal);

impl Drawer {
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self(Modal::new(name).variant("right"))
    }

    /// # Panics
    ///
    /// Panics if `side` is not `left` or `right`.
    #[must_use]
    pub fn side(mut self, side: &str) -> Self {
        assert!(matches!(side, "left" | "right"), "Drawer side 只接受 left 或 right。");
        self.0 = self.0.variant(side);
        self
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<Content>) -> Self {
        self.0 = self.0.title(title);
        self
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.0 = self.0.description(description);
        self
    }

    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.0 = self.0.label(label);
        self
    }

    #[must_use]
    pub fn static_backdrop(mut self, is_static: bool) -> Self {
        self.0 = self.0.static_backdrop(is_static);
        self
    }

    #[must_use]
    pub fn close_button(mut self, show: bool) -> Self {
        self.0 = self.0.close_button(show);
        self
    }

    #[must_use]
    pub fn push(mut self, component: impl Component) -> Self {
        self.0 = self.0.push(component);
        self
    }

    #[must_use]
    pub fn body(mut self, content: impl Into<Content>) -> Self {
        self.0 = self.0.body(content);
        self
    }

    #[must_use]
    pub fn push_footer(mut self, action: impl Component) -> Self {
        self.0 = self.0.push_footer(action);
        self
    }

    #[must_use]
    pub fn open_button(&self, label: impl Into<Content>) -> Button {
        self.0.open_button(label)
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

impl Component for Drawer {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Drawer {
    const NAME: &'static str = "Drawer";
    const ROOT: &'static str = "cg-modal";
    const SLOTS: &'static [crate::Slot] = &[
        ("backdrop", "cg-modal-backdrop"),
        ("panel", "cg-modal-panel"),
        ("head", "cg-modal-head"),
        ("heading", "cg-modal-heading"),
        ("title", "cg-modal-title"),
        ("description", "cg-modal-description"),
        ("close", "cg-modal-close"),
        ("body", "cg-modal-body"),
        ("foot", "cg-modal-foot"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        crate::Slotted::slot_attributes(&self.0)
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        crate::Slotted::slot_attributes_mut(&mut self.0)
    }
}

impl Drawer {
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
        self.0.write_modal(html, "drawer");
    }
}
