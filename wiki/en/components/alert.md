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
cg_alert(message?, title=, type=, icon=, dismissible=, close_label=, visibility_state=, scope=, actions=[], attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Content in a call block

With many components inside, write the content in a `{% call %}…{% endcall %}` block; the output is the same as passing it as a parameter.

```jinja
{% call cg_alert(title="已儲存", type="success") %}
    變更已套用到 <strong>3</strong> 筆訂單。
    {% call cg_slot("actions") %}
        {{ cg_button("復原", variant="ghost", size="sm") }}
    {% endcall %}
{% endcall %}
```

Inside the block, `{% call cg_slot("name") %}…{% endcall %}` marks a named slot; everything else is the default slot. This component's named slots: `actions`.

Rules and caveats: [Template functions & attributes](./templates#content-in-a-call-block).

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

<<< @/../crates/cg-component/tests/wiki_examples.rs#alert-slots{rust}

```jinja
{{ cg_alert("儲存成功", title="完成", type="success", slots={"icon": "size-5", "body": "p-4"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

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

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
