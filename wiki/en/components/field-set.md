# FieldSet

Wraps related fields in a group with a legend.

| Category | Template function | Rust |
|---|---|---|
| Structure | `cg_field_set` | `cg_component::FieldSet` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#field-set{rust}

## Template usage

```jinja
{{ cg_field_set("聯絡方式", items=[cg_text_input("email", label="Email")]) }}
```

Signature:

```text
cg_field_set(legend, items=[], description=, description_id=, disabled=, hide_legend=, columns=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Content in a call block

With many components inside, write the content in a `{% call %}…{% endcall %}` block; the output is the same as passing it as a parameter.

```jinja
{% call cg_field_set("聯絡方式") %}
    {{ cg_text_input("phone", label="電話") }}
    {{ cg_text_input("email", label="電子郵件", type="email") }}
{% endcall %}
```

This component has no named slots: the whole block becomes its main content.

Rules and caveats: [Template functions & attributes](./templates#content-in-a-call-block).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<fieldset class="cg-fieldset cg-fieldset--columns-1" data-component="field-set">
  <legend class="cg-fieldset__legend">聯絡方式</legend>
  <div class="cg-fieldset__content">
    <div class="cg-field" data-field="email">
      <label class="cg-field__label" for="cg-field-email">Email</label>
      <input class="cg-field__control cg-text-input" type="text" id="cg-field-email" name="email" data-component="text-input">
    </div>
  </div>
</fieldset>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `legend` | `<legend class="cg-fieldset__legend">` |
| `description` | `.cg-fieldset__description` (not in the example above) |
| `content` | `<div class="cg-fieldset__content">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#field-set-slots{rust}

```jinja
{{ cg_field_set("聯絡方式", items=[cg_text_input("email", label="Email")], slots={"legend": "text-lg font-semibold", "content": "p-4"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

| Method |
|---|
| `FieldSet::new(legend: impl Into<Content>)` |
| `.push(component: impl Component)` |
| `.push_html(html: Html)` |
| `.description(description: impl Into<Content>)` |
| `.description_id(id: impl Into<String>)` |
| `.disabled(disabled: bool)` |
| `.hide_legend(hidden: bool)` |
| `.columns(columns: u8)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
