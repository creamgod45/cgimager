# Hero

首頁的主視覺區塊。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 頁面結構 | `cg_hero` | `cg_component::Hero` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#hero{rust}

## 樣板用法

```jinja
{{ cg_hero("歡迎", eyebrow="新功能", description="用後端物件拼出介面。") }}
```

函式簽名：

```text
cg_hero(title, eyebrow=, description=, heading_level=, align=, size=, tone=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<section class="cg-hero cg-hero--start cg-hero--md cg-hero--default" data-component="hero">
  <div class="cg-hero__content">
    <div class="cg-hero__eyebrow">新功能</div>
    <h1 class="cg-hero__title">歡迎</h1>
    <div class="cg-hero__description">用後端物件拼出介面。</div>
  </div>
</section>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `body` | `.cg-hero__body` （上方範例沒有輸出這一層） |
| `content` | `<div class="cg-hero__content">` |
| `eyebrow` | `<div class="cg-hero__eyebrow">` |
| `title` | `<h1 class="cg-hero__title">` |
| `description` | `<div class="cg-hero__description">` |
| `actions` | `.cg-hero__actions` （上方範例沒有輸出這一層） |
| `media` | `.cg-hero__media` （上方範例沒有輸出這一層） |

<<< @/../crates/cg-component/tests/wiki_examples.rs#hero-slots{rust}

```jinja
{{ cg_hero("歡迎", eyebrow="新功能", description="用後端物件拼出介面。", slots={"content": "p-4", "eyebrow": "p-4"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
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

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
