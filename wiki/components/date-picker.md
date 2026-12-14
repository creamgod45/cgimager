# DatePicker

附月曆彈窗的日期選擇器。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 表單欄位 | `cg_date_picker` | `cg_component::DatePicker` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#date-picker{rust}

## 樣板用法

```jinja
{{ cg_date_picker("start", label="開始日", value="2026-12-07", clearable=true) }}
```

函式簽名：

```text
cg_date_picker(name, label=, value=, min=, max=, display_format=, week_starts_on=, placeholder=, clearable=, ...)
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-field" data-field="start" data-date-picker data-date-picker-format="Y-m-d" data-date-picker-week-start="0" data-date-picker-month="2026-12" data-date-picker-readonly="false" data-date-picker-placeholder="選擇日期">
  <label class="cg-field__label" for="cg-field-start">開始日</label>
  <div class="cg-date-picker__control-wrap">
    <input class="cg-field__control cg-date-picker__native" type="date" id="cg-field-start" name="start" value="2026-12-07" data-component="date-picker" data-date-picker-value>
    <button type="button" class="cg-field__control cg-date-picker__trigger" id="cg-field-start-trigger" data-date-picker-trigger aria-haspopup="dialog" aria-expanded="false" aria-controls="cg-field-start-calendar" hidden>
      <span data-date-picker-display>2026-12-07</span>
      <span aria-hidden="true">▾</span>
    </button>
  </div>
  <div class="cg-date-picker__calendar" id="cg-field-start-calendar" data-date-picker-calendar role="dialog" aria-modal="false" aria-label="選擇日期" hidden>
    <div class="cg-date-picker__header">
      <button type="button" data-date-picker-previous aria-label="上一個月">‹</button>
      <strong data-date-picker-month-label aria-live="polite">
      </strong>
      <button type="button" data-date-picker-next aria-label="下一個月">›</button>
    </div>
    <div class="cg-date-picker__grid" data-date-picker-grid role="grid">
    </div>
    <button type="button" class="cg-date-picker__clear" data-date-picker-clear>清除日期</button>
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
| `control-wrap` | `<div class="cg-date-picker__control-wrap">` |
| `native` | `<input class="cg-date-picker__native">` |
| `trigger` | `<button class="cg-date-picker__trigger">` |
| `clear` | `<button class="cg-date-picker__clear">` |
| `calendar` | `<div class="cg-date-picker__calendar">` |
| `header` | `<div class="cg-date-picker__header">` |
| `grid` | `<div class="cg-date-picker__grid">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#date-picker-slots{rust}

```jinja
{{ cg_date_picker("start", label="開始日", value="2026-12-07", clearable=true, slots={"field": "mb-6", "label": "text-lg font-semibold"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 驗證錯誤與舊值

驗證失敗導回這頁時，欄位會自己從 session 帶上第一則錯誤訊息（`.error()` 有給就用它），多數欄位也會填回送出的值。同頁多個表單用 `.error_bag("名稱")`。詳見[驗證錯誤與舊值](./form-errors)。

## 可用方法

| 方法 |
|---|
| `DatePicker::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.value(value: impl Into<String>)` |
| `.min(min: impl Into<String>)` |
| `.max(max: impl Into<String>)` |
| `.display_format(format: impl Into<String>)` |
| `.week_starts_on(day: u8)` |
| `.placeholder(placeholder: impl Into<String>)` |
| `.clearable(clearable: bool)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
