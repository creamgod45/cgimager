use std::fmt::Write;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{escape, safe_media_url};
use crate::sound::{MediaSource, MediaTrack};

#[derive(Clone, Debug)]
pub struct Video {
    label: String,
    sources: Vec<MediaSource>,
    tracks: Vec<MediaTrack>,
    poster: Option<String>,
    controls: bool,
    autoplay: bool,
    muted: bool,
    should_loop: bool,
    plays_inline: bool,
    preload: &'static str,
    cross_origin: Option<&'static str>,
    width: Option<u32>,
    height: Option<u32>,
    attributes: Attributes,
}

impl Video {
    #[must_use]
    pub fn new(source: impl Into<String>) -> Self {
        Self {
            label: "影片".to_owned(),
            sources: vec![MediaSource::new(source, None)],
            tracks: Vec::new(),
            poster: None,
            controls: true,
            autoplay: false,
            muted: false,
            should_loop: false,
            plays_inline: true,
            preload: "metadata",
            cross_origin: None,
            width: None,
            height: None,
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
    pub fn poster(mut self, poster: impl Into<String>) -> Self {
        self.poster = Some(poster.into());
        self
    }

    #[must_use]
    pub const fn controls(mut self, controls: bool) -> Self {
        self.controls = controls;
        self
    }

    #[must_use]
    pub const fn autoplay(mut self, autoplay: bool) -> Self {
        self.autoplay = autoplay;
        if autoplay {
            self.muted = true;
        }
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

    #[must_use]
    pub const fn plays_inline(mut self, plays_inline: bool) -> Self {
        self.plays_inline = plays_inline;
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
            _ => panic!("Video preload 只接受 none、metadata 或 auto。"),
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
            _ => panic!("Video crossOrigin 不受支援。"),
        });
        self
    }

    /// # Panics
    ///
    /// Panics if `width` or `height` is zero.
    #[must_use]
    pub fn dimensions(mut self, width: Option<u32>, height: Option<u32>) -> Self {
        assert!(
            width.is_none_or(|w| w >= 1) && height.is_none_or(|h| h >= 1),
            "Video width 與 height 必須是正整數。"
        );
        self.width = width;
        self.height = height;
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

impl Component for Video {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Video {
    const NAME: &'static str = "Video";
    const ROOT: &'static str = "";
    const SLOTS: &'static [crate::Slot] = &[];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Video {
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
        assert!(!self.label.trim().is_empty(), "Video accessible label 必須是非空字串。");
        if let Some(poster) = &self.poster {
            assert!(
                !poster.is_empty() && safe_media_url(poster),
                "Video poster 必須是安全的相對、http 或 https 網址。"
            );
        }
        assert!(!self.sources.is_empty(), "Video 至少需要一個 VideoSource。");
        assert!(
            self.tracks.iter().filter(|t| t.is_default).count() <= 1,
            "Video 只能有一個 default VideoTrack。"
        );
        assert!(!self.autoplay || self.muted, "Video autoplay 必須同時 muted。");
        assert!(!self.autoplay || self.controls, "Video autoplay 必須保留 controls。");

        let _ = write!(
            html,
            "<video{} data-component=\"video\" aria-label=\"{}\" preload=\"{}\"",
            self.attributes.render_except(
                &["cg-video"],
                &[
                    "data-component",
                    "aria-label",
                    "poster",
                    "preload",
                    "crossorigin",
                    "width",
                    "height",
                    "controls",
                    "autoplay",
                    "muted",
                    "loop",
                    "playsinline",
                ]
            ),
            escape(&self.label),
            self.preload
        );
        if let Some(poster) = &self.poster {
            let _ = write!(html, " poster=\"{}\"", escape(poster));
        }
        if let Some(co) = self.cross_origin {
            let _ = write!(html, " crossorigin=\"{co}\"");
        }
        if let Some(w) = self.width {
            let _ = write!(html, " width=\"{w}\"");
        }
        if let Some(h) = self.height {
            let _ = write!(html, " height=\"{h}\"");
        }
        if self.controls {
            html.push_str(" controls");
        }
        if self.autoplay {
            html.push_str(" autoplay");
        }
        if self.muted {
            html.push_str(" muted");
        }
        if self.should_loop {
            html.push_str(" loop");
        }
        if self.plays_inline {
            html.push_str(" playsinline");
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
        html.push_str("Your browser does not support embedded videos.</video>");
    }
}
