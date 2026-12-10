# Components overview

cg-component started as a PHP (Laravel + Blade) component framework: server-rendered HTML, state in the GET query string, usable without JavaScript. Laravel for Rust templates are MiniJinja and can't run Blade, so here the components are **Rust structs that write their own HTML**. The output has the same structure as the PHP version, so `resources/css/cg-component.css` and the JS are shared unchanged.

## All components

Each component has a page with Rust usage, template usage, real output and its methods. The Rust examples live in `crates/cg-component/tests/wiki_examples.rs`, where tests compile and run them.

### Primitives

| Component | Template function | Description |
|---|---|---|
| [Badge](./badge) | `cg_badge` | A status or category label. |
| [Heading](./heading) | `cg_heading` | A heading with an optional description. |
| [Icon](./icon) | `cg_icon` | An SVG icon. |
| [Image](./image) | `cg_image` | A responsive image, lazy loaded by default. |
| [Label](./label) | `cg_label` | A form field label. |
| [Separator](./separator) | `cg_separator` | A horizontal or vertical divider, optionally labelled. |
| [Stack](./stack) | `cg_stack` | A flex container that lays out its children. |

### Actions

| Component | Template function | Description |
|---|---|---|
| [Button](./button) | `cg_button` | An interactive button. |
| [ButtonGroup](./button-group) | `cg_button_group` | Groups related buttons. |
| [DropdownMenu](./dropdown-menu) | `cg_dropdown_menu` | A dropdown built on native `<details>`; it opens without JavaScript. |
| [Link](./link) | `cg_link` | A hyperlink styled like a button. |

### Form Fields

| Component | Template function | Description |
|---|---|---|
| [Checkbox](./checkbox) | `cg_checkbox` | A checkbox. |
| [ColorPicker](./color-picker) | `cg_color_picker` | A color picker with optional presets. |
| [Combobox](./combobox) | `cg_combobox` | A searchable dropdown. |
| [DateInput](./date-input) | `cg_date_input` | A native date and time input. |
| [DatePicker](./date-picker) | `cg_date_picker` | A date picker with a calendar popup. |
| [FileDrop](./file-drop) | `cg_file_drop` | A drag-and-drop upload area that sends files in resumable chunks. Files upload as soon as they are picked, and each finished file's id goes into a hidden field submitted with the form. |
| [FileUpload](./file-upload) | `cg_file_upload` | A file upload field with type, count and size limits. |
| [RadioButton](./radio-button) | `cg_radio_button` | A radio button. Buttons sharing a `name` are exclusive. |
| [Rating](./rating) | `cg_rating` | A star rating. |
| [RichTextEditor](./rich-text-editor) | `cg_rich_text_editor` | A rich text editor. |
| [SearchInput](./search-input) | `cg_search_input` | A search box that can be cleared and can carry a submit button. |
| [SegmentedControl](./segmented-control) | `cg_segmented_control` | A segmented single-choice control. |
| [Select](./select) | `cg_select` | A native select, with multiple selection. |
| [Slider](./slider) | `cg_slider` | A numeric range slider. |
| [TextArea](./text-area) | `cg_text_area` | A multi-line text input. |
| [TextInput](./text-input) | `cg_text_input` | A single-line input; `input_type` picks text, email, number and so on. |
| [Toggle](./toggle) | `cg_toggle` | A toggle switch. |

### Data

| Component | Template function | Description |
|---|---|---|
| [Accordion](./accordion) | `cg_accordion` | Collapsible panels built on native `<details>`. |
| [Chart](./chart) | `cg_chart` | A chart (amCharts / Chart.js) with its data embedded in the HTML. |
| [ItemList](./item-list) | `cg_item_list` | A structured list with descriptions, links and icons. |
| [Table](./table) | `cg_table` | A data table with sort links, pagination and an empty state. |
| [Tabs](./tabs) | `cg_tabs` | Tabbed content. |
| [TreeView](./tree-view) | `cg_tree_view` | A hierarchical tree. |

### Feedback

| Component | Template function | Description |
|---|---|---|
| [Alert](./alert) | `cg_alert` | An inline alert or status message. |
| [Callout](./callout) | `cg_callout` | A supplementary note set beside the content. |
| [Toast](./toast) | `cg_toast` | A floating notification with a configurable timeout. |

### Navigation

| Component | Template function | Description |
|---|---|---|
| [Breadcrumbs](./breadcrumbs) | `cg_breadcrumbs` | A breadcrumb trail. |
| [Navigation](./navigation) | `cg_navigation` | A main navigation menu that can nest. |
| [Pagination](./pagination) | `cg_pagination` | Page links kept in the query string; works without JavaScript. |

### Status

| Component | Template function | Description |
|---|---|---|
| [ProgressBar](./progress-bar) | `cg_progress_bar` | A linear progress bar. |
| [ProgressIndicator](./progress-indicator) | `cg_progress_indicator` | A circular progress indicator. |
| [Skeleton](./skeleton) | `cg_skeleton` | A loading skeleton placeholder. |
| [Spinner](./spinner) | `cg_spinner` | A spinning loading indicator. |
| [Stepper](./stepper) | `cg_stepper` | A progress tracker for multi-step flows. |

### Content

