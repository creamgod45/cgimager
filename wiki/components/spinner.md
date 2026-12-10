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

## 可用方法

| 方法 |
|---|
| `Spinner::new(label: impl Into<String>)` |
| `.color(color: &str)` |
| `.size(size: &str)` |
| `.decorative(decorative: bool)` |

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
