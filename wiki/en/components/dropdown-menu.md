# DropdownMenu

A dropdown built on native `<details>`; it opens without JavaScript.

| Category | Template function | Rust |
|---|---|---|
| Actions | `cg_dropdown_menu` | `cg_component::DropdownMenu` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#dropdown-menu{rust}

## Template usage

```jinja
{{ cg_dropdown_menu("更多", items=[cg_link("編輯", "/orders/1/edit"), cg_link("刪除", "/orders/1/delete")]) }}
```

Signature:

```text
cg_dropdown_menu(label, items=[], color=, size=, variant=, icon=, icon_position=, /// disabled=, placement=, width=, open=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<details class="cg-dropdown cg-dropdown--start cg-dropdown--md" data-component="dropdown-menu">
  <summary class="cg-action cg-dropdown-trigger cg-action--outline cg-action--neutral cg-action--md">
    <span class="cg-action__label">更多</span>
    <svg class="cg-icon cg-icon--sm" data-component="icon" data-icon="chevron-down" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" focusable="false" aria-hidden="true">
      <path d="m6 9 6 6 6-6" />
    </svg>
  </summary>
  <div class="cg-dropdown__panel">
    <div class="cg-dropdown__item">
      <a class="cg-action cg-link cg-action--solid cg-action--primary cg-action--md" data-component="link" href="/orders/1/edit" target="_self">
        <span class="cg-action__label">編輯</span>
      </a>
    </div>
    <div class="cg-dropdown__item">
      <a class="cg-action cg-link cg-action--solid cg-action--primary cg-action--md" data-component="link" href="/orders/1/delete" target="_self">
        <span class="cg-action__label">刪除</span>
      </a>
    </div>
  </div>
</details>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `trigger` | `<summary class="cg-dropdown-trigger">` |
| `panel` | `<div class="cg-dropdown__panel">` |
| `item` | `<div class="cg-dropdown__item">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#dropdown-menu-slots{rust}

```jinja
{{ cg_dropdown_menu("更多", items=[cg_link("編輯", "/orders/1/edit"), cg_link("刪除", "/orders/1/delete")], slots={"trigger": "p-4", "panel": "p-4"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

| Method |
|---|
| `DropdownMenu::new(label: impl Into<Content>)` |
| `.push(action: impl Component)` |
| `.push_html(html: Html)` |
| `.color(color: Color)` |
| `.size(size: Size)` |
| `.variant(variant: Variant)` |
| `.icon(icon: impl Into<IconInput>)` |
| `.without_icon()` |
| `.icon_position(position: IconPosition)` |
| `.disabled(disabled: bool)` |
| `.placement(placement: &str)` |
| `.width(width: &str)` |
| `.open(open: bool)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
