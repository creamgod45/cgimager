# Header

頁面頁首，含品牌與導覽。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 頁面結構 | `cg_header` | `cg_component::Header` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#header{rust}

## 樣板用法

```jinja
{{ cg_header(brand="Example", brand_url="/", sticky=true) }}
```

函式簽名：

```text
cg_header(brand=, brand_url=, variant=, sticky=, bordered=, compact=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<header class="cg-header cg-header--default cg-header--sticky cg-header--bordered" data-component="header">
  <div class="cg-header__inner">
    <a class="cg-header__brand" href="/">Example</a>
  </div>
</header>
```

## 可用方法

| 方法 |
|---|
| `Header::new()` |
| `.brand(brand: impl Into<Content>, url: Option<&str>)` |
| `.push(component: impl Component)` |
| `.push_action(action: impl Component)` |
| `.variant(variant: &str)` |
| `.sticky(sticky: bool)` |
| `.bordered(bordered: bool)` |
| `.compact(compact: bool)` |

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
