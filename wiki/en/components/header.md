# Header

A page header with brand and navigation.

| Category | Template function | Rust |
|---|---|---|
| Structure | `cg_header` | `cg_component::Header` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#header{rust}

## Template usage

```jinja
{{ cg_header(brand="Example", brand_url="/", sticky=true) }}
```

Signature:

```text
cg_header(brand=, brand_url=, variant=, sticky=, bordered=, compact=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<header class="cg-header cg-header--default cg-header--sticky cg-header--bordered" data-component="header">
  <div class="cg-header__inner">
    <a class="cg-header__brand" href="/">Example</a>
  </div>
</header>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `inner` | `<div class="cg-header__inner">` |
| `brand` | `<a class="cg-header__brand">` |
| `content` | `.cg-header__content` (not in the example above) |
| `actions` | `.cg-header__actions` (not in the example above) |

<<< @/../crates/cg-component/tests/wiki_examples.rs#header-slots{rust}

```jinja
{{ cg_header(brand="Example", brand_url="/", sticky=true, slots={"inner": "p-4", "brand": "p-4"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

| Method |
|---|
| `Header::new()` |
| `.brand(brand: impl Into<Content>, url: Option<&str>)` |
| `.push(component: impl Component)` |
| `.push_action(action: impl Component)` |
| `.variant(variant: &str)` |
| `.sticky(sticky: bool)` |
| `.bordered(bordered: bool)` |
| `.compact(compact: bool)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
