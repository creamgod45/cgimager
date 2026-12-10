use std::fmt::Write;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::escape;

#[derive(Clone, Debug)]
pub struct Skeleton {
    label: String,
    shape: &'static str,
    animation: &'static str,
    width: String,
    height: String,
    lines: u8,
    decorative: bool,
    attributes: Attributes,
}

impl Default for Skeleton {
    fn default() -> Self {
        Self::new("載入中")
    }
}

impl Skeleton {
    /// # Panics
    ///
    /// Panics if `label` is empty.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        let label = label.into();
        assert!(!label.trim().is_empty(), "Skeleton accessible label 不可為空。");
        Self {
            label,
            shape: "text",
            animation: "pulse",
            width: "100%".to_owned(),
            height: "1rem".to_owned(),
            lines: 1,
            decorative: false,
            attributes: Attributes::default(),
        }
    }

    /// # Panics
    ///
    /// Panics if `shape` is not `text`, `rectangle`, or `circle`.
    #[must_use]
    pub fn shape(mut self, shape: &str) -> Self {
        self.shape = match shape {
            "text" => "text",
            "rectangle" => "rectangle",
            "circle" => "circle",
            _ => panic!("Skeleton shape 只接受 text、rectangle 或 circle。"),
        };
        self
    }

    /// # Panics
    ///
    /// Panics if `animation` is not `pulse`, `wave`, or `none`.
    #[must_use]
    pub fn animation(mut self, animation: &str) -> Self {
        self.animation = match animation {
            "pulse" => "pulse",
            "wave" => "wave",
            "none" => "none",
            _ => panic!("Skeleton animation 只接受 pulse、wave 或 none。"),
        };
        self
    }

    /// # Panics
    ///
    /// Panics if CSS length is invalid.
    #[must_use]
    pub fn dimensions(mut self, width: &str, height: Option<&str>) -> Self {
        self.width = validate_css_length(width, "width");
        if let Some(h) = height {
            self.height = validate_css_length(h, "height");
        } else if self.shape == "circle" {
            self.height.clone_from(&self.width);
        }
        self
    }

    /// # Panics
    ///
    /// Panics if `lines` is outside `1..=20`.
    #[must_use]
    pub fn lines(mut self, lines: u8) -> Self {
        assert!((1..=20).contains(&lines), "Skeleton lines 必須介於 1 到 20。");
        self.lines = lines;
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

fn validate_css_length(value: &str, property: &str) -> String {
    let trimmed = value.trim();
    let units = ["px", "rem", "em", "%", "vw", "vh"];
    let valid = units.iter().any(|unit| {
        trimmed.strip_suffix(unit).is_some_and(|num| {
            !num.is_empty()
                && num.chars().all(|c| c.is_ascii_digit() || c == '.')
                && num.parse::<f64>().is_ok_and(|n| n.is_finite() && n >= 0.0)
        })
    });
    assert!(valid, "Skeleton {property} 必須是安全的 CSS 長度。");
    trimmed.to_owned()
}

impl Component for Skeleton {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Skeleton {
    const NAME: &'static str = "Skeleton";
    const ROOT: &'static str = "cg-skeleton";
    const SLOTS: &'static [crate::Slot] = &[("block", "cg-skeleton__block")];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Skeleton {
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
            self.shape == "text" || self.lines == 1,
            "Skeleton lines 只適用於 text shape。"
        );
        let height = if self.shape == "circle" && self.height == "1rem" {
            &self.width
        } else {
            &self.height
        };
        let shape_cls = format!("cg-skeleton--{}", self.shape);
        let anim_cls = format!("cg-skeleton--{}", self.animation);

        let _ = write!(
            html,
            "<div{} data-component=\"skeleton\"",
            self.attributes.render_except(
                &["cg-skeleton", &shape_cls, &anim_cls],
                &["data-component", "role", "aria-label", "aria-hidden", "aria-busy"]
            )
        );
        if self.decorative {
            html.push_str(" aria-hidden=\"true\">");
        } else {
            let _ = write!(
                html,
                " role=\"status\" aria-label=\"{}\" aria-busy=\"true\">",
                escape(&self.label)
            );
        }

        if self.shape == "text" {
            for line in 1..=self.lines {
                let w = if line == self.lines && self.lines > 1 {
                    "75%"
                } else {
                    self.width.as_str()
                };
                let _ = write!(
                    html,
                    "<span class=\"cg-skeleton__block\" aria-hidden=\"true\" style=\"width: {w}; height: {height}\"></span>"
                );
            }
        } else {
            let _ = write!(
                html,
                "<span class=\"cg-skeleton__block\" aria-hidden=\"true\" style=\"width: {}; height: {height}\"></span>",
                self.width
            );
        }

        html.push_str("</div>");
    }
}
