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
cg_callout(message?, title=, type=, icon=, dismissible=, close_label=, visibility_state=, actions=[], attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Content in a call block

With many components inside, write the content in a `{% call %}…{% endcall %}` block; the output is the same as passing it as a parameter.

```jinja
{% call cg_callout(title="提示", type="info") %}
    匯入前請先確認欄位對應。
    {% call cg_slot("actions") %}
        {{ cg_link("看說明", "/docs/import") }}
    {% endcall %}
{% endcall %}
```

Inside the block, `{% call cg_slot("name") %}…{% endcall %}` marks a named slot; everything else is the default slot. This component's named slots: `actions`.

Rules and caveats: [Template functions & attributes](./templates#content-in-a-call-block).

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

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `icon` | `<span class="cg-feedback__icon">` |
| `body` | `<div class="cg-feedback__body">` |
| `title` | `<p class="cg-feedback__title">` |
| `message` | `<div class="cg-feedback__message">` |
| `actions` | `.cg-feedback__actions` (not in the example above) |
| `close` | `.cg-feedback__close` (not in the example above) |

<<< @/../crates/cg-component/tests/wiki_examples.rs#callout-slots{rust}

```jinja
{{ cg_callout("請先備份資料再升級。", title="注意", type="warning", slots={"icon": "size-5", "body": "p-4"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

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

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
