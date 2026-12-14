# ProgressIndicator

環形進度指示器。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 狀態 | `cg_progress_indicator` | `cg_component::ProgressIndicator` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#progress-indicator{rust}

## 樣板用法

```jinja
{{ cg_progress_indicator("完成度", value=75, show_value=true) }}
```

函式簽名：

```text
cg_progress_indicator(label, value=, min=, max=, show_value=, suffix=, prefix=, color=, size=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-progress-indicator cg-progress-indicator--primary cg-progress-indicator--md" data-component="progress-indicator" role="progressbar" aria-label="完成度" aria-valuemin="0" aria-valuemax="100" aria-valuenow="75" aria-valuetext="75%">
  <svg class="cg-progress-indicator__svg" viewBox="0 0 36 36" aria-hidden="true">
    <circle class="cg-progress-indicator__track" cx="18" cy="18" r="15.9155" fill="none" stroke-width="3">
  </circle>
  <circle class="cg-progress-indicator__value" cx="18" cy="18" r="15.9155" fill="none" stroke-width="3" stroke-dasharray="100" stroke-dashoffset="25">
</circle>
</svg>
<span class="cg-progress-indicator__text">75%</span>
</div>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `svg` | `<svg class="cg-progress-indicator__svg">` |
| `track` | `<circle class="cg-progress-indicator__track">` |
| `value` | `<circle class="cg-progress-indicator__value">` |
| `text` | `<span class="cg-progress-indicator__text">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#progress-indicator-slots{rust}

```jinja
{{ cg_progress_indicator("完成度", value=75, show_value=true, slots={"svg": "p-4", "track": "p-4"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
|---|
| `ProgressIndicator::new(label: impl Into<String>)` |
| `.label(label: impl Into<String>)` |
| `.value(value: f64)` |
| `.range(min: f64, max: f64)` |
| `.show_value(show: bool)` |
| `.unit(suffix: impl Into<String>, prefix: impl Into<String>)` |
| `.color(color: &str)` |
| `.size(size: &str)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
