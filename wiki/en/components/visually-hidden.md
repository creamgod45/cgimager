# VisuallyHidden

Text that only screen readers read.

| Category | Template function | Rust |
|---|---|---|
| Accessibility | `cg_visually_hidden` | `cg_component::VisuallyHidden` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#visually-hidden{rust}

## Template usage

```jinja
{{ cg_visually_hidden("螢幕閱讀器專用文字") }}
```

Signature:

```text
cg_visually_hidden(text, tag=, focusable=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<span class="cg-visually-hidden" data-component="visually-hidden">螢幕閱讀器專用文字</span>
```

## Styling inner layers

This component has a single layer: add Tailwind classes with `class` (`attrs={"class": …}` in templates).

## Methods

| Method |
|---|
| `VisuallyHidden::new(content: impl Into<Content>)` |
| `.tag(tag: &str)` |
| `.focusable(focusable: bool)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
