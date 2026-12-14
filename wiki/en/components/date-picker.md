# DatePicker

A date picker with a calendar popup.

| Category | Template function | Rust |
|---|---|---|
| Form Fields | `cg_date_picker` | `cg_component::DatePicker` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#date-picker{rust}

## Template usage

```jinja
{{ cg_date_picker("start", label="開始日", value="2026-12-07", clearable=true) }}
```

Signature:

```text
cg_date_picker(name, label=, value=, min=, max=, display_format=, week_starts_on=, placeholder=, clearable=, ...)
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-field" data-field="start" data-date-picker data-date-picker-format="Y-m-d" data-date-picker-week-start="0" data-date-picker-month="2026-12" data-date-picker-readonly="false" data-date-picker-placeholder="選擇日期">
  <label class="cg-field__label" for="cg-field-start">開始日</label>
  <div class="cg-date-picker__control-wrap">
    <input class="cg-field__control cg-date-picker__native" type="date" id="cg-field-start" name="start" value="2026-12-07" data-component="date-picker" data-date-picker-value>
    <button type="button" class="cg-field__control cg-date-picker__trigger" id="cg-field-start-trigger" data-date-picker-trigger aria-haspopup="dialog" aria-expanded="false" aria-controls="cg-field-start-calendar" hidden>
      <span data-date-picker-display>2026-12-07</span>
      <span aria-hidden="true">▾</span>
    </button>
  </div>
  <div class="cg-date-picker__calendar" id="cg-field-start-calendar" data-date-picker-calendar role="dialog" aria-modal="false" aria-label="選擇日期" hidden>
    <div class="cg-date-picker__header">
      <button type="button" data-date-picker-previous aria-label="上一個月">‹</button>
      <strong data-date-picker-month-label aria-live="polite">
      </strong>
      <button type="button" data-date-picker-next aria-label="下一個月">›</button>
    </div>
    <div class="cg-date-picker__grid" data-date-picker-grid role="grid">
    </div>
    <button type="button" class="cg-date-picker__clear" data-date-picker-clear>清除日期</button>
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
| `control-wrap` | `<div class="cg-date-picker__control-wrap">` |
| `native` | `<input class="cg-date-picker__native">` |
| `trigger` | `<button class="cg-date-picker__trigger">` |
| `clear` | `<button class="cg-date-picker__clear">` |
| `calendar` | `<div class="cg-date-picker__calendar">` |
| `header` | `<div class="cg-date-picker__header">` |
| `grid` | `<div class="cg-date-picker__grid">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#date-picker-slots{rust}

```jinja
{{ cg_date_picker("start", label="開始日", value="2026-12-07", clearable=true, slots={"field": "mb-6", "label": "text-lg font-semibold"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Validation errors & old input

Back on this page after a failed validation, the field shows its first error from the session on its own (an explicit `.error()` wins), and most fields refill the submitted value. With several forms on a page, use `.error_bag("name")`. See [Validation errors & old input](./form-errors).

## Methods

| Method |
|---|
| `DatePicker::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.value(value: impl Into<String>)` |
| `.min(min: impl Into<String>)` |
| `.max(max: impl Into<String>)` |
| `.display_format(format: impl Into<String>)` |
| `.week_starts_on(day: u8)` |
| `.placeholder(placeholder: impl Into<String>)` |
| `.clearable(clearable: bool)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
