# Image

A responsive image, lazy loaded by default.

| Category | Template function | Rust |
|---|---|---|
| Primitives | `cg_image` | `cg_component::Image` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#image{rust}

## Template usage

```jinja
{{ cg_image("/images/cover.jpg", alt="商品封面", width=640, height=360, fit="cover") }}
```

Signature:

```text
cg_image(src, alt="", width=, height=, fit=, eager=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<img class="cg-image cg-image--cover" data-component="image" src="/images/cover.jpg" alt="商品封面" width="640" height="360" loading="lazy" decoding="async">
```

## Styling inner layers

This component has a single layer: add Tailwind classes with `class` (`attrs={"class": …}` in templates).

## Methods

| Method |
|---|
| `Image::new(source: impl Into<String>, alt: impl Into<String>)` |
| `.dimensions(width: Option<u32>, height: Option<u32>)` |
| `.fit(fit: &str)` |
| `.eager(eager: bool)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
