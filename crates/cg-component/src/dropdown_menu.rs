use std::fmt::Write;

use laravel::view::Html;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::Content;
use crate::icon::{Icon, IconInput};
use crate::options::{Color, IconPosition, IconSize, Size, Variant};

#[derive(Clone, Debug)]
pub struct DropdownMenu {
    label: Content,
    actions: Vec<Html>,
    color: Color,
    size: Size,
    variant: Variant,
    icon: Option<Icon>,
    icon_position: IconPosition,
    disabled: bool,
    placement: &'static str,
    width: &'static str,
    open: bool,
    attributes: Attributes,
}

impl DropdownMenu {
    #[must_use]
    pub fn new(label: impl Into<Content>) -> Self {
        Self {
            label: label.into(),
            actions: Vec::new(),
            color: Color::Neutral,
            size: Size::Md,
            variant: Variant::Outline,
            icon: Some(Icon::new("chevron-down").size(IconSize::Sm)),
            icon_position: IconPosition::After,
            disabled: false,
            placement: "start",
            width: "md",
            open: false,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn push(mut self, action: impl Component) -> Self {
        self.actions.push(action.render());
        self
    }

    #[must_use]
    pub fn push_html(mut self, html: Html) -> Self {
        self.actions.push(html);
        self
    }

    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    #[must_use]
    pub const fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub const fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    #[must_use]
    pub fn icon(mut self, icon: impl Into<IconInput>) -> Self {
        self.icon = Some(icon.into().into_icon());
        self
    }

    #[must_use]
    pub fn without_icon(mut self) -> Self {
        self.icon = None;
        self
    }

    #[must_use]
    pub const fn icon_position(mut self, position: IconPosition) -> Self {
        self.icon_position = position;
        self
    }

    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// # Panics
    ///
    /// Panics if `placement` is not `start` or `end`.
    #[must_use]
    pub fn placement(mut self, placement: &str) -> Self {
        self.placement = match placement {
            "start" => "start",
            "end" => "end",
            _ => panic!("DropdownMenu placement 只接受 start 或 end。"),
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
            _ => panic!("DropdownMenu width 可用：sm, md, lg。"),
        };
        self
    }

    #[must_use]
    pub const fn open(mut self, open: bool) -> Self {
        self.open = open;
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

impl Component for DropdownMenu {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for DropdownMenu {
    const NAME: &'static str = "DropdownMenu";
    const ROOT: &'static str = "cg-dropdown";
    const SLOTS: &'static [crate::Slot] = &[
        ("trigger", "cg-dropdown-trigger"),
        ("panel", "cg-dropdown__panel"),
        ("item", "cg-dropdown__item"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl DropdownMenu {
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
        let variant = format!("cg-action--{}", self.variant);
        let color = format!("cg-action--{}", self.color);
        let size = format!("cg-action--{}", self.size);

        if self.disabled {
            html.push_str("<span");
            html.push_str(&self.attributes.render_except(
                &[
                    "cg-action",
                    "cg-dropdown-trigger",
                    &variant,
                    &color,
                    &size,
                    "is-disabled",
                ],
                &["data-linker-bind", "data-state-set", "data-state-toggle"],
            ));
            let _ = write!(
                html,
                " data-component=\"dropdown-menu\" aria-disabled=\"true\"><span class=\"cg-action__label\">{}</span>",
                self.label.to_markup()
            );
            if let Some(icon) = &self.icon {
                icon.write_html(html);
            }
            html.push_str("</span>");
            return;
        }

        let _ = write!(
            html,
            "<details class=\"cg-dropdown cg-dropdown--{} cg-dropdown--{}\" data-component=\"dropdown-menu\"{}>",
            self.placement,
            self.width,
            if self.open { " open" } else { "" }
        );
        html.push_str("<summary");
        html.push_str(
            &self
                .attributes
                .render(&["cg-action", "cg-dropdown-trigger", &variant, &color, &size]),
        );
        html.push('>');
        if let Some(icon) = self
            .icon
            .as_ref()
            .filter(|_| self.icon_position == IconPosition::Before)
        {
            icon.write_html(html);
        }
        let _ = write!(
            html,
            "<span class=\"cg-action__label\">{}</span>",
            self.label.to_markup()
        );
        if let Some(icon) = self.icon.as_ref().filter(|_| self.icon_position == IconPosition::After) {
            icon.write_html(html);
        }
        html.push_str("</summary><div class=\"cg-dropdown__panel\">");
        for action in &self.actions {
            let _ = write!(html, "<div class=\"cg-dropdown__item\">{}</div>", action.as_str());
        }
        html.push_str("</div></details>");
    }
}
