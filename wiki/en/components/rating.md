# Rating

A star rating.

| Category | Template function | Rust |
|---|---|---|
| Form Fields | `cg_rating` | `cg_component::Rating` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#rating{rust}

## Template usage

```jinja
{{ cg_rating("score", label="評分", max=5, value=4) }}
```

Signature:

```text
cg_rating(name, label=, max=, value=, show_value=, clearable=, ...)
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<fieldset class="cg-field cg-rating-field" data-component="rating" data-field="score" data-rating data-rating-max="5">
  <legend class="cg-field__label">評分</legend>
  <div class="cg-rating__row">
    <span class="cg-rating__stars">
      <input class="cg-rating__input" type="radio" id="cg-field-score-1" name="score" value="1" aria-label="1 / 5" data-rating-input>
      <label class="cg-rating__star is-filled" for="cg-field-score-1" aria-hidden="true" data-rating-star="1">★</label>
      <input class="cg-rating__input" type="radio" id="cg-field-score-2" name="score" value="2" aria-label="2 / 5" data-rating-input>
      <label class="cg-rating__star is-filled" for="cg-field-score-2" aria-hidden="true" data-rating-star="2">★</label>
      <input class="cg-rating__input" type="radio" id="cg-field-score-3" name="score" value="3" aria-label="3 / 5" data-rating-input>
      <label class="cg-rating__star is-filled" for="cg-field-score-3" aria-hidden="true" data-rating-star="3">★</label>
      <input class="cg-rating__input" type="radio" id="cg-field-score-4" name="score" value="4" checked aria-label="4 / 5" data-rating-input>
      <label class="cg-rating__star is-filled" for="cg-field-score-4" aria-hidden="true" data-rating-star="4">★</label>
      <input class="cg-rating__input" type="radio" id="cg-field-score-5" name="score" value="5" aria-label="5 / 5" data-rating-input>
      <label class="cg-rating__star" for="cg-field-score-5" aria-hidden="true" data-rating-star="5">★</label>
    </span>
    <output class="cg-rating__output" data-rating-output>4 / 5</output>
    <button type="button" class="cg-rating__clear" data-rating-clear aria-label="清除評分">×</button>
  </div>
</fieldset>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `field` | `<fieldset class="cg-field">` |
| `label` | `<legend class="cg-field__label">` |
| `required` | `.cg-field__required` (not in the example above) |
| `help` | `.cg-field__help` (not in the example above) |
| `error` | `.cg-field__error` (not in the example above) |
| `row` | `<div class="cg-rating__row">` |
| `stars` | `<span class="cg-rating__stars">` |
| `star` | `<label class="cg-rating__star">` |
| `input` | `<input class="cg-rating__input">` |
| `clear` | `<button class="cg-rating__clear">` |
| `output` | `<output class="cg-rating__output">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#rating-slots{rust}

```jinja
{{ cg_rating("score", label="評分", max=5, value=4, slots={"field": "mb-6", "label": "text-lg font-semibold"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Validation errors & old input

Back on this page after a failed validation, the field shows its first error from the session on its own (an explicit `.error()` wins), and most fields refill the submitted value. With several forms on a page, use `.error_bag("name")`. See [Validation errors & old input](./form-errors).

## Methods

| Method |
|---|
| `Rating::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.max(max: u8)` |
| `.value(value: u8)` |
| `.show_value(show: bool)` |
| `.clearable(clearable: bool)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
