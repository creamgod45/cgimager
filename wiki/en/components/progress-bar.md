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

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
