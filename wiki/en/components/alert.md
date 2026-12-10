# Alert

An inline alert or status message.

| Category | Template function | Rust |
|---|---|---|
| Feedback | `cg_alert` | `cg_component::Alert` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#alert{rust}

## Template usage

```jinja
{{ cg_alert("儲存成功", title="完成", type="success") }}
```

Signature:

```text
cg_alert(message, title=, type=, icon=, dismissible=, close_label=, visibility_state=, scope=, actions=[], attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-feedback cg-alert cg-feedback--success" data-component="alert" role="status" aria-live="polite" aria-atomic="true">
  <span class="cg-feedback__icon">
    <svg class="cg-icon cg-icon--md" data-component="icon" data-icon="check" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" focusable="false" aria-hidden="true">
      <path d="M5 12.5l4 4L19 6.5" />
    </svg>
  </span>
  <div class="cg-feedback__body">
    <p class="cg-feedback__title">完成</p>
    <div class="cg-feedback__message">儲存成功</div>
  </div>
</div>
```

## Methods

| Method |
|---|
| `Alert::new(message: impl Into<Content>)` |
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
| `.scope(scope: impl Into<String>)` |

### FeedbackType

| Method |
|---|
| `.default_icon()` |
| `.role()` |
| `.live()` |

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
