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

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
