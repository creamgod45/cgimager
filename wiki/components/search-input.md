# SearchInput

搜尋輸入框，可清除、可帶送出按鈕。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 表單欄位 | `cg_search_input` | `cg_component::SearchInput` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#search-input{rust}

## 樣板用法

```jinja
{{ cg_search_input("q", label="搜尋", placeholder="關鍵字", clearable=true) }}
```

函式簽名：

```text
cg_search_input(name, label=, value=, placeholder=, clearable=, submit_label=, ...)
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-field" data-field="q">
  <label class="cg-field__label" for="cg-field-q">搜尋</label>
  <div class="cg-search-input" data-search-input>
    <div class="cg-search-input__field">
      <span class="cg-search-input__icon" aria-hidden="true">
        <svg class="cg-icon cg-icon--sm" data-component="icon" data-icon="search" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" focusable="false" aria-hidden="true">
          <path d="m21 21-4.35-4.35" />
          <path d="M19 11a8 8 0 1 1-16 0 8 8 0 0 1 16 0Z" />
        </svg>
      </span>
      <input class="cg-field__control cg-search-input__control" type="search" id="cg-field-q" name="q" placeholder="關鍵字" data-component="search-input">
      <button type="button" class="cg-search-input__clear" data-search-clear aria-label="清除搜尋" hidden>×</button>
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
| `field` | `<div class="cg-search-input__field">` |
| `icon` | `<span class="cg-search-input__icon">` |
| `clear` | `<button class="cg-search-input__clear">` |
| `submit` | `.cg-search-input__submit` （上方範例沒有輸出這一層） |

<<< @/../crates/cg-component/tests/wiki_examples.rs#search-input-slots{rust}

```jinja
{{ cg_search_input("q", label="搜尋", placeholder="關鍵字", clearable=true, slots={"field": "mb-6", "label": "text-lg font-semibold"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 驗證錯誤與舊值

驗證失敗導回這頁時，欄位會自己從 session 帶上第一則錯誤訊息（`.error()` 有給就用它），多數欄位也會填回送出的值。同頁多個表單用 `.error_bag("名稱")`。詳見[驗證錯誤與舊值](./form-errors)。

## 可用方法

| 方法 |
|---|
| `SearchInput::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.value(value: impl Into<String>)` |
| `.placeholder(placeholder: impl Into<String>)` |
| `.clearable(clearable: bool)` |
| `.submit_label(label: impl Into<String>)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
