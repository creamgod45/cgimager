# RadioButton

A radio button. Buttons sharing a `name` are exclusive.

| Category | Template function | Rust |
|---|---|---|
| Form Fields | `cg_radio_button` | `cg_component::RadioButton` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#radio-button{rust}

## Template usage

```jinja
{{ cg_radio_button("plan", "pro", label="專業版", checked=true) }}
```

Signature:

```text
cg_radio_button(name, value, label=, checked=, ...)
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-field cg-choice-field" data-field="plan">
  <div class="cg-choice-field__row">
    <input class="cg-choice-field__control cg-radio-button" type="radio" id="cg-field-plan" name="plan" value="pro" checked="" data-component="radio-button">
    <label class="cg-field__label" for="cg-field-plan">專業版</label>
  </div>
</div>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `field` | `<div class="cg-field">` |
| `row` | `<div class="cg-choice-field__row">` |
| `control` | `<input class="cg-choice-field__control">` |
| `help` | `.cg-field__help` (not in the example above) |
| `error` | `.cg-field__error` (not in the example above) |

<<< @/../crates/cg-component/tests/wiki_examples.rs#radio-button-slots{rust}

```jinja
{{ cg_radio_button("plan", "pro", label="專業版", checked=true, slots={"field": "mb-6", "row": "gap-3"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Validation errors & old input

Back on this page after a failed validation, the field shows its first error from the session on its own (an explicit `.error()` wins), and most fields refill the submitted value. With several forms on a page, use `.error_bag("name")`. See [Validation errors & old input](./form-errors).

## Methods

| Method |
|---|
| `RadioButton::new(name: impl Into<String>, value: impl Into<String>, label: impl IntoLabel)` |
| `.checked(checked: bool)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
