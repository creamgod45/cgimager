use std::fmt::Write;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::escape;
use crate::progress_bar::{ProgressValue, format_number};

#[derive(Clone, Debug)]
pub struct ProgressIndicator {
    progress: ProgressValue,
    color: &'static str,
    size: &'static str,
    attributes: Attributes,
}

impl Default for ProgressIndicator {
    fn default() -> Self {
        Self::new("處理進度")
    }
}

impl ProgressIndicator {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            progress: ProgressValue::new(label),
            color: "primary",
            size: "md",
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.progress.label = label.into();
        self
    }

    #[must_use]
    pub const fn value(mut self, value: f64) -> Self {
        self.progress.value = Some(value);
        self
    }

    #[must_use]
    pub fn range(mut self, min: f64, max: f64) -> Self {
        self.progress.set_range(min, max);
        self
    }

    #[must_use]
    pub const fn show_value(mut self, show: bool) -> Self {
        self.progress.show_value = show;
        self
    }

    #[must_use]
    pub fn unit(mut self, suffix: impl Into<String>, prefix: impl Into<String>) -> Self {
        self.progress.suffix = suffix.into();
        self.progress.prefix = prefix.into();
        self
    }

    /// # Panics
    ///
    /// Panics if `color` is unsupported.
    #[must_use]
    pub fn color(mut self, color: &str) -> Self {
        self.color = match color {
            "primary" => "primary",
            "success" => "success",
            "warning" => "warning",
            "danger" => "danger",
            "info" => "info",
            _ => panic!("ProgressIndicator color 不受支援。"),
        };
        self
    }

    /// # Panics
    ///
    /// Panics if `size` is not `sm`, `md`, `lg`, or `xl`.
    #[must_use]
    pub fn size(mut self, size: &str) -> Self {
        self.size = match size {
            "sm" => "sm",
            "md" => "md",
            "lg" => "lg",
            "xl" => "xl",
            _ => panic!("ProgressIndicator size 只接受 sm、md、lg 或 xl。"),
        };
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

impl Component for ProgressIndicator {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for ProgressIndicator {
    const NAME: &'static str = "ProgressIndicator";
    const ROOT: &'static str = "cg-progress-indicator";
    const SLOTS: &'static [crate::Slot] = &[
        ("svg", "cg-progress-indicator__svg"),
        ("track", "cg-progress-indicator__track"),
        ("value", "cg-progress-indicator__value"),
        ("text", "cg-progress-indicator__text"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl ProgressIndicator {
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
        let data = self.progress.resolve();
        let indeterminate = data.value.is_none();
        let color_cls = format!("cg-progress-indicator--{}", self.color);
        let size_cls = format!("cg-progress-indicator--{}", self.size);
        let indet_cls = if indeterminate { "is-indeterminate" } else { "" };

        let _ = write!(
            html,
            "<div{} data-component=\"progress-indicator\" role=\"progressbar\" aria-label=\"{}\" aria-valuemin=\"{}\" aria-valuemax=\"{}\"",
            self.attributes.render_except(
                &["cg-progress-indicator", &color_cls, &size_cls, indet_cls],
                &[
                    "data-component",
                    "role",
                    "aria-label",
                    "aria-valuemin",
                    "aria-valuemax",
                    "aria-valuenow",
                    "aria-valuetext",
                ]
            ),
            escape(&data.label),
            data.min,
            data.max
        );
        if let (Some(val), Some(disp)) = (&data.value, &data.display_value) {
            let _ = write!(html, " aria-valuenow=\"{val}\" aria-valuetext=\"{}\"", escape(disp));
        }
        html.push_str("><svg class=\"cg-progress-indicator__svg\" viewBox=\"0 0 36 36\" aria-hidden=\"true\"><circle class=\"cg-progress-indicator__track\" cx=\"18\" cy=\"18\" r=\"15.9155\" fill=\"none\" stroke-width=\"3\"></circle><circle class=\"cg-progress-indicator__value\" cx=\"18\" cy=\"18\" r=\"15.9155\" fill=\"none\" stroke-width=\"3\" stroke-dasharray=\"100\"");
        if let Some(pct) = data.percent {
            let _ = write!(html, " stroke-dashoffset=\"{}\"", format_number(100.0 - pct));
        }
        html.push_str("></circle></svg>");

        if data.show_value
            && let Some(disp) = &data.display_value
        {
            let _ = write!(
                html,
                "<span class=\"cg-progress-indicator__text\">{}</span>",
                escape(disp)
            );
        } else {
            let _ = write!(
                html,
                "<span class=\"cg-visually-hidden\">{}</span>",
                escape(&data.label)
            );
        }
        html.push_str("</div>");
    }
}
