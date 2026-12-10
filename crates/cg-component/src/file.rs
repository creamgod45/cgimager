use std::fmt::Write;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{Content, escape, safe_http_url};
use crate::icon::{Icon, IconInput};
use crate::link::Download;
use crate::options::IconSize;

#[derive(Clone, Debug)]
pub struct File {
    name: Content,
    url: String,
    description: Option<Content>,
    size_bytes: Option<u64>,
    mime_type: Option<String>,
    modified_at: Option<String>,
    icon: Option<Icon>,
    download: Download,
    target: &'static str,
    variant: &'static str,
    disabled: bool,
    attributes: Attributes,
}

impl File {
    #[must_use]
    pub fn new(name: impl Into<Content>, url: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            url: url.into(),
            description: None,
            size_bytes: None,
            mime_type: None,
            modified_at: None,
            icon: None,
            download: Download::None,
            target: "_self",
            variant: "default",
            disabled: false,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<Content>) -> Self {
        self.description = Some(description.into());
        self
    }

    #[must_use]
    pub const fn size_bytes(mut self, bytes: u64) -> Self {
        self.size_bytes = Some(bytes);
        self
    }

    #[must_use]
    pub fn mime_type(mut self, mime: impl Into<String>) -> Self {
        self.mime_type = Some(mime.into());
        self
    }

    #[must_use]
    pub fn modified_at(mut self, formatted: impl Into<String>) -> Self {
        self.modified_at = Some(formatted.into());
        self
    }

    #[must_use]
    pub fn icon(mut self, icon: impl Into<IconInput>) -> Self {
        self.icon = Some(icon.into().into_icon());
        self
    }

    /// # Panics
    ///
    /// Panics if a custom filename contains path separators or control chars.
    #[must_use]
    pub fn download(mut self, filename: Option<&str>) -> Self {
        self.download = match filename {
            None => Download::Default,
            Some(name) => {
                assert!(
                    !name.trim().is_empty()
                        && !name.contains(['/', '\\'])
                        && !name.chars().any(char::is_control)
                        && name.chars().count() <= 255,
                    "File download filename 不合法。"
                );
                Download::Filename(name.to_owned())
            }
        };
        self
    }

    #[must_use]
    pub const fn new_tab(mut self, new_tab: bool) -> Self {
        self.target = if new_tab { "_blank" } else { "_self" };
        self
    }

    /// # Panics
    ///
    /// Panics if `variant` is not `default` or `compact`.
    #[must_use]
    pub fn variant(mut self, variant: &str) -> Self {
        self.variant = match variant {
            "default" => "default",
            "compact" => "compact",
            _ => panic!("File variant 只接受 default 或 compact。"),
        };
        self
    }

    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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

fn human_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        let formatted = format!("{value:.1}");
        let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
        format!("{trimmed} {}", UNITS[unit])
    }
}

fn extract_extension(url: &str, name: &Content) -> Option<String> {
    let path = url.split(['?', '#']).next().unwrap_or(url);
    let from_url = path
        .rsplit('/')
        .next()
        .and_then(|segment| segment.rsplit_once('.'))
        .map(|(_, ext)| ext)
        .filter(|ext| !ext.is_empty());
    let candidate = from_url.or_else(|| {
        name.as_text()
            .and_then(|text| text.rsplit_once('.'))
            .map(|(_, ext)| ext)
            .filter(|ext| !ext.is_empty())
    })?;
    Some(candidate.chars().take(12).collect::<String>().to_uppercase())
}

impl Component for File {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for File {
    const NAME: &'static str = "File";
    const ROOT: &'static str = "cg-file";
    const SLOTS: &'static [crate::Slot] = &[
        ("icon", "cg-file__icon"),
        ("body", "cg-file__body"),
        ("content", "cg-file__content"),
        ("name", "cg-file__name"),
        ("description", "cg-file__description"),
        ("metadata", "cg-file__metadata"),
        ("download", "cg-file__download"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl File {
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
            !self.url.is_empty() && safe_http_url(&self.url),
            "File URL 必須是安全的相對、http 或 https 網址。"
        );
        let variant_cls = format!("cg-file--{}", self.variant);
        let dis_cls = if self.disabled { "is-disabled" } else { "" };

        let _ = write!(
            html,
            "<article{} data-component=\"file\"{}>",
            self.attributes.render_except(
                &["cg-file", &variant_cls, dis_cls],
                &["data-component", "aria-disabled"]
            ),
            if self.disabled { " aria-disabled=\"true\"" } else { "" }
        );

        if self.disabled {
            html.push_str("<span class=\"cg-file__content\">");
        } else {
            let _ = write!(
                html,
                "<a class=\"cg-file__content\" href=\"{}\" target=\"{}\"",
                escape(&self.url),
                self.target
            );
            if self.target == "_blank" {
                html.push_str(" rel=\"noopener noreferrer\"");
            }
            match &self.download {
                Download::None => {}
                Download::Default => html.push_str(" download"),
                Download::Filename(name) => {
                    let _ = write!(html, " download=\"{}\"", escape(name));
                }
            }
            html.push('>');
        }

        html.push_str("<span class=\"cg-file__icon\">");
        let icon = self
            .icon
            .clone()
            .unwrap_or_else(|| Icon::new("file").size(IconSize::Lg));
        icon.write_html(html);
        html.push_str("</span><span class=\"cg-file__body\">");
        let _ = write!(html, "<span class=\"cg-file__name\">{}</span>", self.name.to_markup());
        if let Some(desc) = &self.description {
            let _ = write!(html, "<span class=\"cg-file__description\">{}</span>", desc.to_markup());
        }

        let mut meta = Vec::new();
        if let Some(ext) = extract_extension(&self.url, &self.name) {
            meta.push(ext);
        }
        if let Some(bytes) = self.size_bytes {
            meta.push(human_size(bytes));
        }
        if let Some(mime) = &self.mime_type {
            meta.push(mime.to_ascii_lowercase());
        }
        if let Some(modified) = &self.modified_at {
            meta.push(modified.clone());
        }
        if !meta.is_empty() {
            html.push_str("<span class=\"cg-file__metadata\">");
            for item in meta {
                let _ = write!(html, "<span>{}</span>", escape(&item));
            }
            html.push_str("</span>");
        }
        html.push_str("</span>");

        if !self.disabled {
            html.push_str("<span class=\"cg-file__download\" aria-hidden=\"true\">");
            Icon::new("download").size(IconSize::Sm).write_html(html);
            html.push_str("</span>");
        }

        html.push_str(if self.disabled {
            "</span></article>"
        } else {
            "</a></article>"
        });
    }
}