| Component | Template function | Description |
|---|---|---|
| [Avatar](./avatar) | `cg_avatar` | A user avatar with an optional status dot. |
| [Card](./card) | `cg_card` | A card container with title, description, image and actions. |
| [Carousel](./carousel) | `cg_carousel` | A carousel of slides. |
| [File](./file) | `cg_file` | A file download card. |
| [Quote](./quote) | `cg_quote` | A quotation with its source. |
| [Sound](./sound) | `cg_sound` | An audio player with an optional transcript. |
| [Video](./video) | `cg_video` | A video player with optional caption tracks. |

### Overlays

| Component | Template function | Description |
|---|---|---|
| [Drawer](./drawer) | `cg_drawer` | A drawer that slides in from the side. |
| [Modal](./modal) | `cg_modal` | A dialog window. |
| [Popover](./popover) | `cg_popover` | Floating content positioned next to its trigger. |
| [Tooltip](./tooltip) | `cg_tooltip` | A hint shown on hover or focus. |

### Structure

| Component | Template function | Description |
|---|---|---|
| [Cluster](./cluster) | `cg_cluster` | Pages sharing one navigation and rendering the active page. |
| [FieldSet](./field-set) | `cg_field_set` | Wraps related fields in a group with a legend. |
| [Footer](./footer) | `cg_footer` | A page footer. |
| [Header](./header) | `cg_header` | A page header with brand and navigation. |
| [Hero](./hero) | `cg_hero` | A landing-page hero. |
| [Page](./page) | `cg_page` | A titled page made of schemas; `schemas([...])` adds several at once. |
| [Schema](./schema) | `cg_schema` | Groups components as `entries`, `actions` or a `form` (with CSRF and method spoofing). `push` takes several at once: a tuple for mixed types, an array or `Vec` for one type. |

### Accessibility

| Component | Template function | Description |
|---|---|---|
| [SkipLink](./skip-link) | `cg_skip_link` | A link that lets keyboard users jump to the main content. |
| [VisuallyHidden](./visually-hidden) | `cg_visually_hidden` | Text that only screen readers read. |

## Two ways to use them

### Build in Rust

```rust
use cg_component::{Badge, Button, ButtonType, Color, Component};
use laravel::prelude::*;
use laravel::view::View;

pub async fn show() -> View {
    let status = Badge::new("Paid").color(Color::Success).icon("check").render();
    let save = Button::new("Save").icon("check").button_type(ButtonType::Submit).render();

    view("orders.show", ()).with_html("status", status).with_html("save", save)
}
```

- `render()` returns Laravel's `Html`. Pass it to a template with `View::with_html` so it isn't escaped; you can also return it directly as a response, or put it inside other HTML (`html.as_str()`).
- Colors, sizes and variants are enums, so typos are caught at compile time.
- Where the PHP version throws (an icon-only button without an icon, an icon name that doesn't exist), Rust **panics**. `Button::validate()` checks first.

### Call from templates

```jinja
{{ cg_badge("Draft", color="warning", icon="warning") }}
{{ cg_button("Next", variant="outline", icon="chevron-right", icon_position="after") }}
{{ cg_button("Close", variant="ghost", color="neutral", size="sm", icon="x", icon_only=true) }}
{{ cg_icon("info", size="lg", label="Help") }}
```

Text is always escaped; only values marked safe (`|safe`, `caller()`) are treated as HTML. Unknown parameters and invalid option values return a template error instead of being silently ignored. All parameters are in [Template functions and attributes](./templates).

## Shared options

| Type | Values | Used by |
|---|---|---|
| `Color` | `Neutral` `Primary` `Success` `Warning` `Danger` `Info` | Badge (default `Neutral`), Button (default `Primary`) |
| `Size` | `Sm` `Md` `Lg` | Badge, Button (default `Md`) |
| `Variant` | `Solid` `Outline` `Ghost` | Button (default `Solid`) |
| `IconSize` | `Xs` `Sm` `Md` `Lg` `Xl` | Icon (default `Md`; `Sm` as a Badge / Button icon) |
| `IconPosition` | `Before` `After` | Button |
| `ButtonType` | `Button` `Submit` `Reset` | Button (default `Button`) |

Every enum has `as_str()`, `ALL`, `Display` and `FromStr` (templates use lowercase strings, such as `"warning"`). When `FromStr` fails, the message lists the valid values.

## The shared attribute API

Every component has:

```rust
Badge::new("x")
    .class("ml-2 shrink-0")                       // append classes
    .attribute("data-state-text", "matchCount")   // a single attribute
    .attributes(runtime::render_object(...));     // merge a set of Attributes
```

The rules are those of PHP's `HasAttributes`: the component's own classes first, then yours; other attributes in the order they were set; a later attribute with the same name replaces the earlier one; `true` outputs `name=""` and `false` outputs nothing. Attribute names must match `^[A-Za-z_:][A-Za-z0-9:._-]*$`; an invalid one panics. See [Template functions and attributes](./templates#attributes).

## Works without JavaScript

Components output plain HTML: Badge and Icon have no behavior; Button is a real `<button>`, and `type="submit"` submits the form normally without JS. Interaction (render fragments, Linker) is progressive enhancement on top. Page state goes in the GET query string, for example a filter form with `method="GET"`, so reloads and shared URLs keep it.
