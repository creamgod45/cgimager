# Label

A form field label.

| Category | Template function | Rust |
|---|---|---|
| Primitives | `cg_label` | `cg_component::Label` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#label{rust}

## Template usage

```jinja
{{ cg_label("電子郵件", required=true) }}
```

Signature:

```text
cg_label(text, for=, required=, visually_hidden=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<label class="cg-field__label" for="email">
  電子郵件
  <span class="cg-field__required" aria-hidden="true">*</span>
</label>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `required` | `<span class="cg-field__required">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#label-slots{rust}

```jinja
{{ cg_label("電子郵件", required=true, slots={"required": "p-4"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

| Method |
|---|
| `Label::new(content: impl Into<Content>)` |
| `.for_id(id: impl Into<String>)` |
| `.required(required: bool)` |
| `.visually_hidden(hidden: bool)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
