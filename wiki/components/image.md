# Image

響應式圖片，預設延遲載入。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 基礎 | `cg_image` | `cg_component::Image` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#image{rust}

## 樣板用法

```jinja
{{ cg_image("/images/cover.jpg", alt="商品封面", width=640, height=360, fit="cover") }}
```

函式簽名：

```text
cg_image(src, alt="", width=, height=, fit=, eager=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<img class="cg-image cg-image--cover" data-component="image" src="/images/cover.jpg" alt="商品封面" width="640" height="360" loading="lazy" decoding="async">
```

## 調整內層樣式

這個元件只有一層，用 `class`（樣板用 `attrs={"class": …}`）加 Tailwind class 即可。

## 可用方法

| 方法 |
|---|
| `Image::new(source: impl Into<String>, alt: impl Into<String>)` |
| `.dimensions(width: Option<u32>, height: Option<u32>)` |
| `.fit(fit: &str)` |
| `.eager(eager: bool)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
