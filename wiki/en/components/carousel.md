# Carousel

A carousel of slides.

| Category | Template function | Rust |
|---|---|---|
| Content | `cg_carousel` | `cg_component::Carousel` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#carousel{rust}

## Template usage

```jinja
{{ cg_carousel(slides=[{"key": "a", "content": "第一張"}, {"key": "b", "content": "第二張"}], active="a") }}
```

Signature:

```text
cg_carousel(slides=[], label=, active=, aspect=, effect=, controls=, indicators=, loop=, autoplay=, scope=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<section class="cg-carousel cg-carousel--video cg-carousel--slide" data-render-blade-object="carousel-edb9b083e1f8" data-render-allow="state:read state:write" id="cg-carousel-carousel-edb9b083e1f8" data-component="carousel" data-carousel="activeSlide" data-carousel-active="a" data-carousel-loop="true" data-carousel-autoplay="0" role="region" aria-roledescription="carousel" aria-label="內容輪播" tabindex="0">
  <div class="cg-carousel__viewport" data-carousel-live aria-live="polite" aria-atomic="false">
    <article class="cg-carousel__slide is-active" id="cg-carousel-carousel-edb9b083e1f8-slide-a" data-component="carousel-slide" data-carousel-slide="a" role="group" aria-roledescription="slide" aria-label="1 / 2">
      <div class="cg-carousel__media">第一張</div>
    </article>
    <article class="cg-carousel__slide" id="cg-carousel-carousel-edb9b083e1f8-slide-b" data-component="carousel-slide" data-carousel-slide="b" role="group" aria-roledescription="slide" aria-label="2 / 2" hidden>
      <div class="cg-carousel__media">第二張</div>
    </article>
  </div>
  <button type="button" class="cg-carousel__control cg-carousel__control--previous" data-carousel-previous aria-label="Previous slide">
    <span aria-hidden="true">‹</span>
  </button>
  <button type="button" class="cg-carousel__control cg-carousel__control--next" data-carousel-next aria-label="Next slide">
    <span aria-hidden="true">›</span>
  </button>
  <div class="cg-carousel__indicators" role="group" aria-label="Choose slide">
    <button type="button" class="cg-carousel__indicator is-active" data-carousel-to="a" aria-label="Go to slide 1" aria-current="true">
    </button>
    <button type="button" class="cg-carousel__indicator" data-carousel-to="b" aria-label="Go to slide 2">
    </button>
  </div>
</section>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `viewport` | `<div class="cg-carousel__viewport">` |
| `slide` | `<article class="cg-carousel__slide">` |
| `media` | `<div class="cg-carousel__media">` |
| `caption` | `.cg-carousel__caption` (not in the example above) |
| `title` | `.cg-carousel__title` (not in the example above) |
| `description` | `.cg-carousel__description` (not in the example above) |
| `control` | `<button class="cg-carousel__control">` |
| `indicators` | `<div class="cg-carousel__indicators">` |
| `indicator` | `<button class="cg-carousel__indicator">` |
| `pause` | `.cg-carousel__pause` (not in the example above) |

<<< @/../crates/cg-component/tests/wiki_examples.rs#carousel-slots{rust}

```jinja
{{ cg_carousel(slides=[{"key": "a", "content": "第一張"}, {"key": "b", "content": "第二張"}], active="a", slots={"viewport": "p-4", "slide": "p-4"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

| Method |
|---|
| `Carousel::new()` |
| `.slides(slides: impl IntoIterator<Item = CarouselSlide>)` |
| `.push(slide: CarouselSlide)` |
| `.label(label: impl Into<String>)` |
| `.active(key: impl Into<String>)` |
| `.state_key(key: impl Into<String>)` |
| `.aspect(aspect: &str)` |
| `.effect(effect: &str)` |
| `.controls(controls: bool)` |
| `.indicators(indicators: bool)` |
| `.should_loop(should_loop: bool)` |
| `.autoplay(seconds: u32)` |
| `.scope(scope: impl Into<String>)` |

### CarouselSlide

| Method |
|---|
| `CarouselSlide::new(key: impl Into<String>, content: impl Into<Content>)` |
| `CarouselSlide::from_component(key: impl Into<String>, component: impl Component)` |
| `.label(label: impl Into<String>)` |
| `.caption(title: Option<Content>, description: Option<Content>)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
