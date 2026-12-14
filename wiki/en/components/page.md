# Page

A titled page made of schemas; `schemas([...])` adds several at once.

| Category | Template function | Rust |
|---|---|---|
| Structure | `cg_page` | `cg_component::Page` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#page{rust}

## Template usage

```jinja
{{ cg_page(title="使用者", schemas=[cg_schema(items=[cg_badge("3 位使用者")])]) }}
```

Signature:

```text
cg_page(title=, schemas=[], slug=, url=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<main class="cg-page" data-page="使用者">
  <header class="cg-page__header">
    <h1 class="cg-page__title">使用者</h1>
  </header>
  <div class="cg-page__schemas">
    <div class="cg-schema cg-schema--entries" data-schema="entries">
      <span class="cg-badge cg-badge--neutral cg-badge--md cg-badge--rounded" data-component="badge">
        <span class="cg-badge__label">3 位使用者</span>
      </span>
    </div>
    <div class="cg-schema cg-schema--actions" role="group" data-schema="actions">
      <button class="cg-action cg-button cg-action--solid cg-action--primary cg-action--md" data-component="button" type="button">
        <span class="cg-action__label">新增</span>
      </button>
      <button class="cg-action cg-button cg-action--solid cg-action--primary cg-action--md" data-component="button" type="button">
        <span class="cg-action__label">匯出</span>
      </button>
    </div>
  </div>
</main>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `header` | `<header class="cg-page__header">` |
| `title` | `<h1 class="cg-page__title">` |
| `schemas` | `<div class="cg-page__schemas">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#page-slots{rust}

```jinja
{{ cg_page(title="使用者", schemas=[cg_schema(items=[cg_badge("3 位使用者")])], slots={"header": "p-4", "title": "text-lg font-semibold"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

| Method |
|---|
| `Page::new(title: impl Into<String>)` |
| `.schema(schema: Schema)` |
| `.schemas(schemas: impl IntoIterator<Item = Schema>)` |
| `.schema_html(html: Html)` |
| `.slug(slug: impl Into<String>)` |
| `.url(url: impl Into<String>)` |
| `.title()` |
| `.get_slug()` |

### Schema

| Method |
|---|
| `Schema::entries()` |
| `Schema::actions()` |
| `Schema::form()` |
| `.push(component: impl Component)` |
| `.push_html(html: Html)` |
| `.method(method: &str)` |
| `.action(action: &str)` |
| `.csrf(token: Option<&str>)` |
| `.multipart(multipart: bool)` |
| `.novalidate(novalidate: bool)` |

### Cluster

| Method |
|---|
| `Cluster::new(label: impl Into<String>)` |
| `.page(page: Page)` |
| `.pages(pages: impl IntoIterator<Item = Page>)` |
| `.slug(slug: impl Into<String>)` |
| `.active_page(slug: impl Into<String>)` |
| `.render_active_page(render: bool)` |
| `.find_page(slug: &str)` |
| `.get_slug()` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
