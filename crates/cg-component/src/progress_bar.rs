use std::fmt::Write;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::escape;

#[derive(Clone, Debug)]
pub(crate) struct ProgressValue {
    pub label: String,
    pub value: Option<f64>,
    pub min: f64,
    pub max: f64,
    pub show_value: bool,
    pub prefix: String,
    pub suffix: String,
}

impl ProgressValue {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: None,
            min: 0.0,
            max: 100.0,
            show_value: false,
            prefix: String::new(),
            suffix: String::new(),
        }
    }

    pub fn set_range(&mut self, min: f64, max: f64) {
        assert!(min.is_finite(), "Progress min 必須是有限數字。");
        assert!(max.is_finite(), "Progress max 必須是有限數字。");
        assert!(min < max, "Progress min 必須小於 max。");
        self.min = min;
        self.max = max;
    }

    pub fn resolve(&self) -> ResolvedProgress {
        assert!(
            !self.label.trim().is_empty(),
            "Progress accessible label 必須是非空字串。"
        );
        let (value, percent, display) = match self.value {
            None => (None, None, None),
            Some(v) => {
                assert!(v.is_finite(), "Progress value 必須是有限數字或 null。");
                assert!(
                    v >= self.min && v <= self.max,
                    "Progress value 必須介於 min 與 max 之間。"
                );
                let val_str = format_number(v);
                let pct = (v - self.min) / (self.max - self.min) * 100.0;
                let disp = if !self.prefix.is_empty() || !self.suffix.is_empty() {
                    format!("{}{val_str}{}", self.prefix, self.suffix)
                } else {
                    format!("{}%", format_number(pct))
                };
                (Some(val_str), Some(pct), Some(disp))
            }
        };

        ResolvedProgress {
            label: self.label.clone(),
            value,
            min: format_number(self.min),
            max: format_number(self.max),
            percent,
            display_value: display,
            show_value: self.show_value,
        }
    }
}

pub(crate) struct ResolvedProgress {
    pub label: String,
    pub value: Option<String>,
    pub min: String,
    pub max: String,
    pub percent: Option<f64>,
    pub display_value: Option<String>,
    pub show_value: bool,
}

pub(crate) fn format_number(value: f64) -> String {
    let s = format!("{value:.10}");
    let trimmed = s.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}

#[derive(Clone, Debug)]
pub struct ProgressBar {
    progress: ProgressValue,
    color: &'static str,
    size: &'static str,
    show_label: bool,
    attributes: Attributes,
}

impl Default for ProgressBar {
    fn default() -> Self {
        Self::new("處理進度")
    }
}

impl ProgressBar {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            progress: ProgressValue::new(label),
            color: "primary",
            size: "md",
            show_label: false,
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
    pub const fn indeterminate(mut self) -> Self {
        self.progress.value = None;
        self
    }

    /// # Panics
    ///
    /// Panics if `min >= max` or non-finite.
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
    pub const fn show_label(mut self, show: bool) -> Self {
        self.show_label = show;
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
            _ => panic!("ProgressBar color 不受支援。"),
        };
        self
    }

    /// # Panics
    ///
    /// Panics if `size` is not `sm`, `md`, or `lg`.
    #[must_use]
    pub fn size(mut self, size: &str) -> Self {
        self.size = match size {
            "sm" => "sm",
            "md" => "md",
            "lg" => "lg",
            _ => panic!("ProgressBar size 只接受 sm、md 或 lg。"),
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

impl Component for ProgressBar {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for ProgressBar {
    const NAME: &'static str = "ProgressBar";
    const ROOT: &'static str = "cg-progress-bar-shell";
    const SLOTS: &'static [crate::Slot] = &[
        ("heading", "cg-progress__heading"),
        ("label", "cg-progress__label"),
        ("value", "cg-progress__value"),
        ("track", "cg-progress-bar"),
        ("fill", "cg-progress-bar__fill"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl ProgressBar {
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

        let _ = write!(
            html,
            "<div{} data-component=\"progress-bar\">",
            self.attributes
                .render_except(&["cg-progress-bar-shell"], &["data-component"])
        );

        if self.show_label || data.show_value {
            html.push_str("<div class=\"cg-progress__heading\">");
            if self.show_label {
                let _ = write!(
                    html,
                    "<span class=\"cg-progress__label\">{}</span>",
                    escape(&data.label)
                );
            }
            if data.show_value
                && let Some(disp) = &data.display_value
            {
                let _ = write!(html, "<span class=\"cg-progress__value\">{}</span>", escape(disp));
            }
            html.push_str("</div>");
        }

        let _ = write!(
            html,
            "<div class=\"cg-progress-bar cg-progress-bar--{} cg-progress-bar--{}{}\" role=\"progressbar\" aria-label=\"{}\" aria-valuemin=\"{}\" aria-valuemax=\"{}\"",
            self.color,
            self.size,
            if indeterminate { " is-indeterminate" } else { "" },
            escape(&data.label),
            data.min,
            data.max
        );
        if let (Some(val), Some(disp)) = (&data.value, &data.display_value) {
            let _ = write!(html, " aria-valuenow=\"{val}\" aria-valuetext=\"{}\"", escape(disp));
        }
        html.push_str("><span class=\"cg-progress-bar__fill\"");
        if let Some(pct) = data.percent {
            let _ = write!(html, " style=\"width: {}%\"", format_number(pct));
        }
        html.push_str("></span></div></div>");
    }
}
