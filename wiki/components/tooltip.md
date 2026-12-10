# Tooltip

懸停或聚焦時出現的提示。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 浮層 | `cg_tooltip` | `cg_component::Tooltip` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#tooltip{rust}

## 樣板用法

```jinja
{{ cg_tooltip(cg_button("?"), "點我看說明", placement="top") }}
```

函式簽名：

```text
cg_tooltip(trigger, text, id=, placement=, delay=, offset=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<span class="cg-floating-root cg-tooltip-root" data-component="tooltip" data-floating="tooltip" data-floating-placement="top" data-floating-align="center" data-floating-offset="8" data-floating-delay="300">
  <button class="cg-action cg-button cg-action--solid cg-action--primary cg-action--md" data-component="button" type="button" aria-describedby="cg-tooltip-pBN9roObAu" data-floating-trigger="">
    <span class="cg-action__label">?</span>
  </button>
  <span class="cg-tooltip" id="cg-tooltip-pBN9roObAu" role="tooltip" data-floating-panel hidden>點我看說明</span>
</span>
```

## 可用方法

| 方法 |
|---|
| `Tooltip::new(trigger: impl Component, content: impl Into<String>)` |
| `Tooltip::with_trigger_html(trigger: Html, content: impl Into<String>)` |
| `.id(id: impl Into<String>)` |
| `.placement(placement: &str)` |
| `.delay(milliseconds: u16)` |
| `.offset(pixels: u8)` |

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
