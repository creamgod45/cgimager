# Heading

標題與說明文字的群組。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 基礎 | `cg_heading` | `cg_component::Heading` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#heading{rust}

## 樣板用法

```jinja
{{ cg_heading("訂單", level=2, description="近 30 天") }}
```

函式簽名：

```text
cg_heading(text, level=, size=, description=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<header class="cg-heading-group" data-component="heading-group">
  <h2 class="cg-heading cg-heading--xl" data-component="heading">訂單</h2>
  <p class="cg-heading__description">近 30 天</p>
</header>
```

## 可用方法

| 方法 |
|---|
| `Heading::new(content: impl Into<Content>)` |
| `.level(level: u8)` |
| `.size(size: &str)` |
| `.description(description: impl Into<String>)` |

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
