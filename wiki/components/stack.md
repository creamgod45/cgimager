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

## 用 call 區塊放內容

要放很多個元件時，可以把內容直接寫在 `{% call %}…{% endcall %}` 區塊裡，輸出跟用參數傳入相同。

```jinja
{% call cg_stack(direction="row", gap="sm") %}
    {{ cg_button("儲存") }}
    {{ cg_button("取消", variant="ghost") }}
{% endcall %}
```

這個元件沒有具名 slot，區塊內容全部放進主要內容。

規則與注意事項見[樣板函式與屬性](./templates#用-call-區塊放內容)。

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

## 調整內層樣式

這個元件只有一層，用 `class`（樣板用 `attrs={"class": …}`）加 Tailwind class 即可。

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

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
