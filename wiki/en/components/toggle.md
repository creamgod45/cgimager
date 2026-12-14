# Toggle

A toggle switch.

| Category | Template function | Rust |
|---|---|---|
| Form Fields | `cg_toggle` | `cg_component::Toggle` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#toggle{rust}

## Template usage

```jinja
{{ cg_toggle("notify", label="接收通知", checked=true, color="success") }}
```

Signature:

```text
cg_toggle(name, label=, value=, unchecked_value=, checked=, color=, size=, inline=, ...)
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-field cg-toggle-field" data-field="notify" data-toggle>
  <input type="hidden" name="notify" value="0">
  <div class="cg-toggle__row">
    <input class="cg-toggle__input" type="checkbox" id="cg-field-notify" name="notify" value="1" checked="" role="switch" data-component="toggle">
    <label class="cg-toggle__track cg-toggle__track--success cg-toggle__track--md" for="cg-field-notify" aria-hidden="true">
      <span class="cg-toggle__thumb">
      </span>
    </label>
    <label class="cg-field__label" for="cg-field-notify">接收通知</label>
  </div>
</div>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `field` | `<div class="cg-field">` |
| `label` | `<label class="cg-field__label">` |
| `required` | `.cg-field__required` (not in the example above) |
| `row` | `<div class="cg-toggle__row">` |
| `input` | `<input class="cg-toggle__input">` |
| `track` | `<label class="cg-toggle__track">` |
| `thumb` | `<span class="cg-toggle__thumb">` |
| `help` | `.cg-field__help` (not in the example above) |
| `error` | `.cg-field__error` (not in the example above) |

<<< @/../crates/cg-component/tests/wiki_examples.rs#toggle-slots{rust}

```jinja
{{ cg_toggle("notify", label="接收通知", checked=true, color="success", slots={"field": "mb-6", "label": "text-lg font-semibold"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Validation errors & old input

Back on this page after a failed validation, the field shows its first error from the session on its own (an explicit `.error()` wins), and most fields refill the submitted value. With several forms on a page, use `.error_bag("name")`. See [Validation errors & old input](./form-errors).

## Methods

| Method |
|---|
| `Toggle::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.value(value: impl Into<String>)` |
| `.unchecked_value(value: Option<String>)` |
| `.checked(checked: bool)` |
| `.color(color: &str)` |
| `.size(size: &str)` |
| `.inline(inline: bool)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
