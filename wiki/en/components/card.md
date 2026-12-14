# Card

A card container with title, description, image and actions.

| Category | Template function | Rust |
|---|---|---|
| Content | `cg_card` | `cg_component::Card` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#card{rust}

## Template usage

```jinja
{{ cg_card(title="方案", description="適合小型團隊", body="每月 NT$299") }}
```

Signature:

```text
cg_card(title=, description=, body=, key=, url=, image=, color=, heading_level=, collapsible=, collapsed=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Content in a call block

With many components inside, write the content in a `{% call %}…{% endcall %}` block; the output is the same as passing it as a parameter.

```jinja
{% call cg_card(title="方案") %}
    <p>適合小型團隊</p>
    {{ cg_badge("熱門", color="success") }}
    {% call cg_slot("actions") %}
        {{ cg_button("選擇方案") }}
    {% endcall %}
{% endcall %}
```

Inside the block, `{% call cg_slot("name") %}…{% endcall %}` marks a named slot; everything else is the default slot. This component's named slots: `actions`.

Rules and caveats: [Template functions & attributes](./templates#content-in-a-call-block).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<article class="cg-card cg-card--default" data-component="card">
  <div class="cg-card__header">
    <div class="cg-card__heading">
      <h3 class="cg-card__title">方案</h3>
      <div class="cg-card__description">適合小型團隊</div>
    </div>
  </div>
  <div class="cg-card__content">每月 NT$299</div>
</article>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `image` | `.cg-card__image` (not in the example above) |
| `header` | `<div class="cg-card__header">` |
| `heading` | `<div class="cg-card__heading">` |
| `title` | `<h3 class="cg-card__title">` |
| `description` | `<div class="cg-card__description">` |
| `toggle` | `.cg-card__toggle` (not in the example above) |
| `content` | `<div class="cg-card__content">` |
| `actions` | `.cg-card__actions` (not in the example above) |

<<< @/../crates/cg-component/tests/wiki_examples.rs#card-slots{rust}

```jinja
{{ cg_card(title="方案", description="適合小型團隊", body="每月 NT$299", slots={"header": "p-4", "heading": "text-lg font-semibold"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

| Method |
|---|
| `Card::new()` |
| `Card::titled(title: impl Into<Content>)` |
| `.key(key: impl Into<String>)` |
| `.title(title: impl Into<Content>)` |
| `.description(description: impl Into<Content>)` |
| `.url(url: impl Into<String>)` |
| `.image(image: impl Into<String>)` |
| `.color(color: &str)` |
| `.heading_level(level: u8)` |
| `.push(component: impl Component)` |
| `.body(content: impl Into<Content>)` |
| `.push_action(action: impl Component)` |
| `.collapsible(collapsed: bool)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
