# Button

A `<button>` action. Corresponds to PHP's `app/Component/Button/ButtonView.blade.php`, which is built on PHP's `Action` base, so its classes are `cg-action cg-button`.

## Rust

```rust
use cg_component::{Button, ButtonType, Color, Component, IconPosition, Size, Variant};

Button::new("Save").icon("check").button_type(ButtonType::Submit).render();
Button::new("Next").variant(Variant::Outline).icon("chevron-right").icon_position(IconPosition::After).render();
Button::new("Close").variant(Variant::Ghost).color(Color::Neutral).size(Size::Sm).icon("x").icon_only(None).render();
Button::new("Delete").disabled(true).name("action").value("delete").render();
```

| Method | Default | Description |
|---|---|---|
| `Button::new(label)` | — | `&str` / `String` (escaped) or `Html` |
| `.color(Color)` | `Primary` | `cg-action--{color}` |
| `.size(Size)` | `Md` | `cg-action--{size}` |
| `.variant(Variant)` | `Solid` | `cg-action--{variant}` |
| `.icon(name or Icon)` | none | A string becomes an `Sm` `Icon` |
| `.icon_position(IconPosition)` | `Before` | Icon before or after the label |
| `.icon_only(Option<&str>)` | no | Shows only the icon and visually hides the label; the argument is the accessible label, `None` uses the label text |
| `.disabled(bool)` | `false` | Outputs `disabled aria-disabled="true"` |
| `.button_type(ButtonType)` | `Button` | The `type` attribute |
| `.name(..)` / `.value(..)` | none | The value the form submits; `value` takes strings, numbers and booleans (`true` → `1`) |
| `.state_set(key, value)` | — | `data-state-set="key=<JSON>"` (PHP `stateSet`) |
| `.state_toggle(key)` | — | `data-state-toggle="key"` |
| `.opens_modal(key)` / `.closes_modal(key)` | — | `state_set(key, true / false)` |
| `.linker_call(LinkerCall or method name)` | — | `data-linker-bind` (PHP `linkerCall`), see below |
| `.validate()` | — | Checks the rules PHP throws for first; returns `Result<(), String>` |
| `.class(...)` / `.attribute(...)` / `.attributes(...)` | — | See [Template functions and attributes](./templates#attributes) |

### When it panics

Wherever PHP throws, `render()` runs `validate()` first:

| Rule | Message |
|---|---|
| `icon_only` without an icon | `iconOnly Action 必須設定 icon。` |
| `icon_only` without a plain-text accessible label (the label is `Html` with no argument given, or blank) | `iconOnly Action 需要純文字 accessible label。` |
| An invalid `state_set` / `state_toggle` key | `不合法的 state key [...]` |
| An invalid `linker_call` method, `on` or `confirm` | `@linkerBind 第 0 組的 … 不合法：…` (same as PHP) |
| An unregistered icon name | `沒有註冊的 Icon [...]` |

For data-driven buttons (with a label from the user, say), call `validate()` first and show something else if it fails, rather than letting the handler panic.

## Template

```jinja
{{ cg_button("Next", variant="outline", icon="chevron-right", icon_position="after") }}
{{ cg_button("Close", variant="ghost", color="neutral", size="sm", icon="x", icon_only=true) }}
{{ cg_button("Search", icon="search", icon_only="Search customers") }}
{{ cg_button("Submit", type="submit", name="action", value="save", attrs={"class": "w-full"}) }}
```

| Parameter | Values |
|---|---|
| `label` (first) | Text; safe values are treated as HTML |
| `color` / `size` / `variant` | As in Rust, lowercase strings |
| `icon` | A registered icon name |
| `icon_position` | `before` / `after` |
| `icon_only` | `true` (the label is the accessible label) or a string (the accessible label) |
| `disabled` | Boolean |
| `type` | `button` / `submit` / `reset` |
| `name` / `value` | Strings; a boolean `value` outputs `1` / `0` |
| `opens` / `closes` | A state key: clicking writes `true` / `false` (opens or closes a Modal, Drawer, Popover) |
| `toggles` | A state key: clicking flips the boolean |
| `state_set` | A map with exactly one key, such as `{"tab": "detail"}` |
| `linker_call` | A method name, or `{call, args, extra, confirm, on, debounce, prevent}` |
| `attrs` | A map |

`opens`, `closes` and `state_set` all write `data-state-set`, so giving more than one is an error.

When those rules are broken, the template function returns a template error (it doesn't panic).

## Output

```html
<button class="cg-action cg-button cg-action--ghost cg-action--neutral cg-action--sm cg-action--icon-only"
        data-component="button" type="button" aria-label="Close">
    <svg class="cg-icon cg-icon--sm" data-component="icon" data-icon="x" … aria-hidden="true">…</svg>
    <span class="cg-action__label cg-visually-hidden">Close</span>
</button>
```

- Attribute order: `class`, the attributes you added, `data-component`, `type`, `name`, `value`, `disabled`, `aria-label`. Snapshot comparisons ignore attribute order.
- The icon-only label is still in the DOM (`cg-visually-hidden`), so screen readers read it; `aria-label` is output too.

## Styling inner layers

`class` only reaches the root element; inner layers take Tailwind classes through `slot_class` (`slots` in templates). See [Template functions & attributes](./templates#styling-inner-layers).

| Slot | Added to |
|---|---|
| `label` | `<span class="cg-action__label">` |
| `icon` | `<svg class="cg-icon">` |

```rust
let html = Button::new("Save")
    .icon("check")
    .slot_class("label", "font-bold")
    .slot_class("icon", "size-5")
    .render();
```

```jinja
{{ cg_button("Save", icon="check", slots={"label": "font-bold", "icon": "size-5"}) }}
```

## With render fragments and Linker

Buttons are where interaction attributes most often go:

```rust
// redraw a fragment on click
Button::new("Refresh")
    .variant(Variant::Outline)
    .attributes(runtime::render_trigger("clock", RenderMethod::Components, Some("#clock"), &[]));

// call a Linker method, with confirmation (PHP linkerCall)
Button::new("Reset")
    .variant(Variant::Ghost)
    .color(Color::Danger)
    .linker_call(LinkerCall::new("reset").confirm("Reset to zero?"));

// with arguments, another event, debounce
Button::new("Delete").linker_call(LinkerCall::new("destroy").args("id").extra("from", "list"));
Button::new("Save").linker_call(LinkerCall::new("save").on("dblclick").debounce(300));
```

`LinkerCall`'s `args`, `extra`, `confirm`, `on`, `debounce` and `prevent` match the parameters of PHP's `linkerCall(...)`, and the JSON it writes is identical. In a template:

```jinja
{{ cg_button("Delete", color="danger", linker_call={"call": "destroy", "args": "id", "confirm": "Delete this?"}) }}
```

The older `data-linker-call` / `data-linker-confirm` attributes still work (the examples come from `src/http/handlers/runtime_demo.rs`).

## Switching client state

```rust
Button::new("List").state_set("tab", "list");      // data-state-set="tab=&quot;list&quot;"
Button::new("Expand").state_toggle("open");
Button::new("Edit").opens_modal("editOpen");
```

Values are JSON-encoded, so the browser reads back the string `"list"` and the boolean `true`. Prefix the key with `@` to write a global key. The button must be inside a render object with `StateWrite`.

## Controlling other interactive components

Inside one render object, each of these components subscribes to its own state key, so a Button (or a [Link](./link)) that writes that key controls it:

| Component | Key | Value written | Example |
|---|---|---|---|
| [Modal](./modal), [Drawer](./drawer) | The component's name | `true` / `false` | `opens="newTicket"` / `.opens_modal("newTicket")` |
| [Popover](./popover) | `.state_key(..)` (default `open`) | `true` / `false` | `toggles="help"` |
| [Tabs](./tabs) | `.state_key(..)` (default `activeTab`) | The tab's key | `state_set={"activeTab": "detail"}` |
| [Carousel](./carousel) | `.state_key(..)` (default `activeSlide`) | The slide's key | `state_set={"activeSlide": "2"}` |

```jinja
<section{{ cg_render_object("orders", ["state:read", "state:write"]) }}>
    {{ cg_button("New order", opens="newOrder") }}
    {{ cg_link("Details", "#order-tabs", state_set={"activeTab": "detail"}) }}
    {{ cg_modal("newOrder", title="New order", body=form) }}
    {{ cg_tabs(...) }}
</section>
```

With two Popovers on one page, give them different `state_key`s, or the default `open` opens and closes them together.

## Tests

`tests/php_parity.rs`: `an_icon_button_matches_the_php_fields_snapshot`, `a_state_button_matches_the_php_interactions_snapshot`, `an_icon_only_button_matches_the_php_interactions_snapshot`.
