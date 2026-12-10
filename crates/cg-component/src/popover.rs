use std::fmt::Write;

use laravel::view::Html;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{Content, escape, is_valid_html_id};

#[derive(Clone, Debug)]
pub struct Popover {
    trigger: Html,
    content: Vec<Html>,
    title: Option<Content>,
    accessible_label: Option<String>,
    placement: &'static str,
    align: &'static str,
    width: &'static str,
    offset: u8,
    open: bool,
    dismissible: bool,
    close_label: String,
    state_key: String,
    popover_id: String,
    scope: Option<String>,
    attributes: Attributes,
}

impl Popover {
    #[must_use]
    pub fn new(trigger: impl Component, content: impl Into<Content>) -> Self {
        Self::with_trigger_html(trigger.render(), content)
    }

    #[must_use]
    pub fn with_trigger_html(trigger: Html, content: impl Into<Content>) -> Self {
        let mut popover = Self {
            trigger,
            content: Vec::new(),
            title: None,
            accessible_label: None,
            placement: "bottom",
            align: "start",
            width: "md",
            offset: 8,
            open: false,
            dismissible: true,
            close_label: "關閉浮動內容".to_owned(),
            state_key: "open".to_owned(),
            popover_id: format!("cg-popover-{}", laravel::str::random(10)),
            scope: None,
            attributes: Attributes::default(),
        };
        let c = content.into();
        if !c.is_empty() {
            popover.content.push(Html::raw(c.to_markup().into_owned()));
        }
        popover
    }

