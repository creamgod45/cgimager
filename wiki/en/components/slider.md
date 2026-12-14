# Slider

A numeric range slider.

| Category | Template function | Rust |
|---|---|---|
| Form Fields | `cg_slider` | `cg_component::Slider` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#slider{rust}

## Template usage

```jinja
{{ cg_slider("volume", label="音量", min=0, max=100, value=40, show_value=true) }}
```

Signature:

```text
cg_slider(name, label=, min=, max=, step=, value=, show_value=, suffix=, prefix=, ...)
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-field" data-field="volume" data-slider>
  <div class="cg-slider__heading">
    <label class="cg-field__label" for="cg-field-volume">音量</label>
    <output class="cg-slider__output" for="cg-field-volume" data-slider-output data-prefix="" data-suffix="">40</output>
  </div>
  <input class="cg-slider" type="range" id="cg-field-volume" name="volume" min="0" max="100" step="1" value="40" aria-valuetext="40" style="--cg-slider-progress: 40%" data-component="slider" data-slider-prefix="" data-slider-suffix="">
</div>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `field` | `<div class="cg-field">` |
| `label` | `<label class="cg-field__label">` |
| `required` | `.cg-field__required` (not in the example above) |
| `help` | `.cg-field__help` (not in the example above) |
| `error` | `.cg-field__error` (not in the example above) |
| `heading` | `<div class="cg-slider__heading">` |
| `output` | `<output class="cg-slider__output">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#slider-slots{rust}

```jinja
{{ cg_slider("volume", label="音量", min=0, max=100, value=40, show_value=true, slots={"field": "mb-6", "label": "text-lg font-semibold"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Validation errors & old input

Back on this page after a failed validation, the field shows its first error from the session on its own (an explicit `.error()` wins), and most fields refill the submitted value. With several forms on a page, use `.error_bag("name")`. See [Validation errors & old input](./form-errors).

## Methods

| Method |
|---|
| `Slider::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.range(min: f64, max: f64)` |
| `.step(step: f64)` |
| `.value(value: f64)` |
| `.show_value(show: bool)` |
| `.unit(suffix: impl Into<String>, prefix: impl Into<String>)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
