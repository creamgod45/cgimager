use std::fmt::Write;

use laravel::view::Html;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{escape, is_valid_html_id};
use crate::popover::inject_first_tag_attrs;

#[derive(Clone, Debug)]
pub struct Tooltip {
    trigger: Html,
    content: String,
    placement: &'static str,
    delay: u16,
    offset: u8,
    tooltip_id: String,
    attributes: Attributes,
}

impl Tooltip {
    #[must_use]
    pub fn new(trigger: impl Component, content: impl Into<String>) -> Self {
        Self::with_trigger_html(trigger.render(), content)
    }

    #[must_use]
    pub fn with_trigger_html(trigger: Html, content: impl Into<String>) -> Self {
        Self {
            trigger,
            content: content.into(),
            placement: "top",
            delay: 300,
            offset: 8,
            tooltip_id: format!("cg-tooltip-{}", laravel::str::random(10)),
            attributes: Attributes::default(),
        }
    }

    /// # Panics
    ///
    /// Panics if `id` is not a valid HTML ID.
    #[must_use]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        let id = id.into();
        assert!(is_valid_html_id(&id), "Tooltip id 不合法 [{id}]。");
        self.tooltip_id = id;
        self
    }

    /// # Panics
    ///
    /// Panics if `placement` is not `top`, `right`, `bottom`, or `left`.
    #[must_use]
    pub fn placement(mut self, placement: &str) -> Self {
        self.placement = match placement {
            "top" => "top",
            "right" => "right",
            "bottom" => "bottom",
            "left" => "left",
            _ => panic!("Tooltip placement 只接受 top、right、bottom 或 left。"),
        };
        self
    }

    /// # Panics
    ///
    /// Panics if `milliseconds > 5000`.
    #[must_use]
    pub fn delay(mut self, milliseconds: u16) -> Self {
        assert!(milliseconds <= 5000, "Tooltip delay 必須介於 0 到 5000 毫秒。");
        self.delay = milliseconds;
        self
    }

    /// # Panics
    ///
    /// Panics if `pixels > 64`.
    #[must_use]
    pub fn offset(mut self, pixels: u8) -> Self {
        assert!(pixels <= 64, "Tooltip offset 必須介於 0 到 64。");
        self.offset = pixels;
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

impl Component for Tooltip {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Tooltip {
    const NAME: &'static str = "Tooltip";
    const ROOT: &'static str = "cg-tooltip-root";
    const SLOTS: &'static [crate::Slot] = &[("bubble", "cg-tooltip")];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Tooltip {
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
        let _ = write!(
            html,
            "<span{} data-component=\"tooltip\" data-floating=\"tooltip\" data-floating-placement=\"{}\" data-floating-align=\"center\" data-floating-offset=\"{}\" data-floating-delay=\"{}\">",
            self.attributes.render_except(
                &["cg-floating-root", "cg-tooltip-root"],
                &[
                    "data-component",
                    "data-floating",
                    "data-floating-placement",
                    "data-floating-align",
                    "data-floating-offset",
                    "data-floating-delay",
                ]
            ),
            self.placement,
            self.offset,
            self.delay
        );

        let trigger_extra = format!(
            " aria-describedby=\"{}\" data-floating-trigger=\"\"",
            escape(&self.tooltip_id)
        );
        html.push_str(&inject_first_tag_attrs(self.trigger.as_str(), &trigger_extra));

        let _ = write!(
            html,
            "<span class=\"cg-tooltip\" id=\"{}\" role=\"tooltip\" data-floating-panel hidden>{}</span></span>",
            escape(&self.tooltip_id),
            escape(&self.content)
        );
    }
}
