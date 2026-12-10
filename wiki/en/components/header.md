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

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
