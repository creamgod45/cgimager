use std::fmt::Write;

use laravel::view::Html;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::button::Button;
use crate::html::{Content, escape, slug};
use crate::options::{Color, Size, Variant};

#[derive(Clone, Debug)]
pub struct Modal {
    pub(crate) name: String,
    pub(crate) title: Option<Content>,
    pub(crate) description: Option<String>,
    pub(crate) accessible_label: Option<String>,
    pub(crate) variant: &'static str,
    pub(crate) is_static: bool,
    pub(crate) focus: Option<String>,
    pub(crate) close_button: bool,
    pub(crate) body: Vec<Html>,
    pub(crate) footer: Vec<Html>,
    pub(crate) attributes: Attributes,
}

impl Modal {
    /// # Panics
    ///
    /// Panics if `name` is invalid.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        let valid = name.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'));
        assert!(valid, "Modal name 不合法 [{name}]。");
        Self {
            name,
            title: None,
            description: None,
            accessible_label: None,
            variant: "center",
            is_static: false,
            focus: None,
            close_button: true,
            body: Vec::new(),
            footer: Vec::new(),
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<Content>) -> Self {
        self.title = Some(title.into());
        self
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.accessible_label = Some(label.into());
        self
    }

    /// # Panics
    ///
    /// Panics if `variant` is not `center`, `left`, or `right`.
    #[must_use]
    pub fn variant(mut self, variant: &str) -> Self {
        self.variant = match variant {
            "center" => "center",
            "left" => "left",
            "right" => "right",
            _ => panic!("Modal variant 可用：center, left, right。"),
        };
        self
    }

    #[must_use]
    pub const fn static_backdrop(mut self, is_static: bool) -> Self {
        self.is_static = is_static;
        self
    }

    #[must_use]
    pub fn autofocus(mut self, selector: impl Into<String>) -> Self {
        self.focus = Some(selector.into());
        self
    }

    #[must_use]
    pub const fn close_button(mut self, show: bool) -> Self {
        self.close_button = show;
        self
    }

    #[must_use]
    pub fn push(mut self, component: impl Component) -> Self {
        self.body.push(component.render());
        self
    }

    #[must_use]
    pub fn body(mut self, content: impl Into<Content>) -> Self {
        self.body.push(Html::raw(content.into().to_markup().into_owned()));
        self
    }

    #[must_use]
    pub fn push_footer(mut self, action: impl Component) -> Self {
        self.footer.push(action.render());
        self
    }

    #[must_use]
    pub fn open_button(&self, label: impl Into<Content>) -> Button {
        Button::new(label).opens_modal(&self.name)
    }

    #[must_use]
    pub fn body_id(&self) -> String {
        format!("cg-modal-body-{}", slug(&self.name))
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

    pub(crate) fn write_modal(&self, html: &mut String, component_name: &str) {
        let slug_name = slug(&self.name);
        let title = self.title.as_ref().filter(|t| !t.is_empty());
        let desc = self.description.as_deref().filter(|d| !d.is_empty());
        let title_id = title.map(|_| format!("cg-modal-title-{slug_name}"));
        let desc_id = desc.map(|_| format!("cg-modal-description-{slug_name}"));

        assert!(
            title_id.is_some() || self.accessible_label.as_deref().is_some_and(|l| !l.trim().is_empty()),
            "Modal 必須提供 title 或 accessible label。"
        );

        let variant_cls = format!("cg-modal--{}", self.variant);
        let _ = write!(
            html,
            "<div{} data-component=\"{component_name}\" data-modal=\"{}\" data-modal-variant=\"{}\"",
            self.attributes.render(&["cg-modal", &variant_cls]),
            escape(&self.name),
            self.variant
        );
        if self.is_static {
            html.push_str(" data-modal-static=\"\"");
        }
        if let Some(focus) = &self.focus {
            let _ = write!(html, " data-modal-focus=\"{}\"", escape(focus));
        }
        html.push_str(" role=\"dialog\" aria-modal=\"true\"");
        if let Some(id) = &title_id {
            let _ = write!(html, " aria-labelledby=\"{}\"", escape(id));
        }
        if let Some(id) = &desc_id {
            let _ = write!(html, " aria-describedby=\"{}\"", escape(id));
        }
        html.push_str(" tabindex=\"-1\" hidden=\"\"");
        if title_id.is_none()
            && let Some(label) = &self.accessible_label
        {
            let _ = write!(html, " aria-label=\"{}\"", escape(label));
        }
        html.push_str("><div class=\"cg-modal-backdrop\" data-modal-dismiss></div><div class=\"cg-modal-panel\" tabindex=\"-1\"><header class=\"cg-modal-head\"><div class=\"cg-modal-heading\">");

        if let (Some(title), Some(id)) = (title, &title_id) {
            let _ = write!(
                html,
                "<h2 class=\"cg-modal-title\" id=\"{}\">{}</h2>",
                escape(id),
                title.to_markup()
            );
        }
        if let (Some(desc), Some(id)) = (desc, &desc_id) {
            let _ = write!(
                html,
                "<p class=\"cg-modal-description\" id=\"{}\">{}</p>",
                escape(id),
                escape(desc)
            );
        }
        html.push_str("</div>");

        if self.close_button {
            Button::new("關閉")
                .icon("x")
                .icon_only(None)
                .size(Size::Sm)
                .color(Color::Neutral)
                .variant(Variant::Ghost)
                .class("cg-modal-close")
                .closes_modal(&self.name)
                .write_html(html);
        }

        let _ = write!(
            html,
            "</header><div class=\"cg-modal-body\" id=\"{}\">",
            escape(&self.body_id())
        );
        for item in &self.body {
            html.push_str(item.as_str());
        }
        html.push_str("</div>");

        if !self.footer.is_empty() {
            html.push_str("<footer class=\"cg-modal-foot\">");
            for action in &self.footer {
                html.push_str(action.as_str());
            }
            html.push_str("</footer>");
        }
        html.push_str("</div></div>");
    }
}

impl Component for Modal {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Modal {
    const NAME: &'static str = "Modal";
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
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Modal {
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
        self.write_modal(html, "modal");
    }
}
