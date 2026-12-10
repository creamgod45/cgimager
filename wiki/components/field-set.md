# FieldSet

把相關欄位包成一組，附圖例標題。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 頁面結構 | `cg_field_set` | `cg_component::FieldSet` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#field-set{rust}

## 樣板用法

```jinja
{{ cg_field_set("聯絡方式", items=[cg_text_input("email", label="Email")]) }}
```

函式簽名：

```text
cg_field_set(legend, items=[], description=, description_id=, disabled=, hide_legend=, columns=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<fieldset class="cg-fieldset cg-fieldset--columns-1" data-component="field-set">
  <legend class="cg-fieldset__legend">聯絡方式</legend>
  <div class="cg-fieldset__content">
    <div class="cg-field" data-field="email">
      <label class="cg-field__label" for="cg-field-email">Email</label>
      <input class="cg-field__control cg-text-input" type="text" id="cg-field-email" name="email" data-component="text-input">
    </div>
  </div>
</fieldset>
```

## 可用方法

| 方法 |
|---|
| `FieldSet::new(legend: impl Into<Content>)` |
| `.push(component: impl Component)` |
| `.push_html(html: Html)` |
| `.description(description: impl Into<Content>)` |
| `.description_id(id: impl Into<String>)` |
| `.disabled(disabled: bool)` |
| `.hide_legend(hidden: bool)` |
| `.columns(columns: u8)` |

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
