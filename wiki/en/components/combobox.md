# Combobox

A searchable dropdown.

| Category | Template function | Rust |
|---|---|---|
| Form Fields | `cg_combobox` | `cg_component::Combobox` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#combobox{rust}

## Template usage

```jinja
{{ cg_combobox("city", label="城市", options=[{"value": "tpe", "label": "台北"}, {"value": "khh", "label": "高雄"}], selected="tpe") }}
```

Signature:

```text
cg_combobox(name, label=, options=[], selected=, placeholder=, clearable=, empty_message=, ...)
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-field" data-field="city">
  <label class="cg-field__label" for="cg-field-city">城市</label>
  <div class="cg-combobox" data-combobox>
    <div class="cg-combobox__control-wrap">
      <input class="cg-field__control cg-combobox__control" type="text" id="cg-field-city" value="台北" placeholder="選擇城市" autocomplete="off" role="combobox" aria-autocomplete="list" aria-haspopup="listbox" aria-expanded="false" aria-controls="cg-field-city-listbox" data-component="combobox" data-combobox-input>
      <button type="button" class="cg-combobox__clear" data-combobox-clear aria-label="清除選項">×</button>
      <span class="cg-combobox__indicator" aria-hidden="true">⌄</span>
    </div>
    <input type="hidden" name="city" value="tpe" data-combobox-value>
    <div class="cg-combobox__listbox" id="cg-field-city-listbox" role="listbox" data-combobox-listbox hidden>
      <div class="cg-combobox__option is-selected" id="cg-field-city-listbox-953d7afd1442" role="option" aria-selected="true" data-combobox-value="tpe" data-combobox-label="台北" data-combobox-search="台北">
        <span class="cg-combobox__option-label">台北</span>
      </div>
      <div class="cg-combobox__option" id="cg-field-city-listbox-65946f6fca40" role="option" aria-selected="false" data-combobox-value="khh" data-combobox-label="高雄" data-combobox-search="高雄">
        <span class="cg-combobox__option-label">高雄</span>
      </div>
      <div class="cg-combobox__empty" data-combobox-empty hidden>沒有符合的選項</div>
    </div>
  </div>
</div>
```

## Validation errors & old input

Back on this page after a failed validation, the field shows its first error from the session on its own (an explicit `.error()` wins), and most fields refill the submitted value. With several forms on a page, use `.error_bag("name")`. See [Validation errors & old input](./form-errors).

## Methods

| Method |
|---|
| `Combobox::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.options(options: impl IntoIterator<Item = ComboboxOption>)` |
| `.push_option(option: ComboboxOption)` |
| `.selected(value: impl Into<String>)` |
| `.placeholder(placeholder: impl Into<String>)` |
| `.clearable(clearable: bool)` |
| `.empty_message(message: impl Into<String>)` |

### ComboboxOption

| Method |
|---|
| `ComboboxOption::new(value: impl Into<String>, label: impl Into<String>)` |
| `.description(description: impl Into<String>)` |
| `.keywords(keywords: impl IntoIterator<Item = impl Into<String>>)` |
| `.disabled(disabled: bool)` |

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
