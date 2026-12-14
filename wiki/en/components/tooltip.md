# Tooltip

A hint shown on hover or focus.

| Category | Template function | Rust |
|---|---|---|
| Overlays | `cg_tooltip` | `cg_component::Tooltip` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#tooltip{rust}

## Template usage

```jinja
{{ cg_tooltip(cg_button("?"), "點我看說明", placement="top") }}
```

Signature:

```text
cg_tooltip(trigger, text, id=, placement=, delay=, offset=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<span class="cg-floating-root cg-tooltip-root" data-component="tooltip" data-floating="tooltip" data-floating-placement="top" data-floating-align="center" data-floating-offset="8" data-floating-delay="300">
  <button class="cg-action cg-button cg-action--solid cg-action--primary cg-action--md" data-component="button" type="button" aria-describedby="cg-tooltip-wCOA4KcpG9" data-floating-trigger="">
    <span class="cg-action__label">?</span>
  </button>
  <span class="cg-tooltip" id="cg-tooltip-wCOA4KcpG9" role="tooltip" data-floating-panel hidden>點我看說明</span>
</span>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `bubble` | `<span class="cg-tooltip">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#tooltip-slots{rust}

```jinja
{{ cg_tooltip(cg_button("?"), "點我看說明", placement="top", slots={"bubble": "p-4"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

| Method |
|---|
| `Tooltip::new(trigger: impl Component, content: impl Into<String>)` |
| `Tooltip::with_trigger_html(trigger: Html, content: impl Into<String>)` |
| `.id(id: impl Into<String>)` |
| `.placement(placement: &str)` |
| `.delay(milliseconds: u16)` |
| `.offset(pixels: u8)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
