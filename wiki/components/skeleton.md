# Skeleton

載入中的骨架佔位。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 狀態 | `cg_skeleton` | `cg_component::Skeleton` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#skeleton{rust}

## 樣板用法

```jinja
{{ cg_skeleton(lines=3) }}
```

函式簽名：

```text
cg_skeleton(label="載入中", shape=, animation=, width=, height=, lines=, decorative=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-skeleton cg-skeleton--text cg-skeleton--pulse" data-component="skeleton" role="status" aria-label="載入中" aria-busy="true">
  <span class="cg-skeleton__block" aria-hidden="true" style="width: 100%; height: 1rem">
  </span>
  <span class="cg-skeleton__block" aria-hidden="true" style="width: 100%; height: 1rem">
  </span>
  <span class="cg-skeleton__block" aria-hidden="true" style="width: 75%; height: 1rem">
  </span>
</div>
```

## 可用方法

| 方法 |
|---|
| `Skeleton::new(label: impl Into<String>)` |
| `.shape(shape: &str)` |
| `.animation(animation: &str)` |
| `.dimensions(width: &str, height: Option<&str>)` |
| `.lines(lines: u8)` |
| `.decorative(decorative: bool)` |

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
