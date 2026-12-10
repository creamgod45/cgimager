# Link

A hyperlink styled like a button.

| Category | Template function | Rust |
|---|---|---|
| Actions | `cg_link` | `cg_component::Link` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#link{rust}

## Template usage

```jinja
{{ cg_link("說明文件", "/docs", new_tab=true) }}
```

Signature:

```text
cg_link(label, url, color=, size=, variant=, icon=, icon_position=, icon_only=, /// disabled=, target=, new_tab=, rel=, download=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<a class="cg-action cg-link cg-action--solid cg-action--primary cg-action--md" data-component="link" href="/docs" target="_blank" rel="noopener noreferrer">
  <span class="cg-action__label">說明文件</span>
</a>
```

## Methods

| Method |
|---|
| `Link::new(label: impl Into<Content>, url: impl Into<String>)` |
| `.color(color: Color)` |
| `.size(size: Size)` |
| `.variant(variant: Variant)` |
| `.icon(icon: impl Into<IconInput>)` |
| `.icon_position(position: IconPosition)` |
| `.icon_only(accessible_label: Option<&str>)` |
| `.disabled(disabled: bool)` |
| `.target(target: &str)` |
| `.new_tab(new_tab: bool)` |
| `.rel(relations: &str)` |
| `.download(filename: Option<&str>)` |
| `.state_set(key: &str, value: impl Into<serde_json::Value>)` |

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
