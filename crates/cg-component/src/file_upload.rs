use std::fmt::Write;

use crate::Component;
use crate::IntoLabel;
use crate::attributes::AttributeValue;
use crate::field::{FieldBase, impl_field_methods};

#[derive(Clone, Debug)]
pub struct FileUpload {
    field: FieldBase,
    accept: Option<String>,
    multiple: bool,
    capture: Option<String>,
    max_files: Option<u32>,
    max_size_kb: Option<u64>,
}

impl_field_methods!(FileUpload);

impl FileUpload {
    #[must_use]
    pub fn new(name: impl Into<String>, label: impl IntoLabel) -> Self {
        let label = label.into_label();
        Self {
            field: FieldBase::new(name, label),
            accept: None,
            multiple: false,
            capture: None,
            max_files: None,
            max_size_kb: None,
        }
    }

    #[must_use]
    pub fn accept(mut self, accept: impl Into<String>) -> Self {
        self.accept = Some(accept.into());
        self
    }

    #[must_use]
    pub const fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    #[must_use]
    pub fn capture(mut self, capture: impl Into<String>) -> Self {
        self.capture = Some(capture.into());
        self
    }

    #[must_use]
    pub const fn max_files(mut self, max: u32) -> Self {
        self.max_files = Some(max);
        self
    }

    #[must_use]
    pub const fn max_size_kb(mut self, kb: u64) -> Self {
        self.max_size_kb = Some(kb);
        self
    }
}

impl Component for FileUpload {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for FileUpload {
    const NAME: &'static str = "FileUpload";
    const ROOT: &'static str = "";
    const SLOTS: &'static [crate::Slot] = &[
        ("field", "cg-field"),
        ("label", "cg-field__label"),
        ("required", "cg-field__required"),
        ("control", "cg-field__control"),
        ("help", "cg-field__help"),
        ("error", "cg-field__error"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.field.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.field.attributes
    }
}

impl FileUpload {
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
        self.field.write_wrapper_start(html, "cg-file-upload", true);

        let id = self.field.resolved_id();
        let described = self.field.described_by();
        let html_name = if self.multiple && !self.field.name.ends_with("[]") {
            format!("{}[]", self.field.name)
        } else {
            self.field.name.clone()
        };
        let max_files = self.max_files.map(|n| n.to_string());
        let max_size = self.max_size_kb.map(|n| n.to_string());

        let defaults = [
            ("type", Some(AttributeValue::from("file"))),
            ("id", Some(AttributeValue::from(id))),
            ("name", Some(AttributeValue::from(html_name))),
            ("accept", FieldBase::opt_text(self.accept.as_deref())),
            ("multiple", FieldBase::opt_flag(self.multiple)),
            ("capture", FieldBase::opt_text(self.capture.as_deref())),
            ("required", FieldBase::opt_flag(self.field.required)),
            ("disabled", FieldBase::opt_flag(self.field.disabled)),
            (
                "aria-invalid",
                self.field.has_error().then(|| AttributeValue::from("true")),
            ),
            ("aria-describedby", FieldBase::opt_text(described.as_deref())),
            ("data-max-files", FieldBase::opt_text(max_files.as_deref())),
            ("data-max-size-kb", FieldBase::opt_text(max_size.as_deref())),
        ];

        let _ = write!(
            html,
            "<input{} data-component=\"file-upload\">",
            self.field.attributes.render_with(
                &["cg-field__control", "cg-file-upload__control"],
                &defaults,
                &[
                    "type",
                    "id",
                    "name",
                    "value",
                    "accept",
                    "multiple",
                    "capture",
                    "required",
                    "disabled",
                    "readonly",
                    "aria-invalid",
                    "aria-describedby",
                ]
            )
        );
        self.field.write_wrapper_end(html);
    }
}
