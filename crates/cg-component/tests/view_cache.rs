use std::path::PathBuf;

use cg_component::view_cache;
use laravel::view::minijinja::{AutoEscape, Environment};

fn environment() -> Environment<'static> {
    let mut environment = Environment::new();
    environment.set_auto_escape_callback(|_| AutoEscape::Html);
    cg_component::jinja::add_functions(&mut environment);
    environment
}

fn scratch(name: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!("cg-view-cache-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(directory.join("views/partials")).unwrap();
    directory
}

#[test]
fn cached_calls_render_the_same_markup_and_keep_arguments_apart() {
    let environment = environment();
    let render = |template: &str| environment.render_str(template, ()).unwrap();

    let first = render(r#"{{ cg_badge("Cached", color="success") }}"#);
    assert_eq!(render(r#"{{ cg_badge("Cached", color="success") }}"#), first);

    assert_ne!(render(r#"{{ cg_badge("Cached", color="danger") }}"#), first);
    assert!(render(r#"{{ cg_badge("<i>x</i>") }}"#).contains("&lt;i&gt;"));
    assert!(render(r#"{{ cg_badge("<i>x</i>"|safe) }}"#).contains("<i>x</i>"));
}

#[test]
fn random_ids_are_never_served_from_the_cache() {
    let environment = environment();
    let template = r#"{{ cg_tooltip("?", "Hint") }}"#;
    let first = environment.render_str(template, ()).unwrap();
    assert_ne!(environment.render_str(template, ()).unwrap(), first);
}

#[test]
fn view_cache_compiles_literal_calls_and_view_clear_removes_them() {
    let directory = scratch("compile");
    std::fs::write(
        directory.join("views/page.html"),
        r#"{% extends "layout" %}{{ cg_badge("Static", color="info") }} {{ cg_badge(label) }}"#,
    )
    .unwrap();
    std::fs::write(
        directory.join("views/partials/actions.html"),
        r#"{{- cg_button("Save", attrs={"class": "w-full", "data-x": "a}}b"}) -}} {{ cg_text_input("name", label="Name") }}"#,
    )
    .unwrap();
    let file = view_cache::path(&directory);

    let report = view_cache::compile(&directory.join("views"), &file, cg_component::jinja::add_functions).unwrap();

    assert_eq!((report.templates, report.calls, report.cached), (2, 4, 2));
    let compiled = std::fs::read_to_string(&file).unwrap();
    assert!(compiled.contains("Static") && compiled.contains("Save"), "{compiled}");
    assert!(
        !compiled.contains("Name"),
        "fields read old input, so they're never compiled"
    );

    assert!(view_cache::clear(&file).unwrap());
    assert!(!file.exists());
    assert!(!view_cache::clear(&file).unwrap());
}
