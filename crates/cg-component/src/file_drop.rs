//! FileDrop, the chunked upload control (PHP `FileDropBuilder`, `components/forms/file-drop`,
//! `HandlesFileDropUploads`, `FileDropToken`, `FileDropPruneCommand`).
//!
//! ```
//! use cg_component::{Component, FileDrop};
//!
//! let html = FileDrop::new("attachments").multiple(5).accept(["image/*", ".pdf"]).max_size("20MB").render();
//! assert!(html.as_str().contains("data-filedrop"));
//! ```
//!
//! The browser uploads in chunks to the six `/file-drop/*` endpoints that
//! [`runtime::routes`](crate::runtime::routes) registers; each finished file becomes a
//! [`StoredFile`] and its id is submitted with the form.

mod endpoints;
mod library;
mod model;
mod prune;
mod token;

use std::fmt::Write;
use std::sync::OnceLock;

use laravel::config::Section;
use laravel::prelude::Router;
use serde_json::{Map, Value, json};

use crate::Component;
use crate::html::escape;

pub use library::FileLibrary;
pub use model::StoredFile;
pub use prune::{PruneReport, prune_stale_uploads};

/// FileDrop settings, from the environment.
#[derive(Clone, Debug, Section)]
pub struct FileDropConfig {
    /// Chunks processed at once before the browser is told to back off.
    #[env("FILEDROP_CAPACITY", default = 8)]
    pub capacity: usize,
    /// Minutes an unfinished `.part` file is kept; longer than a ticket lives (2 hours).
    #[env("FILEDROP_PRUNE_AFTER", default = 180)]
    pub prune_after: u64,
    /// The disk finished files are stored on.
    #[env("FILEDROP_DISK", default = "public")]
    pub disk: String,
    /// Where chunks are appended while uploading, relative to the application's base path.
    #[env("FILEDROP_TEMP_PATH", default = "storage/app/filedrop/tmp")]
    pub temp_path: String,
    /// The language used when the session has no `locale`.
    #[env("APP_LOCALE", default = "en")]
    pub locale: String,
}

pub(crate) fn config() -> FileDropConfig {
    laravel::config().section::<FileDropConfig>().clone()
}

/// Registers the upload endpoints (PHP `Route::prefix('file-drop')`). `U` owns the files.
pub fn routes<U: laravel::auth::Authenticatable>(route: &mut Router) {
    route.post("/file-drop/init", endpoints::init::<U>);
    route.post("/file-drop/chunk", endpoints::chunk);
    route.post("/file-drop/complete", endpoints::complete::<U>);
    route.post("/file-drop/abort", endpoints::abort);
    route.post("/file-drop/remove", endpoints::remove::<U>);
    route.get("/file-drop/status", endpoints::status);
}

const LAYOUTS: [&str; 7] = ["filepond", "grid", "flex", "table", "card", "tag", "custom"];

fn translations() -> &'static Map<String, Value> {
    static LANG: OnceLock<Map<String, Value>> = OnceLock::new();
    LANG.get_or_init(|| serde_json::from_str(include_str!("../resources/filedrop-lang.json")).unwrap_or_default())
}

/// The `filedrop` translations of `locale`, falling back to English.
fn lang(locale: &str) -> &'static Value {
    let all = translations();
    all.get(locale)
        .or_else(|| all.get(&locale.replace('-', "_")))
        .or_else(|| all.get("en"))
        .unwrap_or(&Value::Null)
}

fn trans(locale: &str, key: &str) -> String {
    key.split('.')
        .try_fold(lang(locale), |value, segment| value.get(segment))
        .and_then(Value::as_str)
        .unwrap_or(key)
        .to_owned()
}

fn default_locale() -> String {
    crate::form_state::session_locale()
        .or_else(|| laravel::context::Context::current().map(|_| config().locale))
        .unwrap_or_else(|| "en".to_owned())
}

