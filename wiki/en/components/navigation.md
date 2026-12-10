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

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
