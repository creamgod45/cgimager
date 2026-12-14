# Skeleton

A loading skeleton placeholder.

| Category | Template function | Rust |
|---|---|---|
| Status | `cg_skeleton` | `cg_component::Skeleton` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#skeleton{rust}

## Template usage

```jinja
{{ cg_skeleton(lines=3) }}
```

Signature:

```text
cg_skeleton(label="載入中", shape=, animation=, width=, height=, lines=, decorative=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-skeleton cg-skeleton--text cg-skeleton--pulse" data-component="skeleton" role="status" aria-label="載入中" aria-busy="true">
  <span class="cg-skeleton__block" aria-hidden="true" style="width: 100%; height: 1rem">
  </span>
  <span class="cg-skeleton__block" aria-hidden="true" style="width: 100%; height: 1rem">
  </span>
  <span class="cg-skeleton__block" aria-hidden="true" style="width: 75%; height: 1rem">
  </span>
</div>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `block` | `<span class="cg-skeleton__block">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#skeleton-slots{rust}

```jinja
{{ cg_skeleton(lines=3, slots={"block": "p-4"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

| Method |
|---|
| `Skeleton::new(label: impl Into<String>)` |
| `.shape(shape: &str)` |
| `.animation(animation: &str)` |
| `.dimensions(width: &str, height: Option<&str>)` |
| `.lines(lines: u8)` |
| `.decorative(decorative: bool)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
