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
cg_modal(name, title=, description=, label=, variant=, body=, footer=, static_backdrop=, autofocus=, close_button=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Content in a call block

With many components inside, write the content in a `{% call %}…{% endcall %}` block; the output is the same as passing it as a parameter.

```jinja
{% call cg_modal("confirm-delete", title="刪除訂單") %}
    <p>刪除後無法復原。</p>
    {{ cg_text_input("reason", label="原因") }}
    {% call cg_slot("footer") %}
        {{ cg_button("取消", variant="ghost", closes="confirm-delete") }}
        {{ cg_button("刪除", color="danger") }}
    {% endcall %}
{% endcall %}
```

Inside the block, `{% call cg_slot("name") %}…{% endcall %}` marks a named slot; everything else is the default slot. This component's named slots: `footer`.

Rules and caveats: [Template functions & attributes](./templates#content-in-a-call-block).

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

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `backdrop` | `<div class="cg-modal-backdrop">` |
| `panel` | `<div class="cg-modal-panel">` |
| `head` | `<header class="cg-modal-head">` |
| `heading` | `<div class="cg-modal-heading">` |
| `title` | `<h2 class="cg-modal-title">` |
| `description` | `.cg-modal-description` (not in the example above) |
| `close` | `<button class="cg-modal-close">` |
| `body` | `<div class="cg-modal-body">` |
| `foot` | `.cg-modal-foot` (not in the example above) |

<<< @/../crates/cg-component/tests/wiki_examples.rs#modal-slots{rust}

```jinja
{{ cg_modal("confirm", title="確認刪除", body="確定要刪除這筆資料嗎？", slots={"backdrop": "p-4", "panel": "p-4"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Opening, closing and hiding

Open and closed are client state; clicking makes no request. The modal's name is the state key: writing `true` opens it, `false` closes it.

The modal must sit inside a render object with `state:read`, or it won't open. Closing with Esc or the backdrop, or writing state from buttons on the page, also needs `state:write`:

```html
<section{{ cg_render_object("tickets", ["state:read", "state:write"]) }}>
    {{ cg_button("New ticket", opens="newTicket") }}
    {{ cg_modal("newTicket", title="New ticket", body=form) }}
</section>
```

Buttons and Links can both open and close it (`opens` / `closes` in templates). On the Rust side use the matching helpers:

```rust
let modal = Modal::new("newTicket")
    .title("New ticket")
    .push_footer(Button::new("Cancel").closes_modal("newTicket"));
let open = modal.open_button("New ticket");   // = Button::new(..).opens_modal("newTicket")
```

| To | Attribute | Rust |
|---|---|---|
| Open | `opens="newTicket"` → `data-state-set="newTicket=true"` | `.opens_modal("newTicket")` |
| Close | `closes="newTicket"` → `data-state-set="newTicket=false"` | `.closes_modal("newTicket")` |
| Flip any boolean | `toggles="advanced"` → `data-state-toggle="advanced"` | `.state_toggle("advanced")` |
| Show when truthy | `data-state-show="advanced"` | `.attribute("data-state-show", "advanced")` |
| Show when equal | `data-state-is="step=2"` | `.attribute("data-state-is", "step=2")` |
| Ignore Esc and backdrop | `data-modal-static` | `.static_backdrop(true)` |

Popover, Tabs and Carousel can be driven from outside the same way; see [Button](./button#controlling-other-interactive-components).

When the server decides (for example closing after a successful submit), return `Action::state_set("tickets", "newTicket", false)` from the Linker method. The first argument is the render object's name.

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

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
