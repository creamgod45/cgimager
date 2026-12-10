# TextInput

A single-line input; `input_type` picks text, email, number and so on.

| Category | Template function | Rust |
|---|---|---|
| Form Fields | `cg_text_input` | `cg_component::TextInput` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#text-input{rust}

## Template usage

```jinja
{{ cg_text_input("email", label="Email", type="email", placeholder="you@example.com") }}
```

Signature:

```text
cg_text_input(name, label=, type=, value=, placeholder=, autocomplete=, min=, max=, step=, min_length=, max_length=, input_mode=, ...)
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-field" data-field="email">
  <label class="cg-field__label" for="cg-field-email">Email</label>
  <input class="cg-field__control cg-text-input" type="email" id="cg-field-email" name="email" placeholder="you@example.com" data-component="text-input">
</div>
```

## Validation errors & old input

Back on this page after a failed validation, the field shows its first error from the session on its own (an explicit `.error()` wins), and most fields refill the submitted value. With several forms on a page, use `.error_bag("name")`. See [Validation errors & old input](./form-errors).

## Methods

| Method |
|---|
| `TextInput::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.input_type(input_type: &str)` |
| `.value(value: impl Into<String>)` |
| `.placeholder(placeholder: impl Into<String>)` |
| `.autocomplete(autocomplete: impl Into<String>)` |
| `.min(min: impl Into<String>)` |
| `.max(max: impl Into<String>)` |
| `.step(step: impl Into<String>)` |
| `.min_length(length: u32)` |
| `.max_length(length: u32)` |
| `.input_mode(mode: impl Into<String>)` |

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
