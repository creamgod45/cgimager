# Avatar

A user avatar with an optional status dot.

| Category | Template function | Rust |
|---|---|---|
| Content | `cg_avatar` | `cg_component::Avatar` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#avatar{rust}

## Template usage

```jinja
{{ cg_avatar("王小明", initials="王", size="lg", status="online") }}
```

Signature:

```text
cg_avatar(name, src=, initials=, shape=, size=, status=, eager=, decorative=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<span class="cg-avatar cg-avatar--circle cg-avatar--lg" data-component="avatar" data-status="online">
  <span class="cg-avatar__initials" role="img" aria-label="王小明">王</span>
  <span class="cg-avatar__status cg-avatar__status--online" aria-hidden="true">
  </span>
  <span class="cg-visually-hidden">Status: online</span>
</span>
```

## Methods

| Method |
|---|
| `Avatar::new(name: impl Into<String>)` |
| `.source(source: impl Into<String>)` |
| `.initials(initials: impl Into<String>)` |
| `.shape(shape: &str)` |
| `.size(size: &str)` |
| `.status(status: &str)` |
| `.eager(eager: bool)` |
| `.decorative(decorative: bool)` |

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
