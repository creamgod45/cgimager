//! The composition layers above components: PHP `Schema` (`Entries`, `Form`, `Actions`), `Page`
//! and `Cluster`. A schema holds components, a page holds schemas, a cluster holds pages and
//! renders a navigation plus the active page.
//!
//! ```
//! use cg_component::{Badge, Cluster, Component, Page, Schema};
//!
//! let html = Cluster::new("Docs")
//!     .page(Page::new("Overview").slug("overview").url("/docs?page=overview")
//!         .schema(Schema::entries().push(&Badge::new("New"))))
//!     .active_page("overview")
//!     .render();
//! assert!(html.as_str().contains(r#"aria-current="page""#));
//! ```

use std::fmt::Write;

use laravel::view::Html;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{escape, safe_http_url};

/// Laravel `Str::slug` that keeps non-ASCII letters, so a page titled `使用者` still has a slug.
fn slugify(text: &str) -> String {
    let mut slug = String::with_capacity(text.len());
    for character in text.chars() {
        let character = if character == '_' { '-' } else { character };
        if character.is_alphanumeric() {
            slug.extend(character.to_lowercase());
        } else if (character == '-' || character.is_whitespace()) && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.trim_matches('-').to_owned()
}

macro_rules! attribute_builders {
    ($ty:ty) => {
        impl $ty {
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
    };
}

/// A group of components (PHP `Schema` subclasses): `entries`, `actions` or `form`.
#[derive(Clone, Debug)]
pub struct Schema {
    kind: &'static str,
    children: String,
    method: &'static str,
    action: Option<String>,
    csrf: Option<String>,
    multipart: bool,
    novalidate: bool,
    attributes: Attributes,
}

attribute_builders!(Schema);

impl Schema {
    fn of(kind: &'static str) -> Self {
        Self {
            kind,
            children: String::new(),
            method: "POST",
            action: None,
            csrf: None,
            multipart: false,
            novalidate: false,
            attributes: Attributes::default(),
        }
    }

    /// PHP `Entries::make()`.
    #[must_use]
    pub fn entries() -> Self {
        Self::of("entries")
    }

    /// PHP `Actions::make()` as a page schema.
    #[must_use]
    pub fn actions() -> Self {
        Self::of("actions")
    }

    /// PHP `Form::make()`. Pass the session token with [`csrf`](Self::csrf) for non-GET forms.
    #[must_use]
    pub fn form() -> Self {
        Self::of("form")
    }

    #[must_use]
    pub fn push(mut self, component: impl Component) -> Self {
        component.write_html(&mut self.children);
        self
    }

    #[must_use]
    pub fn push_html(mut self, html: Html) -> Self {
        self.children.push_str(html.as_str());
        self
    }

    /// # Panics
    ///
    /// Panics unless GET, POST, PUT, PATCH or DELETE.
    #[must_use]
    pub fn method(mut self, method: &str) -> Self {
        self.method = match method.to_ascii_uppercase().as_str() {
            "GET" => "GET",
            "POST" => "POST",
            "PUT" => "PUT",
            "PATCH" => "PATCH",
            "DELETE" => "DELETE",
            _ => panic!("Form method 只接受 GET、POST、PUT、PATCH 或 DELETE。"),
        };
        self
    }

    /// # Panics
    ///
    /// Panics unless a relative, `http` or `https` URL.
    #[must_use]
    pub fn action(mut self, action: &str) -> Self {
        assert!(
            safe_http_url(action),
            "Form action 只接受安全的相對、http 或 https 網址。"
        );
        self.action = Some(action.to_owned());
        self
    }

    /// The CSRF token to print (PHP `@csrf`); `None` turns it off (PHP `csrf(false)`).
    #[must_use]
    pub fn csrf(mut self, token: Option<&str>) -> Self {
        self.csrf = token.map(str::to_owned);
        self
    }

    #[must_use]
    pub const fn multipart(mut self, multipart: bool) -> Self {
        self.multipart = multipart;
        self
    }

    #[must_use]
    pub const fn novalidate(mut self, novalidate: bool) -> Self {
        self.novalidate = novalidate;
        self
    }
}

impl Component for Schema {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Schema {
    const NAME: &'static str = "Schema";
    const ROOT: &'static str = "cg-schema";
    const SLOTS: &'static [crate::Slot] = &[];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Schema {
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
        if self.kind == "form" {
            html.push_str("<form");
            html.push_str(&self.attributes.render_except(
                &["cg-schema", "cg-schema--form"],
                &["method", "action", "enctype", "novalidate"],
            ));
            let _ = write!(
                html,
                " method=\"{}\"",
                if self.method == "GET" { "GET" } else { "POST" }
            );
            if let Some(action) = &self.action {
                let _ = write!(html, " action=\"{}\"", escape(action));
            }
            if self.multipart {
                html.push_str(" enctype=\"multipart/form-data\"");
            }
            if self.novalidate {
                html.push_str(" novalidate");
            }
            html.push('>');
            if let Some(token) = self.csrf.as_ref().filter(|_| self.method != "GET") {
                let _ = write!(
                    html,
                    "<input type=\"hidden\" name=\"_token\" value=\"{}\" autocomplete=\"off\">",
                    escape(token)
                );
            }
            if matches!(self.method, "PUT" | "PATCH" | "DELETE") {
                let _ = write!(
                    html,
                    "<input type=\"hidden\" name=\"_method\" value=\"{}\">",
                    self.method
                );
            }
            html.push_str(&self.children);
            html.push_str("</form>");
            return;
        }

        let kind = format!("cg-schema--{}", self.kind);
        html.push_str("<div");
        html.push_str(&self.attributes.render(&["cg-schema", &kind]));
        if self.kind == "actions" {
            html.push_str(" role=\"group\"");
        }
        let _ = write!(html, " data-schema=\"{}\">", self.kind);
        html.push_str(&self.children);
        html.push_str("</div>");
    }
}

/// A titled page of schemas (PHP `Page`).
#[derive(Clone, Debug)]
pub struct Page {
    title: String,
    slug: Option<String>,
    url: Option<String>,
    schemas: String,
    attributes: Attributes,
}

attribute_builders!(Page);

impl Page {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            slug: None,
            url: None,
            schemas: String::new(),
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn schema(mut self, schema: Schema) -> Self {
        schema.write_html(&mut self.schemas);
        self
    }

    #[must_use]
    pub fn schemas(mut self, schemas: impl IntoIterator<Item = Schema>) -> Self {
        for schema in schemas {
            schema.write_html(&mut self.schemas);
        }
        self
    }

    #[must_use]
    pub fn schema_html(mut self, html: Html) -> Self {
        self.schemas.push_str(html.as_str());
        self
    }

    #[must_use]
    pub fn slug(mut self, slug: impl Into<String>) -> Self {
        self.slug = Some(slug.into());
        self
    }

    #[must_use]
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The explicit slug, else `Str::slug($title)`.
    #[must_use]
    pub fn get_slug(&self) -> String {
        self.slug.clone().unwrap_or_else(|| slugify(&self.title))
    }
}

impl Component for Page {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Page {
    const NAME: &'static str = "Page";
    const ROOT: &'static str = "cg-page";
    const SLOTS: &'static [crate::Slot] = &[
        ("header", "cg-page__header"),
        ("title", "cg-page__title"),
        ("schemas", "cg-page__schemas"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Page {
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
        html.push_str("<main");
        html.push_str(&self.attributes.render(&["cg-page"]));
        let _ = write!(
            html,
            " data-page=\"{}\"><header class=\"cg-page__header\"><h1 class=\"cg-page__title\">{}</h1></header>\
             <div class=\"cg-page__schemas\">{}</div></main>",
            escape(&self.get_slug()),
            escape(&self.title),
            self.schemas
        );
    }
}

/// Pages under one navigation, rendering the active page (PHP `Cluster`).
#[derive(Clone, Debug)]
pub struct Cluster {
    label: String,
    slug: Option<String>,
    pages: Vec<Page>,
    active: Option<String>,
    render_active: bool,
    attributes: Attributes,
}

attribute_builders!(Cluster);

impl Cluster {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            slug: None,
            pages: Vec::new(),
            active: None,
            render_active: false,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn page(mut self, page: Page) -> Self {
        self.pages.push(page);
        self
    }

    #[must_use]
    pub fn pages(mut self, pages: impl IntoIterator<Item = Page>) -> Self {
        self.pages = pages.into_iter().collect();
        self
    }

    #[must_use]
    pub fn slug(mut self, slug: impl Into<String>) -> Self {
        self.slug = Some(slug.into());
        self
    }

    /// Selects a page and renders it below the navigation.
    #[must_use]
    pub fn active_page(mut self, slug: impl Into<String>) -> Self {
        self.active = Some(slug.into());
        self.render_active = true;
        self
    }

    #[must_use]
    pub const fn render_active_page(mut self, render: bool) -> Self {
        self.render_active = render;
        self
    }

    /// The page with this slug (PHP `page($key)`).
    #[must_use]
    pub fn find_page(&self, slug: &str) -> Option<&Page> {
        self.pages.iter().find(|page| page.get_slug() == slug)
    }

    #[must_use]
    pub fn get_slug(&self) -> String {
        self.slug.clone().unwrap_or_else(|| slugify(&self.label))
    }

    fn resolved_active(&self) -> Option<&Page> {
        match &self.active {
            Some(key) => Some(
                self.find_page(key)
                    .unwrap_or_else(|| panic!("Cluster [{}] 找不到 Page [{key}]。", self.get_slug())),
            ),
            None => self.pages.first(),
        }
    }
}

impl Component for Cluster {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Cluster {
    const NAME: &'static str = "Cluster";
    const ROOT: &'static str = "cg-cluster";
    const SLOTS: &'static [crate::Slot] = &[
        ("header", "cg-cluster__header"),
        ("title", "cg-cluster__title"),
        ("navigation", "cg-cluster__navigation"),
        ("page", "cg-cluster__page"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Cluster {
    /// Appends classes (usually Tailwind utilities) to one inner layer; `Self::SLOTS` lists them.
    ///
    /// # Panics
    ///
    /// Panics when `slot` isn't one of this component's slots.
    #[must_use]
    pub fn slot_class(self, slot: &str, classes: &str) -> Self {
        crate::Slotted::slot_class(self, slot, classes)
    }

    /// # Panics
    ///
    /// Panics when the active page doesn't exist.
    fn write_layers(&self, html: &mut String) {
        let active = self.resolved_active();
        let label = escape(&self.label);
        html.push_str("<section");
        html.push_str(&self.attributes.render(&["cg-cluster"]));
        let _ = write!(
            html,
            " data-cluster=\"{}\"><header class=\"cg-cluster__header\"><h2 class=\"cg-cluster__title\">{label}</h2></header>\
             <nav class=\"cg-cluster__navigation\" aria-label=\"{label}\">",
            escape(&self.get_slug())
        );
        for page in &self.pages {
            let page_slug = page.get_slug();
            let href = page.url.clone().unwrap_or_else(|| format!("#{page_slug}"));
            let _ = write!(html, "<a href=\"{}\"", escape(&href));
            if active.is_some_and(|active| std::ptr::eq(active, page)) {
                html.push_str(" aria-current=\"page\" class=\"is-active\"");
            }
            let _ = write!(
                html,
                " data-page-link=\"{}\">{}</a>",
                escape(&page_slug),
                escape(&page.title)
            );
        }
        html.push_str("</nav>");
        if let Some(page) = active.filter(|_| self.render_active) {
            let _ = write!(
                html,
                "<div class=\"cg-cluster__page\" data-active-page=\"{}\">",
                escape(&page.get_slug())
            );
            page.write_html(html);
            html.push_str("</div>");
        }
        html.push_str("</section>");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Badge;

    #[test]
    fn form_prints_method_spoofing_and_csrf() {
        let html = Schema::form()
            .method("PUT")
            .action("/users/1")
            .csrf(Some("tok"))
            .push(Badge::new("x"))
            .render();
        let html = html.as_str();
        assert!(html.starts_with("<form class=\"cg-schema cg-schema--form\" method=\"POST\" action=\"/users/1\">"));
        assert!(html.contains(r#"<input type="hidden" name="_token" value="tok" autocomplete="off">"#));
        assert!(html.contains(r#"<input type="hidden" name="_method" value="PUT">"#));
    }

    #[test]
    fn get_form_has_no_token() {
        let html = Schema::form().method("get").csrf(Some("tok")).render();
        assert!(html.as_str().contains(r#"method="GET""#));
        assert!(!html.as_str().contains("_token"));
    }

    #[test]
    #[should_panic(expected = "Form action")]
    fn form_rejects_unsafe_action() {
        let _ = Schema::form().action("javascript:alert(1)");
    }

    #[test]
    fn non_ascii_titles_keep_a_slug() {
        assert_eq!(Page::new("使用者 設定").get_slug(), "使用者-設定");
        assert_eq!(Cluster::new("後台").get_slug(), "後台");
    }

    #[test]
    fn actions_schema_is_a_group() {
        let html = Schema::actions().render();
        assert!(html.as_str().contains(r#"role="group" data-schema="actions""#));
    }

    #[test]
    fn cluster_marks_and_renders_the_active_page() {
        let html = Cluster::new("Docs")
            .page(Page::new("Overview").url("/docs?page=overview"))
            .page(Page::new("Setup Guide"))
            .active_page("setup-guide")
            .render();
        let html = html.as_str();
        assert!(html.contains(
            r##"<a href="#setup-guide" aria-current="page" class="is-active" data-page-link="setup-guide">"##
        ));
        assert!(html.contains(r#"<a href="/docs?page=overview" data-page-link="overview">Overview</a>"#));
        assert!(html.contains(r#"data-active-page="setup-guide""#));
    }

    #[test]
    #[should_panic(expected = "找不到 Page")]
    fn cluster_panics_on_unknown_active_page() {
        let _ = Cluster::new("Docs").active_page("nope").render();
    }
}
