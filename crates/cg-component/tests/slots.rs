use cg_component::{Card, Component, FileDrop, Modal, TextInput};
use laravel::view::minijinja::Environment;

fn environment() -> Environment<'static> {
    let mut environment = Environment::new();
    environment.set_auto_escape_callback(|_| laravel::view::minijinja::AutoEscape::Html);
    cg_component::jinja::add_functions(&mut environment);
    environment
}

fn render(template: &str) -> String {
    environment().render_str(template, ()).expect("template renders")
}

#[test]
fn slot_classes_land_on_the_inner_layers() {
    let html = Card::titled("Orders")
        .description("This week")
        .body("Hello")
        .slot_class("header", "px-6 bg-gray-50")
        .slot_class("title", "text-xl")
        .slot_class("header", "py-2")
        .render()
        .into_string();

    assert!(
        html.contains(r#"<div class="cg-card__header px-6 bg-gray-50 py-2">"#),
        "{html}"
    );
    assert!(html.contains(r#"<h3 class="cg-card__title text-xl">"#), "{html}");
    assert!(html.contains(r#"<div class="cg-card__description">"#), "{html}");
}

#[test]
fn markup_is_unchanged_without_slot_classes() {
    let card = Card::titled("Orders").body("Hello");

    assert_eq!(card.clone().slot_class("header", "  ").render(), card.render());
}

#[test]
fn a_nested_component_of_the_same_kind_keeps_its_own_layers() {
    let inner = Card::titled("Inner");
    let html = Card::titled("Outer")
        .push(inner)
        .slot_class("title", "text-xl")
        .render()
        .into_string();

    assert_eq!(html.matches("cg-card__title text-xl").count(), 1, "{html}");
    assert!(html.contains(r#"<h3 class="cg-card__title">Inner</h3>"#), "{html}");
}

#[test]
fn field_slots_reach_the_wrapper_label_and_help() {
    let html = TextInput::new("email", "Email")
        .helper_text("We never share it.")
        .slot_class("field", "mb-6")
        .slot_class("label", "font-bold")
        .slot_class("help", "text-xs")
        .class("rounded-none")
        .render()
        .into_string();

    assert!(html.contains(r#"class="cg-field mb-6""#), "{html}");
    assert!(html.contains("cg-field__label font-bold"), "{html}");
    assert!(html.contains("cg-field__help text-xs"), "{html}");
    assert!(html.contains("rounded-none"), "{html}");
}

#[test]
fn file_drop_takes_slots_without_root_attributes() {
    let html = FileDrop::new("files")
        .slot_class("zone", "border-dashed")
        .render()
        .into_string();

    assert!(html.contains("cg-filedrop-zone border-dashed"), "{html}");
}

#[test]
#[should_panic(expected = "Card 沒有內層 [heder]；可用：image, header")]
fn unknown_slots_panic_with_the_available_ones() {
    let _ = Card::new().slot_class("heder", "px-6");
}

#[test]
fn templates_take_a_slots_map() {
    assert_eq!(
        render(
            r#"{{ cg_modal("confirm", title="Confirm", slots={"panel": "max-w-lg", "title": ["text-lg", "font-bold"]}) }}"#
        ),
        Modal::new("confirm")
            .title("Confirm")
            .slot_class("panel", "max-w-lg")
            .slot_class("title", "text-lg font-bold")
            .render()
            .into_string(),
    );
    assert!(
        render(r#"{{ cg_text_input("email", label="Email", slots={"field": "mb-6"}) }}"#).contains("cg-field mb-6")
    );
    assert!(render(r#"{{ cg_file_drop("files", slots={"zone": "p-8"}) }}"#).contains("cg-filedrop-zone p-8"));
}

#[test]
fn templates_reject_unknown_or_malformed_slots() {
    let environment = environment();

    let error = environment
        .render_str(r#"{{ cg_card(title="x", slots={"heder": "px-6"}) }}"#, ())
        .unwrap_err();
    assert!(error.to_string().contains("Card 沒有內層 [heder]"), "{error}");

    let error = environment
        .render_str(r#"{{ cg_card(title="x", slots="px-6") }}"#, ())
        .unwrap_err();
    assert!(error.to_string().contains("slots 必須是 map"), "{error}");

    let error = environment
        .render_str(r#"{{ cg_icon("check", slots={"x": "y"}) }}"#, ())
        .unwrap_err();
    assert!(error.to_string().contains("Icon 沒有可加 class 的內層 [x]"), "{error}");
}

#[test]
fn the_hand_written_wiki_examples_work() {
    use cg_component::{Badge, Button};

    let badge = Badge::new("已付款")
        .icon("check")
        .slot_class("label", "tracking-wide")
        .slot_class("icon", "text-green-600")
        .render()
        .into_string();
    assert!(badge.contains("cg-badge__label tracking-wide"), "{badge}");
    assert!(badge.contains("text-green-600"), "{badge}");
    assert_eq!(
        render(r#"{{ cg_badge("已付款", icon="check", slots={"label": "tracking-wide", "icon": "text-green-600"}) }}"#),
        badge
    );

    let button = Button::new("儲存")
        .icon("check")
        .slot_class("label", "font-bold")
        .slot_class("icon", "size-5")
        .render()
        .into_string();
    assert!(button.contains("cg-action__label font-bold"), "{button}");
    assert_eq!(
        render(r#"{{ cg_button("儲存", icon="check", slots={"label": "font-bold", "icon": "size-5"}) }}"#),
        button
    );

    let card = Card::titled("訂單")
        .description("近 30 天")
        .slot_class("header", "px-6 bg-gray-50")
        .slot_class("title", "text-xl")
        .slot_class("header", "py-2")
        .render()
        .into_string();
    assert!(
        card.contains(r#"<div class="cg-card__header px-6 bg-gray-50 py-2">"#),
        "{card}"
    );
    assert!(
        render(
            r#"{{ cg_card(title="訂單", slots={"header": "px-6 bg-gray-50", "title": ["text-xl", "font-bold"]}) }}"#
        )
        .contains("cg-card__title text-xl font-bold")
    );
}
