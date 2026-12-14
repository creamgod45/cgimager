# Toggle

開關切換。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 表單欄位 | `cg_toggle` | `cg_component::Toggle` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#toggle{rust}

## 樣板用法

```jinja
{{ cg_toggle("notify", label="接收通知", checked=true, color="success") }}
```

函式簽名：

```text
cg_toggle(name, label=, value=, unchecked_value=, checked=, color=, size=, inline=, ...)
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-field cg-toggle-field" data-field="notify" data-toggle>
  <input type="hidden" name="notify" value="0">
  <div class="cg-toggle__row">
    <input class="cg-toggle__input" type="checkbox" id="cg-field-notify" name="notify" value="1" checked="" role="switch" data-component="toggle">
    <label class="cg-toggle__track cg-toggle__track--success cg-toggle__track--md" for="cg-field-notify" aria-hidden="true">
      <span class="cg-toggle__thumb">
      </span>
    </label>
    <label class="cg-field__label" for="cg-field-notify">接收通知</label>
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
| `row` | `<div class="cg-toggle__row">` |
| `input` | `<input class="cg-toggle__input">` |
| `track` | `<label class="cg-toggle__track">` |
| `thumb` | `<span class="cg-toggle__thumb">` |
| `help` | `.cg-field__help` （上方範例沒有輸出這一層） |
| `error` | `.cg-field__error` （上方範例沒有輸出這一層） |

<<< @/../crates/cg-component/tests/wiki_examples.rs#toggle-slots{rust}

```jinja
{{ cg_toggle("notify", label="接收通知", checked=true, color="success", slots={"field": "mb-6", "label": "text-lg font-semibold"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 驗證錯誤與舊值

驗證失敗導回這頁時，欄位會自己從 session 帶上第一則錯誤訊息（`.error()` 有給就用它），多數欄位也會填回送出的值。同頁多個表單用 `.error_bag("名稱")`。詳見[驗證錯誤與舊值](./form-errors)。

## 可用方法

| 方法 |
|---|
| `Toggle::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.value(value: impl Into<String>)` |
| `.unchecked_value(value: Option<String>)` |
| `.checked(checked: bool)` |
| `.color(color: &str)` |
| `.size(size: &str)` |
| `.inline(inline: bool)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
