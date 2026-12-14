# Select

A native select, with multiple selection.

| Category | Template function | Rust |
|---|---|---|
| Form Fields | `cg_select` | `cg_component::Select` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#select{rust}

## Template usage

```jinja
{{ cg_select("role", label="角色", options=[{"value": "admin", "label": "管理員"}, {"value": "user", "label": "一般使用者"}], selected="user") }}
```

Signature:

```text
cg_select(name, label=, options=[], selected=, placeholder=, multiple=, ...)
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-field" data-field="role">
  <label class="cg-field__label" for="cg-field-role">角色</label>
  <select class="cg-field__control cg-select" id="cg-field-role" name="role" data-component="select">
    <option value="admin">管理員</option>
    <option value="user" selected>一般使用者</option>
  </select>
</div>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `field` | `<div class="cg-field">` |
| `label` | `<label class="cg-field__label">` |
| `required` | `.cg-field__required` (not in the example above) |
| `control` | `<select class="cg-field__control">` |
| `help` | `.cg-field__help` (not in the example above) |
| `error` | `.cg-field__error` (not in the example above) |

<<< @/../crates/cg-component/tests/wiki_examples.rs#select-slots{rust}

```jinja
{{ cg_select("role", label="角色", options=[{"value": "admin", "label": "管理員"}, {"value": "user", "label": "一般使用者"}], selected="user", slots={"field": "mb-6", "label": "text-lg font-semibold"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Validation errors & old input

Back on this page after a failed validation, the field shows its first error from the session on its own (an explicit `.error()` wins), and most fields refill the submitted value. With several forms on a page, use `.error_bag("name")`. See [Validation errors & old input](./form-errors).

## Methods

| Method |
|---|
| `Select::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.options(options: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)` |
| `.push_option(option: SelectOption)` |
| `.selected(value: impl Into<String>)` |
| `.selected_many(values: impl IntoIterator<Item = impl Into<String>>)` |
| `.placeholder(placeholder: impl Into<String>)` |
| `.multiple(multiple: bool)` |

### SelectOption

| Method |
|---|
| `SelectOption::item(value: impl Into<String>, label: impl Into<String>)` |
| `SelectOption::group(label: impl Into<String>, options: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
