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

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `image` | `.cg-avatar__image` (not in the example above) |
| `initials` | `<span class="cg-avatar__initials">` |
| `status` | `<span class="cg-avatar__status">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#avatar-slots{rust}

```jinja
{{ cg_avatar("王小明", initials="王", size="lg", status="online", slots={"initials": "p-4", "status": "text-sm text-gray-500"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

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

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
