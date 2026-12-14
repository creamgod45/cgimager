# Spinner

A spinning loading indicator.

| Category | Template function | Rust |
|---|---|---|
| Status | `cg_spinner` | `cg_component::Spinner` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#spinner{rust}

## Template usage

```jinja
{{ cg_spinner(size="lg") }}
```

Signature:

```text
cg_spinner(label="載入中", color=, size=, decorative=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<span class="cg-spinner cg-spinner--current cg-spinner--lg" data-component="spinner" role="status" aria-label="載入中">
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <circle class="cg-spinner__track" cx="12" cy="12" r="9" fill="none" stroke-width="3">
  </circle>
  <path class="cg-spinner__arc" d="M12 3a9 9 0 0 1 9 9" fill="none" stroke-width="3" stroke-linecap="round">
</path>
</svg>
</span>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `track` | `<circle class="cg-spinner__track">` |
| `arc` | `<path class="cg-spinner__arc">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#spinner-slots{rust}

```jinja
{{ cg_spinner(size="lg", slots={"track": "p-4", "arc": "p-4"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

| Method |
|---|
| `Spinner::new(label: impl Into<String>)` |
| `.color(color: &str)` |
| `.size(size: &str)` |
| `.decorative(decorative: bool)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
