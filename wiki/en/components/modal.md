# Modal

A dialog window.

| Category | Template function | Rust |
|---|---|---|
| Overlays | `cg_modal` | `cg_component::Modal` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#modal{rust}

## Template usage

```jinja
{{ cg_modal("confirm", title="確認刪除", body="確定要刪除這筆資料嗎？") }}
```

Signature:

```text
cg_modal(name, title=, description=, label=, variant=, body=, static_backdrop=, autofocus=, close_button=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-modal cg-modal--center" data-component="modal" data-modal="confirm" data-modal-variant="center" role="dialog" aria-modal="true" aria-labelledby="cg-modal-title-confirm" tabindex="-1" hidden="">
  <div class="cg-modal-backdrop" data-modal-dismiss>
  </div>
  <div class="cg-modal-panel" tabindex="-1">
    <header class="cg-modal-head">
      <div class="cg-modal-heading">
        <h2 class="cg-modal-title" id="cg-modal-title-confirm">確認刪除</h2>
      </div>
      <button class="cg-action cg-button cg-action--ghost cg-action--neutral cg-action--sm cg-action--icon-only cg-modal-close" data-state-set="confirm=false" data-component="button" type="button" aria-label="關閉">
        <svg class="cg-icon cg-icon--sm" data-component="icon" data-icon="x" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" focusable="false" aria-hidden="true">
          <path d="M6 6l12 12" />
          <path d="M18 6 6 18" />
        </svg>
        <span class="cg-action__label cg-visually-hidden">關閉</span>
      </button>
    </header>
    <div class="cg-modal-body" id="cg-modal-body-confirm">確定要刪除這筆資料嗎？</div>
  </div>
</div>
```

## Methods

| Method |
|---|
| `Modal::new(name: impl Into<String>)` |
| `.title(title: impl Into<Content>)` |
| `.description(description: impl Into<String>)` |
| `.label(label: impl Into<String>)` |
| `.variant(variant: &str)` |
| `.static_backdrop(is_static: bool)` |
| `.autofocus(selector: impl Into<String>)` |
| `.close_button(show: bool)` |
| `.push(component: impl Component)` |
| `.body(content: impl Into<Content>)` |
| `.push_footer(action: impl Component)` |
| `.open_button(label: impl Into<Content>)` |
| `.body_id()` |

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
