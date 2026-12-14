# Template functions and attributes

## Registering

`cg_component::register` adds the template functions to MiniJinja (the starter already does this):

```rust
// src/app.rs
.with_views(|views, _| {
    cg_component::register(views);
})
```

With a bare MiniJinja `Environment` (in tests, say), use `cg_component::jinja::add_functions(&mut env)`.

## The functions

| Function | Parameters | Output |
| --- | --- | --- |
| `cg_badge(label, …)` | `color`, `size`, `icon`, `rounded`, `attrs` | [Badge](./badge) |
| `cg_button(label, …)` | `color`, `size`, `variant`, `icon`, `icon_position`, `icon_only`, `disabled`, `type`, `name`, `value`, `opens`, `closes`, `toggles`, `state_set`, `linker_call`, `linker_bind`, `attrs` | [Button](./button) |
| `cg_icon(name, …)` | `size`, `label`, `attrs` | [Icon](./icon) |
| `cg_slot(name)` | Only as `{% call cg_slot("footer") %}…{% endcall %}` inside a container's call block | Puts the content into that component's named slot; see [Content in a call block](#content-in-a-call-block) |
| `cg_head()` | — | For the layout's `<head>`: CSRF, render token and endpoint meta tags |
| `cg_html_attrs()` | — | For the layout's `<html>`: ` data-cg-endpoints="m-…"` |
| `cg_render_object(name, allow)` | `allow`: a list of `render`, `state:read`, `state:write` | PHP `@renderObject`: ` data-render-blade-object="…" data-render-allow="…"` |
| `cg_linker_bind(bindings)` | `bindings`: a list of `{on, call, args, value, extra, debounce, prevent, confirm}` maps | PHP `@linkerBind`: ` data-linker-bind="[…]"` |

`cg_head()` and `cg_html_attrs()` output the values the `share_head` middleware prepared for this request; without that middleware (for example non-GET or AJAX requests) they output an empty string.

## Escaping

- Text is always escaped, with the same rules as PHP's `e()` (`&` `<` `>` `"` `'` → `&amp;` `&lt;` `&gt;` `&quot;` `&#039;`), so the output matches Blade character for character.
- Only values marked safe are treated as HTML: the `|safe` filter, the output of `caller()`, and the return values of other template functions.

```jinja
{{ cg_badge("<b>Bold</b>") }}            {# shows the characters <b>Bold</b> #}
{{ cg_badge("<b>Bold</b>"|safe) }}       {# bold; only do this with strings you hard-coded #}

{% call cg_button_with_body() %}…{% endcall %}   {# caller() in your own macro counts as safe too #}
```

Pass component HTML from Rust with `View::with_html(name, html)` and write `{{ name }}` in the template; it isn't escaped twice.

## Strict parameters

- **Unknown parameters are errors** (`kwargs.assert_all_used()`), so a misspelled `colour=` isn't silently ignored.
- An invalid option value produces an error listing the valid values: `color 不支援 [red]；可用：neutral, primary, success, warning, danger, info。`
- Rules like an unregistered icon name or icon-only without an icon return a template error (the Rust builder panics instead).

During development, template errors are shown on the error page; with `APP_DEBUG=false` users only see a 500.

## attrs

`attrs` is a map, with the same rules as PHP's `attributes()`:

```jinja
{{ cg_button("Submit", attrs={
    "class": ["w-full", "mt-4"],
    "data-linker-call": "save",
    "data-x": 1,
    "hidden": false,
    "autofocus": true,
    "title": none,
}) }}
```

| Value | Output |
|---|---|
| String, number | `name="value"` (escaped) |
| `true` | `name=""` |
| `false`, `none` | Nothing |
| A string or array for `class` | Appended **after** the component's own classes |
| Anything else (maps, other arrays) | A template error |

Attribute names must match `^[A-Za-z_:][A-Za-z0-9:._-]*$` (`on click`, for example, isn't allowed).

## Attributes

On the Rust side the same rules are `cg_component::Attributes`, which functions like `runtime::render_object` also return:

```rust
use cg_component::{AttributeValue, Attributes};

let mut attrs = Attributes::default();
attrs.set("data-x", "1");
attrs.set("class", "extra more");     // class is split and appended
attrs.set("hidden", true);            // → hidden=""
attrs.set("data-x", "2");             // same name: keeps its position, replaces the value
attrs.set("skipped", false);          // not output

assert_eq!(attrs.render(&["base"]), r#" class="base extra more" data-x="2" hidden="""#);
```

| Method | Description |
|---|---|
| `set(name, value)` | `value` takes `&str`, `String`, `bool`, integers, `f64`; panics on an invalid name |
| `add_classes(iter)` | Appends several classes, skipping empty strings |
| `merge(other)` | Merges another set; attributes with the same name take `other`'s value |
| `get(name)` | `Option<&AttributeValue>` |
| `render(default_classes)` | Outputs ` class="defaults yours" other="…"`, with a leading space when there's anything |

A component's `.attribute(..)`, `.class(..)` and `.attributes(..)` all wrap this. Order rules:

1. The component's own classes (the `render` argument)
2. The classes you add, in the order added
3. Other attributes, in the order first set

## Content in a call block

When a container holds many components, write its content in a `{% call %}…{% endcall %}` block instead of building it with `{% set %}` and passing `body=`. Inside the block, `cg_slot` marks named slots, like Blade's `<x-slot name="footer">`:

```jinja
{% call cg_drawer("filters", side="right", title="Filters") %}
    {# unmarked content is the default slot (body) #}
    {{ cg_text_input("q", label="Keyword") }}
    {{ cg_date_input("from", label="From") }}

    {# a named slot #}
    {% call cg_slot("footer") %}
        {{ cg_button("Cancel", variant="ghost", closes="filters") }}
        {{ cg_button("Apply", type="submit") }}
    {% endcall %}
{% endcall %}
```

| Function | Default slot goes to | Named slots |
|---|---|---|
| `cg_card` | Content (`body`) | `actions` |
| `cg_modal`, `cg_drawer` | Content (`body`) | `footer` |
| `cg_alert`, `cg_callout` | Message (`message`, optional with a block) | `actions` |
| `cg_popover` | Content (the second parameter `body`, optional with a block) | — |
| `cg_field_set`, `cg_stack`, `cg_schema` | Children (like `items=`) | — |

Blocks can use loops and outer variables and can nest other containers. A `cg_slot` always goes to the nearest container, so a card's `actions` never lands in the surrounding drawer's `footer`.

Without a block, `cg_modal` / `cg_drawer` also take the footer as `footer=`, usually from `{% set %}`:

```jinja
{% set actions %}{{ cg_button("Cancel") }}{{ cg_button("Apply", type="submit") }}{% endset %}
{{ cg_drawer("filters", title="Filters", body=fields, footer=actions) }}
```

Rules:

| Case | Result |
|---|---|
| Both the parameter (`body=`, `message`, `items=`) and default content in the block | Error, so nothing is silently replaced. A block holding only named slots still works with `body=` |
| The same named slot several times | Joined in order |
| A misspelt `cg_slot` name | Error listing the component's named slots |
| `cg_slot` outside a container's call block, or written as `{{ cg_slot(...) }}` | Error |
| A call block on a function that doesn't take one, such as `{% call cg_badge(…) %}` | Error listing the functions that do |
| A block holding only whitespace | Treated as no content |

- The block runs once. A named slot outputs nothing where it stands.
- Block content goes into the component as HTML, like content captured by `{% set %}`. Plain variables printed with `{{ }}` inside it are still escaped.
- To reuse the same content on many pages, define it with `{% macro %}` and call it inside the block.
- These slots are places for content. `slot_class` / `slots={…}` in the next section are insertion points for styling inner layers; they're a different thing.

## Styling inner layers

`class` only reaches a component's root element. Inner layers, such as a card's header, a modal's panel or a field's wrapper, take classes (usually Tailwind utilities) through slots:

```rust
use cg_component::{Card, Component};

let html = Card::titled("Orders")
    .description("Last 30 days")
    .slot_class("header", "px-6 bg-gray-50")
    .slot_class("title", "text-xl")
    .slot_class("header", "py-2")          // a slot can take more later
    .render();
// <div class="cg-card__header px-6 bg-gray-50 py-2">…<h3 class="cg-card__title text-xl">…
```

Templates use `slots`, whose values are a string or a list of strings:

```jinja
{{ cg_card(title="Orders", slots={"header": "px-6 bg-gray-50", "title": ["text-xl", "font-bold"]}) }}
```

Each component page lists its slots and the element each one reaches under "Styling inner layers". In Rust, `Card::SLOTS` holds the `(slot, class)` pairs.

| Case | Result |
|---|---|
| A misspelt slot | Rust's `slot_class` panics with the available slots; templates return an error. To handle the error yourself, use `Slotted::try_slot_class` (`use cg_component::Slotted`) |
| `slots` isn't a map, or a value isn't a string or list of strings | Template error |
| No slot classes at all | Exactly the PHP markup |

How it works, and its caveats:

- After the component renders, the classes are added to every element carrying the layer's class (for example `cg-card__header`). Repeated layers (each tab, each row, each star) all get them.
- A nested component of the same kind (a card inside a card) is left alone. Other components aren't skipped, so a few slots deliberately reach child components, such as ButtonGroup's `button`.
- Only server-rendered elements are reached. Elements JavaScript creates later (FileDrop's file items, a Toast built from a Linker response) aren't.
- On form fields, `class` goes on the input itself; the outer `<div class="cg-field">` is the `field` slot and the label is `label`.
- `resources/css/site.css` imports the component styles with `@import './cg-component.css' layer(components);`, so Tailwind utilities win over the component's own styles. When upgrading an older project, change that line too.
- Tailwind only generates classes it can see in the source (`site.css` scans `src/` and `resources/views/` with `@source`). Write whole class names; don't build them from pieces.

## Runtime attributes in templates

Write a render object (PHP's `@renderObject`) straight in the template:

```html
<section{{ cg_render_object("tickets", ["state:read", "state:write"]) }}>…</section>
```

`allow` can also be passed as the keyword `allow=[...]`. An unknown permission makes the template fail to render, with the same message as Rust's `Allow`.

The other runtime attributes (`render_trigger`, `render_auto` and so on) have no template function. Call them in the handler, turn the result into a string and pass it to the template:

```rust
view("page", data! {})
    .with_html("panel_attrs", Html::raw(runtime::render_object("panel", &[Allow::StateRead]).render(&[])))
```

```html
<section{{ panel_attrs }}>…</section>
```

The result of `render(&[])` already starts with a space, so write it right after the tag name.
