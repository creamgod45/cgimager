# Navigation

A main navigation menu that can nest.

| Category | Template function | Rust |
|---|---|---|
| Navigation | `cg_navigation` | `cg_component::Navigation` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#navigation{rust}

## Template usage

```jinja
{{ cg_navigation(items=[{"key": "home", "label": "首頁", "url": "/", "current": true}, {"key": "settings", "label": "設定", "url": "/settings"}]) }}
```

Signature:

```text
cg_navigation(items=[], label=, orientation=, single=, group_name=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<nav class="cg-navigation cg-navigation--vertical" data-component="navigation" aria-label="主要導覽">
  <ul class="cg-navigation__list" data-navigation-level="1">
    <li class="cg-navigation__item is-current" data-navigation-item="home">
      <a class="cg-navigation__link" href="/" aria-current="page">
        <span class="cg-navigation__text">
          <span class="cg-navigation__label">首頁</span>
        </span>
      </a>
    </li>
    <li class="cg-navigation__item" data-navigation-item="settings">
      <a class="cg-navigation__link" href="/settings">
        <span class="cg-navigation__text">
          <span class="cg-navigation__label">設定</span>
        </span>
      </a>
    </li>
  </ul>
</nav>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `list` | `<ul class="cg-navigation__list">` |
| `item` | `<li class="cg-navigation__item">` |
| `link` | `<a class="cg-navigation__link">` |
| `branch` | `.cg-navigation__branch` (not in the example above) |
| `summary` | `.cg-navigation__summary` (not in the example above) |
| `indicator` | `.cg-navigation__indicator` (not in the example above) |
| `text` | `<span class="cg-navigation__text">` |
| `label` | `<span class="cg-navigation__label">` |
| `description` | `.cg-navigation__description` (not in the example above) |
| `badge` | `.cg-navigation__badge` (not in the example above) |

<<< @/../crates/cg-component/tests/wiki_examples.rs#navigation-slots{rust}

```jinja
{{ cg_navigation(items=[{"key": "home", "label": "首頁", "url": "/", "current": true}, {"key": "settings", "label": "設定", "url": "/settings"}], slots={"list": "gap-3", "item": "p-4"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

| Method |
|---|
| `Navigation::new()` |
| `.items(items: impl IntoIterator<Item = NavigationItem>)` |
| `.push(item: NavigationItem)` |
| `.label(label: impl Into<String>)` |
| `.orientation(orientation: &str)` |
| `.single(single: bool)` |
| `.group_name(name: impl Into<String>)` |

### NavigationItem

| Method |
|---|
| `NavigationItem::new(key: impl Into<String>, label: impl Into<Content>)` |
| `.url(url: impl Into<String>)` |
| `.description(description: impl Into<String>)` |
| `.badge(badge: impl Into<Content>)` |
| `.icon(icon: impl Into<IconInput>)` |
| `.push(child: Self)` |
| `.children(children: impl IntoIterator<Item = Self>)` |
| `.current(current: bool)` |
| `.disabled(disabled: bool)` |
| `.expanded(expanded: bool)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
