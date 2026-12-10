# Link

套用按鈕樣式的超連結。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 動作 | `cg_link` | `cg_component::Link` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#link{rust}

## 樣板用法

```jinja
{{ cg_link("說明文件", "/docs", new_tab=true) }}
```

函式簽名：

```text
cg_link(label, url, color=, size=, variant=, icon=, icon_position=, icon_only=, /// disabled=, target=, new_tab=, rel=, download=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<a class="cg-action cg-link cg-action--solid cg-action--primary cg-action--md" data-component="link" href="/docs" target="_blank" rel="noopener noreferrer">
  <span class="cg-action__label">說明文件</span>
</a>
```

## 可用方法

| 方法 |
|---|
| `Link::new(label: impl Into<Content>, url: impl Into<String>)` |
| `.color(color: Color)` |
| `.size(size: Size)` |
| `.variant(variant: Variant)` |
| `.icon(icon: impl Into<IconInput>)` |
| `.icon_position(position: IconPosition)` |
| `.icon_only(accessible_label: Option<&str>)` |
| `.disabled(disabled: bool)` |
| `.target(target: &str)` |
| `.new_tab(new_tab: bool)` |
| `.rel(relations: &str)` |
| `.download(filename: Option<&str>)` |
| `.state_set(key: &str, value: impl Into<serde_json::Value>)` |

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
