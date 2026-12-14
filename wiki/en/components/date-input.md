# DateInput

A native date and time input.

| Category | Template function | Rust |
|---|---|---|
| Form Fields | `cg_date_input` | `cg_component::DateInput` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#date-input{rust}

## Template usage

```jinja
{{ cg_date_input("birthday", label="生日", mode="date", max="2026-12-31") }}
```

Signature:

```text
cg_date_input(name, label=, mode=, value=, min=, max=, step=, autocomplete=, ...)
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-field" data-field="birthday">
  <label class="cg-field__label" for="cg-field-birthday">生日</label>
  <input class="cg-field__control cg-date-input" type="date" id="cg-field-birthday" name="birthday" max="2026-12-31" data-component="date-input">
</div>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `field` | `<div class="cg-field">` |
| `label` | `<label class="cg-field__label">` |
| `required` | `.cg-field__required` (not in the example above) |
| `control` | `<input class="cg-field__control">` |
| `help` | `.cg-field__help` (not in the example above) |
| `error` | `.cg-field__error` (not in the example above) |

<<< @/../crates/cg-component/tests/wiki_examples.rs#date-input-slots{rust}

```jinja
{{ cg_date_input("birthday", label="生日", mode="date", max="2026-12-31", slots={"field": "mb-6", "label": "text-lg font-semibold"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Validation errors & old input

Back on this page after a failed validation, the field shows its first error from the session on its own (an explicit `.error()` wins), and most fields refill the submitted value. With several forms on a page, use `.error_bag("name")`. See [Validation errors & old input](./form-errors).

## Methods

| Method |
|---|
| `DateInput::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.mode(mode: &str)` |
| `.value(value: impl Into<String>)` |
| `.min(min: impl Into<String>)` |
| `.max(max: impl Into<String>)` |
| `.step(step: impl Into<String>)` |
| `.autocomplete(autocomplete: impl Into<String>)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
