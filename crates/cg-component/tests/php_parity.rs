//! Rust components must produce the same HTML structure as the PHP package, so the shared CSS and
//! JavaScript keep working. The fixtures are copies of the PHP repository's visual snapshots
//! (`tests/Snapshots/ComponentShowcase/`); refresh them with `scripts/sync-php-assets.sh`.
//!
//! "Same structure" means the same element tree, tag names, attribute names and values, class
//! lists and text. Whitespace between tags and attribute order are ignored: Blade indents its
//! output, and neither affects CSS selectors or the JavaScript runtime.

use cg_component::{
    Accordion, AccordionItem, Alert, Avatar, Badge, BreadcrumbItem, Breadcrumbs, Button, ButtonGroup, Callout, Card,
    Carousel, CarouselSlide, Chart, ChartSeries, Checkbox, Color, ColorPicker, Combobox, ComboboxOption, Component,
    Content, DateInput, DatePicker, Drawer, DropdownMenu, FieldSet, File, FileUpload, Footer, Header, Heading, Hero,
    Icon, Image, ItemList, Label, Link, LinkerCall, ListItem, Modal, Navigation, NavigationItem, Pagination, Popover,
    ProgressBar, ProgressIndicator, Quote, RadioButton, Rating, RichTextEditor, SearchInput, SegmentedControl,
    SegmentedOption, Select, Separator, Size, Skeleton, SkipLink, Slider, Sound, Spinner, Stack, Step, Stepper, Tab,
    Table, TableColumn, TableRow, Tabs, TextArea, TextInput, Toast, Toggle, Tooltip, TreeNode, TreeView, Variant,
    Video, VisuallyHidden,
};
use scraper::{ElementRef, Html, Node, Selector};

#[test]
fn badges_match_the_php_overview_snapshot() {
    let cases = [
        ("Component", Color::Primary),
        ("Form / Actions / Entries", Color::Info),
        ("Page", Color::Warning),
        ("Cluster", Color::Success),
    ];

    for (label, color) in cases {
        let rust = Badge::new(label).color(color).render();

        assert_same_structure(&php_component("overview", "badge", label), rust.as_str());
    }
}

#[test]
fn the_default_badge_matches_the_php_catalog_snapshot() {
    let rust = Badge::new("Badge").render();

    assert_same_structure(&php_component("catalog", "badge", "Badge"), rust.as_str());
}

