use std::str::FromStr;

use laravel::view::minijinja::value::{Kwargs, ValueKind};
use laravel::view::minijinja::{Environment, Error, ErrorKind, State, Value};
use laravel::view::{Html, ViewConfig};

use crate::attributes::{AttributeValue, Attributes, validate_name};
use crate::{
    Accordion, AccordionItem, Alert, Avatar, Badge, BreadcrumbItem, Breadcrumbs, Button, ButtonGroup, ButtonValue,
    Callout, Card, Carousel, CarouselSlide, Chart, ChartSeries, Checkbox, Cluster, ColorPicker, Combobox,
    ComboboxOption, Component, Content, DateInput, DatePicker, Drawer, DropdownMenu, FeedbackType, FieldSet, File,
    FileUpload, Footer, Header, Heading, Hero, Icon, IconDefinition, Image, ItemList, Label, Link, ListItem, Modal,
    Navigation, NavigationItem, Page, Pagination, Popover, ProgressBar, ProgressIndicator, Quote, RadioButton, Rating,
    RichTextEditor, Schema, SearchInput, SegmentedControl, SegmentedOption, Select, SelectOption, Separator, Skeleton,
    SkipLink, Slider, Sound, Spinner, Stack, Step, StepStatus, Stepper, Tab, Table, TableColumn, TableRow, Tabs,
    TextArea, TextInput, Toast, Toggle, Tooltip, TreeNode, TreeView, Video, VisuallyHidden,
};

/// Registers all 65 CG component template functions plus `cg_head` and `cg_html_attrs`.
///
/// Call it from `with_views` in `src/app.rs` (or a package's service provider):
///
/// ```ignore
/// .with_views(|views, _| {
///     cg_component::register(views);
/// })
/// ```
pub fn register(views: &mut ViewConfig) {
    views.minijinja(add_functions);
}

/// Adds the component functions to a bare MiniJinja environment.
pub fn add_functions(environment: &mut Environment<'static>) {
    // Runtime helpers
    environment.add_function("cg_head", head);
    environment.add_function("cg_html_attrs", html_attrs);
    environment.add_function("cg_slot", slot);
    environment.add_function("cg_render_object", render_object);
    environment.add_function("cg_linker_bind", linker_bind);

    // Primitive
    environment.add_function("cg_badge", badge);
    environment.add_function("cg_heading", heading);
    environment.add_function("cg_icon", icon);
    environment.add_function("cg_image", image);
    environment.add_function("cg_label", label);
    environment.add_function("cg_separator", separator);
    environment.add_function("cg_stack", stack);

    // Action
    environment.add_function("cg_button", button);
    environment.add_function("cg_button_group", button_group);
    environment.add_function("cg_dropdown_menu", dropdown_menu);
    environment.add_function("cg_link", link);

    // Field
    environment.add_function("cg_checkbox", checkbox);
    environment.add_function("cg_color_picker", color_picker);
    environment.add_function("cg_combobox", combobox);
    environment.add_function("cg_date_input", date_input);
    environment.add_function("cg_date_picker", date_picker);
    environment.add_function("cg_file_upload", file_upload);
    environment.add_function("cg_file_drop", file_drop);
    environment.add_function("cg_radio_button", radio_button);
    environment.add_function("cg_rating", rating);
    environment.add_function("cg_rich_text_editor", rich_text_editor);
    environment.add_function("cg_search_input", search_input);
    environment.add_function("cg_segmented_control", segmented_control);
    environment.add_function("cg_select", select);
    environment.add_function("cg_slider", slider);
    environment.add_function("cg_text_area", text_area);
    environment.add_function("cg_text_input", text_input);
    environment.add_function("cg_toggle", toggle);

    // Data
    environment.add_function("cg_accordion", accordion);
    environment.add_function("cg_chart", chart);
    environment.add_function("cg_item_list", item_list);
    environment.add_function("cg_table", table);
    environment.add_function("cg_tabs", tabs);
    environment.add_function("cg_tree_view", tree_view);

    // Feedback
    environment.add_function("cg_alert", alert);
    environment.add_function("cg_callout", callout);
    environment.add_function("cg_toast", toast);

    // Navigation
    environment.add_function("cg_breadcrumbs", breadcrumbs);
    environment.add_function("cg_navigation", navigation);
    environment.add_function("cg_pagination", pagination);

    // Status
    environment.add_function("cg_progress_bar", progress_bar);
    environment.add_function("cg_progress_indicator", progress_indicator);
    environment.add_function("cg_skeleton", skeleton);
    environment.add_function("cg_spinner", spinner);
    environment.add_function("cg_stepper", stepper);

    // Content
    environment.add_function("cg_avatar", avatar);
    environment.add_function("cg_card", card);
    environment.add_function("cg_carousel", carousel);
    environment.add_function("cg_file", file);
    environment.add_function("cg_quote", quote);
    environment.add_function("cg_sound", sound);
    environment.add_function("cg_video", video);

    // Overlay
    environment.add_function("cg_drawer", drawer);
    environment.add_function("cg_modal", modal);
    environment.add_function("cg_popover", popover);
    environment.add_function("cg_tooltip", tooltip);

    // Structure
    environment.add_function("cg_cluster", cluster);
    environment.add_function("cg_field_set", field_set);
    environment.add_function("cg_footer", footer);
    environment.add_function("cg_header", header);
    environment.add_function("cg_hero", hero);
    environment.add_function("cg_page", page);
    environment.add_function("cg_schema", schema);

    // Accessibility
    environment.add_function("cg_skip_link", skip_link);
    environment.add_function("cg_visually_hidden", visually_hidden);
}

/// `cg_head()`: the CSRF, render-token and endpoint meta tags that
/// [`share_head`](crate::runtime::share_head) prepared for this request. Empty without it.
fn head(state: &State) -> Value {
    shared_markup(state, crate::runtime::HEAD_VARIABLE)
}

/// `<html{{ cg_html_attrs() }}>`: ` data-cg-endpoints="m-…"`.
fn html_attrs(state: &State) -> Value {
    shared_markup(state, crate::runtime::HTML_ATTRIBUTE_VARIABLE)
}

/// `cg_render_object(name, allow=["render", "state:read", "state:write"])`, PHP `@renderObject(name, [...])`.
///
/// `allow` may also be given positionally, as in PHP.
#[expect(
    clippy::needless_pass_by_value,
    reason = "MiniJinja passes keyword arguments by value"
)]
fn render_object(name: &str, allow: Option<Value>, kwargs: Kwargs) -> Result<Value, Error> {
    let keyword = kwargs.get::<Option<Value>>("allow")?;
    finish(&kwargs)?;
    let invalid = |message: String| Error::new(ErrorKind::InvalidOperation, message);
    if allow.is_some() && keyword.is_some() {
        return Err(invalid("cg_render_object 的 allow 只能給一次".to_owned()));
    }
    if name.trim().is_empty() {
        return Err(invalid("cg_render_object 需要名稱".to_owned()));
    }
    let mut permissions = Vec::new();
    if let Some(list) = allow.or(keyword).filter(|v| !v.is_none() && !v.is_undefined()) {
        let items = list
            .try_iter()
            .map_err(|_| invalid("cg_render_object 的 allow 要是清單".to_owned()))?;
        for item in items {
            let text = item
                .as_str()
                .ok_or_else(|| invalid(format!("cg_render_object 的 allow 只收字串 [{item}]")))?;
            permissions.push(text.parse::<crate::runtime::Allow>().map_err(invalid)?);
        }
    }
    Ok(Value::from_safe_string(
        crate::runtime::render_object(name, &permissions).render(&[]),
    ))
}

/// `cg_linker_bind([...])`, PHP `@linkerBind([...])`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "MiniJinja passes template arguments by value"
)]
fn linker_bind(bindings: Value) -> Result<Value, Error> {
    let encoded = encode_linker_bind(&to_json(&bindings)?)?;
    let mut attrs = Attributes::default();
    attrs.set("data-linker-bind", encoded);
    Ok(Value::from_safe_string(attrs.render(&[])))
}

fn shared_markup(state: &State, name: &str) -> Value {
    let markup = state
        .lookup(name)
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default();
    Value::from_safe_string(markup)
}

// ============================================================================
// Primitive
// ============================================================================

/// `cg_badge(label, color=, size=, icon=, rounded=, attrs={})`
fn badge(label: Value, kwargs: Kwargs) -> Result<Value, Error> {
    let mut badge = Badge::new(content(&label));

    if let Some(color) = kwargs.get::<Option<&str>>("color")? {
        badge = badge.color(parse(color)?);
    }
    if let Some(size) = kwargs.get::<Option<&str>>("size")? {
        badge = badge.size(parse(size)?);
    }
    if let Some(name) = kwargs.get::<Option<&str>>("icon")? {
        badge = badge.icon(small_icon(name)?);
    }
    if let Some(rounded) = kwargs.get::<Option<bool>>("rounded")? {
        badge = badge.rounded(rounded);
    }
    let attributes = attributes(&kwargs)?;
    finish(&kwargs)?;

    safe(badge.attributes(attributes))
}

