# Spinner

旋轉的載入指示器。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 狀態 | `cg_spinner` | `cg_component::Spinner` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#spinner{rust}

## 樣板用法

```jinja
{{ cg_spinner(size="lg") }}
```

函式簽名：

```text
cg_spinner(label="載入中", color=, size=, decorative=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<span class="cg-spinner cg-spinner--current cg-spinner--lg" data-component="spinner" role="status" aria-label="載入中">
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <circle class="cg-spinner__track" cx="12" cy="12" r="9" fill="none" stroke-width="3">
  </circle>
  <path class="cg-spinner__arc" d="M12 3a9 9 0 0 1 9 9" fill="none" stroke-width="3" stroke-linecap="round">
</path>
</svg>
</span>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `track` | `<circle class="cg-spinner__track">` |
| `arc` | `<path class="cg-spinner__arc">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#spinner-slots{rust}

```jinja
{{ cg_spinner(size="lg", slots={"track": "p-4", "arc": "p-4"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
|---|
| `Spinner::new(label: impl Into<String>)` |
| `.color(color: &str)` |
| `.size(size: &str)` |
| `.decorative(decorative: bool)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
