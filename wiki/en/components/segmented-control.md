# SegmentedControl

A segmented single-choice control.

| Category | Template function | Rust |
|---|---|---|
| Form Fields | `cg_segmented_control` | `cg_component::SegmentedControl` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#segmented-control{rust}

## Template usage

```jinja
{{ cg_segmented_control("view", label="檢視", options=[{"value": "list", "label": "清單"}, {"value": "grid", "label": "格狀"}], selected="list") }}
```

Signature:

```text
cg_segmented_control(name, label=, options=[], selected=, size=, block=, ...)
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<fieldset class="cg-field cg-segmented-control" data-field="view" data-component="segmented-control">
  <legend class="cg-segmented-control__legend">檢視</legend>
  <div class="cg-segmented-control__group cg-segmented-control__group--md">
    <div class="cg-segmented-control__option">
      <input class="cg-segmented-control__input" type="radio" id="cg-field-view-0" name="view" value="list" checked="" data-segmented-option>
      <label for="cg-field-view-0" class="cg-segmented-control__label">清單</label>
    </div>
    <div class="cg-segmented-control__option">
      <input class="cg-segmented-control__input" type="radio" id="cg-field-view-1" name="view" value="grid" data-segmented-option>
      <label for="cg-field-view-1" class="cg-segmented-control__label">格狀</label>
    </div>
  </div>
</fieldset>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `field` | `<fieldset class="cg-field">` |
| `legend` | `<legend class="cg-segmented-control__legend">` |
| `group` | `<div class="cg-segmented-control__group">` |
| `option` | `<div class="cg-segmented-control__option">` |
| `input` | `<input class="cg-segmented-control__input">` |
| `label` | `<label class="cg-segmented-control__label">` |
| `help` | `.cg-field__help` (not in the example above) |
| `error` | `.cg-field__error` (not in the example above) |

<<< @/../crates/cg-component/tests/wiki_examples.rs#segmented-control-slots{rust}

```jinja
{{ cg_segmented_control("view", label="檢視", options=[{"value": "list", "label": "清單"}, {"value": "grid", "label": "格狀"}], selected="list", slots={"field": "mb-6", "legend": "text-lg font-semibold"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Validation errors & old input

Back on this page after a failed validation, the field shows its first error from the session on its own (an explicit `.error()` wins), and most fields refill the submitted value. With several forms on a page, use `.error_bag("name")`. See [Validation errors & old input](./form-errors).

## Methods

| Method |
|---|
| `SegmentedControl::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.options(options: impl IntoIterator<Item = (impl Into<String>, impl Into<Content>)` |
| `.push_option(option: SegmentedOption)` |
| `.selected(value: impl Into<String>)` |
| `.size(size: &str)` |
| `.block(block: bool)` |

### SegmentedOption

| Method |
|---|
| `SegmentedOption::new(value: impl Into<String>, label: impl Into<Content>)` |
| `.disabled(disabled: bool)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
