# Heading

A heading with an optional description.

| Category | Template function | Rust |
|---|---|---|
| Primitives | `cg_heading` | `cg_component::Heading` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#heading{rust}

## Template usage

```jinja
{{ cg_heading("訂單", level=2, description="近 30 天") }}
```

Signature:

```text
cg_heading(text, level=, size=, description=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<header class="cg-heading-group" data-component="heading-group">
  <h2 class="cg-heading cg-heading--xl" data-component="heading">訂單</h2>
  <p class="cg-heading__description">近 30 天</p>
</header>
```

## Methods

| Method |
|---|
| `Heading::new(content: impl Into<Content>)` |
| `.level(level: u8)` |
| `.size(size: &str)` |
| `.description(description: impl Into<String>)` |

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
