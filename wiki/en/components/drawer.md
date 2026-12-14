# Drawer

A drawer that slides in from the side.

| Category | Template function | Rust |
|---|---|---|
| Overlays | `cg_drawer` | `cg_component::Drawer` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#drawer{rust}

## Template usage

```jinja
{{ cg_drawer("filters", side="right", title="篩選", body="篩選條件放這裡") }}
```

Signature:

```text
cg_drawer(name, side=, title=, description=, label=, body=, footer=, static_backdrop=, close_button=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Content in a call block

With many components inside, write the content in a `{% call %}…{% endcall %}` block; the output is the same as passing it as a parameter.

```jinja
{% call cg_drawer("filters", side="right", title="篩選") %}
    {{ cg_text_input("q", label="關鍵字") }}
    {{ cg_date_input("from", label="開始日期") }}
    {% call cg_slot("footer") %}
        {{ cg_button("套用", type="submit") }}
    {% endcall %}
{% endcall %}
```

Inside the block, `{% call cg_slot("name") %}…{% endcall %}` marks a named slot; everything else is the default slot. This component's named slots: `footer`.

Rules and caveats: [Template functions & attributes](./templates#content-in-a-call-block).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-modal cg-modal--right" data-component="drawer" data-modal="filters" data-modal-variant="right" role="dialog" aria-modal="true" aria-labelledby="cg-modal-title-filters" tabindex="-1" hidden="">
  <div class="cg-modal-backdrop" data-modal-dismiss>
  </div>
  <div class="cg-modal-panel" tabindex="-1">
    <header class="cg-modal-head">
      <div class="cg-modal-heading">
        <h2 class="cg-modal-title" id="cg-modal-title-filters">篩選</h2>
      </div>
      <button class="cg-action cg-button cg-action--ghost cg-action--neutral cg-action--sm cg-action--icon-only cg-modal-close" data-state-set="filters=false" data-component="button" type="button" aria-label="關閉">
        <svg class="cg-icon cg-icon--sm" data-component="icon" data-icon="x" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" focusable="false" aria-hidden="true">
          <path d="M6 6l12 12" />
          <path d="M18 6 6 18" />
        </svg>
        <span class="cg-action__label cg-visually-hidden">關閉</span>
      </button>
    </header>
    <div class="cg-modal-body" id="cg-modal-body-filters">篩選條件放這裡</div>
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

<<< @/../crates/cg-component/tests/wiki_examples.rs#drawer-slots{rust}

```jinja
{{ cg_drawer("filters", side="right", title="篩選", body="篩選條件放這裡", slots={"backdrop": "p-4", "panel": "p-4"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Opening and closing

Same as [Modal](./modal#opening-closing-and-hiding): put it inside a `cg_render_object(...)` with `state:read` and `state:write`, and use `drawer.open_button(..)` or `Button::new(..).opens_modal("filters")` / `.closes_modal("filters")`.

## Methods

| Method |
|---|
| `Drawer::new(name: impl Into<String>)` |
| `.side(side: &str)` |
| `.title(title: impl Into<Content>)` |
| `.description(description: impl Into<String>)` |
| `.label(label: impl Into<String>)` |
| `.static_backdrop(is_static: bool)` |
| `.close_button(show: bool)` |
| `.push(component: impl Component)` |
| `.body(content: impl Into<Content>)` |
| `.push_footer(action: impl Component)` |
| `.open_button(label: impl Into<Content>)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
