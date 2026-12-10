use std::fmt::Write;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{escape, safe_media_url};

#[derive(Clone, Debug)]
pub struct Image {
    source: String,
    alt: String,
    width: Option<u32>,
    height: Option<u32>,
    fit: String,
    loading: &'static str,
    attributes: Attributes,
}

impl Image {
    pub const FITS: &'static [&'static str] = &["contain", "cover", "fill", "none", "scale-down"];

    /// # Panics
    ///
    /// Panics when `source` is empty or fails safe media URL validation.
    #[must_use]
    pub fn new(source: impl Into<String>, alt: impl Into<String>) -> Self {
        let source = source.into();
        assert!(
            !source.is_empty() && safe_media_url(&source),
            "Image source 必須是安全的相對、http 或 https 網址。"
        );
        Self {
            source,
            alt: alt.into(),
            width: None,
            height: None,
            fit: "cover".to_owned(),
            loading: "lazy",
            attributes: Attributes::default(),
        }
    }

    /// # Panics
    ///
    /// Panics when `width` or `height` is zero.
    #[must_use]
    pub fn dimensions(mut self, width: Option<u32>, height: Option<u32>) -> Self {
        assert!(
            width.is_none_or(|w| w >= 1) && height.is_none_or(|h| h >= 1),
            "Image width 與 height 必須是正整數。"
        );
        self.width = width;
        self.height = height;
        self
    }

    /// # Panics
    ///
    /// Panics when `fit` is not in [`Self::FITS`].
    #[must_use]
    pub fn fit(mut self, fit: &str) -> Self {
        assert!(Self::FITS.contains(&fit), "Image fit 可用：{}。", Self::FITS.join(", "));
        self.fit = fit.to_owned();
        self
    }

    #[must_use]
    pub const fn eager(mut self, eager: bool) -> Self {
        self.loading = if eager { "eager" } else { "lazy" };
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

impl Component for Image {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Image {
    const NAME: &'static str = "Image";
    const ROOT: &'static str = "";
    const SLOTS: &'static [crate::Slot] = &[];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Image {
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
        let fit_class = format!("cg-image--{}", self.fit);
        html.push_str("<img");
        html.push_str(&self.attributes.render(&["cg-image", &fit_class]));
        let _ = write!(
            html,
            " data-component=\"image\" src=\"{}\" alt=\"{}\"",
            escape(&self.source),
            escape(&self.alt)
        );
        if let Some(w) = self.width {
            let _ = write!(html, " width=\"{w}\"");
        }
        if let Some(h) = self.height {
            let _ = write!(html, " height=\"{h}\"");
        }
        let _ = write!(html, " loading=\"{}\" decoding=\"async\">", self.loading);
    }
}
