# Breadcrumbs

A breadcrumb trail.

| Category | Template function | Rust |
|---|---|---|
| Navigation | `cg_breadcrumbs` | `cg_component::Breadcrumbs` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#breadcrumbs{rust}

## Template usage

```jinja
{{ cg_breadcrumbs(items=[{"key": "home", "label": "首頁", "url": "/"}, {"key": "orders", "label": "訂單", "current": true}]) }}
```

Signature:

```text
cg_breadcrumbs(items=[], label=, separator=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<nav class="cg-breadcrumbs" data-component="breadcrumbs" aria-label="麵包屑導覽">
  <ol class="cg-breadcrumbs__list">
    <li class="cg-breadcrumbs__item">
      <a class="cg-breadcrumbs__link" href="/">
        <span>首頁</span>
      </a>
    </li>
    <li class="cg-breadcrumbs__item">
      <span class="cg-breadcrumbs__separator" aria-hidden="true">/</span>
      <span class="cg-breadcrumbs__current" aria-current="page">
        <span>訂單</span>
      </span>
    </li>
  </ol>
</nav>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `list` | `<ol class="cg-breadcrumbs__list">` |
| `item` | `<li class="cg-breadcrumbs__item">` |
| `link` | `<a class="cg-breadcrumbs__link">` |
| `current` | `<span class="cg-breadcrumbs__current">` |
| `separator` | `<span class="cg-breadcrumbs__separator">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#breadcrumbs-slots{rust}

```jinja
{{ cg_breadcrumbs(items=[{"key": "home", "label": "首頁", "url": "/"}, {"key": "orders", "label": "訂單", "current": true}], slots={"list": "gap-3", "item": "p-4"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

| Method |
|---|
| `Breadcrumbs::new()` |
| `.items(items: impl IntoIterator<Item = BreadcrumbItem>)` |
| `.push(item: BreadcrumbItem)` |
| `.label(label: impl Into<String>)` |
| `.separator(separator: impl Into<Content>)` |

### BreadcrumbItem

| Method |
|---|
| `BreadcrumbItem::new(key: impl Into<String>, label: impl Into<Content>)` |
| `.url(url: impl Into<String>)` |
| `.icon(icon: impl Into<IconInput>)` |
| `.current(current: bool)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
