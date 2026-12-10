# Separator

A horizontal or vertical divider, optionally labelled.

| Category | Template function | Rust |
|---|---|---|
| Primitives | `cg_separator` | `cg_component::Separator` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#separator{rust}

## Template usage

```jinja
{{ cg_separator(label="或") }}
```

Signature:

```text
cg_separator(label=, orientation=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-separator cg-separator--labeled" data-component="separator" role="separator" aria-orientation="horizontal">
  <span class="cg-separator__line" aria-hidden="true">
  </span>
  <span class="cg-separator__label">或</span>
  <span class="cg-separator__line" aria-hidden="true">
  </span>
</div>
```

## Methods

| Method |
|---|
| `Separator::new()` |
| `Separator::labeled(label: impl Into<String>)` |
| `.orientation(orientation: &str)` |

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
