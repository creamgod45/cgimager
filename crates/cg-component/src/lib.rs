//! CG components for Laravel for Rust.
//!
//! Each component is a builder that renders its own HTML, matching the markup of the PHP
//! `cg-component` package (`app/Component/<Name>/<Name>View.blade.php`), so the same
//! `components.css` and JavaScript work on both stacks. Use them from Rust:
//!
//! ```
//! use cg_component::{Badge, Color, Component};
//!
//! let badge = Badge::new("Draft").color(Color::Warning).render();
//! assert!(badge.as_str().contains(r#"<span class="cg-badge__label">Draft</span>"#));
//! ```
//!
//! or from templates, after [`register`]ing the template functions (or registering
//! [`CgServiceProvider`]):
//!
//! ```jinja
//! {{ cg_badge("Draft", color="warning") }}
//! {{ cg_button("Save", icon="check", type="submit") }}
//! ```

mod accordion;
mod alert;
mod attributes;
mod avatar;
mod badge;
mod breadcrumbs;
mod button;
mod button_group;
mod callout;
mod card;
mod carousel;
pub mod catalog;
mod chart;
mod checkbox;
mod color_picker;
mod combobox;
pub mod console;
mod date_input;
mod date_picker;
mod drawer;
mod dropdown_menu;
mod field;
mod field_set;
mod file;
pub mod file_drop;
mod file_upload;
mod footer;
mod form_state;
mod header;
mod heading;
mod hero;
mod html;
mod icon;
mod image;
mod item_list;
pub mod jinja;
mod label;
mod link;
mod modal;
mod navigation;
mod options;
mod pagination;
mod popover;
mod progress_bar;
mod progress_indicator;
mod provider;
mod quote;
mod radio_button;
mod rating;
mod rich_text_editor;
pub mod runtime;
mod search_input;
mod segmented_control;
mod select;
mod separator;
mod skeleton;
mod skip_link;
mod slider;
mod slots;
mod sound;
mod spinner;
mod stack;
mod stepper;
mod structure;
mod table;
mod tabs;
mod text_area;
mod text_input;
mod toast;
mod toggle;
mod tooltip;
mod tree_view;
mod video;
mod visually_hidden;
// make:component:mod

use laravel::view::Html;

pub use accordion::{Accordion, AccordionItem};
pub use alert::{Alert, FeedbackType};
pub use attributes::{AttributeValue, Attributes};
pub use avatar::Avatar;
pub use badge::Badge;
pub use breadcrumbs::{BreadcrumbItem, Breadcrumbs};
pub use button::{Button, ButtonValue, LinkerCall};
pub use button_group::ButtonGroup;
pub use callout::Callout;
pub use card::Card;
pub use carousel::{Carousel, CarouselSlide};
pub use cg_component_macros::{computable, linker_component};
pub use chart::{Chart, ChartSeries};
pub use checkbox::Checkbox;
pub use color_picker::ColorPicker;
pub use combobox::{Combobox, ComboboxOption};
pub use date_input::DateInput;
pub use date_picker::DatePicker;
pub use drawer::Drawer;
pub use dropdown_menu::DropdownMenu;
pub use field::FieldBase;
pub use field_set::FieldSet;
pub use file::File;
pub use file_drop::{FileDrop, FileLibrary};
pub use file_upload::FileUpload;
pub use footer::Footer;
pub use form_state::share_form_state;
pub use header::Header;
pub use heading::Heading;
pub use hero::Hero;
pub use html::{Content, escape};
pub use icon::{Icon, IconDefinition, IconInput};
pub use image::Image;
pub use item_list::{ItemList, ListItem};
pub use jinja::register;
pub use label::Label;
pub use link::{Download, Link};
pub use modal::Modal;
pub use navigation::{Navigation, NavigationItem};
pub use options::{ButtonType, Color, IconPosition, IconSize, Size, Variant};
pub use pagination::Pagination;
pub use popover::Popover;
pub use progress_bar::ProgressBar;
pub use progress_indicator::ProgressIndicator;
pub use provider::CgServiceProvider;
pub use quote::Quote;
pub use radio_button::RadioButton;
pub use rating::Rating;
pub use rich_text_editor::RichTextEditor;
pub use search_input::SearchInput;
pub use segmented_control::{SegmentedControl, SegmentedOption};
pub use select::{Select, SelectOption};
pub use separator::Separator;
pub use skeleton::Skeleton;
pub use skip_link::SkipLink;
pub use slider::Slider;
pub use slots::{Slot, Slotted};
pub use sound::{MediaSource, MediaTrack, Sound};
pub use spinner::Spinner;
pub use stack::Stack;
pub use stepper::{Step, StepStatus, Stepper};
pub use structure::{Cluster, Page, Schema};
pub use table::{Table, TableColumn, TableRow};
pub use tabs::{Tab, Tabs};
pub use text_area::TextArea;
pub use text_input::TextInput;
pub use toast::Toast;
pub use toggle::Toggle;
pub use tooltip::Tooltip;
pub use tree_view::{TreeNode, TreeView};
pub use video::Video;
pub use visually_hidden::VisuallyHidden;
// make:component:use

