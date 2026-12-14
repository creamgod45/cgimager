# ProgressBar

A linear progress bar.

| Category | Template function | Rust |
|---|---|---|
| Status | `cg_progress_bar` | `cg_component::ProgressBar` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#progress-bar{rust}

## Template usage

```jinja
{{ cg_progress_bar("上傳進度", value=60, show_value=true) }}
```

Signature:

```text
cg_progress_bar(label, value=, indeterminate=, min=, max=, show_value=, show_label=, suffix=, prefix=, color=, size=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-progress-bar-shell" data-component="progress-bar">
  <div class="cg-progress__heading">
    <span class="cg-progress__value">60%</span>
  </div>
  <div class="cg-progress-bar cg-progress-bar--primary cg-progress-bar--md" role="progressbar" aria-label="上傳進度" aria-valuemin="0" aria-valuemax="100" aria-valuenow="60" aria-valuetext="60%">
    <span class="cg-progress-bar__fill" style="width: 60%">
    </span>
  </div>
</div>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `heading` | `<div class="cg-progress__heading">` |
| `label` | `.cg-progress__label` (not in the example above) |
| `value` | `<span class="cg-progress__value">` |
| `track` | `<div class="cg-progress-bar">` |
| `fill` | `<span class="cg-progress-bar__fill">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#progress-bar-slots{rust}

```jinja
{{ cg_progress_bar("上傳進度", value=60, show_value=true, slots={"heading": "text-lg font-semibold", "value": "p-4"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

| Method |
|---|
| `ProgressBar::new(label: impl Into<String>)` |
| `.label(label: impl Into<String>)` |
| `.value(value: f64)` |
| `.indeterminate()` |
| `.range(min: f64, max: f64)` |
| `.show_value(show: bool)` |
| `.show_label(show: bool)` |
| `.unit(suffix: impl Into<String>, prefix: impl Into<String>)` |
| `.color(color: &str)` |
| `.size(size: &str)` |

### ProgressValue

| Method |
|---|
| `ProgressValue::new(label: impl Into<String>)` |
| `.set_range(min: f64, max: f64)` |
| `.resolve()` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
