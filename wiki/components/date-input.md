# DateInput

原生日期與時間輸入。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 表單欄位 | `cg_date_input` | `cg_component::DateInput` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#date-input{rust}

## 樣板用法

```jinja
{{ cg_date_input("birthday", label="生日", mode="date", max="2026-12-31") }}
```

函式簽名：

```text
cg_date_input(name, label=, mode=, value=, min=, max=, step=, autocomplete=, ...)
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-field" data-field="birthday">
  <label class="cg-field__label" for="cg-field-birthday">生日</label>
  <input class="cg-field__control cg-date-input" type="date" id="cg-field-birthday" name="birthday" max="2026-12-31" data-component="date-input">
</div>
```

## 驗證錯誤與舊值

驗證失敗導回這頁時，欄位會自己從 session 帶上第一則錯誤訊息（`.error()` 有給就用它），多數欄位也會填回送出的值。同頁多個表單用 `.error_bag("名稱")`。詳見[驗證錯誤與舊值](./form-errors)。

## 可用方法

| 方法 |
|---|
| `DateInput::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.mode(mode: &str)` |
| `.value(value: impl Into<String>)` |
| `.min(min: impl Into<String>)` |
| `.max(max: impl Into<String>)` |
| `.step(step: impl Into<String>)` |
| `.autocomplete(autocomplete: impl Into<String>)` |

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