    /// # Panics
    ///
    /// Panics if `id` is not a valid HTML ID.
    #[must_use]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        let id = id.into();
        assert!(is_valid_html_id(&id), "Popover id 不合法 [{id}]。");
        self.popover_id = id;
        self
    }

    #[must_use]
    pub fn push(mut self, component: impl Component) -> Self {
        self.content.push(component.render());
        self
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<Content>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// # Panics
    ///
    /// Panics if `label` is empty.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        let label = label.into();
        assert!(!label.trim().is_empty(), "Popover accessible label 不可為空。");
        self.accessible_label = Some(label);
        self
    }

    /// # Panics
    ///
    /// Panics if `placement` or `align` is invalid.
    #[must_use]
    pub fn placement(mut self, placement: &str, align: &str) -> Self {
        self.placement = match placement {
            "top" => "top",
            "right" => "right",
            "bottom" => "bottom",
            "left" => "left",
            _ => panic!("Popover placement 只接受 top、right、bottom 或 left。"),
        };
        self.align = match align {
            "start" => "start",
            "center" => "center",
            "end" => "end",
            _ => panic!("Popover align 只接受 start、center 或 end。"),
        };
        self
    }

    /// # Panics
    ///
    /// Panics if `width` is not `sm`, `md`, or `lg`.
    #[must_use]
    pub fn width(mut self, width: &str) -> Self {
        self.width = match width {
            "sm" => "sm",
            "md" => "md",
            "lg" => "lg",
            _ => panic!("Popover width 只接受 sm、md 或 lg。"),
        };
        self
    }

    /// # Panics
    ///
    /// Panics if `pixels > 64`.
    #[must_use]
    pub fn offset(mut self, pixels: u8) -> Self {
        assert!(pixels <= 64, "Popover offset 必須介於 0 到 64。");
        self.offset = pixels;
        self
    }

    #[must_use]
    pub const fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// # Panics
    ///
    /// Panics if `dismissible` is true and `close_label` is empty.
    #[must_use]
    pub fn dismissible(mut self, dismissible: bool, close_label: Option<&str>) -> Self {
        let label = close_label.unwrap_or("關閉浮動內容");
        assert!(
            !dismissible || !label.trim().is_empty(),
            "Popover close label 不可為空。"
        );
        self.dismissible = dismissible;
        self.close_label = label.to_owned();
        self
    }

    #[must_use]
    pub fn state_key(mut self, key: impl Into<String>) -> Self {
        self.state_key = key.into();
        self
    }

    #[must_use]
    pub fn scope(mut self, scope: impl Into<String>) -> Self {
        self.scope = Some(scope.into());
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

/// Injects floating trigger attributes onto the opening tag of a rendered trigger element.
pub(crate) fn inject_first_tag_attrs(markup: &str, extra: &str) -> String {
    if let Some(gt) = markup.find('>') {
        let self_close = gt > 0 && markup.as_bytes()[gt - 1] == b'/';
        let insert_at = if self_close { gt - 1 } else { gt };
        let mut out = String::with_capacity(markup.len() + extra.len());
        out.push_str(&markup[..insert_at]);
        out.push_str(extra);
        out.push_str(&markup[insert_at..]);
        out
    } else {
        markup.to_owned()
    }
}

impl Component for Popover {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Popover {
    const NAME: &'static str = "Popover";
    const ROOT: &'static str = "cg-popover-root";
    const SLOTS: &'static [crate::Slot] = &[
        ("panel", "cg-popover"),
        ("header", "cg-popover__header"),
        ("title", "cg-popover__title"),
        ("close", "cg-popover__close"),
        ("content", "cg-popover__content"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Popover {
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
        let title = self.title.as_ref().filter(|t| !t.is_empty());
        assert!(
            title.is_some() || self.accessible_label.is_some(),
            "Popover 需要 title 或 accessible label。"
        );
        let title_id = title.map(|_| format!("{}-title", self.popover_id));
        let scope = self.scope.clone().unwrap_or_else(|| {
            format!(
                "popover-{}",
                &crate::runtime::render::fingerprint(&self.popover_id)[..12]
            )
        });

        let mut attrs = self.attributes.clone();
        attrs.set("data-render-blade-object", scope.as_str());
        attrs.set("data-render-allow", "state:read state:write");

        let _ = write!(
            html,
            "<div{} data-component=\"popover\" data-floating=\"popover\" data-floating-placement=\"{}\" data-floating-align=\"{}\" data-floating-offset=\"{}\" data-floating-state=\"{}\" data-floating-open=\"{}\">",
            attrs.render_except(
                &["cg-floating-root", "cg-popover-root"],
                &[
                    "data-component",
                    "data-floating",
                    "data-floating-placement",
                    "data-floating-align",
                    "data-floating-offset",
                    "data-floating-state",
                    "data-floating-open",
                ]
            ),
            self.placement,
            self.align,
            self.offset,
            escape(&self.state_key),
            if self.open { "true" } else { "false" }
        );

        let trigger_extra = format!(
            " data-floating-trigger=\"\" aria-haspopup=\"dialog\" aria-controls=\"{}\" aria-expanded=\"{}\"",
            escape(&self.popover_id),
            if self.open { "true" } else { "false" }
        );
        html.push_str(&inject_first_tag_attrs(self.trigger.as_str(), &trigger_extra));

        let _ = write!(
            html,
            "<div class=\"cg-popover cg-popover--{}\" id=\"{}\" role=\"dialog\" data-floating-panel tabindex=\"-1\"",
            self.width,
            escape(&self.popover_id)
        );
        if let Some(id) = &title_id {
            let _ = write!(html, " aria-labelledby=\"{}\"", escape(id));
        } else if let Some(label) = &self.accessible_label {
            let _ = write!(html, " aria-label=\"{}\"", escape(label));
        }
        if !self.open {
            html.push_str(" hidden");
        }
        html.push('>');

        if let (Some(title), Some(id)) = (title, &title_id) {
            let _ = write!(
                html,
                "<div class=\"cg-popover__header\"><div class=\"cg-popover__title\" id=\"{}\">{}</div>",
                escape(id),
                title.to_markup()
            );
            if self.dismissible {
                let _ = write!(
                    html,
                    "<button type=\"button\" class=\"cg-popover__close\" data-floating-close aria-label=\"{}\">×</button>",
                    escape(&self.close_label)
                );
            }
            html.push_str("</div>");
        } else if self.dismissible {
            let _ = write!(
                html,
                "<button type=\"button\" class=\"cg-popover__close cg-popover__close--corner\" data-floating-close aria-label=\"{}\">×</button>",
                escape(&self.close_label)
            );
        }

        html.push_str("<div class=\"cg-popover__content\">");
        for item in &self.content {
            html.push_str(item.as_str());
        }
        html.push_str("</div></div></div>");
    }
}
