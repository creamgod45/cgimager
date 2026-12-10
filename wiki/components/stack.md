# Stack

用 flex 排列子元件的容器。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 基礎 | `cg_stack` | `cg_component::Stack` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#stack{rust}

## 樣板用法

```jinja
{{ cg_stack(items=[cg_badge("A"), cg_badge("B")], direction="row", gap="sm") }}
```

函式簽名：

```text
cg_stack(items=[], direction=, gap=, align=, justify=, wrap=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-stack cg-stack--row cg-stack--gap-sm cg-stack--align-stretch cg-stack--justify-start" data-component="stack">
  <span class="cg-badge cg-badge--neutral cg-badge--md cg-badge--rounded" data-component="badge">
    <span class="cg-badge__label">A</span>
  </span>
  <span class="cg-badge cg-badge--neutral cg-badge--md cg-badge--rounded" data-component="badge">
    <span class="cg-badge__label">B</span>
  </span>
</div>
```

## 可用方法

| 方法 |
|---|
| `Stack::new()` |
| `.push(component: impl Component)` |
| `.push_html(html: Html)` |
| `.children(items: impl IntoIterator<Item = Html>)` |
| `.direction(direction: &str)` |
| `.gap(gap: &str)` |
| `.align(align: &str)` |
| `.justify(justify: &str)` |
| `.wrap(wrap: bool)` |

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
