# ColorPicker

色彩選擇器，可附常用色。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 表單欄位 | `cg_color_picker` | `cg_component::ColorPicker` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#color-picker{rust}

## 樣板用法

```jinja
{{ cg_color_picker("color", label="主題色", value="#3b82f6", presets=["#3b82f6", "#10b981"]) }}
```

函式簽名：

```text
cg_color_picker(name, label=, value=, presets=, show_text=, uppercase=, ...field kwargs)
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-field" data-field="color" data-color-picker data-color-uppercase="false">
  <label class="cg-field__label" for="cg-field-color">主題色</label>
  <div class="cg-color-picker__row">
    <input class="cg-color-picker__control" type="color" id="cg-field-color" value="#3b82f6" data-component="color-picker" data-color-control>
    <input type="hidden" name="color" value="#3b82f6" data-color-value>
    <input type="text" class="cg-field__control cg-color-picker__text" value="#3b82f6" inputmode="text" autocomplete="off" aria-label="色碼" pattern="#[0-9A-Fa-f]{6}" maxlength="7" data-color-text>
  </div>
  <div class="cg-color-picker__presets" aria-label="預設色彩">
    <button type="button" class="cg-color-picker__preset is-selected" style="--cg-preset-color: #3b82f6" data-color-preset="#3b82f6" aria-label="使用色彩 #3b82f6">
    </button>
    <button type="button" class="cg-color-picker__preset" style="--cg-preset-color: #10b981" data-color-preset="#10b981" aria-label="使用色彩 #10b981">
    </button>
  </div>
</div>
```

## 驗證錯誤與舊值

驗證失敗導回這頁時，欄位會自己從 session 帶上第一則錯誤訊息（`.error()` 有給就用它），多數欄位也會填回送出的值。同頁多個表單用 `.error_bag("名稱")`。詳見[驗證錯誤與舊值](./form-errors)。

## 可用方法

| 方法 |
|---|
| `ColorPicker::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.value(hex: &str)` |
| `.presets(presets: impl IntoIterator<Item = impl Into<String>>)` |
| `.show_text(show: bool)` |
| `.uppercase(uppercase: bool)` |

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
