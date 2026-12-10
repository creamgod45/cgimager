# Stack

A flex container that lays out its children.

| Category | Template function | Rust |
|---|---|---|
| Primitives | `cg_stack` | `cg_component::Stack` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#stack{rust}

## Template usage

```jinja
{{ cg_stack(items=[cg_badge("A"), cg_badge("B")], direction="row", gap="sm") }}
```

Signature:

```text
cg_stack(items=[], direction=, gap=, align=, justify=, wrap=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-stack cg-stack--row cg-stack--gap-sm cg-stack--align-stretch cg-stack--justify-start" data-component="stack">
  <span class="cg-badge cg-badge--neutral cg-badge--md cg-badge--rounded" data-component="badge">
    <span class="cg-badge__label">A</span>
  </span>
  <span class="cg-badge cg-badge--neutral cg-badge--md cg-badge--rounded" data-component="badge">
    <span class="cg-badge__label">B</span>
  </span>
</div>
```

## Methods

| Method |
|---|
| `Stack::new()` |
| `.push(component: impl Component)` |
| `.push_html(html: Html)` |
| `.children(items: impl IntoIterator<Item = Html>)` |
| `.direction(direction: &str)` |
| `.gap(gap: &str)` |
| `.align(align: &str)` |
| `.justify(justify: &str)` |
| `.wrap(wrap: bool)` |

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
