# ProgressIndicator

A circular progress indicator.

| Category | Template function | Rust |
|---|---|---|
| Status | `cg_progress_indicator` | `cg_component::ProgressIndicator` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#progress-indicator{rust}

## Template usage

```jinja
{{ cg_progress_indicator("完成度", value=75, show_value=true) }}
```

Signature:

```text
cg_progress_indicator(label, value=, min=, max=, show_value=, suffix=, prefix=, color=, size=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-progress-indicator cg-progress-indicator--primary cg-progress-indicator--md" data-component="progress-indicator" role="progressbar" aria-label="完成度" aria-valuemin="0" aria-valuemax="100" aria-valuenow="75" aria-valuetext="75%">
  <svg class="cg-progress-indicator__svg" viewBox="0 0 36 36" aria-hidden="true">
    <circle class="cg-progress-indicator__track" cx="18" cy="18" r="15.9155" fill="none" stroke-width="3">
  </circle>
  <circle class="cg-progress-indicator__value" cx="18" cy="18" r="15.9155" fill="none" stroke-width="3" stroke-dasharray="100" stroke-dashoffset="25">
</circle>
</svg>
<span class="cg-progress-indicator__text">75%</span>
</div>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `svg` | `<svg class="cg-progress-indicator__svg">` |
| `track` | `<circle class="cg-progress-indicator__track">` |
| `value` | `<circle class="cg-progress-indicator__value">` |
| `text` | `<span class="cg-progress-indicator__text">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#progress-indicator-slots{rust}

```jinja
{{ cg_progress_indicator("完成度", value=75, show_value=true, slots={"svg": "p-4", "track": "p-4"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

| Method |
|---|
| `ProgressIndicator::new(label: impl Into<String>)` |
| `.label(label: impl Into<String>)` |
| `.value(value: f64)` |
| `.range(min: f64, max: f64)` |
| `.show_value(show: bool)` |
| `.unit(suffix: impl Into<String>, prefix: impl Into<String>)` |
| `.color(color: &str)` |
| `.size(size: &str)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
