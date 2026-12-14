# SkipLink

讓鍵盤使用者跳到主要內容的連結。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 無障礙 | `cg_skip_link` | `cg_component::SkipLink` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#skip-link{rust}

## 樣板用法

```jinja
{{ cg_skip_link("main-content", label="跳到主要內容") }}
```

函式簽名：

```text
cg_skip_link(target, label=, position=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<a class="cg-skip-link cg-skip-link--start" data-component="skip-link" data-skip-link="main-content" href="#main-content">跳到主要內容</a>
```

## 調整內層樣式

這個元件只有一層，用 `class`（樣板用 `attrs={"class": …}`）加 Tailwind class 即可。

## 可用方法

| 方法 |
|---|
| `SkipLink::new(target: &str)` |
| `.label(label: impl Into<Content>)` |
| `.position(position: &str)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
