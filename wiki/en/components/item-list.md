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

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `item` | `<li class="cg-list-item">` |
| `item-icon` | `.cg-list-item__icon` (not in the example above) |
| `item-body` | `<span class="cg-list-item__body">` |
| `item-content` | `<span class="cg-list-item__content">` |
| `item-label` | `<span class="cg-list-item__label">` |
| `item-description` | `<span class="cg-list-item__description">` |
| `item-meta` | `.cg-list-item__meta` (not in the example above) |

<<< @/../crates/cg-component/tests/wiki_examples.rs#item-list-slots{rust}

```jinja
{{ cg_item_list(items=[{"key": "a", "label": "第一項", "description": "說明文字"}, {"key": "b", "label": "第二項", "url": "/b"}], slots={"item": "p-4", "item-body": "p-4"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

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

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
