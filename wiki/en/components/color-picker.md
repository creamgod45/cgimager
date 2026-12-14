# ColorPicker

A color picker with optional presets.

| Category | Template function | Rust |
|---|---|---|
| Form Fields | `cg_color_picker` | `cg_component::ColorPicker` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#color-picker{rust}

## Template usage

```jinja
{{ cg_color_picker("color", label="主題色", value="#3b82f6", presets=["#3b82f6", "#10b981"]) }}
```

Signature:

```text
cg_color_picker(name, label=, value=, presets=, show_text=, uppercase=, ...field kwargs)
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-field" data-field="color" data-color-picker data-color-uppercase="false">
  <label class="cg-field__label" for="cg-field-color">主題色</label>
  <div class="cg-color-picker__row">
    <input class="cg-color-picker__control" type="color" id="cg-field-color" value="#3b82f6" data-component="color-picker" data-color-control>
    <input type="hidden" name="color" value="#3b82f6" data-color-value>
    <input type="text" class="cg-field__control cg-color-picker__text" value="#3b82f6" inputmode="text" autocomplete="off" aria-label="色碼" pattern="#[0-9A-Fa-f]{6}" maxlength="7" data-color-text>
  </div>
  <div class="cg-color-picker__presets" aria-label="預設色彩">
    <button type="button" class="cg-color-picker__preset is-selected" style="--cg-preset-color: #3b82f6" data-color-preset="#3b82f6" aria-label="使用色彩 #3b82f6">
    </button>
    <button type="button" class="cg-color-picker__preset" style="--cg-preset-color: #10b981" data-color-preset="#10b981" aria-label="使用色彩 #10b981">
    </button>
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
| `control` | `<input class="cg-field__control">` |
| `help` | `.cg-field__help` (not in the example above) |
| `error` | `.cg-field__error` (not in the example above) |
| `row` | `<div class="cg-color-picker__row">` |
| `control` | `<input class="cg-color-picker__control">` |
| `text` | `<input class="cg-color-picker__text">` |
| `presets` | `<div class="cg-color-picker__presets">` |
| `preset` | `<button class="cg-color-picker__preset">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#color-picker-slots{rust}

```jinja
{{ cg_color_picker("color", label="主題色", value="#3b82f6", presets=["#3b82f6", "#10b981"], slots={"field": "mb-6", "label": "text-lg font-semibold"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Validation errors & old input

Back on this page after a failed validation, the field shows its first error from the session on its own (an explicit `.error()` wins), and most fields refill the submitted value. With several forms on a page, use `.error_bag("name")`. See [Validation errors & old input](./form-errors).

## Methods

| Method |
|---|
| `ColorPicker::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.value(hex: &str)` |
| `.presets(presets: impl IntoIterator<Item = impl Into<String>>)` |
| `.show_text(show: bool)` |
| `.uppercase(uppercase: bool)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
