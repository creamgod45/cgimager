# ProgressBar

線性進度條。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 狀態 | `cg_progress_bar` | `cg_component::ProgressBar` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#progress-bar{rust}

## 樣板用法

```jinja
{{ cg_progress_bar("上傳進度", value=60, show_value=true) }}
```

函式簽名：

```text
cg_progress_bar(label, value=, indeterminate=, min=, max=, show_value=, show_label=, suffix=, prefix=, color=, size=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-progress-bar-shell" data-component="progress-bar">
  <div class="cg-progress__heading">
    <span class="cg-progress__value">60%</span>
  </div>
  <div class="cg-progress-bar cg-progress-bar--primary cg-progress-bar--md" role="progressbar" aria-label="上傳進度" aria-valuemin="0" aria-valuemax="100" aria-valuenow="60" aria-valuetext="60%">
    <span class="cg-progress-bar__fill" style="width: 60%">
    </span>
  </div>
</div>
```

## 可用方法

| 方法 |
|---|
| `ProgressBar::new(label: impl Into<String>)` |
| `.label(label: impl Into<String>)` |
| `.value(value: f64)` |
| `.indeterminate()` |
| `.range(min: f64, max: f64)` |
| `.show_value(show: bool)` |
| `.show_label(show: bool)` |
| `.unit(suffix: impl Into<String>, prefix: impl Into<String>)` |
| `.color(color: &str)` |
| `.size(size: &str)` |

### ProgressValue

| 方法 |
|---|
| `ProgressValue::new(label: impl Into<String>)` |
| `.set_range(min: f64, max: f64)` |
| `.resolve()` |

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
