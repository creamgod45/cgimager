# SkipLink

A link that lets keyboard users jump to the main content.

| Category | Template function | Rust |
|---|---|---|
| Accessibility | `cg_skip_link` | `cg_component::SkipLink` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#skip-link{rust}

## Template usage

```jinja
{{ cg_skip_link("main-content", label="跳到主要內容") }}
```

Signature:

```text
cg_skip_link(target, label=, position=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<a class="cg-skip-link cg-skip-link--start" data-component="skip-link" data-skip-link="main-content" href="#main-content">跳到主要內容</a>
```

## Styling inner layers

This component has a single layer: add Tailwind classes with `class` (`attrs={"class": …}` in templates).

## Methods

| Method |
|---|
| `SkipLink::new(target: &str)` |
| `.label(label: impl Into<Content>)` |
| `.position(position: &str)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
