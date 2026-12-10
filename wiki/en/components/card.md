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

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
