# Combobox

可輸入搜尋的下拉選單。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 表單欄位 | `cg_combobox` | `cg_component::Combobox` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#combobox{rust}

## 樣板用法

```jinja
{{ cg_combobox("city", label="城市", options=[{"value": "tpe", "label": "台北"}, {"value": "khh", "label": "高雄"}], selected="tpe") }}
```

函式簽名：

```text
cg_combobox(name, label=, options=[], selected=, placeholder=, clearable=, empty_message=, ...)
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-field" data-field="city">
  <label class="cg-field__label" for="cg-field-city">城市</label>
  <div class="cg-combobox" data-combobox>
    <div class="cg-combobox__control-wrap">
      <input class="cg-field__control cg-combobox__control" type="text" id="cg-field-city" value="台北" placeholder="選擇城市" autocomplete="off" role="combobox" aria-autocomplete="list" aria-haspopup="listbox" aria-expanded="false" aria-controls="cg-field-city-listbox" data-component="combobox" data-combobox-input>
      <button type="button" class="cg-combobox__clear" data-combobox-clear aria-label="清除選項">×</button>
      <span class="cg-combobox__indicator" aria-hidden="true">⌄</span>
    </div>
    <input type="hidden" name="city" value="tpe" data-combobox-value>
    <div class="cg-combobox__listbox" id="cg-field-city-listbox" role="listbox" data-combobox-listbox hidden>
      <div class="cg-combobox__option is-selected" id="cg-field-city-listbox-953d7afd1442" role="option" aria-selected="true" data-combobox-value="tpe" data-combobox-label="台北" data-combobox-search="台北">
        <span class="cg-combobox__option-label">台北</span>
      </div>
      <div class="cg-combobox__option" id="cg-field-city-listbox-65946f6fca40" role="option" aria-selected="false" data-combobox-value="khh" data-combobox-label="高雄" data-combobox-search="高雄">
        <span class="cg-combobox__option-label">高雄</span>
      </div>
      <div class="cg-combobox__empty" data-combobox-empty hidden>沒有符合的選項</div>
    </div>
  </div>
</div>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `field` | `<div class="cg-field">` |
| `label` | `<label class="cg-field__label">` |
| `required` | `.cg-field__required` （上方範例沒有輸出這一層） |
| `control` | `<input class="cg-field__control">` |
| `help` | `.cg-field__help` （上方範例沒有輸出這一層） |
| `error` | `.cg-field__error` （上方範例沒有輸出這一層） |
| `control-wrap` | `<div class="cg-combobox__control-wrap">` |
| `indicator` | `<span class="cg-combobox__indicator">` |
| `clear` | `<button class="cg-combobox__clear">` |
| `listbox` | `<div class="cg-combobox__listbox">` |
| `option` | `<div class="cg-combobox__option">` |
| `option-label` | `<span class="cg-combobox__option-label">` |
| `option-description` | `.cg-combobox__option-description` （上方範例沒有輸出這一層） |
| `empty` | `<div class="cg-combobox__empty">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#combobox-slots{rust}

```jinja
{{ cg_combobox("city", label="城市", options=[{"value": "tpe", "label": "台北"}, {"value": "khh", "label": "高雄"}], selected="tpe", slots={"field": "mb-6", "label": "text-lg font-semibold"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 驗證錯誤與舊值

驗證失敗導回這頁時，欄位會自己從 session 帶上第一則錯誤訊息（`.error()` 有給就用它），多數欄位也會填回送出的值。同頁多個表單用 `.error_bag("名稱")`。詳見[驗證錯誤與舊值](./form-errors)。

## 可用方法

| 方法 |
|---|
| `Combobox::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.options(options: impl IntoIterator<Item = ComboboxOption>)` |
| `.push_option(option: ComboboxOption)` |
| `.selected(value: impl Into<String>)` |
| `.placeholder(placeholder: impl Into<String>)` |
| `.clearable(clearable: bool)` |
| `.empty_message(message: impl Into<String>)` |

### ComboboxOption

| 方法 |
|---|
| `ComboboxOption::new(value: impl Into<String>, label: impl Into<String>)` |
| `.description(description: impl Into<String>)` |
| `.keywords(keywords: impl IntoIterator<Item = impl Into<String>>)` |
| `.disabled(disabled: bool)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
