# Pagination

Page links kept in the query string; works without JavaScript.

| Category | Template function | Rust |
|---|---|---|
| Navigation | `cg_pagination` | `cg_component::Pagination` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#pagination{rust}

## Template usage

```jinja
{{ cg_pagination(3, 10, "/orders") }}
```

Signature:

```text
cg_pagination(current_page, last_page, base_url, page_param=, on_each_side=, label=, show_summary=, hide_when_single_page=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<nav class="cg-pagination" data-component="pagination" role="navigation" aria-label="分頁導覽">
  <a class="cg-pagination__step" href="/orders?page=2" rel="prev">上一頁</a>
  <span class="cg-pagination__pages">
    <a class="cg-pagination__page" href="/orders?page=1">1</a>
    <a class="cg-pagination__page" href="/orders?page=2">2</a>
    <span class="cg-pagination__page is-current" aria-current="page">3</span>
    <a class="cg-pagination__page" href="/orders?page=4">4</a>
    <a class="cg-pagination__page" href="/orders?page=5">5</a>
    <span class="cg-pagination__ellipsis" aria-hidden="true">…</span>
    <a class="cg-pagination__page" href="/orders?page=10">10</a>
  </span>
  <span class="cg-pagination__summary">21–30 / 100</span>
  <a class="cg-pagination__step" href="/orders?page=4" rel="next">下一頁</a>
</nav>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `summary` | `<span class="cg-pagination__summary">` |
| `pages` | `<span class="cg-pagination__pages">` |
| `page` | `<a class="cg-pagination__page">` |
| `step` | `<a class="cg-pagination__step">` |
| `ellipsis` | `<span class="cg-pagination__ellipsis">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#pagination-slots{rust}

```jinja
{{ cg_pagination(3, 10, "/orders", slots={"summary": "text-sm text-gray-500", "pages": "gap-3"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## With the framework's paginator

A `laravel::pagination::Paginator` from a query's `paginate()` turns straight into the controls, with no page counts or summary to work out:

```rust
let orders = Order::query()
    .order_by(Order::id)
    .paginate(15)
    .await?
    .with_query_string();              // keep search and sort parameters across pages

let pagination = Pagination::from_paginator(&orders).render();
// the pages, the "16–30 / 100" summary and every page URL come from orders
```

In templates, pass the paginator you gave the view; the other parameters work as usual:

```jinja
{{ cg_pagination(orders) }}
{{ cg_pagination(orders, label="Order pages", on_each_side=1) }}
```

- URLs come from the paginator's own `url(page)`, so `with_query_string()`, `appends(..)`, `with_path(..)` and a custom page parameter carry over.
- It needs `paginate()`, which knows the page count. `simple_paginate()` and `cursor_paginate()` have no `last_page`, and templates return an error for them.
- With a paginator, don't also pass `last_page` or `base_url`; the `cg_pagination(current_page, last_page, base_url)` form is unchanged.

## Methods

| Method |
|---|
| `Pagination::new(current_page: u64, last_page: u64, base_url: impl Into<String>)` |
| `Pagination::from_paginator(paginator: &laravel::pagination::Paginator<T>)` |
| `.summary(from: u64, to: u64, total: u64)` |
| `.page_param(param: impl Into<String>)` |
| `.on_each_side(pages: u64)` |
| `.label(label: impl Into<String>)` |
| `.show_summary(show: bool)` |
| `.hide_when_single_page(hide: bool)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
