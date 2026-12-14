# ButtonGroup

Groups related buttons.

| Category | Template function | Rust |
|---|---|---|
| Actions | `cg_button_group` | `cg_component::ButtonGroup` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#button-group{rust}

## Template usage

```jinja
{{ cg_button_group(items=[cg_button("上一頁"), cg_button("下一頁")], attached=true) }}
```

Signature:

```text
cg_button_group(items=[], orientation=, attached=, label=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-button-group cg-button-group--horizontal cg-button-group--attached" data-component="button-group" role="group">
  <button class="cg-action cg-button cg-action--solid cg-action--primary cg-action--md" data-component="button" type="button">
    <span class="cg-action__label">上一頁</span>
  </button>
  <button class="cg-action cg-button cg-action--solid cg-action--primary cg-action--md" data-component="button" type="button">
    <span class="cg-action__label">下一頁</span>
  </button>
</div>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `button` | `<button class="cg-action">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#button-group-slots{rust}

```jinja
{{ cg_button_group(items=[cg_button("上一頁"), cg_button("下一頁")], attached=true, slots={"button": "p-4"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

| Method |
|---|
| `ButtonGroup::new()` |
| `.push(action: impl Component)` |
| `.push_html(html: Html)` |
| `.orientation(orientation: &str)` |
| `.attached(attached: bool)` |
| `.label(label: impl Into<String>)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
