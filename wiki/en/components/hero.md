# Hero

A landing-page hero.

| Category | Template function | Rust |
|---|---|---|
| Structure | `cg_hero` | `cg_component::Hero` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#hero{rust}

## Template usage

```jinja
{{ cg_hero("歡迎", eyebrow="新功能", description="用後端物件拼出介面。") }}
```

Signature:

```text
cg_hero(title, eyebrow=, description=, heading_level=, align=, size=, tone=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<section class="cg-hero cg-hero--start cg-hero--md cg-hero--default" data-component="hero">
  <div class="cg-hero__content">
    <div class="cg-hero__eyebrow">新功能</div>
    <h1 class="cg-hero__title">歡迎</h1>
    <div class="cg-hero__description">用後端物件拼出介面。</div>
  </div>
</section>
```

## Methods

| Method |
|---|
| `Hero::new(title: impl Into<Content>)` |
| `.eyebrow(eyebrow: impl Into<Content>)` |
| `.description(description: impl Into<Content>)` |
| `.push(component: impl Component)` |
| `.media(media: impl Component)` |
| `.push_action(action: impl Component)` |
| `.heading_level(level: u8)` |
| `.align(alignment: &str)` |
| `.size(size: &str)` |
| `.tone(tone: &str)` |

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
