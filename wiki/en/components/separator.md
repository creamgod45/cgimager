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

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `line` | `<span class="cg-separator__line">` |
| `label` | `<span class="cg-separator__label">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#separator-slots{rust}

```jinja
{{ cg_separator(label="或", slots={"line": "p-4", "label": "text-lg font-semibold"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

| Method |
|---|
| `Separator::new()` |
| `Separator::labeled(label: impl Into<String>)` |
| `.orientation(orientation: &str)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
