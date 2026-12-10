use std::fmt::Write;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::escape;

#[derive(Clone, Debug)]
pub struct Spinner {
    label: String,
    color: &'static str,
    size: &'static str,
    decorative: bool,
    attributes: Attributes,
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new("載入中")
    }
}

impl Spinner {
    /// # Panics
    ///
    /// Panics if `label` is empty.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        let label = label.into();
        assert!(!label.trim().is_empty(), "Spinner accessible label 不可為空。");
        Self {
            label,
            color: "current",
            size: "md",
            decorative: false,
            attributes: Attributes::default(),
        }
    }

    /// # Panics
    ///
    /// Panics if `color` is unsupported.
    #[must_use]
    pub fn color(mut self, color: &str) -> Self {
        self.color = match color {
            "current" => "current",
            "primary" => "primary",
            "success" => "success",
            "warning" => "warning",
            "danger" => "danger",
            "info" => "info",
            _ => panic!("Spinner color 不受支援。"),
        };
        self
    }

    /// # Panics
    ///
    /// Panics if `size` is unsupported.
    #[must_use]
    pub fn size(mut self, size: &str) -> Self {
        self.size = match size {
            "xs" => "xs",
            "sm" => "sm",
            "md" => "md",
            "lg" => "lg",
            "xl" => "xl",
            _ => panic!("Spinner size 不受支援。"),
        };
        self
    }

    #[must_use]
    pub const fn decorative(mut self, decorative: bool) -> Self {
        self.decorative = decorative;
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

impl Component for Spinner {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Spinner {
    const NAME: &'static str = "Spinner";
    const ROOT: &'static str = "cg-spinner";
    const SLOTS: &'static [crate::Slot] = &[("track", "cg-spinner__track"), ("arc", "cg-spinner__arc")];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Spinner {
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
        let color_cls = format!("cg-spinner--{}", self.color);
        let size_cls = format!("cg-spinner--{}", self.size);
        let _ = write!(
            html,
            "<span{} data-component=\"spinner\"",
            self.attributes.render_except(
                &["cg-spinner", &color_cls, &size_cls],
                &["data-component", "role", "aria-label", "aria-hidden"]
            )
        );
        if self.decorative {
            html.push_str(" aria-hidden=\"true\">");
        } else {
            let _ = write!(html, " role=\"status\" aria-label=\"{}\">", escape(&self.label));
        }
        html.push_str("<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><circle class=\"cg-spinner__track\" cx=\"12\" cy=\"12\" r=\"9\" fill=\"none\" stroke-width=\"3\"></circle><path class=\"cg-spinner__arc\" d=\"M12 3a9 9 0 0 1 9 9\" fill=\"none\" stroke-width=\"3\" stroke-linecap=\"round\"></path></svg></span>");
    }
}
