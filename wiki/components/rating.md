# Rating

星級評分。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 表單欄位 | `cg_rating` | `cg_component::Rating` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#rating{rust}

## 樣板用法

```jinja
{{ cg_rating("score", label="評分", max=5, value=4) }}
```

函式簽名：

```text
cg_rating(name, label=, max=, value=, show_value=, clearable=, ...)
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<fieldset class="cg-field cg-rating-field" data-component="rating" data-field="score" data-rating data-rating-max="5">
  <legend class="cg-field__label">評分</legend>
  <div class="cg-rating__row">
    <span class="cg-rating__stars">
      <input class="cg-rating__input" type="radio" id="cg-field-score-1" name="score" value="1" aria-label="1 / 5" data-rating-input>
      <label class="cg-rating__star is-filled" for="cg-field-score-1" aria-hidden="true" data-rating-star="1">★</label>
      <input class="cg-rating__input" type="radio" id="cg-field-score-2" name="score" value="2" aria-label="2 / 5" data-rating-input>
      <label class="cg-rating__star is-filled" for="cg-field-score-2" aria-hidden="true" data-rating-star="2">★</label>
      <input class="cg-rating__input" type="radio" id="cg-field-score-3" name="score" value="3" aria-label="3 / 5" data-rating-input>
      <label class="cg-rating__star is-filled" for="cg-field-score-3" aria-hidden="true" data-rating-star="3">★</label>
      <input class="cg-rating__input" type="radio" id="cg-field-score-4" name="score" value="4" checked aria-label="4 / 5" data-rating-input>
      <label class="cg-rating__star is-filled" for="cg-field-score-4" aria-hidden="true" data-rating-star="4">★</label>
      <input class="cg-rating__input" type="radio" id="cg-field-score-5" name="score" value="5" aria-label="5 / 5" data-rating-input>
      <label class="cg-rating__star" for="cg-field-score-5" aria-hidden="true" data-rating-star="5">★</label>
    </span>
    <output class="cg-rating__output" data-rating-output>4 / 5</output>
    <button type="button" class="cg-rating__clear" data-rating-clear aria-label="清除評分">×</button>
  </div>
</fieldset>
```

## 驗證錯誤與舊值

驗證失敗導回這頁時，欄位會自己從 session 帶上第一則錯誤訊息（`.error()` 有給就用它），多數欄位也會填回送出的值。同頁多個表單用 `.error_bag("名稱")`。詳見[驗證錯誤與舊值](./form-errors)。

## 可用方法

| 方法 |
|---|
| `Rating::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.max(max: u8)` |
| `.value(value: u8)` |
| `.show_value(show: bool)` |
| `.clearable(clearable: bool)` |

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
