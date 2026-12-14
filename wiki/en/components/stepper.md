# Stepper

A progress tracker for multi-step flows.

| Category | Template function | Rust |
|---|---|---|
| Status | `cg_stepper` | `cg_component::Stepper` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#stepper{rust}

## Template usage

```jinja
{{ cg_stepper(steps=[{"key": "cart", "label": "購物車", "status": "complete"}, {"key": "pay", "label": "付款", "status": "current"}, {"key": "done", "label": "完成"}], active="pay") }}
```

Signature:

```text
cg_stepper(steps=[], label=, orientation=, active=, numbered=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<nav class="cg-stepper cg-stepper--horizontal" data-component="stepper" aria-label="流程進度">
  <ol class="cg-stepper__list">
    <li class="cg-step cg-step--complete" data-component="step" data-step="cart" data-status="complete">
      <span class="cg-step__content">
        <span class="cg-step__marker">
          <svg class="cg-icon cg-icon--sm" data-component="icon" data-icon="check" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" focusable="false" aria-hidden="true">
            <path d="M5 12.5l4 4L19 6.5" />
          </svg>
        </span>
        <span class="cg-step__text">
          <span class="cg-step__label">購物車</span>
        </span>
      </span>
      <span class="cg-step__connector" aria-hidden="true">
      </span>
    </li>
    <li class="cg-step cg-step--current" data-component="step" data-step="pay" data-status="current">
      <span class="cg-step__content" aria-current="step">
        <span class="cg-step__marker">2</span>
        <span class="cg-step__text">
          <span class="cg-step__label">付款</span>
        </span>
      </span>
      <span class="cg-step__connector" aria-hidden="true">
      </span>
    </li>
    <li class="cg-step cg-step--pending" data-component="step" data-step="done" data-status="pending">
      <span class="cg-step__content">
        <span class="cg-step__marker">3</span>
        <span class="cg-step__text">
          <span class="cg-step__label">完成</span>
        </span>
      </span>
    </li>
  </ol>
</nav>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `list` | `<ol class="cg-stepper__list">` |
| `step` | `<li class="cg-step">` |
| `marker` | `<span class="cg-step__marker">` |
| `dot` | `.cg-step__dot` (not in the example above) |
| `connector` | `<span class="cg-step__connector">` |
| `content` | `<span class="cg-step__content">` |
| `text` | `<span class="cg-step__text">` |
| `label` | `<span class="cg-step__label">` |
| `description` | `.cg-step__description` (not in the example above) |

<<< @/../crates/cg-component/tests/wiki_examples.rs#stepper-slots{rust}

```jinja
{{ cg_stepper(steps=[{"key": "cart", "label": "購物車", "status": "complete"}, {"key": "pay", "label": "付款", "status": "current"}, {"key": "done", "label": "完成"}], active="pay", slots={"list": "gap-3", "step": "p-4"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

| Method |
|---|
| `Stepper::new()` |
| `.steps(steps: impl IntoIterator<Item = Step>)` |
| `.push(step: Step)` |
| `.label(label: impl Into<String>)` |
| `.orientation(orientation: &str)` |
| `.active(key: impl Into<String>)` |
| `.numbered(numbered: bool)` |

### Step

| Method |
|---|
| `Step::new(key: impl Into<String>, label: impl Into<Content>)` |
| `.description(description: impl Into<String>)` |
| `.url(url: impl Into<String>)` |
| `.status(status: StepStatus)` |
| `.complete()` |
| `.current()` |
| `.error()` |
| `.disabled(disabled: bool)` |
| `.icon(icon: impl Into<IconInput>)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
