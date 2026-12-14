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

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `block` | `<span class="cg-skeleton__block">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#skeleton-slots{rust}

```jinja
{{ cg_skeleton(lines=3, slots={"block": "p-4"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
|---|
| `Skeleton::new(label: impl Into<String>)` |
| `.shape(shape: &str)` |
| `.animation(animation: &str)` |
| `.dimensions(width: &str, height: Option<&str>)` |
| `.lines(lines: u8)` |
| `.decorative(decorative: bool)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
