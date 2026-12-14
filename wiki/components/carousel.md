# Carousel

多張內容的輪播。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 內容 | `cg_carousel` | `cg_component::Carousel` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#carousel{rust}

## 樣板用法

```jinja
{{ cg_carousel(slides=[{"key": "a", "content": "第一張"}, {"key": "b", "content": "第二張"}], active="a") }}
```

函式簽名：

```text
cg_carousel(slides=[], label=, active=, aspect=, effect=, controls=, indicators=, loop=, autoplay=, scope=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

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

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `viewport` | `<div class="cg-carousel__viewport">` |
| `slide` | `<article class="cg-carousel__slide">` |
| `media` | `<div class="cg-carousel__media">` |
| `caption` | `.cg-carousel__caption` （上方範例沒有輸出這一層） |
| `title` | `.cg-carousel__title` （上方範例沒有輸出這一層） |
| `description` | `.cg-carousel__description` （上方範例沒有輸出這一層） |
| `control` | `<button class="cg-carousel__control">` |
| `indicators` | `<div class="cg-carousel__indicators">` |
| `indicator` | `<button class="cg-carousel__indicator">` |
| `pause` | `.cg-carousel__pause` （上方範例沒有輸出這一層） |

<<< @/../crates/cg-component/tests/wiki_examples.rs#carousel-slots{rust}

```jinja
{{ cg_carousel(slides=[{"key": "a", "content": "第一張"}, {"key": "b", "content": "第二張"}], active="a", slots={"viewport": "p-4", "slide": "p-4"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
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

| 方法 |
|---|
| `CarouselSlide::new(key: impl Into<String>, content: impl Into<Content>)` |
| `CarouselSlide::from_component(key: impl Into<String>, component: impl Component)` |
| `.label(label: impl Into<String>)` |
| `.caption(title: Option<Content>, description: Option<Content>)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