/// `cg_heading(text, level=, size=, description=, attrs={})`
fn heading(text: Value, kwargs: Kwargs) -> Result<Value, Error> {
    let mut heading = Heading::new(content(&text));
    if let Some(level) = kwargs.get::<Option<u8>>("level")? {
        heading = heading.level(level);
    }
    if let Some(size) = kwargs.get::<Option<&str>>("size")? {
        heading = heading.size(size);
    }
    if let Some(description) = kwargs.get::<Option<&str>>("description")? {
        heading = heading.description(description);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(heading.attributes(attrs))
}

/// `cg_icon(name, size=, label=, attrs={})`
fn icon(name: &str, kwargs: Kwargs) -> Result<Value, Error> {
    IconDefinition::find(name).map_err(invalid)?;
    let mut icon = Icon::new(name);

    if let Some(size) = kwargs.get::<Option<&str>>("size")? {
        icon = icon.size(parse(size)?);
    }
    if let Some(label) = kwargs.get::<Option<&str>>("label")? {
        icon = icon.label(label);
    }
    let attributes = attributes(&kwargs)?;
    finish(&kwargs)?;

    safe(icon.attributes(attributes))
}

/// `cg_image(src, alt="", width=, height=, fit=, eager=, attrs={})`
fn image(src: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let alt = kwargs.get::<Option<&str>>("alt")?.unwrap_or("");
    let mut img = Image::new(src, alt);
    let width = kwargs.get::<Option<u32>>("width")?;
    let height = kwargs.get::<Option<u32>>("height")?;
    if width.is_some() || height.is_some() {
        img = img.dimensions(width, height);
    }
    if let Some(fit) = kwargs.get::<Option<&str>>("fit")? {
        img = img.fit(fit);
    }
    if let Some(eager) = kwargs.get::<Option<bool>>("eager")? {
        img = img.eager(eager);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(img.attributes(attrs))
}

/// `cg_label(text, for=, required=, visually_hidden=, attrs={})`
fn label(text: Value, kwargs: Kwargs) -> Result<Value, Error> {
    let mut lbl = Label::new(content(&text));
    if let Some(for_id) = kwargs.get::<Option<&str>>("for")? {
        lbl = lbl.for_id(for_id);
    }
    if let Some(required) = kwargs.get::<Option<bool>>("required")? {
        lbl = lbl.required(required);
    }
    if let Some(hidden) = kwargs.get::<Option<bool>>("visually_hidden")? {
        lbl = lbl.visually_hidden(hidden);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(lbl.attributes(attrs))
}

/// `cg_separator(label=, orientation=, attrs={})`
fn separator(kwargs: Kwargs) -> Result<Value, Error> {
    let mut sep = match kwargs.get::<Option<&str>>("label")? {
        Some(text) => Separator::labeled(text),
        None => Separator::new(),
    };
    if let Some(orientation) = kwargs.get::<Option<&str>>("orientation")? {
        sep = sep.orientation(orientation);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(sep.attributes(attrs))
}

/// `cg_stack(items=[], direction=, gap=, align=, justify=, wrap=, attrs={})`
fn stack(state: &State, kwargs: Kwargs) -> Result<Value, Error> {
    let mut stack = Stack::new();
    let items = kwargs.get::<Option<Value>>("items")?;
    let block = call_block(state, &kwargs, "cg_stack", ("items=", items.is_some()), &[])?;
    if let Some(items) = items {
        for html in html_seq(&items)? {
            stack = stack.push_html(html);
        }
    }
    if let Some(html) = block.and_then(|block| block.body) {
        stack = stack.push_html(html);
    }
    if let Some(direction) = kwargs.get::<Option<&str>>("direction")? {
        stack = stack.direction(direction);
    }
    if let Some(gap) = kwargs.get::<Option<&str>>("gap")? {
        stack = stack.gap(gap);
    }
    if let Some(align) = kwargs.get::<Option<&str>>("align")? {
        stack = stack.align(align);
    }
    if let Some(justify) = kwargs.get::<Option<&str>>("justify")? {
        stack = stack.justify(justify);
    }
    if let Some(wrap) = kwargs.get::<Option<bool>>("wrap")? {
        stack = stack.wrap(wrap);
    }
    let attrs = attributes(&kwargs)?;
    kwargs.assert_all_used()?;
    safe(stack.attributes(attrs))
}

/// `cg_schema(kind="entries", items=[], method=, action=, csrf=, multipart=, novalidate=, attrs={})`
fn schema(state: &State, kwargs: Kwargs) -> Result<Value, Error> {
    let mut schema = match kwargs.get::<Option<&str>>("kind")?.unwrap_or("entries") {
        "entries" => Schema::entries(),
        "actions" => Schema::actions(),
        "form" => Schema::form(),
        other => {
            return Err(Error::new(
                ErrorKind::InvalidOperation,
                format!("cg_schema 不支援 kind [{other}]。"),
            ));
        }
    };
    let items = kwargs.get::<Option<Value>>("items")?;
    let block = call_block(state, &kwargs, "cg_schema", ("items=", items.is_some()), &[])?;
    if let Some(items) = items {
        for html in html_seq(&items)? {
            schema = schema.push_html(html);
        }
    }
    if let Some(html) = block.and_then(|block| block.body) {
        schema = schema.push_html(html);
    }
    if let Some(method) = kwargs.get::<Option<&str>>("method")? {
        schema = schema.method(method);
    }
    if let Some(action) = kwargs.get::<Option<&str>>("action")? {
        schema = schema.action(action);
    }
    if let Some(token) = kwargs.get::<Option<&str>>("csrf")? {
        schema = schema.csrf(Some(token));
    }
    if let Some(multipart) = kwargs.get::<Option<bool>>("multipart")? {
        schema = schema.multipart(multipart);
    }
    if let Some(novalidate) = kwargs.get::<Option<bool>>("novalidate")? {
        schema = schema.novalidate(novalidate);
    }
    let attrs = attributes(&kwargs)?;
    kwargs.assert_all_used()?;
    safe(schema.attributes(attrs))
}

/// `cg_page(title=, schemas=[], slug=, url=, attrs={})`
fn page(kwargs: Kwargs) -> Result<Value, Error> {
    let mut page = page_from(&kwargs)?;
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    page = page.attributes(attrs);
    safe(&page)
}

fn page_from(kwargs: &Kwargs) -> Result<Page, Error> {
    let mut page = Page::new(kwargs.get::<&str>("title")?);
    if let Some(schemas) = kwargs.get::<Option<Value>>("schemas")? {
        for html in html_seq(&schemas)? {
            page = page.schema_html(html);
        }
    }
    if let Some(slug) = kwargs.get::<Option<&str>>("slug")? {
        page = page.slug(slug);
    }
    if let Some(url) = kwargs.get::<Option<&str>>("url")? {
        page = page.url(url);
    }
    Ok(page)
}

/// `cg_cluster(label=, pages=[{title, slug, url, schemas}], active=, slug=, attrs={})`
fn cluster(kwargs: Kwargs) -> Result<Value, Error> {
    let mut cluster = Cluster::new(kwargs.get::<&str>("label")?);
    if let Some(pages) = kwargs.get::<Option<Value>>("pages")? {
        for item in seq_items(&pages)? {
            let mut page = Page::new(map_str(&item, "title")?.unwrap_or_default());
            if let Some(schemas) = map_value(&item, "schemas")? {
                for html in html_seq(&schemas)? {
                    page = page.schema_html(html);
                }
            }
            if let Some(slug) = map_str(&item, "slug")? {
                page = page.slug(slug);
            }
            if let Some(url) = map_str(&item, "url")? {
                page = page.url(url);
            }
            cluster = cluster.page(page);
        }
    }
    if let Some(slug) = kwargs.get::<Option<&str>>("slug")? {
        cluster = cluster.slug(slug);
    }
    if let Some(active) = kwargs.get::<Option<&str>>("active")? {
        if cluster.find_page(active).is_none() {
            return Err(Error::new(
                ErrorKind::InvalidOperation,
                format!("cg_cluster 找不到 Page [{active}]。"),
            ));
        }
        cluster = cluster.active_page(active);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(cluster.attributes(attrs))
}

// ============================================================================
// Action
// ============================================================================

/// `cg_button(label, color=, size=, variant=, icon=, icon_position=, icon_only=, disabled=,
/// type=, name=, value=, opens=, closes=, toggles=, state_set={key: value}, linker_call=, attrs={})`.
/// `icon_only` is `true` or the accessible label; `linker_call` is a method name or
/// `{call, args, extra, confirm, on, debounce, prevent}`.
fn button(label: Value, kwargs: Kwargs) -> Result<Value, Error> {
    let mut button = Button::new(content(&label));

    if let Some(color) = kwargs.get::<Option<&str>>("color")? {
        button = button.color(parse(color)?);
    }
    if let Some(size) = kwargs.get::<Option<&str>>("size")? {
        button = button.size(parse(size)?);
    }
    if let Some(variant) = kwargs.get::<Option<&str>>("variant")? {
        button = button.variant(parse(variant)?);
    }
    if let Some(name) = kwargs.get::<Option<&str>>("icon")? {
        button = button.icon(small_icon(name)?);
    }
    if let Some(position) = kwargs.get::<Option<&str>>("icon_position")? {
        button = button.icon_position(parse(position)?);
    }
    if let Some(icon_only) = kwargs.get::<Option<Value>>("icon_only")? {
        match icon_only.as_str() {
            Some(label) => button = button.icon_only(Some(label)),
            None if icon_only.is_true() => button = button.icon_only(None),
            None => {}
        }
    }
    if let Some(disabled) = kwargs.get::<Option<bool>>("disabled")? {
        button = button.disabled(disabled);
    }
    if let Some(button_type) = kwargs.get::<Option<&str>>("type")? {
        button = button.button_type(parse(button_type)?);
    }
    if let Some(name) = kwargs.get::<Option<&str>>("name")? {
        button = button.name(name);
    }
    if let Some(value) = kwargs.get::<Option<Value>>("value")? {
        button = button.value(button_value(&value));
    }
    let interactions = interactions(&kwargs)?;
    let attributes = attributes(&kwargs)?;
    finish(&kwargs)?;

    let button = button.attributes(interactions).attributes(attributes);
    button.validate().map_err(invalid)?;

    safe(&button)
}

/// `cg_button_group(items=[], orientation=, attached=, label=, attrs={})`
fn button_group(kwargs: Kwargs) -> Result<Value, Error> {
    let mut group = ButtonGroup::new();
    if let Some(items) = kwargs.get::<Option<Value>>("items")? {
        for html in html_seq(&items)? {
            group = group.push_html(html);
        }
    }
    if let Some(orientation) = kwargs.get::<Option<&str>>("orientation")? {
        group = group.orientation(orientation);
    }
    if let Some(attached) = kwargs.get::<Option<bool>>("attached")? {
        group = group.attached(attached);
    }
    if let Some(label) = kwargs.get::<Option<&str>>("label")? {
        group = group.label(label);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(group.attributes(attrs))
}

/// `cg_dropdown_menu(label, items=[], color=, size=, variant=, icon=, icon_position=,
/// disabled=, placement=, width=, open=, attrs={})`
fn dropdown_menu(label: Value, kwargs: Kwargs) -> Result<Value, Error> {
    let mut menu = DropdownMenu::new(content(&label));
    if let Some(items) = kwargs.get::<Option<Value>>("items")? {
        for html in html_seq(&items)? {
            menu = menu.push_html(html);
        }
    }
    if let Some(color) = kwargs.get::<Option<&str>>("color")? {
        menu = menu.color(parse(color)?);
    }
    if let Some(size) = kwargs.get::<Option<&str>>("size")? {
        menu = menu.size(parse(size)?);
    }
    if let Some(variant) = kwargs.get::<Option<&str>>("variant")? {
        menu = menu.variant(parse(variant)?);
    }
    if let Some(icon_val) = kwargs.get::<Option<Value>>("icon")? {
        match icon_val.kind() {
            ValueKind::Bool if !icon_val.is_true() => menu = menu.without_icon(),
            ValueKind::String => {
                if let Some(name) = icon_val.as_str() {
                    menu = menu.icon(small_icon(name)?);
                }
            }
            _ => {}
        }
    }
    if let Some(position) = kwargs.get::<Option<&str>>("icon_position")? {
        menu = menu.icon_position(parse(position)?);
    }
    if let Some(disabled) = kwargs.get::<Option<bool>>("disabled")? {
        menu = menu.disabled(disabled);
    }
    if let Some(placement) = kwargs.get::<Option<&str>>("placement")? {
        menu = menu.placement(placement);
    }
    if let Some(width) = kwargs.get::<Option<&str>>("width")? {
        menu = menu.width(width);
    }
    if let Some(open) = kwargs.get::<Option<bool>>("open")? {
        menu = menu.open(open);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(menu.attributes(attrs))
}

/// `cg_link(label, url, color=, size=, variant=, icon=, icon_position=, icon_only=,
/// disabled=, target=, new_tab=, rel=, download=, opens=, closes=, toggles=, state_set=, linker_call=, attrs={})`,
/// with the same interaction keywords as `cg_button`.
fn link(label: Value, url: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut link = Link::new(content(&label), url);
    if let Some(color) = kwargs.get::<Option<&str>>("color")? {
        link = link.color(parse(color)?);
    }
    if let Some(size) = kwargs.get::<Option<&str>>("size")? {
        link = link.size(parse(size)?);
    }
    if let Some(variant) = kwargs.get::<Option<&str>>("variant")? {
        link = link.variant(parse(variant)?);
    }
    if let Some(name) = kwargs.get::<Option<&str>>("icon")? {
        link = link.icon(small_icon(name)?);
    }
    if let Some(position) = kwargs.get::<Option<&str>>("icon_position")? {
        link = link.icon_position(parse(position)?);
    }
    if let Some(icon_only) = kwargs.get::<Option<Value>>("icon_only")? {
        match icon_only.as_str() {
            Some(label) => link = link.icon_only(Some(label)),
            None if icon_only.is_true() => link = link.icon_only(None),
            None => {}
        }
    }
    if let Some(disabled) = kwargs.get::<Option<bool>>("disabled")? {
        link = link.disabled(disabled);
    }
    if let Some(target) = kwargs.get::<Option<&str>>("target")? {
        link = link.target(target);
    }
    if let Some(new_tab) = kwargs.get::<Option<bool>>("new_tab")? {
        link = link.new_tab(new_tab);
    }
    if let Some(rel) = kwargs.get::<Option<&str>>("rel")? {
        link = link.rel(rel);
    }
    if let Some(download) = kwargs.get::<Option<Value>>("download")? {
        match download.as_str() {
            Some(filename) => link = link.download(Some(filename)),
            None if download.is_true() => link = link.download(None),
            None => {}
        }
    }
    let interactions = interactions(&kwargs)?;
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(link.attributes(interactions).attributes(attrs))
}

// ============================================================================
// Field
// ============================================================================

macro_rules! apply_field_kwargs {
    ($field:ident, $kwargs:ident) => {{
        if let Some(id) = $kwargs.get::<Option<&str>>("id")? {
            $field = $field.id(id);
        }
        if let Some(help) = $kwargs.get::<Option<&str>>("help")? {
            $field = $field.helper_text(help);
        }
        if let Some(error) = $kwargs.get::<Option<&str>>("error")? {
            $field = $field.error(error);
        }
        if let Some(bag) = $kwargs.get::<Option<&str>>("error_bag")? {
            $field = $field.error_bag(bag);
        }
        if let Some(required) = $kwargs.get::<Option<bool>>("required")? {
            $field = $field.required(required);
        }
        if let Some(disabled) = $kwargs.get::<Option<bool>>("disabled")? {
            $field = $field.disabled(disabled);
        }
        if let Some(read_only) = $kwargs.get::<Option<bool>>("readonly")? {
            $field = $field.read_only(read_only);
        }
        if let Some(state) = $kwargs.get::<Option<&str>>("state")? {
            $field = $field.state(state);
        }
        if let Some(binding) = field_linker_bind(&$kwargs)? {
            $field = $field.attribute("data-linker-bind", binding);
        }
        let attrs = attributes(&$kwargs)?;
        $field = $field.attributes(attrs);
    }};
}

fn opt_label(kwargs: &Kwargs) -> Result<Option<Content>, Error> {
    Ok(kwargs
        .get::<Option<Value>>("label")?
        .filter(|v| !v.is_none() && !v.is_undefined())
        .map(|v| content(&v)))
}

/// `cg_checkbox(name, label=, value=, unchecked_value=, checked=, ...field kwargs)`
fn checkbox(name: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut field = Checkbox::new(name, opt_label(&kwargs)?);
    if let Some(value) = kwargs.get::<Option<&str>>("value")? {
        field = field.value(value);
    }
    if let Some(val) = kwargs.get::<Option<Value>>("unchecked_value")? {
        field = field.unchecked_value(match val.kind() {
            ValueKind::None | ValueKind::Undefined => None,
            ValueKind::Bool if !val.is_true() => None,
            _ => Some(val.to_string()),
        });
    }
    if let Some(checked) = kwargs.get::<Option<bool>>("checked")? {
        field = field.checked(checked);
    }
    apply_field_kwargs!(field, kwargs);
    finish(&kwargs)?;
    safe(&field)
}

/// `cg_color_picker(name, label=, value=, presets=, show_text=, uppercase=, ...field kwargs)`
fn color_picker(name: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut field = ColorPicker::new(name, opt_label(&kwargs)?);
    if let Some(value) = kwargs.get::<Option<&str>>("value")? {
        field = field.value(value);
    }
    if let Some(presets) = kwargs.get::<Option<Value>>("presets")? {
        field = field.presets(string_seq(&presets)?);
    }
    if let Some(show_text) = kwargs.get::<Option<bool>>("show_text")? {
        field = field.show_text(show_text);
    }
    if let Some(uppercase) = kwargs.get::<Option<bool>>("uppercase")? {
        field = field.uppercase(uppercase);
    }
    apply_field_kwargs!(field, kwargs);
    finish(&kwargs)?;
    safe(&field)
}

/// `cg_combobox(name, label=, options=[], selected=, placeholder=, clearable=, empty_message=, ...)`
fn combobox(name: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut field = Combobox::new(name, opt_label(&kwargs)?);
    if let Some(opts) = kwargs.get::<Option<Value>>("options")? {
        let mut parsed = Vec::new();
        for item in seq_items(&opts)? {
            let val = map_str(&item, "value")?.unwrap_or_default();
            let lbl = map_str(&item, "label")?.unwrap_or_else(|| val.clone());
            let mut opt = ComboboxOption::new(val, lbl);
            if let Some(desc) = map_str(&item, "description")? {
                opt = opt.description(desc);
            }
            if let Some(disabled) = map_bool(&item, "disabled")? {
                opt = opt.disabled(disabled);
            }
            parsed.push(opt);
        }
        field = field.options(parsed);
    }
    if let Some(selected) = kwargs.get::<Option<&str>>("selected")? {
        field = field.selected(selected);
    }
    if let Some(placeholder) = kwargs.get::<Option<&str>>("placeholder")? {
        field = field.placeholder(placeholder);
    }
    if let Some(clearable) = kwargs.get::<Option<bool>>("clearable")? {
        field = field.clearable(clearable);
    }
    if let Some(empty) = kwargs.get::<Option<&str>>("empty_message")? {
        field = field.empty_message(empty);
    }
    apply_field_kwargs!(field, kwargs);
    finish(&kwargs)?;
    safe(&field)
}

/// `cg_date_input(name, label=, mode=, value=, min=, max=, step=, autocomplete=, ...)`
fn date_input(name: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut field = DateInput::new(name, opt_label(&kwargs)?);
    if let Some(mode) = kwargs.get::<Option<&str>>("mode")? {
        field = field.mode(mode);
    }
    if let Some(value) = kwargs.get::<Option<&str>>("value")? {
        field = field.value(value);
    }
    if let Some(min) = kwargs.get::<Option<&str>>("min")? {
        field = field.min(min);
    }
    if let Some(max) = kwargs.get::<Option<&str>>("max")? {
        field = field.max(max);
    }
    if let Some(step) = kwargs.get::<Option<&str>>("step")? {
        field = field.step(step);
    }
    if let Some(ac) = kwargs.get::<Option<&str>>("autocomplete")? {
        field = field.autocomplete(ac);
    }
    apply_field_kwargs!(field, kwargs);
    finish(&kwargs)?;
    safe(&field)
}

/// `cg_date_picker(name, label=, value=, min=, max=, display_format=, week_starts_on=, placeholder=, clearable=, ...)`
fn date_picker(name: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut field = DatePicker::new(name, opt_label(&kwargs)?);
    if let Some(value) = kwargs.get::<Option<&str>>("value")? {
        field = field.value(value);
    }
    if let Some(min) = kwargs.get::<Option<&str>>("min")? {
        field = field.min(min);
    }
    if let Some(max) = kwargs.get::<Option<&str>>("max")? {
        field = field.max(max);
    }
    if let Some(fmt) = kwargs.get::<Option<&str>>("display_format")? {
        field = field.display_format(fmt);
    }
    if let Some(day) = kwargs.get::<Option<u8>>("week_starts_on")? {
        field = field.week_starts_on(day);
    }
    if let Some(placeholder) = kwargs.get::<Option<&str>>("placeholder")? {
        field = field.placeholder(placeholder);
    }
    if let Some(clearable) = kwargs.get::<Option<bool>>("clearable")? {
        field = field.clearable(clearable);
    }
    apply_field_kwargs!(field, kwargs);
    finish(&kwargs)?;
    safe(&field)
}

/// `cg_file_upload(name, label=, accept=, multiple=, capture=, max_files=, max_size_kb=, ...)`
fn file_upload(name: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut field = FileUpload::new(name, opt_label(&kwargs)?);
    if let Some(accept) = kwargs.get::<Option<&str>>("accept")? {
        field = field.accept(accept);
    }
    if let Some(multiple) = kwargs.get::<Option<bool>>("multiple")? {
        field = field.multiple(multiple);
    }
    if let Some(capture) = kwargs.get::<Option<&str>>("capture")? {
        field = field.capture(capture);
    }
    if let Some(max_files) = kwargs.get::<Option<u32>>("max_files")? {
        field = field.max_files(max_files);
    }
    if let Some(max_size_kb) = kwargs.get::<Option<u64>>("max_size_kb")? {
        field = field.max_size_kb(max_size_kb);
    }
    apply_field_kwargs!(field, kwargs);
    finish(&kwargs)?;
    safe(&field)
}

/// `cg_file_drop(name, id=, multiple=, layout=, behavior=, accept=[], max_size=, chunk=, concurrency=,
/// preview=[image, video, audio], thumbnail=[w, h, fit], animate=, dropzone=, rename=, probe=, guard=,
/// retry=[times, backoff], removed_field=, locale=, on={event: expression})`
#[expect(
    clippy::needless_pass_by_value,
    reason = "MiniJinja passes keyword arguments by value"
)]
fn file_drop(name: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let invalid = |message: String| Error::new(ErrorKind::InvalidOperation, message);
    let mut drop = crate::FileDrop::new(name);
    if let Some(id) = kwargs.get::<Option<&str>>("id")? {
        if !crate::html::is_valid_html_id(id) {
            return Err(invalid(format!("cg_file_drop id 不合法 [{id}]")));
        }
        drop = drop.id(id);
    }
    if let Some(max) = kwargs.get::<Option<u64>>("multiple")? {
        drop = drop.multiple(max);
    }
    if let Some(layout) = kwargs.get::<Option<&str>>("layout")? {
        drop = drop.layout(layout);
    }
    if let Some(behavior) = kwargs.get::<Option<&str>>("behavior")? {
        drop = if behavior == "manual" {
            drop.manual()
        } else {
            drop.auto()
        };
    }
    if let Some(accept) = kwargs.get::<Option<Vec<String>>>("accept")? {
        drop = drop.accept(accept);
    }
    if let Some(size) = kwargs.get::<Option<&str>>("max_size")? {
        drop = drop.max_size(size);
    }
    if let Some(size) = kwargs.get::<Option<&str>>("chunk")? {
        drop = drop.chunk(size);
    }
    if let Some(count) = kwargs.get::<Option<u64>>("concurrency")? {
        drop = drop.concurrency(count);
    }
    if let Some(kinds) = kwargs.get::<Option<Vec<bool>>>("preview")? {
        let kind = |index: usize| kinds.get(index).copied().unwrap_or(true);
        drop = drop.preview(kind(0), kind(1), kind(2));
    }
    if let Some(thumbnail) = kwargs.get::<Option<Value>>("thumbnail")? {
        let item = |index: usize| {
            thumbnail
                .get_item(&Value::from(index))
                .ok()
                .filter(|v| !v.is_undefined())
        };
        let size = |index: usize| item(index).and_then(|v| u64::try_from(v).ok()).unwrap_or(160);
        let fit = item(2).and_then(|v| v.as_str().map(str::to_owned)).unwrap_or_default();
        drop = drop.thumbnail(size(0), size(1), &fit);
    }
    if let Some(animate) = kwargs.get::<Option<bool>>("animate")? {
        drop = drop.animate(animate);
    }
    if let Some(dropzone) = kwargs.get::<Option<Value>>("dropzone")? {
        drop = if dropzone.as_str() == Some("auto") {
            drop.dropzone_auto()
        } else {
            drop.dropzone(dropzone.is_true())
        };
    }
    if let Some(rename) = kwargs.get::<Option<bool>>("rename")? {
        drop = drop.rename(rename);
    }
    if let Some(probe) = kwargs.get::<Option<bool>>("probe")? {
        drop = drop.probe(probe);
    }
    if let Some(guard) = kwargs.get::<Option<Value>>("guard")? {
        drop = match guard.as_str() {
            Some(mode) => drop.guard(mode),
            None if guard.is_true() => drop.guard("strict"),
            None => drop.unguarded(),
        };
    }
    if let Some(retry) = kwargs.get::<Option<Vec<u64>>>("retry")? {
        drop = drop.retry(
            retry.first().copied().unwrap_or(3),
            retry.get(1).copied().unwrap_or(600),
        );
    }
    if let Some(field) = kwargs.get::<Option<&str>>("removed_field")? {
        drop = drop.removed_field(field);
    }
    if let Some(locale) = kwargs.get::<Option<&str>>("locale")? {
        drop = drop.locale(locale);
    }
    if let Some(hooks) = kwargs.get::<Option<Value>>("on")? {
        for event in hooks.try_iter()? {
            let expression = hooks.get_item(&event)?;
            drop = drop.on(&event.to_string(), &expression.to_string());
        }
    }
    for (slot, classes) in slots(&kwargs)? {
        drop = crate::Slotted::try_slot_class(drop, &slot, &classes).map_err(invalid)?;
    }
    finish(&kwargs)?;
    safe(drop)
}

/// `cg_radio_button(name, value, label=, checked=, ...)`
fn radio_button(name: &str, value: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut field = RadioButton::new(name, value, opt_label(&kwargs)?);
    if let Some(checked) = kwargs.get::<Option<bool>>("checked")? {
        field = field.checked(checked);
    }
    apply_field_kwargs!(field, kwargs);
    finish(&kwargs)?;
    safe(&field)
}

/// `cg_rating(name, label=, max=, value=, show_value=, clearable=, ...)`
fn rating(name: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut field = Rating::new(name, opt_label(&kwargs)?);
    if let Some(max) = kwargs.get::<Option<u8>>("max")? {
        field = field.max(max);
    }
    if let Some(value) = kwargs.get::<Option<u8>>("value")? {
        field = field.value(value);
    }
    if let Some(show_value) = kwargs.get::<Option<bool>>("show_value")? {
        field = field.show_value(show_value);
    }
    if let Some(clearable) = kwargs.get::<Option<bool>>("clearable")? {
        field = field.clearable(clearable);
    }
    apply_field_kwargs!(field, kwargs);
    finish(&kwargs)?;
    safe(&field)
}

/// `cg_rich_text_editor(name, label=, value=, placeholder=, height=, max_length=, tools=, ...)`
fn rich_text_editor(name: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut field = RichTextEditor::new(name, opt_label(&kwargs)?);
    if let Some(value) = kwargs.get::<Option<Value>>("value")? {
        field = field.value(content(&value));
    }
    if let Some(placeholder) = kwargs.get::<Option<&str>>("placeholder")? {
        field = field.placeholder(placeholder);
    }
    if let Some(height) = kwargs.get::<Option<&str>>("height")? {
        field = field.height(height);
    }
    if let Some(max_length) = kwargs.get::<Option<u32>>("max_length")? {
        field = field.max_length(max_length);
    }
    if let Some(tools) = kwargs.get::<Option<Value>>("tools")? {
        let mut parsed = Vec::new();
        for item in seq_items(&tools)? {
            let key = map_str(&item, "key")?.unwrap_or_else(|| item.to_string());
            let lbl = map_str(&item, "label")?.unwrap_or_else(|| key.clone());
            parsed.push((key, lbl));
        }
        field = field.tools(parsed);
    }
    apply_field_kwargs!(field, kwargs);
    finish(&kwargs)?;
    safe(&field)
}

/// `cg_search_input(name, label=, value=, placeholder=, clearable=, submit_label=, ...)`
fn search_input(name: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut field = SearchInput::new(name, opt_label(&kwargs)?);
    if let Some(value) = kwargs.get::<Option<&str>>("value")? {
        field = field.value(value);
    }
    if let Some(placeholder) = kwargs.get::<Option<&str>>("placeholder")? {
        field = field.placeholder(placeholder);
    }
    if let Some(clearable) = kwargs.get::<Option<bool>>("clearable")? {
        field = field.clearable(clearable);
    }
    if let Some(submit_label) = kwargs.get::<Option<&str>>("submit_label")? {
        field = field.submit_label(submit_label);
    }
    apply_field_kwargs!(field, kwargs);
    finish(&kwargs)?;
    safe(&field)
}

/// `cg_segmented_control(name, label=, options=[], selected=, size=, block=, ...)`
fn segmented_control(name: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut field = SegmentedControl::new(name, opt_label(&kwargs)?);
    if let Some(opts) = kwargs.get::<Option<Value>>("options")? {
        for item in seq_items(&opts)? {
            let val = map_str(&item, "value")?.unwrap_or_default();
            let lbl = map_value(&item, "label")?
                .map(|v| content(&v))
                .unwrap_or_else(|| Content::from(val.clone()));
            let mut opt = SegmentedOption::new(val, lbl);
            if let Some(disabled) = map_bool(&item, "disabled")? {
                opt = opt.disabled(disabled);
            }
            field = field.push_option(opt);
        }
    }
    if let Some(selected) = kwargs.get::<Option<&str>>("selected")? {
        field = field.selected(selected);
    }
    if let Some(size) = kwargs.get::<Option<&str>>("size")? {
        field = field.size(size);
    }
    if let Some(block) = kwargs.get::<Option<bool>>("block")? {
        field = field.block(block);
    }
    apply_field_kwargs!(field, kwargs);
    finish(&kwargs)?;
    safe(&field)
}

/// `cg_select(name, label=, options=[], selected=, placeholder=, multiple=, ...)`
fn select(name: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut field = Select::new(name, opt_label(&kwargs)?);
    if let Some(opts) = kwargs.get::<Option<Value>>("options")? {
        for item in seq_items(&opts)? {
            let val = map_str(&item, "value")?.unwrap_or_default();
            let lbl = map_str(&item, "label")?.unwrap_or_else(|| val.clone());
            field = field.push_option(SelectOption::item(val, lbl));
        }
    }
    if let Some(selected) = kwargs.get::<Option<Value>>("selected")? {
        match selected.kind() {
            ValueKind::Seq => field = field.selected_many(string_seq(&selected)?),
            ValueKind::None | ValueKind::Undefined => {}
            _ => field = field.selected(selected.to_string()),
        }
    }
    if let Some(placeholder) = kwargs.get::<Option<&str>>("placeholder")? {
        field = field.placeholder(placeholder);
    }
    if let Some(multiple) = kwargs.get::<Option<bool>>("multiple")? {
        field = field.multiple(multiple);
    }
    apply_field_kwargs!(field, kwargs);
    finish(&kwargs)?;
    safe(&field)
}

/// `cg_slider(name, label=, min=, max=, step=, value=, show_value=, suffix=, prefix=, ...)`
fn slider(name: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut field = Slider::new(name, opt_label(&kwargs)?);
    let min = kwargs.get::<Option<f64>>("min")?;
    let max = kwargs.get::<Option<f64>>("max")?;
    if min.is_some() || max.is_some() {
        field = field.range(min.unwrap_or(0.0), max.unwrap_or(100.0));
    }
    if let Some(step) = kwargs.get::<Option<f64>>("step")? {
        field = field.step(step);
    }
    if let Some(value) = kwargs.get::<Option<f64>>("value")? {
        field = field.value(value);
    }
    if let Some(show_value) = kwargs.get::<Option<bool>>("show_value")? {
        field = field.show_value(show_value);
    }
    let suffix = kwargs.get::<Option<&str>>("suffix")?;
    let prefix = kwargs.get::<Option<&str>>("prefix")?;
    if suffix.is_some() || prefix.is_some() {
        field = field.unit(suffix.unwrap_or(""), prefix.unwrap_or(""));
    }
    apply_field_kwargs!(field, kwargs);
    finish(&kwargs)?;
    safe(&field)
}

/// `cg_text_area(name, label=, value=, placeholder=, rows=, min_length=, max_length=, ...)`
fn text_area(name: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut field = TextArea::new(name, opt_label(&kwargs)?);
    if let Some(value) = kwargs.get::<Option<&str>>("value")? {
        field = field.value(value);
    }
    if let Some(placeholder) = kwargs.get::<Option<&str>>("placeholder")? {
        field = field.placeholder(placeholder);
    }
    if let Some(rows) = kwargs.get::<Option<u32>>("rows")? {
        field = field.rows(rows);
    }
    if let Some(min_length) = kwargs.get::<Option<u32>>("min_length")? {
        field = field.min_length(min_length);
    }
    if let Some(max_length) = kwargs.get::<Option<u32>>("max_length")? {
        field = field.max_length(max_length);
    }
    apply_field_kwargs!(field, kwargs);
    finish(&kwargs)?;
    safe(&field)
}

/// `cg_text_input(name, label=, type=, value=, placeholder=, autocomplete=, min=, max=, step=, min_length=, max_length=, input_mode=, ...)`
fn text_input(name: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut field = TextInput::new(name, opt_label(&kwargs)?);
    if let Some(input_type) = kwargs.get::<Option<&str>>("type")? {
        field = field.input_type(input_type);
    }
    if let Some(value) = kwargs.get::<Option<&str>>("value")? {
        field = field.value(value);
    }
    if let Some(placeholder) = kwargs.get::<Option<&str>>("placeholder")? {
        field = field.placeholder(placeholder);
    }
    if let Some(ac) = kwargs.get::<Option<&str>>("autocomplete")? {
        field = field.autocomplete(ac);
    }
    if let Some(min) = kwargs.get::<Option<&str>>("min")? {
        field = field.min(min);
    }
    if let Some(max) = kwargs.get::<Option<&str>>("max")? {
        field = field.max(max);
    }
    if let Some(step) = kwargs.get::<Option<&str>>("step")? {
        field = field.step(step);
    }
    if let Some(min_length) = kwargs.get::<Option<u32>>("min_length")? {
        field = field.min_length(min_length);
    }
    if let Some(max_length) = kwargs.get::<Option<u32>>("max_length")? {
        field = field.max_length(max_length);
    }
    if let Some(mode) = kwargs.get::<Option<&str>>("input_mode")? {
        field = field.input_mode(mode);
    }
    apply_field_kwargs!(field, kwargs);
    finish(&kwargs)?;
    safe(&field)
}

/// `cg_toggle(name, label=, value=, unchecked_value=, checked=, color=, size=, inline=, ...)`
fn toggle(name: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut field = Toggle::new(name, opt_label(&kwargs)?);
    if let Some(value) = kwargs.get::<Option<&str>>("value")? {
        field = field.value(value);
    }
    if let Some(val) = kwargs.get::<Option<Value>>("unchecked_value")? {
        field = field.unchecked_value(match val.kind() {
            ValueKind::None | ValueKind::Undefined => None,
            ValueKind::Bool if !val.is_true() => None,
            _ => Some(val.to_string()),
        });
    }
    if let Some(checked) = kwargs.get::<Option<bool>>("checked")? {
        field = field.checked(checked);
    }
    if let Some(color) = kwargs.get::<Option<&str>>("color")? {
        field = field.color(color);
    }
    if let Some(size) = kwargs.get::<Option<&str>>("size")? {
        field = field.size(size);
    }
    if let Some(inline) = kwargs.get::<Option<bool>>("inline")? {
        field = field.inline(inline);
    }
    apply_field_kwargs!(field, kwargs);
    finish(&kwargs)?;
    safe(&field)
}

// ============================================================================
// Data
// ============================================================================

/// `cg_accordion(items=[], single=, label=, group_name=, attrs={})`
fn accordion(kwargs: Kwargs) -> Result<Value, Error> {
    let mut acc = Accordion::new();
    if let Some(items) = kwargs.get::<Option<Value>>("items")? {
        for item in seq_items(&items)? {
            let key = map_str(&item, "key")?.unwrap_or_default();
            let lbl = map_value(&item, "label")?
                .map(|v| content(&v))
                .unwrap_or_else(|| Content::from(key.clone()));
            let body = map_value(&item, "content")?
                .map(|v| content(&v))
                .unwrap_or_else(|| Content::from(""));
            let mut entry = AccordionItem::new(key, lbl, body);
            if let Some(name) = map_str(&item, "icon")? {
                entry = entry.icon(small_icon(&name)?);
            }
            if let Some(open) = map_bool(&item, "open")? {
                entry = entry.open(open);
            }
            acc = acc.push(entry);
        }
    }
    if let Some(single) = kwargs.get::<Option<bool>>("single")? {
        acc = acc.single(single);
    }
    if let Some(label) = kwargs.get::<Option<&str>>("label")? {
        acc = acc.label(label);
    }
    if let Some(group) = kwargs.get::<Option<&str>>("group_name")? {
        acc = acc.group_name(group);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(acc.attributes(attrs))
}

/// `cg_chart(name, type=, label=, title=, subtitle=, height=, category_field=, date_field=, series=[], data=[], source=, driver=, attrs={})`
fn chart(name: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut chart = Chart::new(name);
    if let Some(kind) = kwargs.get::<Option<&str>>("type")? {
        chart = chart.chart_type(kind);
    }
    if let Some(label) = kwargs.get::<Option<&str>>("label")? {
        chart = chart.label(label);
    }
    if let Some(title) = kwargs.get::<Option<&str>>("title")? {
        chart = chart.title(title);
    }
    if let Some(subtitle) = kwargs.get::<Option<&str>>("subtitle")? {
        chart = chart.subtitle(subtitle);
    }
    if let Some(height) = kwargs.get::<Option<&str>>("height")? {
        chart = chart.height(height);
    }
    if let Some(field) = kwargs.get::<Option<&str>>("category_field")? {
        chart = chart.category_field(field);
    }
    if let Some(field) = kwargs.get::<Option<&str>>("date_field")? {
        chart = chart.date_field(field);
    }
    if let Some(series) = kwargs.get::<Option<Value>>("series")? {
        for item in seq_items(&series)? {
            let field = map_str(&item, "field")?.unwrap_or_default();
            let lbl = map_str(&item, "label")?.unwrap_or_else(|| field.clone());
            let mut s = ChartSeries::new(field, lbl);
            if let Some(kind) = map_str(&item, "type")? {
                s = s.chart_type(kind);
            }
            if let Some(color) = map_str(&item, "color")? {
                s = s.color(color);
            }
            if map_bool(&item, "y2")?.unwrap_or(false) {
                s = s.y2();
            }
            chart = chart.push_series(s);
        }
    }
    if let Some(data) = kwargs.get::<Option<Value>>("data")? {
        let json: serde_json::Value = serde_json::to_value(&data).map_err(|e| invalid(e.to_string()))?;
        if let Some(rows) = json.as_array() {
            chart = chart.data(rows.clone());
        }
    }
    if let Some(source) = kwargs.get::<Option<&str>>("source")? {
        chart = chart.source(source);
    }
    if let Some(driver) = kwargs.get::<Option<&str>>("driver")? {
        chart = chart.driver(driver);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(chart.attributes(attrs))
}

/// `cg_item_list(items=[], ordered=, start=, spacing=, divided=, label=, attrs={})`
fn item_list(kwargs: Kwargs) -> Result<Value, Error> {
    let mut list = ItemList::new();
    if let Some(items) = kwargs.get::<Option<Value>>("items")? {
        for item in seq_items(&items)? {
            let key = map_str(&item, "key")?.unwrap_or_default();
            let lbl = map_value(&item, "label")?
                .map(|v| content(&v))
                .unwrap_or_else(|| Content::from(key.clone()));
            let mut entry = ListItem::new(key, lbl);
            if let Some(desc) = map_value(&item, "description")? {
                entry = entry.description(content(&desc));
            }
            if let Some(meta) = map_value(&item, "meta")? {
                entry = entry.meta(content(&meta));
            }
            if let Some(url) = map_str(&item, "url")? {
                entry = entry.url(url);
            }
            if let Some(name) = map_str(&item, "icon")? {
                entry = entry.icon(small_icon(&name)?);
            }
            if let Some(current) = map_bool(&item, "current")? {
                entry = entry.current(current);
            }
            if let Some(disabled) = map_bool(&item, "disabled")? {
                entry = entry.disabled(disabled);
            }
            list = list.push(entry);
        }
    }
    if let Some(ordered) = kwargs.get::<Option<bool>>("ordered")? {
        let start = kwargs.get::<Option<u32>>("start")?.unwrap_or(1);
        list = list.ordered(ordered, start);
    } else if let Some(start) = kwargs.get::<Option<u32>>("start")? {
        list = list.ordered(true, start);
    }
    if let Some(spacing) = kwargs.get::<Option<&str>>("spacing")? {
        list = list.spacing(spacing);
    }
    if let Some(divided) = kwargs.get::<Option<bool>>("divided")? {
        list = list.divided(divided);
    }
    if let Some(label) = kwargs.get::<Option<&str>>("label")? {
        list = list.label(label);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(list.attributes(attrs))
}

/// `cg_table(columns=[], rows=[], caption=, label=, empty=, striped=, hoverable=, compact=, sticky_header=, attrs={})`
fn table(kwargs: Kwargs) -> Result<Value, Error> {
    let mut table = Table::new();
    if let Some(cols) = kwargs.get::<Option<Value>>("columns")? {
        for col in seq_items(&cols)? {
            let key = map_str(&col, "key")?.unwrap_or_default();
            let lbl = map_str(&col, "label")?.unwrap_or_else(|| key.clone());
            let mut c = TableColumn::new(key, lbl);
            if let Some(align) = map_str(&col, "align")? {
                c = c.align(&align);
            }
            if let Some(wrap) = map_bool(&col, "wrap")? {
                c = c.wrap(wrap);
            }
            table = table.push_column(c);
        }
    }
    if let Some(rows) = kwargs.get::<Option<Value>>("rows")? {
        for (idx, row) in seq_items(&rows)?.into_iter().enumerate() {
            let key = map_str(&row, "key")?.unwrap_or_else(|| format!("row-{}", idx + 1));
            let mut r = TableRow::new(key);
            if row.kind() == ValueKind::Map {
                for k in row.try_iter()? {
                    let k_str = k.to_string();
                    if k_str == "key" {
                        continue;
                    }
                    let val = row.get_item(&k)?;
                    r = r.cell(k_str, content(&val));
                }
            }
            table = table.push_row(r);
        }
    }
    if let Some(caption) = kwargs.get::<Option<Value>>("caption")? {
        table = table.caption(content(&caption));
    }
    if let Some(label) = kwargs.get::<Option<&str>>("label")? {
        table = table.label(label);
    }
    if let Some(empty) = kwargs.get::<Option<Value>>("empty")? {
        table = table.empty_state(content(&empty));
    }
    if let Some(striped) = kwargs.get::<Option<bool>>("striped")? {
        table = table.striped(striped);
    }
    if let Some(hoverable) = kwargs.get::<Option<bool>>("hoverable")? {
        table = table.hoverable(hoverable);
    }
    if let Some(compact) = kwargs.get::<Option<bool>>("compact")? {
        table = table.compact(compact);
    }
    if let Some(sticky) = kwargs.get::<Option<bool>>("sticky_header")? {
        table = table.sticky_header(sticky);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(table.attributes(attrs))
}

/// `cg_tabs(tabs=[], active=, orientation=, activation=, label=, state_key=, scope=, attrs={})`
fn tabs(kwargs: Kwargs) -> Result<Value, Error> {
    let mut tabs = Tabs::new();
    if let Some(items) = kwargs.get::<Option<Value>>("tabs")? {
        for item in seq_items(&items)? {
            let key = map_str(&item, "key")?.unwrap_or_default();
            let lbl = map_value(&item, "label")?
                .map(|v| content(&v))
                .unwrap_or_else(|| Content::from(key.clone()));
            let body = map_value(&item, "content")?
                .map(|v| content(&v))
                .unwrap_or_else(|| Content::from(""));
            let mut t = Tab::new(key, lbl, body);
            if let Some(name) = map_str(&item, "icon")? {
                t = t.icon(small_icon(&name)?);
            }
            if let Some(disabled) = map_bool(&item, "disabled")? {
                t = t.disabled(disabled);
            }
            tabs = tabs.push(t);
        }
    }
    if let Some(active) = kwargs.get::<Option<&str>>("active")? {
        tabs = tabs.active(active);
    }
    if let Some(orientation) = kwargs.get::<Option<&str>>("orientation")? {
        tabs = tabs.orientation(orientation);
    }
    if let Some(activation) = kwargs.get::<Option<&str>>("activation")? {
        tabs = tabs.activation(activation);
    }
    if let Some(label) = kwargs.get::<Option<&str>>("label")? {
        tabs = tabs.label(label);
    }
    if let Some(state_key) = kwargs.get::<Option<&str>>("state_key")? {
        tabs = tabs.state_key(state_key);
    }
    if let Some(scope) = kwargs.get::<Option<&str>>("scope")? {
        tabs = tabs.scope(scope);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(tabs.attributes(attrs))
}

fn parse_tree_node(item: &Value) -> Result<TreeNode, Error> {
    let key = map_str(item, "key")?.unwrap_or_default();
    let lbl = map_value(item, "label")?
        .map(|v| content(&v))
        .unwrap_or_else(|| Content::from(key.clone()));
    let mut node = TreeNode::new(key, lbl);
    if let Some(desc) = map_str(item, "description")? {
        node = node.description(desc);
    }
    if let Some(name) = map_str(item, "icon")? {
        node = node.icon(small_icon(&name)?);
    }
    if let Some(url) = map_str(item, "url")? {
        node = node.url(url);
    }
    if let Some(disabled) = map_bool(item, "disabled")? {
        node = node.disabled(disabled);
    }
    if let Some(selected) = map_bool(item, "selected")? {
        node = node.selected(selected);
    }
    if let Some(expanded) = map_bool(item, "expanded")? {
        node = node.expanded(expanded);
    }
    if let Some(children) = map_value(item, "children")? {
        for child in seq_items(&children)? {
            node = node.push(parse_tree_node(&child)?);
        }
    }
    Ok(node)
}

/// `cg_tree_view(nodes=[], label=, selection=, selected=, expanded=, scope=, attrs={})`
fn tree_view(kwargs: Kwargs) -> Result<Value, Error> {
    let mut tree = TreeView::new();
    if let Some(nodes) = kwargs.get::<Option<Value>>("nodes")? {
        for item in seq_items(&nodes)? {
            tree = tree.push(parse_tree_node(&item)?);
        }
    }
    if let Some(label) = kwargs.get::<Option<&str>>("label")? {
        tree = tree.label(label);
    }
    if let Some(selection) = kwargs.get::<Option<&str>>("selection")? {
        tree = tree.selection(selection);
    }
    if let Some(selected) = kwargs.get::<Option<Value>>("selected")? {
        tree = tree.selected(string_seq(&selected)?);
    }
    if let Some(expanded) = kwargs.get::<Option<Value>>("expanded")? {
        tree = tree.expanded(string_seq(&expanded)?);
    }
    if let Some(scope) = kwargs.get::<Option<&str>>("scope")? {
        tree = tree.scope(scope);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(tree.attributes(attrs))
}

// ============================================================================
// Feedback
// ============================================================================

/// `cg_alert(message?, title=, type=, icon=, dismissible=, close_label=, visibility_state=, scope=, actions=[], attrs={})`
fn alert(state: &State, message: Option<Value>, kwargs: Kwargs) -> Result<Value, Error> {
    let message = message.filter(|message| !message.is_none() && !message.is_undefined());
    let mut block = call_block(state, &kwargs, "cg_alert", ("message", message.is_some()), &["actions"])?;
    let message = match (message, block.as_mut().and_then(|block| block.body.take())) {
        (Some(message), _) => content(&message),
        (None, Some(html)) => Content::Html(html),
        (None, None) => {
            return Err(invalid("cg_alert 需要 message 或 {% call %} 區塊內容。".to_owned()));
        }
    };
    let mut alert = Alert::new(message);
    if let Some(actions) = block.as_mut().and_then(|block| block.take("actions")) {
        alert = alert.push_action_html(actions);
    }
    if let Some(title) = kwargs.get::<Option<Value>>("title")? {
        alert = alert.title(content(&title));
    }
    if let Some(kind) = kwargs.get::<Option<&str>>("type")? {
        alert = alert.feedback_type(parse::<FeedbackType>(kind)?);
    }
    if let Some(icon_val) = kwargs.get::<Option<Value>>("icon")? {
        match icon_val.kind() {
            ValueKind::Bool if !icon_val.is_true() => alert = alert.without_icon(),
            ValueKind::String => {
                if let Some(name) = icon_val.as_str() {
                    alert = alert.icon(small_icon(name)?);
                }
            }
            _ => {}
        }
    }
    let close_label = kwargs.get::<Option<&str>>("close_label")?;
    if let Some(dismissible) = kwargs.get::<Option<bool>>("dismissible")? {
        alert = alert.dismissible(dismissible, close_label);
    }
    if let Some(key) = kwargs.get::<Option<&str>>("visibility_state")? {
        alert = alert.visibility_state(key);
    }
    if let Some(scope) = kwargs.get::<Option<&str>>("scope")? {
        alert = alert.scope(scope);
    }
    if let Some(actions) = kwargs.get::<Option<Value>>("actions")? {
        for html in html_seq(&actions)? {
            alert = alert.push_action_html(html);
        }
    }
    let attrs = attributes(&kwargs)?;
    kwargs.assert_all_used()?;
    safe(alert.attributes(attrs))
}

/// `cg_callout(message?, title=, type=, icon=, dismissible=, close_label=, visibility_state=, actions=[], attrs={})`
fn callout(state: &State, message: Option<Value>, kwargs: Kwargs) -> Result<Value, Error> {
    let message = message.filter(|message| !message.is_none() && !message.is_undefined());
    let mut block = call_block(
        state,
        &kwargs,
        "cg_callout",
        ("message", message.is_some()),
        &["actions"],
    )?;
    let message = match (message, block.as_mut().and_then(|block| block.body.take())) {
        (Some(message), _) => content(&message),
        (None, Some(html)) => Content::Html(html),
        (None, None) => {
            return Err(invalid("cg_callout 需要 message 或 {% call %} 區塊內容。".to_owned()));
        }
    };
    let mut callout = Callout::new(message);
    if let Some(actions) = block.as_mut().and_then(|block| block.take("actions")) {
        callout = callout.push_action_html(actions);
    }
    if let Some(title) = kwargs.get::<Option<Value>>("title")? {
        callout = callout.title(content(&title));
    }
    if let Some(kind) = kwargs.get::<Option<&str>>("type")? {
        callout = callout.feedback_type(parse::<FeedbackType>(kind)?);
    }
    if let Some(icon_val) = kwargs.get::<Option<Value>>("icon")? {
        match icon_val.kind() {
            ValueKind::Bool if !icon_val.is_true() => callout = callout.without_icon(),
            ValueKind::String => {
                if let Some(name) = icon_val.as_str() {
                    callout = callout.icon(small_icon(name)?);
                }
            }
            _ => {}
        }
    }
    let close_label = kwargs.get::<Option<&str>>("close_label")?;
    if let Some(dismissible) = kwargs.get::<Option<bool>>("dismissible")? {
        callout = callout.dismissible(dismissible, close_label);
    }
    if let Some(key) = kwargs.get::<Option<&str>>("visibility_state")? {
        callout = callout.visibility_state(key);
    }
    if let Some(actions) = kwargs.get::<Option<Value>>("actions")? {
        for html in html_seq(&actions)? {
            callout = callout.push_action_html(html);
        }
    }
    let attrs = attributes(&kwargs)?;
    kwargs.assert_all_used()?;
    safe(callout.attributes(attrs))
}

/// `cg_toast(message, id=, title=, type=, icon=, timeout=, delay=, stay=, dismissible=, close_label=, actions=[], attrs={})`
fn toast(message: Value, kwargs: Kwargs) -> Result<Value, Error> {
    let mut toast = Toast::new(content(&message));
    if let Some(id) = kwargs.get::<Option<&str>>("id")? {
        toast = toast.id(id);
    }
    if let Some(title) = kwargs.get::<Option<Value>>("title")? {
        toast = toast.title(content(&title));
    }
    if let Some(kind) = kwargs.get::<Option<&str>>("type")? {
        toast = toast.feedback_type(parse::<FeedbackType>(kind)?);
    }
    if let Some(icon_val) = kwargs.get::<Option<Value>>("icon")? {
        match icon_val.kind() {
            ValueKind::Bool if !icon_val.is_true() => toast = toast.without_icon(),
            ValueKind::String => {
                if let Some(name) = icon_val.as_str() {
                    toast = toast.icon(small_icon(name)?);
                }
            }
            _ => {}
        }
    }
    if let Some(timeout) = kwargs.get::<Option<u64>>("timeout")? {
        toast = toast.timeout(timeout);
    }
    if let Some(delay) = kwargs.get::<Option<u64>>("delay")? {
        toast = toast.delay(delay);
    }
    if kwargs.get::<Option<bool>>("stay")?.unwrap_or(false) {
        toast = toast.stay(true);
    }
    let close_label = kwargs.get::<Option<&str>>("close_label")?;
    if let Some(dismissible) = kwargs.get::<Option<bool>>("dismissible")? {
        toast = toast.dismissible(dismissible, close_label);
    }
    if let Some(actions) = kwargs.get::<Option<Value>>("actions")? {
        for html in html_seq(&actions)? {
            toast = toast.push_action_html(html);
        }
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(toast.attributes(attrs))
}

// ============================================================================
// Navigation
// ============================================================================

/// `cg_breadcrumbs(items=[], label=, separator=, attrs={})`
fn breadcrumbs(kwargs: Kwargs) -> Result<Value, Error> {
    let mut bc = Breadcrumbs::new();
    if let Some(items) = kwargs.get::<Option<Value>>("items")? {
        for item in seq_items(&items)? {
            let key = map_str(&item, "key")?.unwrap_or_default();
            let lbl = map_value(&item, "label")?
                .map(|v| content(&v))
                .unwrap_or_else(|| Content::from(key.clone()));
            let mut entry = BreadcrumbItem::new(key, lbl);
            if let Some(url) = map_str(&item, "url")? {
                entry = entry.url(url);
            }
            if let Some(name) = map_str(&item, "icon")? {
                entry = entry.icon(small_icon(&name)?);
            }
            if let Some(current) = map_bool(&item, "current")? {
                entry = entry.current(current);
            }
            bc = bc.push(entry);
        }
    }
    if let Some(label) = kwargs.get::<Option<&str>>("label")? {
        bc = bc.label(label);
    }
    if let Some(sep) = kwargs.get::<Option<Value>>("separator")? {
        bc = bc.separator(content(&sep));
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(bc.attributes(attrs))
}

fn parse_nav_item(item: &Value) -> Result<NavigationItem, Error> {
    let key = map_str(item, "key")?.unwrap_or_default();
    let lbl = map_value(item, "label")?
        .map(|v| content(&v))
        .unwrap_or_else(|| Content::from(key.clone()));
    let mut entry = NavigationItem::new(key, lbl);
    if let Some(url) = map_str(item, "url")? {
        entry = entry.url(url);
    }
    if let Some(desc) = map_str(item, "description")? {
        entry = entry.description(desc);
    }
    if let Some(badge) = map_value(item, "badge")? {
        entry = entry.badge(content(&badge));
    }
    if let Some(name) = map_str(item, "icon")? {
        entry = entry.icon(small_icon(&name)?);
    }
    if let Some(current) = map_bool(item, "current")? {
        entry = entry.current(current);
    }
    if let Some(disabled) = map_bool(item, "disabled")? {
        entry = entry.disabled(disabled);
    }
    if let Some(expanded) = map_bool(item, "expanded")? {
        entry = entry.expanded(expanded);
    }
    if let Some(children) = map_value(item, "children")? {
        for child in seq_items(&children)? {
            entry = entry.push(parse_nav_item(&child)?);
        }
    }
    Ok(entry)
}

/// `cg_navigation(items=[], label=, orientation=, single=, group_name=, attrs={})`
fn navigation(kwargs: Kwargs) -> Result<Value, Error> {
    let mut nav = Navigation::new();
    if let Some(items) = kwargs.get::<Option<Value>>("items")? {
        for item in seq_items(&items)? {
            nav = nav.push(parse_nav_item(&item)?);
        }
    }
    if let Some(label) = kwargs.get::<Option<&str>>("label")? {
        nav = nav.label(label);
    }
    if let Some(orientation) = kwargs.get::<Option<&str>>("orientation")? {
        nav = nav.orientation(orientation);
    }
    if let Some(single) = kwargs.get::<Option<bool>>("single")? {
        nav = nav.single(single);
    }
    if let Some(group) = kwargs.get::<Option<&str>>("group_name")? {
        nav = nav.group_name(group);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(nav.attributes(attrs))
}

/// `cg_pagination(current_page, last_page, base_url, page_param=, on_each_side=, label=, show_summary=, hide_when_single_page=, attrs={})`
/// The first argument can also be a framework Paginator passed to the view: cg_pagination(paginator, …).
fn pagination(first: Value, last_page: Option<u64>, base_url: Option<&str>, kwargs: Kwargs) -> Result<Value, Error> {
    let mut pag = match (first.kind(), last_page, base_url) {
        (ValueKind::Map, None, None) => paginator_controls(&first)?,
        (ValueKind::Map, ..) => {
            return Err(invalid(
                "cg_pagination 傳入 paginator 時，不要再給 last_page 與 base_url。".to_owned(),
            ));
        }
        (_, Some(last_page), Some(base_url)) => {
            let current_page = u64::try_from(first.clone())
                .map_err(|_| invalid("cg_pagination 的第一個參數必須是頁碼或 paginator。".to_owned()))?;
            Pagination::new(current_page, last_page, base_url)
        }
        _ => {
            return Err(invalid(
                "cg_pagination 需要 (current_page, last_page, base_url) 或一個 paginator。".to_owned(),
            ));
        }
    };
    if let Some(param) = kwargs.get::<Option<&str>>("page_param")? {
        pag = pag.page_param(param);
    }
    if let Some(sides) = kwargs.get::<Option<u64>>("on_each_side")? {
        pag = pag.on_each_side(sides);
    }
    if let Some(label) = kwargs.get::<Option<&str>>("label")? {
        pag = pag.label(label);
    }
    if let Some(show) = kwargs.get::<Option<bool>>("show_summary")? {
        pag = pag.show_summary(show);
    }
    if let Some(hide) = kwargs.get::<Option<bool>>("hide_when_single_page")? {
        pag = pag.hide_when_single_page(hide);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(pag.attributes(attrs))
}

/// Controls from a serialized framework `Paginator` (`current_page`, `last_page`,
/// `first_page_url`, `from`, `to`, `total`).
fn paginator_controls(paginator: &Value) -> Result<Pagination, Error> {
    let number = |key: &str| -> Result<Option<u64>, Error> {
        let value = paginator.get_attr(key)?;
        if value.is_none() || value.is_undefined() {
            return Ok(None);
        }
        u64::try_from(value)
            .map(Some)
            .map_err(|_| invalid(format!("paginator 的 {key} 必須是數字。")))
    };
    let Some(last_page) = number("last_page")? else {
        return Err(invalid(
            "cg_pagination 需要有 last_page 的 Paginator；simple_paginate 與 cursor_paginate 沒有總頁數。".to_owned(),
        ));
    };
    let current_page = number("current_page")?.ok_or_else(|| invalid("paginator 缺少 current_page。".to_owned()))?;
    let first_page_url = paginator.get_attr("first_page_url")?;
    let first_page_url = first_page_url
        .as_str()
        .ok_or_else(|| invalid("paginator 缺少 first_page_url。".to_owned()))?;

    let mut pagination = Pagination::from_first_page_url(current_page, last_page, first_page_url);
    if let Some(total) = number("total")? {
        pagination = pagination.summary(number("from")?.unwrap_or(0), number("to")?.unwrap_or(0), total);
    }
    Ok(pagination)
}

// ============================================================================
// Status
// ============================================================================

/// `cg_progress_bar(label, value=, indeterminate=, min=, max=, show_value=, show_label=, suffix=, prefix=, color=, size=, attrs={})`
fn progress_bar(label: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut bar = ProgressBar::new(label);
    if let Some(value) = kwargs.get::<Option<f64>>("value")? {
        bar = bar.value(value);
    }
    if kwargs.get::<Option<bool>>("indeterminate")?.unwrap_or(false) {
        bar = bar.indeterminate();
    }
    let min = kwargs.get::<Option<f64>>("min")?;
    let max = kwargs.get::<Option<f64>>("max")?;
    if min.is_some() || max.is_some() {
        bar = bar.range(min.unwrap_or(0.0), max.unwrap_or(100.0));
    }
    if let Some(show) = kwargs.get::<Option<bool>>("show_value")? {
        bar = bar.show_value(show);
    }
    if let Some(show) = kwargs.get::<Option<bool>>("show_label")? {
        bar = bar.show_label(show);
    }
    let suffix = kwargs.get::<Option<&str>>("suffix")?;
    let prefix = kwargs.get::<Option<&str>>("prefix")?;
    if suffix.is_some() || prefix.is_some() {
        bar = bar.unit(suffix.unwrap_or(""), prefix.unwrap_or(""));
    }
    if let Some(color) = kwargs.get::<Option<&str>>("color")? {
        bar = bar.color(color);
    }
    if let Some(size) = kwargs.get::<Option<&str>>("size")? {
        bar = bar.size(size);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(bar.attributes(attrs))
}

/// `cg_progress_indicator(label, value=, min=, max=, show_value=, suffix=, prefix=, color=, size=, attrs={})`
fn progress_indicator(label: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut pi = ProgressIndicator::new(label);
    if let Some(value) = kwargs.get::<Option<f64>>("value")? {
        pi = pi.value(value);
    }
    let min = kwargs.get::<Option<f64>>("min")?;
    let max = kwargs.get::<Option<f64>>("max")?;
    if min.is_some() || max.is_some() {
        pi = pi.range(min.unwrap_or(0.0), max.unwrap_or(100.0));
    }
    if let Some(show) = kwargs.get::<Option<bool>>("show_value")? {
        pi = pi.show_value(show);
    }
    let suffix = kwargs.get::<Option<&str>>("suffix")?;
    let prefix = kwargs.get::<Option<&str>>("prefix")?;
    if suffix.is_some() || prefix.is_some() {
        pi = pi.unit(suffix.unwrap_or(""), prefix.unwrap_or(""));
    }
    if let Some(color) = kwargs.get::<Option<&str>>("color")? {
        pi = pi.color(color);
    }
    if let Some(size) = kwargs.get::<Option<&str>>("size")? {
        pi = pi.size(size);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(pi.attributes(attrs))
}

/// `cg_skeleton(label="載入中", shape=, animation=, width=, height=, lines=, decorative=, attrs={})`
fn skeleton(kwargs: Kwargs) -> Result<Value, Error> {
    let label = kwargs.get::<Option<&str>>("label")?.unwrap_or("載入中");
    let mut sk = Skeleton::new(label);
    if let Some(shape) = kwargs.get::<Option<&str>>("shape")? {
        sk = sk.shape(shape);
    }
    if let Some(animation) = kwargs.get::<Option<&str>>("animation")? {
        sk = sk.animation(animation);
    }
    if let Some(width) = kwargs.get::<Option<&str>>("width")? {
        let height = kwargs.get::<Option<&str>>("height")?;
        sk = sk.dimensions(width, height);
    } else if kwargs.get::<Option<&str>>("height")?.is_some() {
        return Err(invalid("cg_skeleton 使用 height 時必須同時提供 width。".to_owned()));
    }
    if let Some(lines) = kwargs.get::<Option<u8>>("lines")? {
        sk = sk.lines(lines);
    }
    if let Some(decorative) = kwargs.get::<Option<bool>>("decorative")? {
        sk = sk.decorative(decorative);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(sk.attributes(attrs))
}

/// `cg_spinner(label="載入中", color=, size=, decorative=, attrs={})`
fn spinner(kwargs: Kwargs) -> Result<Value, Error> {
    let label = kwargs.get::<Option<&str>>("label")?.unwrap_or("載入中");
    let mut sp = Spinner::new(label);
    if let Some(color) = kwargs.get::<Option<&str>>("color")? {
        sp = sp.color(color);
    }
    if let Some(size) = kwargs.get::<Option<&str>>("size")? {
        sp = sp.size(size);
    }
    if let Some(decorative) = kwargs.get::<Option<bool>>("decorative")? {
        sp = sp.decorative(decorative);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(sp.attributes(attrs))
}

/// `cg_stepper(steps=[], label=, orientation=, active=, numbered=, attrs={})`
fn stepper(kwargs: Kwargs) -> Result<Value, Error> {
    let mut stepper = Stepper::new();
    if let Some(steps) = kwargs.get::<Option<Value>>("steps")? {
        for item in seq_items(&steps)? {
            let key = map_str(&item, "key")?.unwrap_or_default();
            let lbl = map_value(&item, "label")?
                .map(|v| content(&v))
                .unwrap_or_else(|| Content::from(key.clone()));
            let mut s = Step::new(key, lbl);
            if let Some(desc) = map_str(&item, "description")? {
                s = s.description(desc);
            }
            if let Some(url) = map_str(&item, "url")? {
                s = s.url(url);
            }
            if let Some(status) = map_str(&item, "status")? {
                s = s.status(parse::<StepStatus>(&status)?);
            }
            if let Some(disabled) = map_bool(&item, "disabled")? {
                s = s.disabled(disabled);
            }
            if let Some(name) = map_str(&item, "icon")? {
                s = s.icon(small_icon(&name)?);
            }
            stepper = stepper.push(s);
        }
    }
    if let Some(label) = kwargs.get::<Option<&str>>("label")? {
        stepper = stepper.label(label);
    }
    if let Some(orientation) = kwargs.get::<Option<&str>>("orientation")? {
        stepper = stepper.orientation(orientation);
    }
    if let Some(active) = kwargs.get::<Option<&str>>("active")? {
        stepper = stepper.active(active);
    }
    if let Some(numbered) = kwargs.get::<Option<bool>>("numbered")? {
        stepper = stepper.numbered(numbered);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(stepper.attributes(attrs))
}

// ============================================================================
// Content
// ============================================================================

/// `cg_avatar(name, src=, initials=, shape=, size=, status=, eager=, decorative=, attrs={})`
fn avatar(name: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut av = Avatar::new(name);
    if let Some(src) = kwargs.get::<Option<&str>>("src")? {
        av = av.source(src);
    }
    if let Some(initials) = kwargs.get::<Option<&str>>("initials")? {
        av = av.initials(initials);
    }
    if let Some(shape) = kwargs.get::<Option<&str>>("shape")? {
        av = av.shape(shape);
    }
    if let Some(size) = kwargs.get::<Option<&str>>("size")? {
        av = av.size(size);
    }
    if let Some(status) = kwargs.get::<Option<&str>>("status")? {
        av = av.status(status);
    }
    if let Some(eager) = kwargs.get::<Option<bool>>("eager")? {
        av = av.eager(eager);
    }
    if let Some(decorative) = kwargs.get::<Option<bool>>("decorative")? {
        av = av.decorative(decorative);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(av.attributes(attrs))
}

/// `cg_card(title=, description=, body=, key=, url=, image=, color=, heading_level=, collapsible=, collapsed=, attrs={})`
fn card(state: &State, kwargs: Kwargs) -> Result<Value, Error> {
    let mut card = Card::new();
    if let Some(key) = kwargs.get::<Option<&str>>("key")? {
        card = card.key(key);
    }
    if let Some(title) = kwargs.get::<Option<Value>>("title")? {
        card = card.title(content(&title));
    }
    if let Some(desc) = kwargs.get::<Option<Value>>("description")? {
        card = card.description(content(&desc));
    }
    let body = kwargs.get::<Option<Value>>("body")?;
    let mut block = call_block(state, &kwargs, "cg_card", ("body=", body.is_some()), &["actions"])?;
    if let Some(body) = body {
        card = card.body(content(&body));
    }
    if let Some(block) = block.as_mut() {
        if let Some(body) = block.body.take() {
            card = card.push(body);
        }
        if let Some(actions) = block.take("actions") {
            card = card.push_action(actions);
        }
    }
    if let Some(url) = kwargs.get::<Option<&str>>("url")? {
        card = card.url(url);
    }
    if let Some(image) = kwargs.get::<Option<&str>>("image")? {
        card = card.image(image);
    }
    if let Some(color) = kwargs.get::<Option<&str>>("color")? {
        card = card.color(color);
    }
    if let Some(level) = kwargs.get::<Option<u8>>("heading_level")? {
        card = card.heading_level(level);
    }
    let collapsed = kwargs.get::<Option<bool>>("collapsed")?.unwrap_or(false);
    if kwargs.get::<Option<bool>>("collapsible")?.unwrap_or(false) {
        card = card.collapsible(collapsed);
    }
    let attrs = attributes(&kwargs)?;
    kwargs.assert_all_used()?;
    safe(card.attributes(attrs))
}

/// `cg_carousel(slides=[], label=, active=, aspect=, effect=, controls=, indicators=, loop=, autoplay=, scope=, attrs={})`
fn carousel(kwargs: Kwargs) -> Result<Value, Error> {
    let mut carousel = Carousel::new();
    if let Some(slides) = kwargs.get::<Option<Value>>("slides")? {
        for item in seq_items(&slides)? {
            let key = map_str(&item, "key")?.unwrap_or_default();
            let body = map_value(&item, "content")?
                .map(|v| content(&v))
                .unwrap_or_else(|| Content::from(""));
            let mut slide = CarouselSlide::new(key, body);
            if let Some(lbl) = map_str(&item, "label")? {
                slide = slide.label(lbl);
            }
            let title = map_value(&item, "title")?.map(|v| content(&v));
            let desc = map_value(&item, "description")?.map(|v| content(&v));
            if title.is_some() || desc.is_some() {
                slide = slide.caption(title, desc);
            }
            carousel = carousel.push(slide);
        }
    }
    if let Some(label) = kwargs.get::<Option<&str>>("label")? {
        carousel = carousel.label(label);
    }
    if let Some(active) = kwargs.get::<Option<&str>>("active")? {
        carousel = carousel.active(active);
    }
    if let Some(aspect) = kwargs.get::<Option<&str>>("aspect")? {
        carousel = carousel.aspect(aspect);
    }
    if let Some(effect) = kwargs.get::<Option<&str>>("effect")? {
        carousel = carousel.effect(effect);
    }
    if let Some(controls) = kwargs.get::<Option<bool>>("controls")? {
        carousel = carousel.controls(controls);
    }
    if let Some(indicators) = kwargs.get::<Option<bool>>("indicators")? {
        carousel = carousel.indicators(indicators);
    }
    if let Some(should_loop) = kwargs.get::<Option<bool>>("loop")? {
        carousel = carousel.should_loop(should_loop);
    }
    if let Some(seconds) = kwargs.get::<Option<u32>>("autoplay")? {
        carousel = carousel.autoplay(seconds);
    }
    if let Some(scope) = kwargs.get::<Option<&str>>("scope")? {
        carousel = carousel.scope(scope);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(carousel.attributes(attrs))
}

/// `cg_file(name, url, description=, size_bytes=, mime_type=, modified_at=, icon=, download=, new_tab=, variant=, disabled=, attrs={})`
fn file(name: Value, url: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut f = File::new(content(&name), url);
    if let Some(desc) = kwargs.get::<Option<Value>>("description")? {
        f = f.description(content(&desc));
    }
    if let Some(bytes) = kwargs.get::<Option<u64>>("size_bytes")? {
        f = f.size_bytes(bytes);
    }
    if let Some(mime) = kwargs.get::<Option<&str>>("mime_type")? {
        f = f.mime_type(mime);
    }
    if let Some(modified) = kwargs.get::<Option<&str>>("modified_at")? {
        f = f.modified_at(modified);
    }
    if let Some(icon_name) = kwargs.get::<Option<&str>>("icon")? {
        f = f.icon(small_icon(icon_name)?);
    }
    if let Some(download) = kwargs.get::<Option<Value>>("download")? {
        match download.as_str() {
            Some(filename) => f = f.download(Some(filename)),
            None if download.is_true() => f = f.download(None),
            None => {}
        }
    }
    if let Some(new_tab) = kwargs.get::<Option<bool>>("new_tab")? {
        f = f.new_tab(new_tab);
    }
    if let Some(variant) = kwargs.get::<Option<&str>>("variant")? {
        f = f.variant(variant);
    }
    if let Some(disabled) = kwargs.get::<Option<bool>>("disabled")? {
        f = f.disabled(disabled);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(f.attributes(attrs))
}

/// `cg_quote(text, author=, source=, source_url=, align=, size=, attrs={})`
fn quote(text: Value, kwargs: Kwargs) -> Result<Value, Error> {
    let mut q = Quote::new(content(&text));
    if let Some(author) = kwargs.get::<Option<Value>>("author")? {
        q = q.author(content(&author));
    }
    let source_url = kwargs.get::<Option<&str>>("source_url")?;
    if let Some(source) = kwargs.get::<Option<Value>>("source")? {
        q = q.source(content(&source), source_url);
    }
    if let Some(align) = kwargs.get::<Option<&str>>("align")? {
        q = q.align(align);
    }
    if let Some(size) = kwargs.get::<Option<&str>>("size")? {
        q = q.size(size);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(q.attributes(attrs))
}

/// `cg_sound(src, label=, show_label=, muted=, loop=, preload=, cross_origin=, transcript=, attrs={})`
fn sound(src: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut s = Sound::new(src);
    if let Some(label) = kwargs.get::<Option<&str>>("label")? {
        s = s.label(label);
    }
    if let Some(show) = kwargs.get::<Option<bool>>("show_label")? {
        s = s.show_label(show);
    }
    if let Some(muted) = kwargs.get::<Option<bool>>("muted")? {
        s = s.muted(muted);
    }
    if let Some(should_loop) = kwargs.get::<Option<bool>>("loop")? {
        s = s.should_loop(should_loop);
    }
    if let Some(preload) = kwargs.get::<Option<&str>>("preload")? {
        s = s.preload(preload);
    }
    if let Some(cross_origin) = kwargs.get::<Option<&str>>("cross_origin")? {
        s = s.cross_origin(cross_origin);
    }
    if let Some(transcript) = kwargs.get::<Option<Value>>("transcript")? {
        s = s.transcript(content(&transcript), None, false);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(s.attributes(attrs))
}

/// `cg_video(src, label=, poster=, controls=, autoplay=, muted=, loop=, plays_inline=, preload=, cross_origin=, width=, height=, attrs={})`
fn video(src: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut v = Video::new(src);
    if let Some(label) = kwargs.get::<Option<&str>>("label")? {
        v = v.label(label);
    }
    if let Some(poster) = kwargs.get::<Option<&str>>("poster")? {
        v = v.poster(poster);
    }
    if let Some(controls) = kwargs.get::<Option<bool>>("controls")? {
        v = v.controls(controls);
    }
    if let Some(autoplay) = kwargs.get::<Option<bool>>("autoplay")? {
        v = v.autoplay(autoplay);
    }
    if let Some(muted) = kwargs.get::<Option<bool>>("muted")? {
        v = v.muted(muted);
    }
    if let Some(should_loop) = kwargs.get::<Option<bool>>("loop")? {
        v = v.should_loop(should_loop);
    }
    if let Some(inline) = kwargs.get::<Option<bool>>("plays_inline")? {
        v = v.plays_inline(inline);
    }
    if let Some(preload) = kwargs.get::<Option<&str>>("preload")? {
        v = v.preload(preload);
    }
    if let Some(cross_origin) = kwargs.get::<Option<&str>>("cross_origin")? {
        v = v.cross_origin(cross_origin);
    }
    let width = kwargs.get::<Option<u32>>("width")?;
    let height = kwargs.get::<Option<u32>>("height")?;
    if width.is_some() || height.is_some() {
        v = v.dimensions(width, height);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(v.attributes(attrs))
}

// ============================================================================
// Overlay
// ============================================================================

/// `cg_drawer(name, side=, title=, description=, label=, body=, footer=, static_backdrop=, close_button=, attrs={})`
fn drawer(state: &State, name: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut d = Drawer::new(name);
    if let Some(side) = kwargs.get::<Option<&str>>("side")? {
        d = d.side(side);
    }
    if let Some(title) = kwargs.get::<Option<Value>>("title")? {
        d = d.title(content(&title));
    }
    if let Some(desc) = kwargs.get::<Option<&str>>("description")? {
        d = d.description(desc);
    }
    if let Some(label) = kwargs.get::<Option<&str>>("label")? {
        d = d.label(label);
    }
    let body = kwargs.get::<Option<Value>>("body")?;
    let footer = kwargs.get::<Option<Value>>("footer")?;
    let mut block = call_block(state, &kwargs, "cg_drawer", ("body=", body.is_some()), &["footer"])?;
    if let Some(body) = body {
        d = d.body(content(&body));
    }
    if let Some(footer) = footer {
        d = d.push_footer(Html::raw(content(&footer).to_markup().into_owned()));
    }
    if let Some(block) = block.as_mut() {
        if let Some(body) = block.body.take() {
            d = d.push(body);
        }
        if let Some(footer) = block.take("footer") {
            d = d.push_footer(footer);
        }
    }
    if let Some(is_static) = kwargs.get::<Option<bool>>("static_backdrop")? {
        d = d.static_backdrop(is_static);
    }
    if let Some(show) = kwargs.get::<Option<bool>>("close_button")? {
        d = d.close_button(show);
    }
    let attrs = attributes(&kwargs)?;
    kwargs.assert_all_used()?;
    safe(d.attributes(attrs))
}

/// `cg_modal(name, title=, description=, label=, variant=, body=, footer=, static_backdrop=, autofocus=, close_button=, attrs={})`
fn modal(state: &State, name: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut m = Modal::new(name);
    if let Some(title) = kwargs.get::<Option<Value>>("title")? {
        m = m.title(content(&title));
    }
    if let Some(desc) = kwargs.get::<Option<&str>>("description")? {
        m = m.description(desc);
    }
    if let Some(label) = kwargs.get::<Option<&str>>("label")? {
        m = m.label(label);
    }
    if let Some(variant) = kwargs.get::<Option<&str>>("variant")? {
        m = m.variant(variant);
    }
    let body = kwargs.get::<Option<Value>>("body")?;
    let footer = kwargs.get::<Option<Value>>("footer")?;
    let mut block = call_block(state, &kwargs, "cg_modal", ("body=", body.is_some()), &["footer"])?;
    if let Some(body) = body {
        m = m.body(content(&body));
    }
    if let Some(footer) = footer {
        m = m.push_footer(Html::raw(content(&footer).to_markup().into_owned()));
    }
    if let Some(block) = block.as_mut() {
        if let Some(body) = block.body.take() {
            m = m.push(body);
        }
        if let Some(footer) = block.take("footer") {
            m = m.push_footer(footer);
        }
    }
    if let Some(is_static) = kwargs.get::<Option<bool>>("static_backdrop")? {
        m = m.static_backdrop(is_static);
    }
    if let Some(selector) = kwargs.get::<Option<&str>>("autofocus")? {
        m = m.autofocus(selector);
    }
    if let Some(show) = kwargs.get::<Option<bool>>("close_button")? {
        m = m.close_button(show);
    }
    let attrs = attributes(&kwargs)?;
    kwargs.assert_all_used()?;
    safe(m.attributes(attrs))
}

/// `cg_popover(trigger, body?, id=, title=, label=, placement=, align=, width=, offset=, open=, dismissible=, close_label=, state_key=, scope=, attrs={})`
fn popover(state: &State, trigger: Value, body: Option<Value>, kwargs: Kwargs) -> Result<Value, Error> {
    let body = body.filter(|body| !body.is_none() && !body.is_undefined());
    let block = call_block(state, &kwargs, "cg_popover", ("body", body.is_some()), &[])?;
    let body = match (body, block.and_then(|block| block.body)) {
        (Some(body), _) => content(&body),
        (None, Some(html)) => Content::Html(html),
        (None, None) => return Err(invalid("cg_popover 需要 body 或 {% call %} 區塊內容。".to_owned())),
    };
    let mut p = Popover::with_trigger_html(Html::raw(trigger.to_string()), body);
    if let Some(id) = kwargs.get::<Option<&str>>("id")? {
        p = p.id(id);
    }
    if let Some(title) = kwargs.get::<Option<Value>>("title")? {
        p = p.title(content(&title));
    }
    if let Some(label) = kwargs.get::<Option<&str>>("label")? {
        p = p.label(label);
    }
    let placement = kwargs.get::<Option<&str>>("placement")?;
    let align = kwargs.get::<Option<&str>>("align")?;
    if placement.is_some() || align.is_some() {
        p = p.placement(placement.unwrap_or("bottom"), align.unwrap_or("start"));
    }
    if let Some(width) = kwargs.get::<Option<&str>>("width")? {
        p = p.width(width);
    }
    if let Some(offset) = kwargs.get::<Option<u8>>("offset")? {
        p = p.offset(offset);
    }
    if let Some(open) = kwargs.get::<Option<bool>>("open")? {
        p = p.open(open);
    }
    let close_label = kwargs.get::<Option<&str>>("close_label")?;
    if let Some(dismissible) = kwargs.get::<Option<bool>>("dismissible")? {
        p = p.dismissible(dismissible, close_label);
    }
    if let Some(state_key) = kwargs.get::<Option<&str>>("state_key")? {
        p = p.state_key(state_key);
    }
    if let Some(scope) = kwargs.get::<Option<&str>>("scope")? {
        p = p.scope(scope);
    }
    let attrs = attributes(&kwargs)?;
    kwargs.assert_all_used()?;
    safe(p.attributes(attrs))
}

/// `cg_tooltip(trigger, text, id=, placement=, delay=, offset=, attrs={})`
fn tooltip(trigger: Value, text: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut tt = Tooltip::with_trigger_html(Html::raw(trigger.to_string()), text);
    if let Some(id) = kwargs.get::<Option<&str>>("id")? {
        tt = tt.id(id);
    }
    if let Some(placement) = kwargs.get::<Option<&str>>("placement")? {
        tt = tt.placement(placement);
    }
    if let Some(delay) = kwargs.get::<Option<u16>>("delay")? {
        tt = tt.delay(delay);
    }
    if let Some(offset) = kwargs.get::<Option<u8>>("offset")? {
        tt = tt.offset(offset);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(tt.attributes(attrs))
}

// ============================================================================
// Structure
// ============================================================================

/// `cg_field_set(legend, items=[], description=, description_id=, disabled=, hide_legend=, columns=, attrs={})`
fn field_set(state: &State, legend: Value, kwargs: Kwargs) -> Result<Value, Error> {
    let mut fs = FieldSet::new(content(&legend));
    let items = kwargs.get::<Option<Value>>("items")?;
    let block = call_block(state, &kwargs, "cg_field_set", ("items=", items.is_some()), &[])?;
    if let Some(items) = items {
        for html in html_seq(&items)? {
            fs = fs.push_html(html);
        }
    }
    if let Some(html) = block.and_then(|block| block.body) {
        fs = fs.push_html(html);
    }
    if let Some(desc) = kwargs.get::<Option<Value>>("description")? {
        fs = fs.description(content(&desc));
    }
    if let Some(desc_id) = kwargs.get::<Option<&str>>("description_id")? {
        fs = fs.description_id(desc_id);
    }
    if let Some(disabled) = kwargs.get::<Option<bool>>("disabled")? {
        fs = fs.disabled(disabled);
    }
    if let Some(hide) = kwargs.get::<Option<bool>>("hide_legend")? {
        fs = fs.hide_legend(hide);
    }
    if let Some(cols) = kwargs.get::<Option<u8>>("columns")? {
        fs = fs.columns(cols);
    }
    let attrs = attributes(&kwargs)?;
    kwargs.assert_all_used()?;
    safe(fs.attributes(attrs))
}

/// `cg_footer(copyright=, variant=, bordered=, attrs={})`
fn footer(kwargs: Kwargs) -> Result<Value, Error> {
    let mut f = Footer::new();
    if let Some(copyright) = kwargs.get::<Option<Value>>("copyright")? {
        f = f.copyright(content(&copyright));
    }
    if let Some(variant) = kwargs.get::<Option<&str>>("variant")? {
        f = f.variant(variant);
    }
    if let Some(bordered) = kwargs.get::<Option<bool>>("bordered")? {
        f = f.bordered(bordered);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(f.attributes(attrs))
}

/// `cg_header(brand=, brand_url=, variant=, sticky=, bordered=, compact=, attrs={})`
fn header(kwargs: Kwargs) -> Result<Value, Error> {
    let mut h = Header::new();
    let brand_url = kwargs.get::<Option<&str>>("brand_url")?;
    if let Some(brand) = kwargs.get::<Option<Value>>("brand")? {
        h = h.brand(content(&brand), brand_url);
    }
    if let Some(variant) = kwargs.get::<Option<&str>>("variant")? {
        h = h.variant(variant);
    }
    if let Some(sticky) = kwargs.get::<Option<bool>>("sticky")? {
        h = h.sticky(sticky);
    }
    if let Some(bordered) = kwargs.get::<Option<bool>>("bordered")? {
        h = h.bordered(bordered);
    }
    if let Some(compact) = kwargs.get::<Option<bool>>("compact")? {
        h = h.compact(compact);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(h.attributes(attrs))
}

/// `cg_hero(title, eyebrow=, description=, heading_level=, align=, size=, tone=, attrs={})`
fn hero(title: Value, kwargs: Kwargs) -> Result<Value, Error> {
    let mut h = Hero::new(content(&title));
    if let Some(eyebrow) = kwargs.get::<Option<Value>>("eyebrow")? {
        h = h.eyebrow(content(&eyebrow));
    }
    if let Some(desc) = kwargs.get::<Option<Value>>("description")? {
        h = h.description(content(&desc));
    }
    if let Some(level) = kwargs.get::<Option<u8>>("heading_level")? {
        h = h.heading_level(level);
    }
    if let Some(align) = kwargs.get::<Option<&str>>("align")? {
        h = h.align(align);
    }
    if let Some(size) = kwargs.get::<Option<&str>>("size")? {
        h = h.size(size);
    }
    if let Some(tone) = kwargs.get::<Option<&str>>("tone")? {
        h = h.tone(tone);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(h.attributes(attrs))
}

// ============================================================================
// Accessibility
// ============================================================================

/// `cg_skip_link(target, label=, position=, attrs={})`
fn skip_link(target: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let mut link = SkipLink::new(target);
    if let Some(label) = kwargs.get::<Option<Value>>("label")? {
        link = link.label(content(&label));
    }
    if let Some(position) = kwargs.get::<Option<&str>>("position")? {
        link = link.position(position);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(link.attributes(attrs))
}

/// `cg_visually_hidden(text, tag=, focusable=, attrs={})`
fn visually_hidden(text: Value, kwargs: Kwargs) -> Result<Value, Error> {
    let mut vh = VisuallyHidden::new(content(&text));
    if let Some(tag) = kwargs.get::<Option<&str>>("tag")? {
        vh = vh.tag(tag);
    }
    if let Some(focusable) = kwargs.get::<Option<bool>>("focusable")? {
        vh = vh.focusable(focusable);
    }
    let attrs = attributes(&kwargs)?;
    finish(&kwargs)?;
    safe(vh.attributes(attrs))
}

// ============================================================================
// Helpers
// ============================================================================

// ============================================================================
// Call blocks and content slots
// ============================================================================

/// Template functions that take a `{% call %}` block, for the error other functions give.
const BLOCK_FUNCTIONS: &str =
    "cg_card, cg_modal, cg_drawer, cg_popover, cg_alert, cg_callout, cg_field_set, cg_stack, cg_schema";

/// `kwargs.assert_all_used()`, with a readable error when a `{% call %}` block reaches a function
/// that has nowhere to put it.
fn finish(kwargs: &Kwargs) -> Result<(), Error> {
    if kwargs.has("caller") {
        return Err(invalid(format!(
            "這個樣板函式不接受 {{% call %}} 區塊；可以放區塊的有：{BLOCK_FUNCTIONS}。"
        )));
    }
    kwargs.assert_all_used()
}

const SLOT_FRAMES: &str = "cg_component.slot_frames";

/// Named slots collected while a container's call block runs; one frame per open container, so a
/// card inside a drawer gets its own slots.
#[derive(Debug, Default)]
struct SlotFrames(std::sync::Mutex<Vec<Vec<(String, String)>>>);

impl laravel::view::minijinja::value::Object for SlotFrames {}

fn slot_frames(state: &State) -> std::sync::Arc<SlotFrames> {
    state.get_or_set_temp_object(SLOT_FRAMES, SlotFrames::default)
}

/// What a container's call block produced: the default slot and the named ones, in order.
struct Block {
    body: Option<Html>,
    named: Vec<(String, String)>,
}

impl Block {
    fn take(&mut self, name: &str) -> Option<Html> {
        let mut html = String::new();
        self.named.retain(|(slot, content)| {
            if slot == name {
                html.push_str(content);
                false
            } else {
                true
            }
        });
        (!html.is_empty()).then(|| Html::raw(html))
    }
}

/// Runs the `{% call %}` block given to `function` once. `named` lists the `cg_slot` names it
/// takes; `keyword` is the parameter the default slot replaces, which can't be given as well.
fn call_block(
    state: &State,
    kwargs: &Kwargs,
    function: &str,
    keyword: (&str, bool),
    named: &[&str],
) -> Result<Option<Block>, Error> {
    let Some(caller) = kwargs.get::<Option<Value>>("caller")? else {
        return Ok(None);
    };
    let frames = slot_frames(state);
    lock(&frames).push(Vec::new());
    let rendered = caller.call(state, &[]);
    let collected = lock(&frames).pop().unwrap_or_default();
    let body = rendered?.to_string();

    if let Some((unknown, _)) = collected.iter().find(|(slot, _)| !named.contains(&slot.as_str())) {
        return Err(invalid(if named.is_empty() {
            format!("{function} 沒有具名 slot [{unknown}]；內容直接寫在區塊裡即可。")
        } else {
            format!("{function} 沒有 slot [{unknown}]；可用：{}。", named.join(", "))
        }));
    }
    let body = (!body.trim().is_empty()).then(|| Html::raw(body));
    let (name, given) = keyword;
    if body.is_some() && given {
        return Err(invalid(format!(
            "{function} 的 {name} 和 {{% call %}} 區塊內容只能擇一。"
        )));
    }
    Ok(Some(Block { body, named: collected }))
}

fn lock(frames: &SlotFrames) -> std::sync::MutexGuard<'_, Vec<Vec<(String, String)>>> {
    frames.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// `{% call cg_slot("footer") %}…{% endcall %}` inside a container's call block: puts the content
/// into that container's named slot (Blade `<x-slot name="footer">`) and outputs nothing here.
fn slot(state: &State, name: &str, kwargs: Kwargs) -> Result<Value, Error> {
    let Some(caller) = kwargs.get::<Option<Value>>("caller")? else {
        return Err(invalid(format!(
            "cg_slot 要寫成 {{% call cg_slot(\"{name}\") %}}…{{% endcall %}}。"
        )));
    };
    kwargs.assert_all_used()?;
    let frames = slot_frames(state);
    if lock(&frames).is_empty() {
        return Err(invalid(format!(
            "cg_slot 只能放在元件的 {{% call %}} 區塊裡，例如 {BLOCK_FUNCTIONS}。"
        )));
    }
    let html = caller.call(state, &[])?.to_string();
    if let Some(frame) = lock(&frames).last_mut() {
        frame.push((name.to_owned(), html));
    }
    Ok(Value::from_safe_string(String::new()))
}

fn safe(component: impl Component) -> Result<Value, Error> {
    if let Some(message) = component.slot_error() {
        return Err(invalid(message));
    }
    Ok(Value::from_safe_string(component.render().into_string()))
}

/// Safe strings (such as `caller()` output or values marked `|safe`) stay markup; anything else
/// is text and gets escaped.
fn content(label: &Value) -> Content {
    if label.is_safe() {
        Content::Html(Html::raw(label.to_string()))
    } else {
        Content::Text(label.to_string())
    }
}

fn small_icon(name: &str) -> Result<Icon, Error> {
    IconDefinition::find(name).map_err(invalid)?;
    Ok(Icon::new(name).size(crate::IconSize::Sm))
}

fn button_value(value: &Value) -> ButtonValue {
    match value.kind() {
        ValueKind::Bool => ButtonValue::from(value.is_true()),
        _ => ButtonValue::from(value.to_string()),
    }
}

fn seq_items(value: &Value) -> Result<Vec<Value>, Error> {
    if value.is_none() || value.is_undefined() {
        return Ok(Vec::new());
    }
    if value.kind() != ValueKind::Seq {
        return Err(invalid("參數必須是序列（list）。".to_owned()));
    }
    Ok(value.try_iter()?.collect())
}

fn string_seq(value: &Value) -> Result<Vec<String>, Error> {
    Ok(seq_items(value)?.into_iter().map(|v| v.to_string()).collect())
}

fn html_seq(value: &Value) -> Result<Vec<Html>, Error> {
    Ok(seq_items(value)?
        .into_iter()
        .map(|v| Html::raw(content(&v).to_markup().into_owned()))
        .collect())
}

fn map_value(map: &Value, key: &str) -> Result<Option<Value>, Error> {
    if map.kind() != ValueKind::Map {
        return Ok(None);
    }
    let val = map.get_attr(key)?;
    if val.is_none() || val.is_undefined() {
        Ok(None)
    } else {
        Ok(Some(val))
    }
}

fn map_str(map: &Value, key: &str) -> Result<Option<String>, Error> {
    Ok(map_value(map, key)?.map(|v| v.to_string()))
}

fn map_bool(map: &Value, key: &str) -> Result<Option<bool>, Error> {
    Ok(map_value(map, key)?.map(|v| v.is_true()))
}

/// Reads `attrs={...}`: strings and numbers become values, `true` a bare attribute, `false` and
/// `none` are skipped, and `class` takes a string or a list.
/// The `attrs` (root element attributes) and `slots` (classes for inner layers) keywords.
fn attributes(kwargs: &Kwargs) -> Result<Attributes, Error> {
    let mut attributes = attribute_map(kwargs.get::<Option<Value>>("attrs")?)?;
    for (slot, classes) in slots(kwargs)? {
        attributes.add_slot_classes(&slot, &classes);
    }
    Ok(attributes)
}

/// `slots={"header": "px-6", "title": ["text-xl", "font-bold"]}` as `(slot, classes)` pairs.
fn slots(kwargs: &Kwargs) -> Result<Vec<(String, String)>, Error> {
    let Some(map) = kwargs
        .get::<Option<Value>>("slots")?
        .filter(|map| !map.is_none() && !map.is_undefined())
    else {
        return Ok(Vec::new());
    };
    if map.kind() != ValueKind::Map {
        return Err(invalid(
            "slots 必須是 map，例如 slots={\"header\": \"px-6\"}。".to_owned(),
        ));
    }
    let mut slots = Vec::new();
    for key in map.try_iter()? {
        let slot = key.to_string();
        let value = map.get_item(&key)?;
        let classes = match value.kind() {
            ValueKind::String => value.to_string(),
            ValueKind::Seq => value
                .try_iter()?
                .map(|class| class.to_string())
                .collect::<Vec<_>>()
                .join(" "),
            ValueKind::None | ValueKind::Undefined => continue,
            _ => return Err(invalid(format!("slots 的 [{slot}] 必須是 class 字串或字串陣列。"))),
        };
        slots.push((slot, classes));
    }
    Ok(slots)
}

fn attribute_map(map: Option<Value>) -> Result<Attributes, Error> {
    let mut attributes = Attributes::default();
    let Some(map) = map.filter(|map| !map.is_none() && !map.is_undefined()) else {
        return Ok(attributes);
    };

    if map.kind() != ValueKind::Map {
        return Err(invalid("attrs 必須是 map，例如 attrs={\"data-x\": 1}。".to_owned()));
    }

    for key in map.try_iter()? {
        let name = key.to_string();
        validate_name(&name).map_err(invalid)?;
        let value = map.get_item(&key)?;

        if name == "class" {
            let classes: Vec<String> = match value.kind() {
                ValueKind::Seq => value.try_iter()?.map(|class| class.to_string()).collect(),
                ValueKind::None | ValueKind::Undefined => Vec::new(),
                _ => value.to_string().split_whitespace().map(str::to_owned).collect(),
            };
            attributes.add_classes(classes);
            continue;
        }

        match value.kind() {
            ValueKind::None | ValueKind::Undefined => {}
            ValueKind::Bool => attributes.set(&name, AttributeValue::Flag(value.is_true())),
            ValueKind::String | ValueKind::Number => attributes.set(&name, value.to_string()),
            _ => {
                return Err(invalid(format!("HTML 屬性 [{name}] 的值必須是字串、數字或布林。")));
            }
        }
    }

    Ok(attributes)
}

fn parse<T: FromStr<Err = String>>(value: &str) -> Result<T, Error> {
    value.parse().map_err(invalid)
}

fn to_json(value: &Value) -> Result<serde_json::Value, Error> {
    serde_json::to_value(value).map_err(|error| invalid(error.to_string()))
}

fn encode_linker_bind(value: &serde_json::Value) -> Result<String, Error> {
    let items = value
        .as_array()
        .ok_or_else(|| invalid("@linkerBind 需要陣列。".to_owned()))?;
    let mut calls = Vec::with_capacity(items.len());
    for (index, item) in items.iter().enumerate() {
        calls.push(crate::LinkerCall::from_json(item, index).map_err(invalid)?);
    }
    crate::LinkerCall::encode_bindings(&calls).map_err(invalid)
}

fn field_linker_bind(kwargs: &Kwargs) -> Result<Option<String>, Error> {
    let single = kwargs
        .get::<Option<Value>>("linker_call")?
        .filter(|v| !v.is_none() && !v.is_undefined());
    let multi = kwargs
        .get::<Option<Value>>("linker_bind")?
        .filter(|v| !v.is_none() && !v.is_undefined());
    match (single, multi) {
        (Some(_), Some(_)) => Err(invalid("linker_call 與 linker_bind 只能擇一".to_owned())),
        (Some(call), None) => {
            let parsed = crate::LinkerCall::from_json(&to_json(&call)?, 0).map_err(invalid)?;
            crate::LinkerCall::encode_bindings(&[parsed]).map(Some).map_err(invalid)
        }
        (None, Some(bindings)) => encode_linker_bind(&to_json(&bindings)?).map(Some),
        (None, None) => Ok(None),
    }
}

/// The interaction keywords shared by `cg_button` and `cg_link` (PHP `HasActionInteraction`).
fn interactions(kwargs: &Kwargs) -> Result<Attributes, Error> {
    let state_key = |key: &str| crate::button::validate_state_key(key).map_err(invalid);
    let mut attributes = Attributes::default();
    let mut writes = Vec::new();

    if let Some(key) = kwargs.get::<Option<&str>>("opens")? {
        state_key(key)?;
        writes.push(format!("{key}=true"));
    }
    if let Some(key) = kwargs.get::<Option<&str>>("closes")? {
        state_key(key)?;
        writes.push(format!("{key}=false"));
    }
    if let Some(map) = kwargs.get::<Option<Value>>("state_set")? {
        let entries = to_json(&map)?;
        let entries = entries
            .as_object()
            .filter(|entries| entries.len() == 1)
            .ok_or_else(|| invalid("state_set 要是只有一個 key 的物件，例如 {\"tab\": \"detail\"}".to_owned()))?;
        for (key, value) in entries {
            state_key(key)?;
            writes.push(format!("{key}={value}"));
        }
    }
    match writes.len() {
        0 => {}
        1 => attributes.set("data-state-set", writes.remove(0)),
        _ => return Err(invalid("opens、closes、state_set 只能擇一".to_owned())),
    }
    if let Some(key) = kwargs.get::<Option<&str>>("toggles")? {
        state_key(key)?;
        attributes.set("data-state-toggle", key);
    }
    let single = kwargs
        .get::<Option<Value>>("linker_call")?
        .filter(|v| !v.is_none() && !v.is_undefined());
    let multi = kwargs
        .get::<Option<Value>>("linker_bind")?
        .filter(|v| !v.is_none() && !v.is_undefined());
    match (single, multi) {
        (Some(_), Some(_)) => return Err(invalid("linker_call 與 linker_bind 只能擇一".to_owned())),
        (Some(call), None) => {
            let value = crate::LinkerCall::from_json(&to_json(&call)?, 0)
                .map_err(invalid)?
                .attribute_value()
                .map_err(invalid)?;
            attributes.set("data-linker-bind", value);
        }
        (None, Some(bindings)) => {
            attributes.set("data-linker-bind", encode_linker_bind(&to_json(&bindings)?)?);
        }
        (None, None) => {}
    }
    Ok(attributes)
}

fn invalid(message: String) -> Error {
    Error::new(ErrorKind::InvalidOperation, message)
}
