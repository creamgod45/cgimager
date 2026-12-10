use std::fmt::Write;

use laravel::view::Html;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{Content, escape, safe_media_url};
use crate::icon::Icon;
use crate::options::IconSize;

#[derive(Clone, Debug)]
pub struct MediaSource {
    pub source: String,
    pub mime_type: Option<String>,
    pub attributes: Attributes,
}

impl MediaSource {
    /// # Panics
    ///
    /// Panics if `source` is empty or fails safe media URL validation.
    #[must_use]
    pub fn new(source: impl Into<String>, mime_type: Option<&str>) -> Self {
        let source = source.into();
        assert!(
            !source.is_empty() && safe_media_url(&source),
            "Media source 必須是安全的相對、http 或 https 網址。"
        );
        Self {
            source,
            mime_type: mime_type.map(str::to_owned),
            attributes: Attributes::default(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct MediaTrack {
    pub source: String,
    pub kind: String,
    pub label: String,
    pub language: Option<String>,
    pub is_default: bool,
    pub attributes: Attributes,
}

impl MediaTrack {
    /// # Panics
    ///
    /// Panics if `source` is unsafe or `label` is empty.
    #[must_use]
    pub fn new(source: impl Into<String>, label: impl Into<String>) -> Self {
        let source = source.into();
        let label = label.into();
        assert!(
            !source.is_empty() && safe_media_url(&source),
            "MediaTrack source 必須是安全的相對、http 或 https 網址。"
        );
        assert!(!label.trim().is_empty(), "MediaTrack label 不可為空。");
        Self {
            source,
            kind: "subtitles".to_owned(),
            label,
            language: None,
            is_default: false,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn kind(mut self, kind: impl Into<String>) -> Self {
        self.kind = kind.into();
        self
    }

    #[must_use]
    pub fn language(mut self, lang: impl Into<String>) -> Self {
        self.language = Some(lang.into());
        self
    }

    #[must_use]
    pub const fn default_track(mut self, is_default: bool) -> Self {
        self.is_default = is_default;
        self
    }
}

#[derive(Clone, Debug)]
pub struct Sound {
    label: String,
    sources: Vec<MediaSource>,
    tracks: Vec<MediaTrack>,
    transcript: Option<Html>,
    transcript_label: String,
    transcript_open: bool,
    show_label: bool,
    muted: bool,
    should_loop: bool,
    preload: &'static str,
    cross_origin: Option<&'static str>,
    attributes: Attributes,
}

impl Sound {
    #[must_use]
    pub fn new(source: impl Into<String>) -> Self {
        Self {
            label: "音訊".to_owned(),
            sources: vec![MediaSource::new(source, None)],
            tracks: Vec::new(),
            transcript: None,
            transcript_label: "顯示逐字稿".to_owned(),
            transcript_open: false,
            show_label: false,
            muted: false,
            should_loop: false,
            preload: "metadata",
            cross_origin: None,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    #[must_use]
    pub fn add_source(mut self, source: MediaSource) -> Self {
        self.sources.push(source);
        self
    }

    #[must_use]
    pub fn add_track(mut self, track: MediaTrack) -> Self {
        self.tracks.push(track);
        self
    }

    #[must_use]
    pub fn transcript(mut self, content: impl Into<Content>, label: Option<&str>, open: bool) -> Self {
        if let Some(l) = label {
            assert!(!l.trim().is_empty(), "Sound transcript label 不可為空。");
            self.transcript_label = l.to_owned();
        }
        self.transcript = Some(Html::raw(content.into().to_markup().into_owned()));
        self.transcript_open = open;
        self
    }

    #[must_use]
    pub const fn show_label(mut self, show: bool) -> Self {
        self.show_label = show;
        self
    }

    #[must_use]
    pub const fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }

    #[must_use]
    pub const fn should_loop(mut self, should_loop: bool) -> Self {
        self.should_loop = should_loop;
        self
    }

    /// # Panics
    ///
    /// Panics if `preload` is not `none`, `metadata`, or `auto`.
    #[must_use]
    pub fn preload(mut self, preload: &str) -> Self {
        self.preload = match preload {
            "none" => "none",
            "metadata" => "metadata",
            "auto" => "auto",
            _ => panic!("Sound preload 只接受 none、metadata 或 auto。"),
        };
        self
    }

    /// # Panics
    ///
    /// Panics if `cross_origin` is unsupported.
    #[must_use]
    pub fn cross_origin(mut self, cross_origin: &str) -> Self {
        self.cross_origin = Some(match cross_origin {
            "anonymous" => "anonymous",
            "use-credentials" => "use-credentials",
            _ => panic!("Sound crossOrigin 不受支援。"),
        });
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

impl Component for Sound {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Sound {
    const NAME: &'static str = "Sound";
    const ROOT: &'static str = "cg-sound";
    const SLOTS: &'static [crate::Slot] = &[
        ("label", "cg-sound__label"),
        ("control", "cg-sound__control"),
        ("transcript", "cg-sound__transcript"),
        ("transcript-content", "cg-sound__transcript-content"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Sound {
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
        assert!(!self.label.trim().is_empty(), "Sound accessible label 必須是非空字串。");
        assert!(!self.sources.is_empty(), "Sound 至少需要一個 SoundSource。");
        assert!(
            self.tracks.iter().filter(|t| t.is_default).count() <= 1,
            "Sound 只能有一個 default SoundTrack。"
        );

        let _ = write!(
            html,
            "<figure{} data-component=\"sound\">",
            self.attributes.render_except(&["cg-sound"], &["data-component"])
        );
        if self.show_label {
            html.push_str("<figcaption class=\"cg-sound__label\">");
            Icon::new("audio").size(IconSize::Sm).write_html(html);
            let _ = write!(html, "<span>{}</span></figcaption>", escape(&self.label));
        }

        let _ = write!(
            html,
            "<audio class=\"cg-sound__control\" controls aria-label=\"{}\" preload=\"{}\"",
            escape(&self.label),
            self.preload
        );
        if let Some(co) = self.cross_origin {
            let _ = write!(html, " crossorigin=\"{co}\"");
        }
        if self.muted {
            html.push_str(" muted");
        }
        if self.should_loop {
            html.push_str(" loop");
        }
        html.push('>');

        for source in &self.sources {
            let _ = write!(
                html,
                "<source{} src=\"{}\"",
                source.attributes.render_except(&[], &["src", "type"]),
                escape(&source.source)
            );
            if let Some(mime) = &source.mime_type {
                let _ = write!(html, " type=\"{}\"", escape(mime));
            }
            html.push('>');
        }
        for track in &self.tracks {
            let _ = write!(
                html,
                "<track{} src=\"{}\" kind=\"{}\" label=\"{}\"",
                track
                    .attributes
                    .render_except(&[], &["src", "kind", "label", "srclang", "default"]),
                escape(&track.source),
                escape(&track.kind),
                escape(&track.label)
            );
            if let Some(lang) = &track.language {
                let _ = write!(html, " srclang=\"{}\"", escape(lang));
            }
            if track.is_default {
                html.push_str(" default");
            }
            html.push('>');
        }
        html.push_str("Your browser does not support embedded audio.</audio>");

        if let Some(transcript) = &self.transcript {
            let _ = write!(
                html,
                "<details class=\"cg-sound__transcript\"{}><summary>{}</summary><div class=\"cg-sound__transcript-content\">{}</div></details>",
                if self.transcript_open { " open" } else { "" },
                escape(&self.transcript_label),
                transcript.as_str()
            );
        }
        html.push_str("</figure>");
    }
}