/// `'20MB'` / `'512KB'` / `1048576` → bytes (PHP `FileDropBuilder::bytes`).
#[must_use]
pub fn bytes(size: &str) -> u64 {
    let size = size.trim();
    let split = size
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(size.len());
    let (number, unit) = size.split_at(split);
    let factor: f64 = match unit.trim().to_uppercase().as_str() {
        "" | "B" => 1.0,
        "K" | "KB" => 1024.0,
        "M" | "MB" => 1_048_576.0,
        "G" | "GB" => 1_073_741_824.0,
        "T" | "TB" => 1_099_511_627_776.0,
        _ => return 0,
    };
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "sizes are small and non-negative"
    )]
    let bytes = (number.parse::<f64>().unwrap_or(0.0) * factor).round() as u64;
    bytes
}

/// The chunked upload control (PHP `FileDropBuilder`). Its methods match the PHP builder's.
#[derive(Clone, Debug)]
pub struct FileDrop {
    settings: Map<String, Value>,
    rename_explicit: bool,
    locale: Option<String>,
    template: Option<laravel::view::Html>,
    slots: crate::Attributes,
}

impl FileDrop {
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        let settings = json!({
            "id": format!("fd-{}", laravel::str::random(8)),
            "name": name.into(),
            "layout": "filepond",
            "behavior": "auto",
            "multiple": false,
            "maxFiles": 1,
            "maxSize": 10_485_760,
            "chunkSize": 1_048_576,
            "concurrency": 1,
            "accept": [],
            "preview": { "image": true, "video": true, "audio": true },
            "thumbnail": { "width": 160, "height": 160, "fit": "cover" },
            "animate": true,
            "dropzone": true,
            "rename": true,
            "probe": true,
            "guard": "strict",
            "retry": { "times": 3, "backoff": 600 },
            "existing": [],
            "removedField": null,
            "template": null,
            "hooks": [],
            "extra": [],
        });
        Self {
            settings: settings.as_object().cloned().unwrap_or_default(),
            rename_explicit: false,
            locale: None,
            template: None,
            slots: crate::Attributes::default(),
        }
    }

    fn set(mut self, key: &str, value: impl Into<Value>) -> Self {
        self.settings.insert(key.to_owned(), value.into());
        self
    }

    fn list(&self, key: &str) -> Vec<Value> {
        self.settings
            .get(key)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    }

    /// The container's `id`; a random `fd-…` by default.
    ///
    /// # Panics
    ///
    /// Panics when `id` is not a valid HTML id.
    #[must_use]
    pub fn id(self, id: impl Into<String>) -> Self {
        let id = id.into();
        assert!(crate::html::is_valid_html_id(&id), "FileDrop id 不合法 [{id}]。");
        self.set("id", id)
    }

    /// The language of the labels; by default the session's `locale`, else `APP_LOCALE`.
    #[must_use]
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    #[must_use]
    pub fn multiple(self, max: u64) -> Self {
        self.set("multiple", true).set("maxFiles", max.max(1))
    }

    #[must_use]
    pub fn single(self) -> Self {
        self.set("multiple", false).set("maxFiles", 1)
    }

    /// `filepond`, `grid`, `flex`, `table`, `card`, `tag` or `custom`; anything else is `filepond`.
    #[must_use]
    pub fn layout(self, layout: &str) -> Self {
        let layout = if LAYOUTS.contains(&layout) { layout } else { "filepond" };
        self.set("layout", layout)
    }

    #[must_use]
    pub fn grid(self) -> Self {
        self.layout("grid")
    }

    #[must_use]
    pub fn table(self) -> Self {
        self.layout("table")
    }

    #[must_use]
    pub fn card(self) -> Self {
        self.layout("card")
    }

    #[must_use]
    pub fn tag(self) -> Self {
        self.layout("tag")
    }

    /// Uploads start as soon as files are picked.
    #[must_use]
    pub fn auto(self) -> Self {
        self.set("behavior", "auto")
    }

    /// Uploads start from the "Start upload" button.
    #[must_use]
    pub fn manual(self) -> Self {
        self.set("behavior", "manual")
    }

    /// MIME types (`image/*`) or extensions (`.pdf`).
    #[must_use]
    pub fn accept<S: AsRef<str>>(mut self, patterns: impl IntoIterator<Item = S>) -> Self {
        let mut accept = self.list("accept");
        for pattern in patterns {
            let pattern = Value::from(pattern.as_ref());
            if !accept.contains(&pattern) {
                accept.push(pattern);
            }
        }
        self.settings.insert("accept".into(), Value::Array(accept));
        self
    }

    /// `"20MB"`, `"512KB"` or a byte count.
    #[must_use]
    pub fn max_size(self, size: &str) -> Self {
        self.set("maxSize", bytes(size))
    }

    /// The chunk size; at least 64KB, or the request count explodes.
    #[must_use]
    pub fn chunk(self, size: &str) -> Self {
        self.set("chunkSize", bytes(size).max(65_536))
    }

    /// Files uploaded at the same time, 1 to 6.
    #[must_use]
    pub fn concurrency(self, count: u64) -> Self {
        self.set("concurrency", count.clamp(1, 6))
    }

    #[must_use]
    pub fn preview(self, image: bool, video: bool, audio: bool) -> Self {
        self.set("preview", json!({ "image": image, "video": video, "audio": audio }))
    }

    /// `fit` is `cover` or `contain`.
    #[must_use]
    pub fn thumbnail(self, width: u64, height: u64, fit: &str) -> Self {
        let fit = if fit == "contain" { "contain" } else { "cover" };
        self.set(
            "thumbnail",
            json!({ "width": width.max(16), "height": height.max(16), "fit": fit }),
        )
    }

    #[must_use]
    pub fn animate(self, animate: bool) -> Self {
        self.set("animate", animate)
    }

    #[must_use]
    pub fn dropzone(self, dropzone: bool) -> Self {
        self.set("dropzone", dropzone)
    }

    /// Show the drop zone only while the list is empty.
    #[must_use]
    pub fn dropzone_auto(self) -> Self {
        self.set("dropzone", "auto")
    }

    /// Whether users may edit a file's display name.
    #[must_use]
    pub fn rename(mut self, enabled: bool) -> Self {
        self.rename_explicit = true;
        self.set("rename", enabled)
    }

    #[must_use]
    pub fn probe(self, probe: bool) -> Self {
        self.set("probe", probe)
    }

    /// Block form submission while files are uploading (`strict`, the default) or only while
    /// files wait to upload (`pending`).
    #[must_use]
    pub fn guard(self, mode: &str) -> Self {
        self.set("guard", if mode == "pending" { "pending" } else { "strict" })
    }

    /// Never block form submission.
    #[must_use]
    pub fn unguarded(self) -> Self {
        self.set("guard", false)
    }

    #[must_use]
    pub fn retry(self, times: u64, backoff_ms: u64) -> Self {
        self.set("retry", json!({ "times": times, "backoff": backoff_ms }))
    }

    /// Files already attached, shown as uploaded.
    #[must_use]
    pub fn existing<'a>(mut self, files: impl IntoIterator<Item = &'a StoredFile>) -> Self {
        let mut existing = self.list("existing");
        existing.extend(files.into_iter().map(StoredFile::to_file_drop));
        self.settings.insert("existing".into(), Value::Array(existing));
        self
    }

    /// The field that submits the ids of existing files the user removed.
    #[must_use]
    pub fn removed_field(self, field: &str) -> Self {
        self.set("removedField", field)
    }

    /// A JavaScript hook (`allDone`, `fileDone`, …). Write the expression yourself; never pass
    /// user input.
    #[must_use]
    pub fn on(mut self, event: &str, expression: &str) -> Self {
        let mut hooks = match self.settings.remove("hooks") {
            Some(Value::Object(hooks)) => hooks,
            _ => Map::new(),
        };
        hooks.insert(event.to_owned(), Value::from(expression));
        self.settings.insert("hooks".into(), Value::Object(hooks));
        self
    }

    /// The `custom` layout: each file is drawn from this `<template>` markup.
    #[must_use]
    pub fn template(mut self, template: laravel::view::Html) -> Self {
        self.template = Some(template);
        self.layout("custom")
    }

    fn resolved_locale(&self) -> String {
        self.locale.clone().unwrap_or_else(default_locale)
    }

    /// The settings the browser reads, with the endpoints and the labels.
    #[must_use]
    pub fn to_json(&self) -> Value {
        let locale = self.resolved_locale();
        let mut settings = self.settings.clone();
        if settings.get("layout").and_then(Value::as_str) == Some("tag") && !self.rename_explicit {
            // tag 版型預設關掉改名，chip 塞不下輸入框
            settings.insert("rename".into(), Value::Bool(false));
        }
        settings.insert(
            "endpoints".into(),
            json!({
                "init": "/file-drop/init",
                "chunk": "/file-drop/chunk",
                "complete": "/file-drop/complete",
                "abort": "/file-drop/abort",
                "remove": "/file-drop/remove",
                "status": "/file-drop/status",
            }),
        );
        settings.insert("lang".into(), lang(&locale).clone());
        Value::Object(settings)
    }
}

