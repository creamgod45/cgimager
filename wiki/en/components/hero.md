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

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `body` | `.cg-hero__body` (not in the example above) |
| `content` | `<div class="cg-hero__content">` |
| `eyebrow` | `<div class="cg-hero__eyebrow">` |
| `title` | `<h1 class="cg-hero__title">` |
| `description` | `<div class="cg-hero__description">` |
| `actions` | `.cg-hero__actions` (not in the example above) |
| `media` | `.cg-hero__media` (not in the example above) |

<<< @/../crates/cg-component/tests/wiki_examples.rs#hero-slots{rust}

```jinja
{{ cg_hero("歡迎", eyebrow="新功能", description="用後端物件拼出介面。", slots={"content": "p-4", "eyebrow": "p-4"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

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

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
