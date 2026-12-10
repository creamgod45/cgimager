# ItemList

A structured list with descriptions, links and icons.

| Category | Template function | Rust |
|---|---|---|
| Data | `cg_item_list` | `cg_component::ItemList` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#item-list{rust}

## Template usage

```jinja
{{ cg_item_list(items=[{"key": "a", "label": "第一項", "description": "說明文字"}, {"key": "b", "label": "第二項", "url": "/b"}]) }}
```

Signature:

```text
cg_item_list(items=[], ordered=, start=, spacing=, divided=, label=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<ul class="cg-item-list cg-item-list--md" data-component="item-list">
  <li class="cg-list-item" data-component="list-item" data-item="a">
    <span class="cg-list-item__content">
      <span class="cg-list-item__body">
        <span class="cg-list-item__label">第一項</span>
        <span class="cg-list-item__description">說明文字</span>
      </span>
    </span>
  </li>
  <li class="cg-list-item" data-component="list-item" data-item="b">
    <a class="cg-list-item__content" href="/b">
      <span class="cg-list-item__body">
        <span class="cg-list-item__label">第二項</span>
      </span>
    </a>
  </li>
</ul>
```

## Methods

| Method |
|---|
| `ItemList::new()` |
| `.items(items: impl IntoIterator<Item = ListItem>)` |
| `.push(item: ListItem)` |
| `.ordered(ordered: bool, start: u32)` |
| `.spacing(spacing: &str)` |
| `.divided(divided: bool)` |
| `.label(label: impl Into<String>)` |

### ListItem

| Method |
|---|
| `ListItem::new(key: impl Into<String>, label: impl Into<Content>)` |
| `.description(description: impl Into<Content>)` |
| `.meta(meta: impl Into<Content>)` |
| `.url(url: impl Into<String>)` |
| `.icon(icon: impl Into<IconInput>)` |
| `.current(current: bool)` |
| `.disabled(disabled: bool)` |

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
