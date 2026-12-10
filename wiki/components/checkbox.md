# Checkbox

核取方塊。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 表單欄位 | `cg_checkbox` | `cg_component::Checkbox` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#checkbox{rust}

## 樣板用法

```jinja
{{ cg_checkbox("agree", label="我同意服務條款", checked=true) }}
```

函式簽名：

```text
cg_checkbox(name, label=, value=, unchecked_value=, checked=, ...field kwargs)
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-field cg-choice-field" data-field="agree">
  <input type="hidden" name="agree" value="0">
  <div class="cg-choice-field__row">
    <input class="cg-choice-field__control cg-checkbox" type="checkbox" id="cg-field-agree" name="agree" value="1" checked="" data-component="checkbox">
    <label class="cg-field__label" for="cg-field-agree">我同意服務條款</label>
  </div>
</div>
```

## 驗證錯誤與舊值

驗證失敗導回這頁時，欄位會自己從 session 帶上第一則錯誤訊息（`.error()` 有給就用它），多數欄位也會填回送出的值。同頁多個表單用 `.error_bag("名稱")`。詳見[驗證錯誤與舊值](./form-errors)。

## 可用方法

| 方法 |
|---|
| `Checkbox::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.value(value: impl Into<String>)` |
| `.unchecked_value(value: Option<String>)` |
| `.checked(checked: bool)` |

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
