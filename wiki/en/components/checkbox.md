# Checkbox

A checkbox.

| Category | Template function | Rust |
|---|---|---|
| Form Fields | `cg_checkbox` | `cg_component::Checkbox` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#checkbox{rust}

## Template usage

```jinja
{{ cg_checkbox("agree", label="我同意服務條款", checked=true) }}
```

Signature:

```text
cg_checkbox(name, label=, value=, unchecked_value=, checked=, ...field kwargs)
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-field cg-choice-field" data-field="agree">
  <input type="hidden" name="agree" value="0">
  <div class="cg-choice-field__row">
    <input class="cg-choice-field__control cg-checkbox" type="checkbox" id="cg-field-agree" name="agree" value="1" checked="" data-component="checkbox">
    <label class="cg-field__label" for="cg-field-agree">我同意服務條款</label>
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

<<< @/../crates/cg-component/tests/wiki_examples.rs#checkbox-slots{rust}

```jinja
{{ cg_checkbox("agree", label="我同意服務條款", checked=true, slots={"field": "mb-6", "row": "gap-3"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Validation errors & old input

Back on this page after a failed validation, the field shows its first error from the session on its own (an explicit `.error()` wins), and most fields refill the submitted value. With several forms on a page, use `.error_bag("name")`. See [Validation errors & old input](./form-errors).

## Methods

| Method |
|---|
| `Checkbox::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.value(value: impl Into<String>)` |
| `.unchecked_value(value: Option<String>)` |
| `.checked(checked: bool)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