impl Component for FileDrop {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for FileDrop {
    const NAME: &'static str = "FileDrop";
    const ROOT: &'static str = "cg-filedrop";
    const SLOTS: &'static [crate::Slot] = &[
        ("zone", "cg-filedrop-zone"),
        ("icon", "cg-filedrop-icon"),
        ("head", "cg-filedrop-head"),
        ("hint", "cg-filedrop-hint"),
        ("browse", "cg-filedrop-browse"),
        ("notice", "cg-filedrop-notice"),
        ("empty", "cg-filedrop-empty"),
        ("queue", "cg-filedrop-queue"),
        ("list", "cg-filedrop-list"),
        ("foot", "cg-filedrop-foot"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.slots
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.slots
    }
}

impl FileDrop {
    /// Appends classes (usually Tailwind utilities) to one inner layer; `Self::SLOTS` lists them.
    ///
    /// # Panics
    ///
    /// Panics when `slot` isn't one of this component's slots.
    #[must_use]
    pub fn slot_class(self, slot: &str, classes: &str) -> Self {
        crate::Slotted::slot_class(self, slot, classes)
    }

    /// The markup of PHP `components/forms/file-drop.blade.php`.
    fn write_layers(&self, html: &mut String) {
        let settings = self.to_json();
        let locale = self.resolved_locale();
        let t = |key: &str| escape(&trans(&locale, key)).into_owned();
        let id = escape(settings["id"].as_str().unwrap_or_default()).into_owned();
        let layout = settings["layout"].as_str().unwrap_or("filepond");
        // PHP @json(..., JSON_HEX_TAG | JSON_HEX_AMP | JSON_HEX_APOS | JSON_HEX_QUOT)
        let config = settings
            .to_string()
            .replace('<', "\\u003C")
            .replace('>', "\\u003E")
            .replace('&', "\\u0026")
            .replace('\'', "\\u0027");

        let _ = write!(
            html,
            "<div class=\"cg-filedrop cg-filedrop--{layout}{}\" id=\"{id}\" data-filedrop><script type=\"application/json\" data-filedrop-config>{config}</script><div data-filedrop-inputs hidden></div>",
            if settings["animate"] == Value::Bool(false) {
                " cg-filedrop--static"
            } else {
                ""
            }
        );
        let accept: Vec<&str> = settings["accept"]
            .as_array()
            .map(|a| a.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let _ = write!(
            html,
            "<input type=\"file\" class=\"cg-filedrop-input\" data-filedrop-file{}{} hidden>",
            if settings["multiple"] == Value::Bool(true) {
                " multiple"
            } else {
                ""
            },
            if accept.is_empty() {
                String::new()
            } else {
                format!(" accept=\"{}\"", escape(&accept.join(",")))
            }
        );
        if settings["dropzone"] != Value::Bool(false) {
            let _ = write!(
                html,
                "<div class=\"cg-filedrop-zone\" data-filedrop-zone tabindex=\"0\" role=\"button\" aria-describedby=\"{id}-hint\"><svg class=\"cg-filedrop-icon\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" aria-hidden=\"true\"><path stroke-linecap=\"round\" stroke-linejoin=\"round\" d=\"M12 16V4m0 0L8 8m4-4 4 4M4 16v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2\"/></svg><p class=\"cg-filedrop-hint\" id=\"{id}-hint\">{} <button type=\"button\" class=\"cg-filedrop-browse\" data-filedrop-browse>{}</button></p></div>",
                t("drop"),
                t("browse")
            );
        }
        if layout == "table" {
            let _ = write!(
                html,
                "<div class=\"cg-filedrop-head\" aria-hidden=\"true\"><span>{}</span><span>{}</span><span>{}</span><span>{}</span></div>",
                t("columns.name"),
                t("columns.size"),
                t("columns.status"),
                t("columns.actions")
            );
        }
        let _ = write!(
            html,
            "<p class=\"cg-filedrop-notice\" data-filedrop-notice role=\"status\" aria-live=\"polite\" hidden></p><div class=\"cg-filedrop-list\" data-filedrop-list role=\"list\"><p class=\"cg-filedrop-empty\" data-filedrop-empty>{}</p></div><div class=\"cg-filedrop-foot\"><span class=\"cg-filedrop-queue\" data-filedrop-queue aria-live=\"polite\"></span><button type=\"button\" class=\"form-input-button fit\" data-filedrop-browse data-filedrop-browse-fallback hidden>{}</button>",
            t("empty"),
            t("browse")
        );
        if settings["behavior"] == "manual" {
            let _ = write!(
                html,
                "<button type=\"button\" class=\"form-input-button fit\" data-filedrop-start hidden>{}</button>",
                t("upload")
            );
        }
        html.push_str("</div>");
        if let Some(template) = &self.template {
            let _ = write!(
                html,
                "<template data-filedrop-template>{}</template>",
                template.as_str()
            );
        }
        html.push_str("</div>");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sizes() {
        assert_eq!(bytes("20MB"), 20 * 1_048_576);
        assert_eq!(bytes("512 KB"), 512 * 1024);
        assert_eq!(bytes("1.5M"), 1_572_864);
        assert_eq!(bytes("1048576"), 1_048_576);
        assert_eq!(bytes("3 parsecs"), 0);
    }

    #[test]
    fn translates_with_an_english_fallback() {
        assert_eq!(trans("zh_TW", "browse"), "選擇檔案");
        assert_eq!(trans("zh-TW", "columns.name"), "檔名");
        assert_eq!(trans("fr", "browse"), "browse");
        assert_eq!(trans("en", "missing.key"), "missing.key");
    }

    #[test]
    fn settings_carry_the_builder_and_the_endpoints() {
        let settings = FileDrop::new("docs")
            .multiple(3)
            .table()
            .accept(["image/*", ".pdf", "image/*"])
            .chunk("1KB")
            .concurrency(9)
            .locale("zh_TW")
            .to_json();
        assert_eq!(settings["maxFiles"], 3);
        assert_eq!(settings["layout"], "table");
        assert_eq!(settings["accept"], json!(["image/*", ".pdf"]));
        assert_eq!(settings["chunkSize"], 65_536);
        assert_eq!(settings["concurrency"], 6);
        assert_eq!(settings["endpoints"]["chunk"], "/file-drop/chunk");
        assert_eq!(settings["lang"]["browse"], "選擇檔案");
    }

    #[test]
    fn the_tag_layout_turns_rename_off_unless_asked() {
        assert_eq!(FileDrop::new("a").tag().to_json()["rename"], false);
        assert_eq!(FileDrop::new("a").tag().rename(true).to_json()["rename"], true);
    }

    #[test]
    fn renders_the_blade_markup() {
        let html = FileDrop::new("docs")
            .id("docs-drop")
            .multiple(2)
            .table()
            .manual()
            .accept([".pdf"])
            .locale("zh_TW")
            .render();
        let html = html.as_str();
        assert!(html.starts_with(r#"<div class="cg-filedrop cg-filedrop--table" id="docs-drop" data-filedrop><script type="application/json" data-filedrop-config>"#));
        assert!(html.contains(
            r#"<input type="file" class="cg-filedrop-input" data-filedrop-file multiple accept=".pdf" hidden>"#
        ));
        assert!(html.contains(r#"aria-describedby="docs-drop-hint""#));
        assert!(html.contains("<span>檔名</span>"));
        assert!(html.contains(r#"data-filedrop-start hidden>開始上傳</button>"#));
        assert!(html.ends_with("</div></div>"));
    }

    #[test]
    fn the_config_cannot_close_its_script_tag() {
        let html = FileDrop::new("a").on("allDone", "x('</script>')").render();
        assert!(!html.as_str().contains("x('</script>')"));
        assert!(html.as_str().contains("\\u003C/script\\u003E"));
    }
}
