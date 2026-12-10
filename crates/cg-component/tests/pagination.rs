use cg_component::{Component, Pagination};
use laravel::pagination::Paginator;
use laravel::view::minijinja::{AutoEscape, Environment, Value};

fn render(template: &str, context: Value) -> Result<String, String> {
    let mut environment = Environment::new();
    environment.set_auto_escape_callback(|_| AutoEscape::Html);
    cg_component::jinja::add_functions(&mut environment);
    environment
        .render_str(template, context)
        .map_err(|error| error.to_string())
}

fn orders() -> Paginator<u32> {
    Paginator::new((16..=30).collect(), 100, 15, 2)
        .with_path("/orders")
        .appends([("q", "abc")])
}

#[test]
fn a_framework_paginator_becomes_the_controls() {
    let html = Pagination::from_paginator(&orders()).render().into_string();

    assert!(html.contains(r#"href="/orders?q=abc&amp;page=3""#), "{html}");
    assert!(html.contains(r#"href="/orders?q=abc&amp;page=1""#), "{html}");
    assert!(html.contains("16–30 / 100"), "{html}");
    assert_eq!(
        html,
        Pagination::new(2, 7, "/orders?q=abc")
            .summary(16, 30, 100)
            .render()
            .into_string()
    );
}

#[test]
fn an_empty_page_shows_a_zero_range() {
    let empty: Paginator<u32> = Paginator::new(Vec::new(), 0, 15, 1).with_path("/orders");
    let html = Pagination::from_paginator(&empty)
        .show_summary(true)
        .hide_when_single_page(false)
        .render()
        .into_string();
    assert!(html.contains("0–0 / 0"), "{html}");
}

#[test]
fn templates_take_the_paginator_passed_to_the_view() {
    let context =
        Value::from_serialize(laravel::view::minijinja::context! { orders => Value::from_serialize(orders()) });
    assert_eq!(
        render("{{ cg_pagination(orders, label=\"訂單分頁\") }}", context).unwrap(),
        Pagination::from_paginator(&orders())
            .label("訂單分頁")
            .render()
            .into_string()
    );
    assert_eq!(
        render(r#"{{ cg_pagination(3, 10, "/orders") }}"#, Value::UNDEFINED).unwrap(),
        Pagination::new(3, 10, "/orders").render().into_string()
    );
}

#[test]
fn templates_reject_paginators_without_pages_and_mixed_arguments() {
    // What a SimplePaginator serializes to: no last_page or total.
    let simple =
        laravel::view::minijinja::context! { current_page => 1, first_page_url => "/orders?page=1", per_page => 15 };
    let context = laravel::view::minijinja::context! { orders => simple };
    assert!(
        render("{{ cg_pagination(orders) }}", context)
            .unwrap_err()
            .contains("simple_paginate")
    );

    let context = laravel::view::minijinja::context! { orders => Value::from_serialize(orders()) };
    assert!(
        render(r#"{{ cg_pagination(orders, 3, "/x") }}"#, context)
            .unwrap_err()
            .contains("不要再給 last_page")
    );
    assert!(
        render("{{ cg_pagination(3) }}", Value::UNDEFINED)
            .unwrap_err()
            .contains("需要 (current_page, last_page, base_url)")
    );
}
