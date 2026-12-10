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

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
