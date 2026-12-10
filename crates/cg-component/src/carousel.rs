use std::fmt::Write;

use laravel::view::Html;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{Content, escape};

#[derive(Clone, Debug)]
pub struct CarouselSlide {
    key: String,
    content: Html,
    label: Option<String>,
    title: Option<Content>,
    description: Option<Content>,
    attributes: Attributes,
}

impl CarouselSlide {
    /// # Panics
    ///
    /// Panics if `key` is invalid.
    #[must_use]
    pub fn new(key: impl Into<String>, content: impl Into<Content>) -> Self {
        let key = key.into();
        let valid = key.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
            && key
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'));
        assert!(valid, "CarouselSlide key 不合法 [{key}]。");
        Self {
            key,
            content: Html::raw(content.into().to_markup().into_owned()),
            label: None,
            title: None,
            description: None,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn from_component(key: impl Into<String>, component: impl Component) -> Self {
        Self::new(key, component.render())
    }

    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    #[must_use]
    pub fn caption(mut self, title: Option<Content>, description: Option<Content>) -> Self {
        self.title = title;
        self.description = description;
        self
    }

    #[must_use]
    pub fn attribute(mut self, name: &str, value: impl Into<AttributeValue>) -> Self {
        self.attributes.set(name, value);
        self
    }
}

#[derive(Clone, Debug)]
pub struct Carousel {
    slides: Vec<CarouselSlide>,
    label: String,
    active_slide: Option<String>,
    state_key: String,
    aspect: &'static str,
    effect: &'static str,
    controls: bool,
    indicators: bool,
    should_loop: bool,
    autoplay_seconds: u32,
    scope: Option<String>,
    attributes: Attributes,
}

impl Default for Carousel {
    fn default() -> Self {
        Self::new()
    }
}

impl Carousel {
    #[must_use]
    pub fn new() -> Self {
        Self {
            slides: Vec::new(),
            label: "內容輪播".to_owned(),
            active_slide: None,
            state_key: "activeSlide".to_owned(),
            aspect: "video",
            effect: "slide",
            controls: true,
            indicators: true,
            should_loop: true,
            autoplay_seconds: 0,
            scope: None,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn slides(mut self, slides: impl IntoIterator<Item = CarouselSlide>) -> Self {
        self.slides = slides.into_iter().collect();
        self
    }

    #[must_use]
    pub fn push(mut self, slide: CarouselSlide) -> Self {
        self.slides.push(slide);
        self
    }

    /// # Panics
    ///
    /// Panics if `label` is empty.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        let label = label.into();
        assert!(!label.trim().is_empty(), "Carousel accessible label 不可為空。");
        self.label = label;
        self
    }

    #[must_use]
    pub fn active(mut self, key: impl Into<String>) -> Self {
        self.active_slide = Some(key.into());
        self
    }

    #[must_use]
    pub fn state_key(mut self, key: impl Into<String>) -> Self {
        self.state_key = key.into();
        self
    }

    /// # Panics
    ///
    /// Panics if `aspect` is unsupported.
    #[must_use]
    pub fn aspect(mut self, aspect: &str) -> Self {
        self.aspect = match aspect {
            "auto" => "auto",
            "video" => "video",
            "square" => "square",
            "portrait" => "portrait",
            _ => panic!("Carousel aspect 不受支援。"),
        };
        self
    }

    /// # Panics
    ///
    /// Panics if `effect` is not `slide` or `fade`.
    #[must_use]
    pub fn effect(mut self, effect: &str) -> Self {
        self.effect = match effect {
            "slide" => "slide",
            "fade" => "fade",
            _ => panic!("Carousel effect 只接受 slide 或 fade。"),
        };
        self
    }

    #[must_use]
    pub const fn controls(mut self, controls: bool) -> Self {
        self.controls = controls;
        self
    }

    #[must_use]
    pub const fn indicators(mut self, indicators: bool) -> Self {
        self.indicators = indicators;
        self
    }

    #[must_use]
    pub const fn should_loop(mut self, should_loop: bool) -> Self {
        self.should_loop = should_loop;
        self
    }

    /// # Panics
    ///
    /// Panics if `seconds` is outside `2..=60`.
    #[must_use]
    pub fn autoplay(mut self, seconds: u32) -> Self {
        assert!((2..=60).contains(&seconds), "Carousel autoplay 秒數必須介於 2 到 60。");
        self.autoplay_seconds = seconds;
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

impl Component for Carousel {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Carousel {
    const NAME: &'static str = "Carousel";
    const ROOT: &'static str = "cg-carousel";
    const SLOTS: &'static [crate::Slot] = &[
        ("viewport", "cg-carousel__viewport"),
        ("slide", "cg-carousel__slide"),
        ("media", "cg-carousel__media"),
        ("caption", "cg-carousel__caption"),
        ("title", "cg-carousel__title"),
        ("description", "cg-carousel__description"),
        ("control", "cg-carousel__control"),
        ("indicators", "cg-carousel__indicators"),
        ("indicator", "cg-carousel__indicator"),
        ("pause", "cg-carousel__pause"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Carousel {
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
        assert!(!self.slides.is_empty(), "Carousel 至少需要一個 CarouselSlide。");
        let active = self.active_slide.as_deref().unwrap_or(&self.slides[0].key);
        assert!(
            self.slides.iter().any(|s| s.key == active),
            "Carousel active key [{active}] 不存在。"
        );

        let scope = self
            .scope
            .clone()
            .unwrap_or_else(|| format!("carousel-{}", &crate::runtime::render::fingerprint(&self.label)[..12]));
        let dom_id = format!("cg-carousel-{scope}");
        let multi = self.slides.len() > 1;
        let autoplay_ms = if multi { self.autoplay_seconds * 1000 } else { 0 };

        let mut attrs = self.attributes.clone();
        attrs.set("data-render-blade-object", scope.as_str());
        attrs.set("data-render-allow", "state:read state:write");

        let aspect_cls = format!("cg-carousel--{}", self.aspect);
        let effect_cls = format!("cg-carousel--{}", self.effect);

        let _ = write!(
            html,
            "<section{} id=\"{}\" data-component=\"carousel\" data-carousel=\"{}\" data-carousel-active=\"{}\" data-carousel-loop=\"{}\" data-carousel-autoplay=\"{autoplay_ms}\" role=\"region\" aria-roledescription=\"carousel\" aria-label=\"{}\" tabindex=\"0\"><div class=\"cg-carousel__viewport\" data-carousel-live aria-live=\"{}\" aria-atomic=\"false\">",
            attrs.render_except(
                &["cg-carousel", &aspect_cls, &effect_cls],
                &[
                    "id",
                    "data-component",
                    "data-carousel",
                    "data-carousel-active",
                    "data-carousel-loop",
                    "data-carousel-autoplay",
                    "role",
                    "aria-roledescription",
                    "aria-label",
                    "tabindex",
                ]
            ),
            escape(&dom_id),
            escape(&self.state_key),
            escape(active),
            if self.should_loop { "true" } else { "false" },
            escape(&self.label),
            if autoplay_ms > 0 { "off" } else { "polite" }
        );

        let total = self.slides.len();
        for (idx, slide) in self.slides.iter().enumerate() {
            assert!(
                !slide.content.as_str().trim().is_empty(),
                "CarouselSlide [{}] 需要 content。",
                slide.key
            );
            let selected = slide.key == active;
            let slide_label = match &slide.label {
                Some(label) => format!("{} / {total}: {label}", idx + 1),
                None => format!("{} / {total}", idx + 1),
            };
            let active_cls = if selected { "is-active" } else { "" };
            let _ = write!(
                html,
                "<article{} id=\"{}-slide-{}\" data-component=\"carousel-slide\" data-carousel-slide=\"{}\" role=\"group\" aria-roledescription=\"slide\" aria-label=\"{}\"{}><div class=\"cg-carousel__media\">{}</div>",
                slide.attributes.render_except(
                    &["cg-carousel__slide", active_cls],
                    &[
                        "id",
                        "data-component",
                        "data-carousel-slide",
                        "role",
                        "aria-roledescription",
                        "aria-label",
                        "hidden",
                    ]
                ),
                escape(&dom_id),
                escape(&slide.key),
                escape(&slide.key),
                escape(&slide_label),
                if selected { "" } else { " hidden" },
                slide.content.as_str()
            );
            if slide.title.is_some() || slide.description.is_some() {
                html.push_str("<div class=\"cg-carousel__caption\">");
                if let Some(title) = &slide.title {
                    let _ = write!(html, "<div class=\"cg-carousel__title\">{}</div>", title.to_markup());
                }
                if let Some(desc) = &slide.description {
                    let _ = write!(
                        html,
                        "<div class=\"cg-carousel__description\">{}</div>",
                        desc.to_markup()
                    );
                }
                html.push_str("</div>");
            }
            html.push_str("</article>");
        }
        html.push_str("</div>");

        if self.controls && multi {
            html.push_str("<button type=\"button\" class=\"cg-carousel__control cg-carousel__control--previous\" data-carousel-previous aria-label=\"Previous slide\"><span aria-hidden=\"true\">‹</span></button><button type=\"button\" class=\"cg-carousel__control cg-carousel__control--next\" data-carousel-next aria-label=\"Next slide\"><span aria-hidden=\"true\">›</span></button>");
        }
        if self.indicators && multi {
            html.push_str("<div class=\"cg-carousel__indicators\" role=\"group\" aria-label=\"Choose slide\">");
            for (idx, slide) in self.slides.iter().enumerate() {
                let selected = slide.key == active;
                let _ = write!(
                    html,
                    "<button type=\"button\" class=\"cg-carousel__indicator{}\" data-carousel-to=\"{}\" aria-label=\"Go to slide {}\"{}></button>",
                    if selected { " is-active" } else { "" },
                    escape(&slide.key),
                    idx + 1,
                    if selected { " aria-current=\"true\"" } else { "" }
                );
            }
            html.push_str("</div>");
        }
        if autoplay_ms > 0 {
            html.push_str("<button type=\"button\" class=\"cg-carousel__pause\" data-carousel-pause data-carousel-play-label=\"Play carousel\" data-carousel-pause-label=\"Pause carousel\" aria-label=\"Pause carousel\" aria-pressed=\"false\"><span data-carousel-pause-icon aria-hidden=\"true\">Ⅱ</span></button>");
        }
        html.push_str("</section>");
    }
}
