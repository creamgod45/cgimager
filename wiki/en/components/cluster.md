# Cluster

Pages sharing one navigation and rendering the active page.

| Category | Template function | Rust |
|---|---|---|
| Structure | `cg_cluster` | `cg_component::Cluster` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#cluster{rust}

## Template usage

```jinja
{{ cg_cluster(label="後台", pages=[{"title": "使用者"}, {"title": "設定"}], active="使用者") }}
```

Signature:

```text
cg_cluster(label=, pages=[{title, slug, url, schemas}], active=, slug=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<section class="cg-cluster" data-cluster="後台">
  <header class="cg-cluster__header">
    <h2 class="cg-cluster__title">後台</h2>
  </header>
  <nav class="cg-cluster__navigation" aria-label="後台">
    <a href="#使用者" aria-current="page" class="is-active" data-page-link="使用者">使用者</a>
    <a href="#設定" data-page-link="設定">設定</a>
  </nav>
  <div class="cg-cluster__page" data-active-page="使用者">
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
      </div>
    </main>
  </div>
</section>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `header` | `<header class="cg-cluster__header">` |
| `title` | `<h2 class="cg-cluster__title">` |
| `navigation` | `<nav class="cg-cluster__navigation">` |
| `page` | `<div class="cg-cluster__page">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#cluster-slots{rust}

```jinja
{{ cg_cluster(label="後台", pages=[{"title": "使用者"}, {"title": "設定"}], active="使用者", slots={"header": "p-4", "title": "text-lg font-semibold"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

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

### Page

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

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
