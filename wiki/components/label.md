# Label

表單欄位標籤。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 基礎 | `cg_label` | `cg_component::Label` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#label{rust}

## 樣板用法

```jinja
{{ cg_label("電子郵件", required=true) }}
```

函式簽名：

```text
cg_label(text, for=, required=, visually_hidden=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<label class="cg-field__label" for="email">
  電子郵件
  <span class="cg-field__required" aria-hidden="true">*</span>
</label>
```

## 可用方法

| 方法 |
|---|
| `Label::new(content: impl Into<Content>)` |
| `.for_id(id: impl Into<String>)` |
| `.required(required: bool)` |
| `.visually_hidden(hidden: bool)` |

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
