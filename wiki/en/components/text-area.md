# TextArea

A multi-line text input.

| Category | Template function | Rust |
|---|---|---|
| Form Fields | `cg_text_area` | `cg_component::TextArea` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#text-area{rust}

## Template usage

```jinja
{{ cg_text_area("note", label="備註", rows=4, max_length=200) }}
```

Signature:

```text
cg_text_area(name, label=, value=, placeholder=, rows=, min_length=, max_length=, ...)
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-field" data-field="note">
  <label class="cg-field__label" for="cg-field-note">備註</label>
  <textarea class="cg-field__control cg-text-area" id="cg-field-note" name="note" rows="4" maxlength="200" data-component="text-area">
  </textarea>
</div>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `field` | `<div class="cg-field">` |
| `label` | `<label class="cg-field__label">` |
| `required` | `.cg-field__required` (not in the example above) |
| `control` | `<textarea class="cg-field__control">` |
| `help` | `.cg-field__help` (not in the example above) |
| `error` | `.cg-field__error` (not in the example above) |

<<< @/../crates/cg-component/tests/wiki_examples.rs#text-area-slots{rust}

```jinja
{{ cg_text_area("note", label="備註", rows=4, max_length=200, slots={"field": "mb-6", "label": "text-lg font-semibold"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Validation errors & old input

Back on this page after a failed validation, the field shows its first error from the session on its own (an explicit `.error()` wins), and most fields refill the submitted value. With several forms on a page, use `.error_bag("name")`. See [Validation errors & old input](./form-errors).

## Methods

| Method |
|---|
| `TextArea::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.value(value: impl Into<String>)` |
| `.placeholder(placeholder: impl Into<String>)` |
| `.rows(rows: u32)` |
| `.min_length(length: u32)` |
| `.max_length(length: u32)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
