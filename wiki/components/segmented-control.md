# SegmentedControl

分段式單選控制項。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 表單欄位 | `cg_segmented_control` | `cg_component::SegmentedControl` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#segmented-control{rust}

## 樣板用法

```jinja
{{ cg_segmented_control("view", label="檢視", options=[{"value": "list", "label": "清單"}, {"value": "grid", "label": "格狀"}], selected="list") }}
```

函式簽名：

```text
cg_segmented_control(name, label=, options=[], selected=, size=, block=, ...)
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<fieldset class="cg-field cg-segmented-control" data-field="view" data-component="segmented-control">
  <legend class="cg-segmented-control__legend">檢視</legend>
  <div class="cg-segmented-control__group cg-segmented-control__group--md">
    <div class="cg-segmented-control__option">
      <input class="cg-segmented-control__input" type="radio" id="cg-field-view-0" name="view" value="list" checked="" data-segmented-option>
      <label for="cg-field-view-0" class="cg-segmented-control__label">清單</label>
    </div>
    <div class="cg-segmented-control__option">
      <input class="cg-segmented-control__input" type="radio" id="cg-field-view-1" name="view" value="grid" data-segmented-option>
      <label for="cg-field-view-1" class="cg-segmented-control__label">格狀</label>
    </div>
  </div>
</fieldset>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `field` | `<fieldset class="cg-field">` |
| `legend` | `<legend class="cg-segmented-control__legend">` |
| `group` | `<div class="cg-segmented-control__group">` |
| `option` | `<div class="cg-segmented-control__option">` |
| `input` | `<input class="cg-segmented-control__input">` |
| `label` | `<label class="cg-segmented-control__label">` |
| `help` | `.cg-field__help` （上方範例沒有輸出這一層） |
| `error` | `.cg-field__error` （上方範例沒有輸出這一層） |

<<< @/../crates/cg-component/tests/wiki_examples.rs#segmented-control-slots{rust}

```jinja
{{ cg_segmented_control("view", label="檢視", options=[{"value": "list", "label": "清單"}, {"value": "grid", "label": "格狀"}], selected="list", slots={"field": "mb-6", "legend": "text-lg font-semibold"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 驗證錯誤與舊值

驗證失敗導回這頁時，欄位會自己從 session 帶上第一則錯誤訊息（`.error()` 有給就用它），多數欄位也會填回送出的值。同頁多個表單用 `.error_bag("名稱")`。詳見[驗證錯誤與舊值](./form-errors)。

## 可用方法

| 方法 |
|---|
| `SegmentedControl::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.options(options: impl IntoIterator<Item = (impl Into<String>, impl Into<Content>)` |
| `.push_option(option: SegmentedOption)` |
| `.selected(value: impl Into<String>)` |
| `.size(size: &str)` |
| `.block(block: bool)` |

### SegmentedOption

| 方法 |
|---|
| `SegmentedOption::new(value: impl Into<String>, label: impl Into<Content>)` |
| `.disabled(disabled: bool)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
