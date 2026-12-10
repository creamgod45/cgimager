use std::fmt::Write;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{Content, escape, is_valid_html_id};

#[derive(Clone, Debug)]
pub struct SkipLink {
    target: String,
    label: Content,
    position: String,
    attributes: Attributes,
}

impl SkipLink {
    pub const POSITIONS: &'static [&'static str] = &["start", "center", "end"];

    /// # Panics
    ///
    /// Panics if `target` (after stripping leading `#`) is not a valid HTML ID.
    #[must_use]
    pub fn new(target: &str) -> Self {
        let target = target.trim_start_matches('#');
        assert!(is_valid_html_id(target), "SkipLink target ID 不合法 [{target}]。");
        Self {
            target: target.to_owned(),
            label: Content::from("跳至主要內容"),
            position: "start".to_owned(),
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn label(mut self, label: impl Into<Content>) -> Self {
        self.label = label.into();
        self
    }

    /// # Panics
    ///
    /// Panics if `position` is not `start`, `center`, or `end`.
    #[must_use]
    pub fn position(mut self, position: &str) -> Self {
        assert!(
            Self::POSITIONS.contains(&position),
            "SkipLink position 只接受 start、center 或 end。"
        );
        self.position = position.to_owned();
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

impl Component for SkipLink {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for SkipLink {
    const NAME: &'static str = "SkipLink";
    const ROOT: &'static str = "";
    const SLOTS: &'static [crate::Slot] = &[];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl SkipLink {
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
        if let Some(text) = self.label.as_text() {
            assert!(!text.trim().is_empty(), "SkipLink label 不可為空。");
        }
        let pos_class = format!("cg-skip-link--{}", self.position);
        let target = escape(&self.target);
        let _ = write!(
            html,
            "<a{} data-component=\"skip-link\" data-skip-link=\"{target}\" href=\"#{target}\">{}</a>",
            self.attributes.render_except(
                &["cg-skip-link", &pos_class],
                &["data-component", "data-skip-link", "href"]
            ),
            self.label.to_markup()
        );
    }
}
