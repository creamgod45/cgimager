use std::fmt::Write;
use std::str::FromStr;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{Content, escape, safe_link_url};
use crate::icon::{Icon, IconInput};
use crate::options::IconSize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepStatus {
    Pending,
    Current,
    Complete,
    Error,
}

impl StepStatus {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Current => "current",
            Self::Complete => "complete",
            Self::Error => "error",
        }
    }
}

impl FromStr for StepStatus {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "pending" => Ok(Self::Pending),
            "current" => Ok(Self::Current),
            "complete" => Ok(Self::Complete),
            "error" => Ok(Self::Error),
            _ => Err(format!("未知的 StepStatus [{value}]。")),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Step {
    key: String,
    label: Content,
    description: Option<String>,
    url: Option<String>,
    status: StepStatus,
    disabled: bool,
    icon: Option<Icon>,
    attributes: Attributes,
}

impl Step {
    /// # Panics
    ///
    /// Panics if `key` is invalid.
    #[must_use]
    pub fn new(key: impl Into<String>, label: impl Into<Content>) -> Self {
        let key = key.into();
        let valid = key.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
            && key
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'));
        assert!(valid, "Step key 不合法 [{key}]。");
        Self {
            key,
            label: label.into(),
            description: None,
            url: None,
            status: StepStatus::Pending,
            disabled: false,
            icon: None,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    #[must_use]
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    #[must_use]
    pub const fn status(mut self, status: StepStatus) -> Self {
        self.status = status;
        self
    }

    #[must_use]
    pub const fn complete(self) -> Self {
        self.status(StepStatus::Complete)
    }

    #[must_use]
    pub const fn current(self) -> Self {
        self.status(StepStatus::Current)
    }

    #[must_use]
    pub const fn error(self) -> Self {
        self.status(StepStatus::Error)
    }

    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub fn icon(mut self, icon: impl Into<IconInput>) -> Self {
        self.icon = Some(icon.into().into_icon());
        self
    }

    #[must_use]
    pub fn attribute(mut self, name: &str, value: impl Into<AttributeValue>) -> Self {
        self.attributes.set(name, value);
        self
    }
}

#[derive(Clone, Debug)]
pub struct Stepper {
    steps: Vec<Step>,
    label: String,
    orientation: &'static str,
    active_step: Option<String>,
    numbered: bool,
    attributes: Attributes,
}

impl Default for Stepper {
    fn default() -> Self {
        Self::new()
    }
}

impl Stepper {
    #[must_use]
    pub fn new() -> Self {
        Self {
            steps: Vec::new(),
            label: "流程進度".to_owned(),
            orientation: "horizontal",
            active_step: None,
            numbered: true,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn steps(mut self, steps: impl IntoIterator<Item = Step>) -> Self {
        self.steps = steps.into_iter().collect();
        self
    }

    #[must_use]
    pub fn push(mut self, step: Step) -> Self {
        self.steps.push(step);
        self
    }

    /// # Panics
    ///
    /// Panics if `label` is empty.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        let label = label.into();
        assert!(!label.trim().is_empty(), "Stepper accessible label 不可為空。");
        self.label = label;
        self
    }

    /// # Panics
    ///
    /// Panics if `orientation` is not `horizontal` or `vertical`.
    #[must_use]
    pub fn orientation(mut self, orientation: &str) -> Self {
        self.orientation = match orientation {
            "horizontal" => "horizontal",
            "vertical" => "vertical",
            _ => panic!("Stepper orientation 只接受 horizontal 或 vertical。"),
        };
        self
    }

    #[must_use]
    pub fn active(mut self, key: impl Into<String>) -> Self {
        self.active_step = Some(key.into());
        self
    }

    #[must_use]
    pub const fn numbered(mut self, numbered: bool) -> Self {
        self.numbered = numbered;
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

impl Component for Stepper {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Stepper {
    const NAME: &'static str = "Stepper";
    const ROOT: &'static str = "cg-stepper";
    const SLOTS: &'static [crate::Slot] = &[
        ("list", "cg-stepper__list"),
        ("step", "cg-step"),
        ("marker", "cg-step__marker"),
        ("dot", "cg-step__dot"),
        ("connector", "cg-step__connector"),
        ("content", "cg-step__content"),
        ("text", "cg-step__text"),
        ("label", "cg-step__label"),
        ("description", "cg-step__description"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Stepper {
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
        assert!(!self.steps.is_empty(), "Stepper 至少需要一個 Step。");

        let mut statuses: Vec<StepStatus> = self.steps.iter().map(|s| s.status).collect();

        if let Some(active_key) = &self.active_step {
            let active_idx = self
                .steps
                .iter()
                .position(|s| s.key == *active_key)
                .unwrap_or_else(|| panic!("Stepper active key [{active_key}] 不存在。"));
            assert!(
                !self.steps[active_idx].disabled,
                "Stepper active key [{active_key}] 不可指向 disabled Step。"
            );
            for (idx, status) in statuses.iter_mut().enumerate() {
                *status = if self.steps[idx].disabled {
                    StepStatus::Pending
                } else if idx < active_idx {
                    StepStatus::Complete
                } else if idx == active_idx {
                    StepStatus::Current
                } else {
                    StepStatus::Pending
                };
            }
        } else {
            let active: Vec<usize> = statuses
                .iter()
                .enumerate()
                .filter_map(|(i, s)| matches!(s, StepStatus::Current | StepStatus::Error).then_some(i))
                .collect();
            assert!(active.len() <= 1, "Stepper 只能有一個 current 或 error Step。");
            if let Some(&idx) = active.first() {
                assert!(
                    !self.steps[idx].disabled,
                    "Stepper disabled Step 不可為 current 或 error。"
                );
            } else if statuses.iter().any(|s| *s != StepStatus::Complete) {
                for (idx, status) in statuses.iter_mut().enumerate() {
                    if !self.steps[idx].disabled && *status != StepStatus::Complete {
                        *status = StepStatus::Current;
                        break;
                    }
                }
            }
        }

        let orient = format!("cg-stepper--{}", self.orientation);
        let _ = write!(
            html,
            "<nav{} data-component=\"stepper\" aria-label=\"{}\"><ol class=\"cg-stepper__list\">",
            self.attributes
                .render_except(&["cg-stepper", &orient], &["data-component", "aria-label"]),
            escape(&self.label)
        );

        let last_idx = self.steps.len() - 1;
        for (idx, (step, status)) in self.steps.iter().zip(statuses.iter().copied()).enumerate() {
            if let Some(url) = &step.url {
                assert!(safe_link_url(url), "Step [{}] URL 不安全。", step.key);
            }
            let status_cls = format!("cg-step--{}", status.as_str());
            let dis_cls = if step.disabled { "is-disabled" } else { "" };
            let _ = write!(
                html,
                "<li{} data-component=\"step\" data-step=\"{}\" data-status=\"{}\">",
                step.attributes.render_except(
                    &["cg-step", &status_cls, dis_cls],
                    &["data-component", "data-step", "data-status"]
                ),
                escape(&step.key),
                status.as_str()
            );

            let is_link = step.url.is_some() && !step.disabled;
            let tag = if is_link { "a" } else { "span" };
            let _ = write!(html, "<{tag} class=\"cg-step__content\"");
            if is_link && let Some(url) = &step.url {
                let _ = write!(html, " href=\"{}\"", escape(url));
            }
            if matches!(status, StepStatus::Current | StepStatus::Error) {
                html.push_str(" aria-current=\"step\"");
            }
            if !is_link && step.disabled {
                html.push_str(" aria-disabled=\"true\"");
            }
            html.push('>');

            html.push_str("<span class=\"cg-step__marker\">");
            let marker = step.icon.clone().or_else(|| match status {
                StepStatus::Complete => Some(Icon::new("check").size(IconSize::Sm)),
                StepStatus::Error => Some(Icon::new("x").size(IconSize::Sm)),
                _ => None,
            });
            if let Some(icon) = marker {
                icon.write_html(html);
            } else if self.numbered {
                let _ = write!(html, "{}", idx + 1);
            } else {
                html.push_str("<span class=\"cg-step__dot\" aria-hidden=\"true\"></span>");
            }
            html.push_str("</span>");

            let _ = write!(
                html,
                "<span class=\"cg-step__text\"><span class=\"cg-step__label\">{}</span>",
                step.label.to_markup()
            );
            if let Some(desc) = &step.description {
                let _ = write!(html, "<span class=\"cg-step__description\">{}</span>", escape(desc));
            }
            let _ = write!(html, "</span></{tag}>");
            if idx < last_idx {
                html.push_str("<span class=\"cg-step__connector\" aria-hidden=\"true\"></span>");
            }
            html.push_str("</li>");
        }

        html.push_str("</ol></nav>");
    }
}
