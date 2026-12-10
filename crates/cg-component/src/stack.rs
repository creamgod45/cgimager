use laravel::view::Html;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};

#[derive(Clone, Debug)]
pub struct Stack {
    children: Vec<Html>,
    direction: String,
    gap: String,
    align: String,
    justify: String,
    wrap: bool,
    attributes: Attributes,
}

impl Default for Stack {
    fn default() -> Self {
        Self::new()
    }
}

impl Stack {
    pub const DIRECTIONS: &'static [&'static str] = &["row", "column"];
    pub const GAPS: &'static [&'static str] = &["none", "xs", "sm", "md", "lg", "xl"];
    pub const ALIGNS: &'static [&'static str] = &["start", "center", "end", "stretch", "baseline"];
    pub const JUSTIFIES: &'static [&'static str] = &["start", "center", "end", "between", "around", "evenly"];

    #[must_use]
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            direction: "column".to_owned(),
            gap: "md".to_owned(),
            align: "stretch".to_owned(),
            justify: "start".to_owned(),
            wrap: false,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn push(mut self, component: impl Component) -> Self {
        self.children.push(component.render());
        self
    }

    #[must_use]
    pub fn push_html(mut self, html: Html) -> Self {
        self.children.push(html);
        self
    }

    #[must_use]
    pub fn children(mut self, items: impl IntoIterator<Item = Html>) -> Self {
        self.children.extend(items);
        self
    }

    /// # Panics
    ///
    /// Panics if `direction` is not in [`Self::DIRECTIONS`].
    #[must_use]
    pub fn direction(mut self, direction: &str) -> Self {
        accept(direction, Self::DIRECTIONS, "direction");
        self.direction = direction.to_owned();
        self
    }

    /// # Panics
    ///
    /// Panics if `gap` is not in [`Self::GAPS`].
    #[must_use]
    pub fn gap(mut self, gap: &str) -> Self {
        accept(gap, Self::GAPS, "gap");
        self.gap = gap.to_owned();
        self
    }

    /// # Panics
    ///
    /// Panics if `align` is not in [`Self::ALIGNS`].
    #[must_use]
    pub fn align(mut self, align: &str) -> Self {
        accept(align, Self::ALIGNS, "align");
        self.align = align.to_owned();
        self
    }

    /// # Panics
    ///
    /// Panics if `justify` is not in [`Self::JUSTIFIES`].
    #[must_use]
    pub fn justify(mut self, justify: &str) -> Self {
        accept(justify, Self::JUSTIFIES, "justify");
        self.justify = justify.to_owned();
        self
    }

    #[must_use]
    pub const fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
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

impl Component for Stack {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Stack {
    const NAME: &'static str = "Stack";
    const ROOT: &'static str = "cg-stack";
    const SLOTS: &'static [crate::Slot] = &[];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Stack {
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
        let dir = format!("cg-stack--{}", self.direction);
        let gap = format!("cg-stack--gap-{}", self.gap);
        let align = format!("cg-stack--align-{}", self.align);
        let justify = format!("cg-stack--justify-{}", self.justify);
        let wrap = if self.wrap { "cg-stack--wrap" } else { "" };

        html.push_str("<div");
        html.push_str(
            &self
                .attributes
                .render(&["cg-stack", &dir, &gap, &align, &justify, wrap]),
        );
        html.push_str(" data-component=\"stack\">");
        for child in &self.children {
            html.push_str(child.as_str());
        }
        html.push_str("</div>");
    }
}

fn accept(value: &str, allowed: &[&str], property: &str) {
    assert!(
        allowed.contains(&value),
        "Stack {property} 不支援 [{value}]；可用：{}。",
        allowed.join(", ")
    );
}
