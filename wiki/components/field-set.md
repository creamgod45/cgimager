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

## 用 call 區塊放內容

要放很多個元件時，可以把內容直接寫在 `{% call %}…{% endcall %}` 區塊裡，輸出跟用參數傳入相同。

```jinja
{% call cg_field_set("聯絡方式") %}
    {{ cg_text_input("phone", label="電話") }}
    {{ cg_text_input("email", label="電子郵件", type="email") }}
{% endcall %}
```

這個元件沒有具名 slot，區塊內容全部放進主要內容。

規則與注意事項見[樣板函式與屬性](./templates#用-call-區塊放內容)。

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

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `legend` | `<legend class="cg-fieldset__legend">` |
| `description` | `.cg-fieldset__description` （上方範例沒有輸出這一層） |
| `content` | `<div class="cg-fieldset__content">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#field-set-slots{rust}

```jinja
{{ cg_field_set("聯絡方式", items=[cg_text_input("email", label="Email")], slots={"legend": "text-lg font-semibold", "content": "p-4"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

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

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
