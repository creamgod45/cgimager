use std::fmt::Write;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{escape, safe_media_url};

#[derive(Clone, Debug)]
pub struct Avatar {
    name: String,
    source: Option<String>,
    initials: Option<String>,
    shape: &'static str,
    size: &'static str,
    status: Option<&'static str>,
    eager: bool,
    decorative: bool,
    attributes: Attributes,
}

impl Avatar {
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            source: None,
            initials: None,
            shape: "circle",
            size: "md",
            status: None,
            eager: false,
            decorative: false,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn source(mut self, source: impl Into<String>) -> Self {
        self.source = Some(source.into());
        self
    }

    #[must_use]
    pub fn initials(mut self, initials: impl Into<String>) -> Self {
        self.initials = Some(initials.into());
        self
    }

    /// # Panics
    ///
    /// Panics if `shape` is not `circle`, `rounded`, or `square`.
    #[must_use]
    pub fn shape(mut self, shape: &str) -> Self {
        self.shape = match shape {
            "circle" => "circle",
            "rounded" => "rounded",
            "square" => "square",
            _ => panic!("Avatar shape 只接受 circle、rounded 或 square。"),
        };
        self
    }

    /// # Panics
    ///
    /// Panics if `size` is unsupported.
    #[must_use]
    pub fn size(mut self, size: &str) -> Self {
        self.size = match size {
            "xs" => "xs",
            "sm" => "sm",
            "md" => "md",
            "lg" => "lg",
            "xl" => "xl",
            "2xl" => "2xl",
            _ => panic!("Avatar size 不受支援。"),
        };
        self
    }

    /// # Panics
    ///
    /// Panics if `status` is unsupported.
    #[must_use]
    pub fn status(mut self, status: &str) -> Self {
        self.status = Some(match status {
            "online" => "online",
            "offline" => "offline",
            "away" => "away",
            "busy" => "busy",
            _ => panic!("Avatar status 只接受 online、offline、away、busy 或 null。"),
        });
        self
    }

    #[must_use]
    pub const fn eager(mut self, eager: bool) -> Self {
        self.eager = eager;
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

    fn derive_initials(name: &str) -> String {
        let parts: Vec<&str> = name.split_whitespace().collect();
        if parts.len() > 1 {
            let first = parts[0].chars().next().unwrap_or_default();
            let last = parts[parts.len() - 1].chars().next().unwrap_or_default();
            format!("{first}{last}")
        } else {
            name.trim().chars().take(2).collect()
        }
    }
}

impl Component for Avatar {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Avatar {
    const NAME: &'static str = "Avatar";
    const ROOT: &'static str = "cg-avatar";
    const SLOTS: &'static [crate::Slot] = &[
        ("image", "cg-avatar__image"),
        ("initials", "cg-avatar__initials"),
        ("status", "cg-avatar__status"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Avatar {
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
        assert!(!self.name.trim().is_empty(), "Avatar name 必須是非空字串。");
        if let Some(src) = &self.source {
            assert!(
                !src.is_empty() && safe_media_url(src),
                "Avatar source 必須是安全的相對、http 或 https 網址。"
            );
        }
        let initials = match &self.initials {
            Some(init) => {
                assert!(!init.trim().is_empty(), "Avatar initials 必須是非空字串或 null。");
                init.clone()
            }
            None => Self::derive_initials(&self.name),
        };
        assert!(initials.chars().count() <= 3, "Avatar initials 最多 3 個字元。");

        let shape_cls = format!("cg-avatar--{}", self.shape);
        let size_cls = format!("cg-avatar--{}", self.size);
        let loading = if self.eager { "eager" } else { "lazy" };

        let _ = write!(
            html,
            "<span{} data-component=\"avatar\"",
            self.attributes.render_except(
                &["cg-avatar", &shape_cls, &size_cls],
                &["data-component", "data-status", "role", "aria-label", "aria-hidden"]
            )
        );
        if let Some(status) = self.status {
            let _ = write!(html, " data-status=\"{status}\"");
        }
        if self.decorative {
            html.push_str(" aria-hidden=\"true\"");
        }
        html.push('>');

        if let Some(src) = &self.source {
            let alt = if self.decorative { "" } else { self.name.as_str() };
            let _ = write!(
                html,
                "<img class=\"cg-avatar__image\" src=\"{}\" alt=\"{}\" loading=\"{loading}\" decoding=\"async\">",
                escape(src),
                escape(alt)
            );
        } else {
            html.push_str("<span class=\"cg-avatar__initials\"");
            if self.decorative {
                html.push_str(" aria-hidden=\"true\"");
            } else {
                let _ = write!(html, " role=\"img\" aria-label=\"{}\"", escape(&self.name));
            }
            let _ = write!(html, ">{}</span>", escape(&initials.to_uppercase()));
        }

        if let Some(status) = self.status {
            let _ = write!(
                html,
                "<span class=\"cg-avatar__status cg-avatar__status--{status}\" aria-hidden=\"true\"></span>"
            );
            if !self.decorative {
                let _ = write!(html, "<span class=\"cg-visually-hidden\">Status: {status}</span>");
            }
        }
        html.push_str("</span>");
    }
}
