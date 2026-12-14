# FileUpload

A file upload field with type, count and size limits.

| Category | Template function | Rust |
|---|---|---|
| Form Fields | `cg_file_upload` | `cg_component::FileUpload` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#file-upload{rust}

## Template usage

```jinja
{{ cg_file_upload("avatar", label="頭像", accept="image/*", max_size_kb=2048) }}
```

Signature:

```text
cg_file_upload(name, label=, accept=, multiple=, capture=, max_files=, max_size_kb=, ...)
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-field cg-file-upload" data-field="avatar">
  <label class="cg-field__label" for="cg-field-avatar">頭像</label>
  <input class="cg-field__control cg-file-upload__control" type="file" id="cg-field-avatar" name="avatar" accept="image/*" data-max-size-kb="2048" data-component="file-upload">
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

<<< @/../crates/cg-component/tests/wiki_examples.rs#file-upload-slots{rust}

```jinja
{{ cg_file_upload("avatar", label="頭像", accept="image/*", max_size_kb=2048, slots={"field": "mb-6", "label": "text-lg font-semibold"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Validation errors & old input

Back on this page after a failed validation, the field shows its first error from the session on its own (an explicit `.error()` wins), and most fields refill the submitted value. With several forms on a page, use `.error_bag("name")`. See [Validation errors & old input](./form-errors).

## Methods

| Method |
|---|
| `FileUpload::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.accept(accept: impl Into<String>)` |
| `.multiple(multiple: bool)` |
| `.capture(capture: impl Into<String>)` |
| `.max_files(max: u32)` |
| `.max_size_kb(kb: u64)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