#[test]
fn icon_matches_the_php_overview_snapshot() {
    let rust = Icon::new("check").render();

    assert_same_structure(
        &php_selector("overview", r#"[data-component="icon"][data-icon="check"]"#),
        rust.as_str(),
    );
}

#[test]
fn alert_matches_the_php_overview_snapshot() {
    let rust = Alert::new("Catalog 已顯式註冊 61 個公開元件。")
        .title("Component → Schema → Page → Cluster")
        .success()
        .render();

    assert_same_structure(&php_selector("overview", r#"[data-component="alert"]"#), rust.as_str());
}

#[test]
fn stack_matches_the_php_overview_snapshot() {
    let rust = Stack::new()
        .direction("row")
        .gap("sm")
        .wrap(true)
        .push(Badge::new("Component").color(Color::Primary))
        .push(Badge::new("Form / Actions / Entries").color(Color::Info))
        .push(Badge::new("Page").color(Color::Warning))
        .push(Badge::new("Cluster").color(Color::Success))
        .render();

    assert_same_structure(&php_selector("overview", r#"[data-component="stack"]"#), rust.as_str());
}

#[test]
fn card_matches_the_php_overview_snapshot() {
    let stack = Stack::new()
        .direction("row")
        .gap("sm")
        .wrap(true)
        .push(Badge::new("Component").color(Color::Primary))
        .push(Badge::new("Form / Actions / Entries").color(Color::Info))
        .push(Badge::new("Page").color(Color::Warning))
        .push(Badge::new("Cluster").color(Color::Success));

    let rust = Card::titled("成熟框架的組合邊界")
        .description("最小元件保持單一職責，上層集合只負責型別、排序與生命週期。")
        .push(&stack)
        .render();

    assert_same_structure(&php_selector("overview", r#"[data-component="card"]"#), rust.as_str());
}

#[test]
fn progress_bar_matches_the_php_overview_snapshot() {
    let rust = ProgressBar::new("公開元件註冊完整度")
        .value(100.0)
        .color("success")
        .show_label(true)
        .render();

    assert_same_structure(
        &php_selector("overview", r#"[data-component="progress-bar"]"#),
        rust.as_str(),
    );
}

#[test]
fn field_set_and_all_fields_match_the_php_fields_snapshot() {
    let project_name = TextInput::new("project_name", Some(Content::from("專案名稱")))
        .placeholder("例如：Customer Portal")
        .required(true);
    let locale = Select::new("locale", Some(Content::from("預設語系")))
        .options([("zh-TW", "繁體中文"), ("en", "English")])
        .selected("zh-TW");
    let density = SegmentedControl::new("density", Some(Content::from("介面密度")))
        .options([("comfortable", "舒適"), ("compact", "緊湊")])
        .selected("comfortable")
        .block(true);
    let notifications = Toggle::new("notifications", Some(Content::from("啟用狀態通知"))).checked(true);
    let notes = TextArea::new("notes", Some(Content::from("備註"))).rows(3);

    assert_same_structure(
        &php_selector("fields", r#"[data-field="project_name"]"#),
        project_name.render().as_str(),
    );
    assert_same_structure(
        &php_selector("fields", r#"[data-field="locale"]"#),
        locale.render().as_str(),
    );
    assert_same_structure(
        &php_selector("fields", r#"[data-field="density"]"#),
        density.render().as_str(),
    );
    assert_same_structure(
        &php_selector("fields", r#"[data-field="notifications"]"#),
        notifications.render().as_str(),
    );
    assert_same_structure(
        &php_selector("fields", r#"[data-field="notes"]"#),
        notes.render().as_str(),
    );

    let fieldset = FieldSet::new("專案設定")
        .description("同一個 Form 可自由堆疊任意數量的 Field Component。")
        .description_id("cg-fieldset-0cc729b0d87c-description")
        .columns(2)
        .push(&project_name)
        .push(&locale)
        .push(&density)
        .push(&notifications)
        .push(&notes)
        .render();

    assert_same_structure(
        &php_selector("fields", r#"[data-component="field-set"]"#),
        fieldset.as_str(),
    );
}

#[test]
fn modal_matches_the_php_interactions_snapshot() {
    let rust = Modal::new("catalog-architecture")
        .title("互動仍是 opt-in")
        .description("只有明確宣告的元件才會掛載客戶端 state、Linker 或 renderBlade。")
        .body("靜態 Component 預設不建立伺服器 instance，也不產生額外請求。")
        .render();

    assert_same_structure(
        &php_selector("interactions", r#"[data-component="modal"]"#),
        rust.as_str(),
    );
}

#[test]
fn card_with_actions_matches_the_php_interactions_snapshot() {
    let rust = Card::titled("漸進增強互動")
        .description("Modal 開關使用原生按鈕與本地狀態。")
        .push_action(
            Button::new("查看互動邊界")
                .icon("info")
                .opens_modal("catalog-architecture"),
        )
        .render();

    assert_same_structure(
        &php_selector("interactions", r#"[data-component="card"]"#),
        rust.as_str(),
    );
}

#[test]
fn an_icon_button_matches_the_php_fields_snapshot() {
    let rust = Button::new("儲存設定").icon("check").render();

    assert_same_structure(&php_component("fields", "button", "儲存設定"), rust.as_str());
}

#[test]
fn a_state_button_matches_the_php_interactions_snapshot() {
    let rust = Button::new("查看互動邊界")
        .icon("info")
        .opens_modal("catalog-architecture")
        .render();

    assert_same_structure(&php_component("interactions", "button", "查看互動邊界"), rust.as_str());
}

#[test]
fn an_icon_only_button_matches_the_php_interactions_snapshot() {
    let rust = Button::new("關閉")
        .variant(Variant::Ghost)
        .color(Color::Neutral)
        .size(Size::Sm)
        .icon("x")
        .icon_only(None)
        .class("cg-modal-close")
        .closes_modal("catalog-architecture")
        .render();

    assert_same_structure(&php_component("interactions", "button", "關閉"), rust.as_str());
}

#[test]
fn all_61_components_render_with_expected_data_component_markers() {
    let trigger = Button::new("Open");

    let rendered: Vec<(&str, String)> = vec![
        ("badge", Badge::new("New").render().into_string()),
        ("heading", Heading::new("Title").level(2).render().into_string()),
        ("icon", Icon::new("check").render().into_string()),
        ("image", Image::new("/img/a.png", "Alt").render().into_string()),
        ("label", Label::new("Name").for_id("name").render().into_string()),
        ("separator", Separator::new().render().into_string()),
        ("stack", Stack::new().push(Badge::new("A")).render().into_string()),
        ("button", Button::new("Save").render().into_string()),
        (
            "button-group",
            ButtonGroup::new().push(Button::new("A")).render().into_string(),
        ),
        (
            "dropdown-menu",
            DropdownMenu::new("More")
                .push(Button::new("Edit"))
                .render()
                .into_string(),
        ),
        ("link", Link::new("Docs", "/docs").render().into_string()),
        (
            "checkbox",
            Checkbox::new("agree", Some(Content::from("Agree")))
                .render()
                .into_string(),
        ),
        (
            "color-picker",
            ColorPicker::new("brand", Some(Content::from("Color")))
                .render()
                .into_string(),
        ),
        (
            "combobox",
            Combobox::new("city", Some(Content::from("City")))
                .push_option(ComboboxOption::new("tpe", "Taipei"))
                .render()
                .into_string(),
        ),
        (
            "date-input",
            DateInput::new("dob", Some(Content::from("Date")))
                .render()
                .into_string(),
        ),
        (
            "date-picker",
            DatePicker::new("due", Some(Content::from("Due")))
                .render()
                .into_string(),
        ),
        (
            "file-upload",
            FileUpload::new("avatar", Some(Content::from("File")))
                .render()
                .into_string(),
        ),
        (
            "radio-button",
            RadioButton::new("plan", "pro", Some(Content::from("Pro")))
                .render()
                .into_string(),
        ),
        (
            "rating",
            Rating::new("score", Some(Content::from("Score")))
                .value(4)
                .render()
                .into_string(),
        ),
        (
            "rich-text-editor",
            RichTextEditor::new("body", Some(Content::from("Body")))
                .render()
                .into_string(),
        ),
        (
            "search-input",
            SearchInput::new("q", Some(Content::from("Search")))
                .render()
                .into_string(),
        ),
        (
            "segmented-control",
            SegmentedControl::new("view", Some(Content::from("View")))
                .push_option(SegmentedOption::new("grid", "Grid"))
                .render()
                .into_string(),
        ),
        (
            "select",
            Select::new("lang", Some(Content::from("Lang")))
                .options([("zh", "中文")])
                .render()
                .into_string(),
        ),
        (
            "slider",
            Slider::new("vol", Some(Content::from("Volume")))
                .value(50.0)
                .render()
                .into_string(),
        ),
        (
            "text-area",
            TextArea::new("bio", Some(Content::from("Bio"))).render().into_string(),
        ),
        (
            "text-input",
            TextInput::new("email", Some(Content::from("Email")))
                .render()
                .into_string(),
        ),
        (
            "toggle",
            Toggle::new("dark", Some(Content::from("Dark"))).render().into_string(),
        ),
        (
            "accordion",
            Accordion::new()
                .push(AccordionItem::new("q1", "Q1", "A1"))
                .render()
                .into_string(),
        ),
        (
            "chart",
            Chart::new("sales")
                .push_series(ChartSeries::new("rev", "Revenue"))
                .render()
                .into_string(),
        ),
        (
            "item-list",
            ItemList::new()
                .push(ListItem::new("i1", "Item 1"))
                .render()
                .into_string(),
        ),
        (
            "table",
            Table::new()
                .push_column(TableColumn::new("name", "Name"))
                .push_row(TableRow::new("r1").cell("name", "Alice"))
                .render()
                .into_string(),
        ),
        (
            "tabs",
            Tabs::new().push(Tab::new("t1", "Tab 1", "Body")).render().into_string(),
        ),
        (
            "tree-view",
            TreeView::new().push(TreeNode::new("n1", "Root")).render().into_string(),
        ),
        ("alert", Alert::new("Saved").render().into_string()),
        ("callout", Callout::new("Tip").render().into_string()),
        ("toast", Toast::new("Done").render().into_string()),
        (
            "breadcrumbs",
            Breadcrumbs::new()
                .push(BreadcrumbItem::new("home", "Home").url("/"))
                .render()
                .into_string(),
        ),
        (
            "navigation",
            Navigation::new()
                .push(NavigationItem::new("home", "Home").url("/"))
                .render()
                .into_string(),
        ),
        ("pagination", Pagination::new(1, 3, "/items").render().into_string()),
        (
            "progress-bar",
            ProgressBar::new("Upload").value(60.0).render().into_string(),
        ),
        (
            "progress-indicator",
            ProgressIndicator::new("Sync").value(75.0).render().into_string(),
        ),
        ("skeleton", Skeleton::new("Loading").render().into_string()),
        ("spinner", Spinner::new("Loading").render().into_string()),
        (
            "stepper",
            Stepper::new().push(Step::new("s1", "Step 1")).render().into_string(),
        ),
        ("avatar", Avatar::new("Alice").render().into_string()),
        ("card", Card::titled("Card").render().into_string()),
        (
            "carousel",
            Carousel::new()
                .push(CarouselSlide::new("s1", "Slide 1"))
                .render()
                .into_string(),
        ),
        (
            "file",
            File::new("report.pdf", "/files/report.pdf").render().into_string(),
        ),
        (
            "quote",
            Quote::new("Simplicity is prerequisite for reliability.")
                .render()
                .into_string(),
        ),
        ("sound", Sound::new("/audio/demo.mp3").render().into_string()),
        ("video", Video::new("/video/demo.mp4").render().into_string()),
        ("drawer", Drawer::new("filters").title("Filters").render().into_string()),
        ("modal", Modal::new("confirm").title("Confirm").render().into_string()),
        (
            "popover",
            Popover::new(&trigger, "Details").title("Info").render().into_string(),
        ),
        ("tooltip", Tooltip::new(&trigger, "Help").render().into_string()),
        (
            "field-set",
            FieldSet::new("Account")
                .push(TextInput::new("user", None))
                .render()
                .into_string(),
        ),
        ("footer", Footer::new().copyright("© 2026").render().into_string()),
        ("header", Header::new().brand("CG", Some("/")).render().into_string()),
        ("hero", Hero::new("Welcome").render().into_string()),
        ("skip-link", SkipLink::new("main").render().into_string()),
        ("visually-hidden", VisuallyHidden::new("Hidden").render().into_string()),
    ];

    assert_eq!(rendered.len(), 61);
    for (id, html) in rendered {
        assert!(!html.is_empty(), "component {id} rendered empty HTML");
        if id == "label" {
            assert!(
                html.contains(r#"class="cg-field__label""#),
                "component label missing expected class:\n{html}"
            );
        } else {
            assert!(
                html.contains(&format!(r#"data-component="{id}""#)),
                "component {id} missing data-component marker:\n{html}"
            );
        }
    }
}

#[test]
fn the_comparison_catches_differences() {
    let php = normalize(&php_component("catalog", "badge", "Badge"));

    for rust in [
        Badge::new("Badge").color(Color::Primary).render(),
        Badge::new("Badge").rounded(false).render(),
        Badge::new("Badge").icon("check").render(),
        Badge::new("Badges").render(),
        Badge::new("Badge").attribute("data-x", "1").render(),
    ] {
        assert_ne!(normalize(rust.as_str()), php, "{}", rust.as_str());
    }
}

#[test]
fn the_fixtures_are_the_snapshots_the_manifest_describes() {
    let manifest = std::fs::read_to_string(fixture_path("manifest.json")).expect("manifest.json");

    for page in ["overview", "fields", "interactions", "catalog"] {
        assert!(
            manifest.contains(&format!("\"{page}.html\"")),
            "manifest lists {page}.html"
        );
    }
}

/// The outer HTML of the first `data-component` element in a PHP snapshot whose label is `label`.
fn php_component(page: &str, component: &str, label: &str) -> String {
    let source = std::fs::read_to_string(fixture_path(&format!("{page}.html"))).expect("snapshot page");
    let document = Html::parse_fragment(&source);
    let selector = Selector::parse(&format!(r#"[data-component="{component}"]"#)).unwrap();

    document
        .select(&selector)
        .find(|element| {
            element
                .text()
                .collect::<String>()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                == label
        })
        .unwrap_or_else(|| panic!("no {component} labelled {label:?} in {page}.html"))
        .html()
}

fn php_selector(page: &str, css: &str) -> String {
    let source = std::fs::read_to_string(fixture_path(&format!("{page}.html"))).expect("snapshot page");
    let document = Html::parse_fragment(&source);
    let selector = Selector::parse(css).unwrap();

    document
        .select(&selector)
        .next()
        .unwrap_or_else(|| panic!("no element matching {css:?} in {page}.html"))
        .html()
}

fn assert_same_structure(php: &str, rust: &str) {
    let php = normalize(php);
    let rust = normalize(rust);

    assert_eq!(rust, php, "\nRust output differs from the PHP snapshot\n");
}

fn normalize(markup: &str) -> String {
    let fragment = Html::parse_fragment(markup);
    let root = fragment
        .root_element()
        .children()
        .find_map(ElementRef::wrap)
        .expect("markup has a root element");

    let mut lines = Vec::new();
    write_element(root, 0, &mut lines);
    lines.join("\n")
}

fn write_element(element: ElementRef<'_>, depth: usize, lines: &mut Vec<String>) {
    let mut attributes: Vec<(String, String)> = element
        .value()
        .attrs()
        .map(|(name, value)| {
            let value = if name == "class" {
                value.split_whitespace().collect::<Vec<_>>().join(" ")
            } else {
                value.to_owned()
            };
            (name.to_owned(), value)
        })
        .collect();
    attributes.sort();

    let attributes: String = attributes
        .iter()
        .map(|(name, value)| format!(" {name}={value:?}"))
        .collect();
    lines.push(format!(
        "{}<{}{attributes}>",
        "  ".repeat(depth),
        element.value().name()
    ));

    for child in element.children() {
        match child.value() {
            Node::Element(_) => write_element(ElementRef::wrap(child).unwrap(), depth + 1, lines),
            Node::Text(text) => {
                let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
                if !text.is_empty() {
                    lines.push(format!("{}{text:?}", "  ".repeat(depth + 1)));
                }
            }
            _ => {}
        }
    }
}

fn fixture_path(name: &str) -> String {
    format!("{}/tests/fixtures/php/{name}", env!("CARGO_MANIFEST_DIR"))
}

/// Rendered by the PHP package (`Button::make(..)->linkerCall(..)`, `Link::make(..)->opensModal(..)`).
#[test]
fn button_and_link_interactions_match_php() {
    let cases = [
        (
            r#"<button class="cg-action cg-button cg-action--solid cg-action--primary cg-action--md" data-linker-bind="[{&quot;call&quot;:&quot;destroy&quot;,&quot;on&quot;:&quot;click&quot;,&quot;args&quot;:&quot;id&quot;,&quot;prevent&quot;:true,&quot;confirm&quot;:{&quot;message&quot;:&quot;確定要刪除？&quot;}}]" data-component="button" type="button"><span class="cg-action__label ">刪除</span></button>"#,
            Button::new("刪除")
                .linker_call(LinkerCall::new("destroy").args("id").confirm("確定要刪除？"))
                .render()
                .into_string(),
        ),
        (
            r#"<button class="cg-action cg-button cg-action--solid cg-action--primary cg-action--md" data-linker-bind="[{&quot;call&quot;:&quot;save&quot;,&quot;on&quot;:&quot;dblclick&quot;,&quot;args&quot;:{&quot;a&quot;:1},&quot;extra&quot;:{&quot;x&quot;:&quot;y&quot;},&quot;debounce&quot;:300,&quot;prevent&quot;:false}]" data-component="button" type="button"><span class="cg-action__label ">存</span></button>"#,
            Button::new("存")
                .linker_call(
                    LinkerCall::new("save")
                        .args(serde_json::json!({ "a": 1 }))
                        .extra("x", "y")
                        .on("dblclick")
                        .debounce(300)
                        .prevent(false),
                )
                .render()
                .into_string(),
        ),
        (
            r##"<a class="cg-action cg-link cg-action--solid cg-action--primary cg-action--md" data-state-set="newTicket=true" data-component="link" href="#" target="_self"><span class="cg-action__label ">開</span></a>"##,
            Link::new("開", "#").opens_modal("newTicket").render().into_string(),
        ),
        (
            r#"<a class="cg-action cg-link cg-action--solid cg-action--primary cg-action--md" data-state-toggle="hint" data-linker-bind="[{&quot;call&quot;:&quot;ping&quot;,&quot;on&quot;:&quot;click&quot;,&quot;prevent&quot;:true}]" data-component="link" href="/x" target="_self"><span class="cg-action__label ">切</span></a>"#,
            Link::new("切", "/x")
                .state_toggle("hint")
                .linker_call("ping")
                .render()
                .into_string(),
        ),
    ];

    for (php, rust) in cases {
        assert_same_structure(php, &rust);
    }
}

#[test]
#[should_panic(expected = "@linkerBind 第 0 組的 call 不合法：bad-name")]
fn linker_call_rejects_what_php_rejects() {
    let _ = Button::new("x").linker_call("bad-name");
}
