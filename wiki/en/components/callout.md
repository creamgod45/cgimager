# Callout

A supplementary note set beside the content.

| Category | Template function | Rust |
|---|---|---|
| Feedback | `cg_callout` | `cg_component::Callout` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#callout{rust}

## Template usage

```jinja
{{ cg_callout("請先備份資料再升級。", title="注意", type="warning") }}
```

Signature:

```text
cg_callout(message, title=, type=, icon=, dismissible=, close_label=, visibility_state=, actions=[], attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<aside class="cg-feedback cg-callout cg-feedback--warning" data-component="callout" role="status" aria-live="polite" aria-atomic="true">
  <span class="cg-feedback__icon">
    <svg class="cg-icon cg-icon--md" data-component="icon" data-icon="warning" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" focusable="false" aria-hidden="true">
      <path d="M12 9v4" />
      <path d="M12 17h.01" />
      <path d="M10.3 3.7 2.6 17a2 2 0 0 0 1.7 3h15.4a2 2 0 0 0 1.7-3L13.7 3.7a2 2 0 0 0-3.4 0Z" />
    </svg>
  </span>
  <div class="cg-feedback__body">
    <p class="cg-feedback__title">注意</p>
    <div class="cg-feedback__message">請先備份資料再升級。</div>
  </div>
</aside>
```

## Methods

| Method |
|---|
| `Callout::new(message: impl Into<Content>)` |
| `.title(title: impl Into<Content>)` |
| `.feedback_type(kind: FeedbackType)` |
| `.success()` |
| `.info()` |
| `.warning()` |
| `.danger()` |
| `.icon(icon: impl Into<IconInput>)` |
| `.without_icon()` |
| `.push_action(action: impl Component)` |
| `.push_action_html(html: Html)` |
| `.dismissible(dismissible: bool, close_label: Option<&str>)` |
| `.visibility_state(key: &str)` |

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
