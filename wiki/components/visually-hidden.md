# VisuallyHidden

只給螢幕閱讀器讀的文字。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 無障礙 | `cg_visually_hidden` | `cg_component::VisuallyHidden` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#visually-hidden{rust}

## 樣板用法

```jinja
{{ cg_visually_hidden("螢幕閱讀器專用文字") }}
```

函式簽名：

```text
cg_visually_hidden(text, tag=, focusable=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<span class="cg-visually-hidden" data-component="visually-hidden">螢幕閱讀器專用文字</span>
```

## 調整內層樣式

這個元件只有一層，用 `class`（樣板用 `attrs={"class": …}`）加 Tailwind class 即可。

## 可用方法

| 方法 |
|---|
| `VisuallyHidden::new(content: impl Into<Content>)` |
| `.tag(tag: &str)` |
| `.focusable(focusable: bool)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
