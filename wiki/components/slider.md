# Slider

數值範圍滑桿。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 表單欄位 | `cg_slider` | `cg_component::Slider` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#slider{rust}

## 樣板用法

```jinja
{{ cg_slider("volume", label="音量", min=0, max=100, value=40, show_value=true) }}
```

函式簽名：

```text
cg_slider(name, label=, min=, max=, step=, value=, show_value=, suffix=, prefix=, ...)
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-field" data-field="volume" data-slider>
  <div class="cg-slider__heading">
    <label class="cg-field__label" for="cg-field-volume">音量</label>
    <output class="cg-slider__output" for="cg-field-volume" data-slider-output data-prefix="" data-suffix="">40</output>
  </div>
  <input class="cg-slider" type="range" id="cg-field-volume" name="volume" min="0" max="100" step="1" value="40" aria-valuetext="40" style="--cg-slider-progress: 40%" data-component="slider" data-slider-prefix="" data-slider-suffix="">
</div>
```

## 驗證錯誤與舊值

驗證失敗導回這頁時，欄位會自己從 session 帶上第一則錯誤訊息（`.error()` 有給就用它），多數欄位也會填回送出的值。同頁多個表單用 `.error_bag("名稱")`。詳見[驗證錯誤與舊值](./form-errors)。

## 可用方法

| 方法 |
|---|
| `Slider::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.range(min: f64, max: f64)` |
| `.step(step: f64)` |
| `.value(value: f64)` |
| `.show_value(show: bool)` |
| `.unit(suffix: impl Into<String>, prefix: impl Into<String>)` |

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
