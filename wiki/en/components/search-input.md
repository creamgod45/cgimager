# SearchInput

A search box that can be cleared and can carry a submit button.

| Category | Template function | Rust |
|---|---|---|
| Form Fields | `cg_search_input` | `cg_component::SearchInput` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#search-input{rust}

## Template usage

```jinja
{{ cg_search_input("q", label="搜尋", placeholder="關鍵字", clearable=true) }}
```

Signature:

```text
cg_search_input(name, label=, value=, placeholder=, clearable=, submit_label=, ...)
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-field" data-field="q">
  <label class="cg-field__label" for="cg-field-q">搜尋</label>
  <div class="cg-search-input" data-search-input>
    <div class="cg-search-input__field">
      <span class="cg-search-input__icon" aria-hidden="true">
        <svg class="cg-icon cg-icon--sm" data-component="icon" data-icon="search" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" focusable="false" aria-hidden="true">
          <path d="m21 21-4.35-4.35" />
          <path d="M19 11a8 8 0 1 1-16 0 8 8 0 0 1 16 0Z" />
        </svg>
      </span>
      <input class="cg-field__control cg-search-input__control" type="search" id="cg-field-q" name="q" placeholder="關鍵字" data-component="search-input">
      <button type="button" class="cg-search-input__clear" data-search-clear aria-label="清除搜尋" hidden>×</button>
    </div>
  </div>
</div>
```

## Validation errors & old input

Back on this page after a failed validation, the field shows its first error from the session on its own (an explicit `.error()` wins), and most fields refill the submitted value. With several forms on a page, use `.error_bag("name")`. See [Validation errors & old input](./form-errors).

## Methods

| Method |
|---|
| `SearchInput::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.value(value: impl Into<String>)` |
| `.placeholder(placeholder: impl Into<String>)` |
| `.clearable(clearable: bool)` |
| `.submit_label(label: impl Into<String>)` |

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
