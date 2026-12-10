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

## Methods

| Method |
|---|
| `Pagination::new(current_page: u64, last_page: u64, base_url: impl Into<String>)` |
| `.summary(from: u64, to: u64, total: u64)` |
| `.page_param(param: impl Into<String>)` |
| `.on_each_side(pages: u64)` |
| `.label(label: impl Into<String>)` |
| `.show_summary(show: bool)` |
| `.hide_when_single_page(hide: bool)` |

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
