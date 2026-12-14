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

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `inner` | `<div class="cg-header__inner">` |
| `brand` | `<a class="cg-header__brand">` |
| `content` | `.cg-header__content` （上方範例沒有輸出這一層） |
| `actions` | `.cg-header__actions` （上方範例沒有輸出這一層） |

<<< @/../crates/cg-component/tests/wiki_examples.rs#header-slots{rust}

```jinja
{{ cg_header(brand="Example", brand_url="/", sticky=true, slots={"inner": "p-4", "brand": "p-4"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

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

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