/// A component that writes its own markup.
pub trait Component {
    /// Appends the component's HTML to `html`.
    fn write_html(&self, html: &mut String);

    /// The component's HTML, ready for a response, `View::with_html`, or another component.
    fn render(&self) -> Html {
        let mut html = String::new();
        self.write_html(&mut html);
        Html::raw(html)
    }

    /// Why the slot classes given to this component can't apply (an unknown slot name), if so.
    /// Template functions turn it into an error; see [`Slotted`].
    fn slot_error(&self) -> Option<String> {
        None
    }
}

/// A form field label: text, [`Html`], [`Content`], or an `Option<Content>` (`None` for no label).
pub trait IntoLabel {
    fn into_label(self) -> Option<Content>;
}

impl IntoLabel for Option<Content> {
    fn into_label(self) -> Option<Content> {
        self
    }
}

macro_rules! label_from {
    ($($ty:ty),*) => {$(
        impl IntoLabel for $ty {
            fn into_label(self) -> Option<Content> {
                Some(self.into())
            }
        }
    )*};
}

label_from!(&str, String, Html, Content);

// Containers take components by value; references, boxes, `Html`, `Option`s and collections are
// components too, so `.push((badge, button))` or `.push(vec![...])` adds several at once.

impl<T: Component + ?Sized> Component for &T {
    fn write_html(&self, html: &mut String) {
        (**self).write_html(html);
    }
}

impl<T: Component + ?Sized> Component for Box<T> {
    fn write_html(&self, html: &mut String) {
        (**self).write_html(html);
    }
}

impl Component for Html {
    fn write_html(&self, html: &mut String) {
        html.push_str(self.as_str());
    }
}

impl<T: Component> Component for Option<T> {
    fn write_html(&self, html: &mut String) {
        if let Some(component) = self {
            component.write_html(html);
        }
    }
}

impl<T: Component> Component for Vec<T> {
    fn write_html(&self, html: &mut String) {
        self.iter().for_each(|component| component.write_html(html));
    }
}

impl<T: Component, const N: usize> Component for [T; N] {
    fn write_html(&self, html: &mut String) {
        self.iter().for_each(|component| component.write_html(html));
    }
}

macro_rules! tuple_components {
    ($($name:ident),+) => {
        impl<$($name: Component),+> Component for ($($name,)+) {
            #[allow(non_snake_case)]
            fn write_html(&self, html: &mut String) {
                let ($($name,)+) = self;
                $($name.write_html(html);)+
            }
        }
    };
}

tuple_components!(A);
tuple_components!(A, B);
tuple_components!(A, B, C);
tuple_components!(A, B, C, D);
tuple_components!(A, B, C, D, E);
tuple_components!(A, B, C, D, E, F);
tuple_components!(A, B, C, D, E, F, G);
tuple_components!(A, B, C, D, E, F, G, H);
tuple_components!(A, B, C, D, E, F, G, H, I);
tuple_components!(A, B, C, D, E, F, G, H, I, J);
tuple_components!(A, B, C, D, E, F, G, H, I, J, K);
tuple_components!(A, B, C, D, E, F, G, H, I, J, K, L);
