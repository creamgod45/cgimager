# Toast

A floating notification with a configurable timeout.

| Category | Template function | Rust |
|---|---|---|
| Feedback | `cg_toast` | `cg_component::Toast` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#toast{rust}

## Template usage

```jinja
{{ cg_toast("已複製到剪貼簿", type="success", timeout=3000) }}
```

Signature:

```text
cg_toast(message, id=, title=, type=, icon=, timeout=, delay=, stay=, dismissible=, close_label=, actions=[], attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-note cg-note--toast cg-note--success" data-component="toast" data-notify-static data-notify-id="toast-IAtV1v2CHG" data-notify-kind="toast" data-notify-timeout="3000" data-notify-delay="0" role="status" aria-live="polite" aria-atomic="true">
  <span class="cg-note-icon">
    <svg class="cg-icon cg-icon--md" data-component="icon" data-icon="check" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" focusable="false" aria-hidden="true">
      <path d="M5 12.5l4 4L19 6.5" />
    </svg>
  </span>
  <div class="cg-note-body">
    <div class="cg-note-message">已複製到剪貼簿</div>
  </div>
  <button type="button" class="cg-note-close" data-notify-action="dismiss" aria-label="關閉通知">×</button>
</div>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `icon` | `<span class="cg-note-icon">` |
| `body` | `<div class="cg-note-body">` |
| `title` | `.cg-note-title` (not in the example above) |
| `message` | `<div class="cg-note-message">` |
| `actions` | `.cg-note-actions` (not in the example above) |
| `close` | `<button class="cg-note-close">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#toast-slots{rust}

```jinja
{{ cg_toast("已複製到剪貼簿", type="success", timeout=3000, slots={"icon": "size-5", "body": "p-4"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

| Method |
|---|
| `Toast::new(message: impl Into<Content>)` |
| `.id(id: impl Into<String>)` |
| `.title(title: impl Into<Content>)` |
| `.feedback_type(kind: FeedbackType)` |
| `.success()` |
| `.info()` |
| `.warning()` |
| `.danger()` |
| `.icon(icon: impl Into<IconInput>)` |
| `.without_icon()` |
| `.timeout(milliseconds: u64)` |
| `.delay(milliseconds: u64)` |
| `.stay(closeable: bool)` |
| `.dismissible(dismissible: bool, close_label: Option<&str>)` |
| `.push_action(action: impl Component)` |
| `.push_action_html(html: Html)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
