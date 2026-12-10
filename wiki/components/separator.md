# Separator

水平或垂直的分隔線，可帶文字。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 基礎 | `cg_separator` | `cg_component::Separator` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#separator{rust}

## 樣板用法

```jinja
{{ cg_separator(label="或") }}
```

函式簽名：

```text
cg_separator(label=, orientation=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-separator cg-separator--labeled" data-component="separator" role="separator" aria-orientation="horizontal">
  <span class="cg-separator__line" aria-hidden="true">
  </span>
  <span class="cg-separator__label">或</span>
  <span class="cg-separator__line" aria-hidden="true">
  </span>
</div>
```

## 可用方法

| 方法 |
|---|
| `Separator::new()` |
| `Separator::labeled(label: impl Into<String>)` |
| `.orientation(orientation: &str)` |

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
