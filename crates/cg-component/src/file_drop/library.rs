//! A ready-made "my files" area: the user's uploaded files with an upload zone.

use laravel::auth::Authenticatable;

use super::{FileDrop, StoredFile};
use crate::Component;

/// The files a user uploaded, shown in a [`FileDrop`] that uploads more and removes them.
///
/// Uploads are recorded as they finish and removals take effect at once, so it needs no form:
///
/// ```ignore
/// let user = auth.user().await?.or_abort(401)?;
/// let files = FileLibrary::for_user(&user).await?.grid().accept(["image/*"]);
/// Page::new("檔案").schema(Schema::entries().push(files))
/// ```
#[derive(Clone, Debug)]
pub struct FileLibrary {
    drop: FileDrop,
    count: u64,
    max_files: u64,
}

impl FileLibrary {
    /// The library of `user`'s files, newest first.
    ///
    /// # Errors
    ///
    /// When the files can't be loaded, or the user's id isn't an integer.
    pub async fn for_user<U: Authenticatable>(user: &U) -> laravel::Result<Self> {
        Ok(Self::new(&StoredFile::owned_by(user).await?))
    }

    /// A library of files already loaded, such as with [`StoredFile::owned_by`].
    #[must_use]
    pub fn new(files: &[StoredFile]) -> Self {
        Self {
            drop: FileDrop::new("files").table().existing(files),
            count: files.len() as u64,
            max_files: 100,
        }
    }

    /// How many files the library may hold in all, uploaded ones included; 100 by default.
    #[must_use]
    pub const fn max_files(mut self, max: u64) -> Self {
        self.max_files = max;
        self
    }

    /// Any other [`FileDrop`] setting: `.configure(|drop| drop.chunk("2MB").concurrency(2))`.
    #[must_use]
    pub fn configure(mut self, configure: impl FnOnce(FileDrop) -> FileDrop) -> Self {
        self.drop = configure(self.drop);
        self
    }

    /// Thumbnails in a grid instead of the default table.
    #[must_use]
    pub fn grid(self) -> Self {
        self.configure(FileDrop::grid)
    }

    #[must_use]
    pub fn card(self) -> Self {
        self.configure(FileDrop::card)
    }

    /// MIME types (`image/*`) or extensions (`.pdf`) the zone accepts.
    #[must_use]
    pub fn accept<S: AsRef<str>>(self, patterns: impl IntoIterator<Item = S>) -> Self {
        self.configure(|drop| drop.accept(patterns))
    }

    /// `"20MB"`, `"512KB"` or a byte count, per file.
    #[must_use]
    pub fn max_size(self, size: &str) -> Self {
        self.configure(|drop| drop.max_size(size))
    }

    #[must_use]
    pub fn locale(self, locale: impl Into<String>) -> Self {
        self.configure(|drop| drop.locale(locale))
    }

    /// # Panics
    ///
    /// Panics when `id` is not a valid HTML id.
    #[must_use]
    pub fn id(self, id: impl Into<String>) -> Self {
        self.configure(|drop| drop.id(id))
    }
}

impl Component for FileLibrary {
    fn write_html(&self, html: &mut String) {
        // FileDrop counts the files already shown against its limit, so leave room to upload.
        let max = self.max_files.max(self.count + 1);
        self.drop.clone().multiple(max).unguarded().write_html(html);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for FileLibrary {
    const NAME: &'static str = "FileLibrary";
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
        crate::Slotted::slot_attributes(&self.drop)
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        crate::Slotted::slot_attributes_mut(&mut self.drop)
    }
}

impl FileLibrary {
    /// Appends classes (usually Tailwind utilities) to one inner layer; `Self::SLOTS` lists them.
    ///
    /// # Panics
    ///
    /// Panics when `slot` isn't one of this component's slots.
    #[must_use]
    pub fn slot_class(self, slot: &str, classes: &str) -> Self {
        crate::Slotted::slot_class(self, slot, classes)
    }
}
