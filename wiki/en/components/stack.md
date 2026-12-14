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

## Content in a call block

With many components inside, write the content in a `{% call %}…{% endcall %}` block; the output is the same as passing it as a parameter.

```jinja
{% call cg_stack(direction="row", gap="sm") %}
    {{ cg_button("儲存") }}
    {{ cg_button("取消", variant="ghost") }}
{% endcall %}
```

This component has no named slots: the whole block becomes its main content.

Rules and caveats: [Template functions & attributes](./templates#content-in-a-call-block).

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

## Styling inner layers

This component has a single layer: add Tailwind classes with `class` (`attrs={"class": …}` in templates).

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

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
