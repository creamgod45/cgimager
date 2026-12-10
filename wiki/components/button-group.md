# ButtonGroup

把相關按鈕排成一組。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 動作 | `cg_button_group` | `cg_component::ButtonGroup` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#button-group{rust}

## 樣板用法

```jinja
{{ cg_button_group(items=[cg_button("上一頁"), cg_button("下一頁")], attached=true) }}
```

函式簽名：

```text
cg_button_group(items=[], orientation=, attached=, label=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-button-group cg-button-group--horizontal cg-button-group--attached" data-component="button-group" role="group">
  <button class="cg-action cg-button cg-action--solid cg-action--primary cg-action--md" data-component="button" type="button">
    <span class="cg-action__label">上一頁</span>
  </button>
  <button class="cg-action cg-button cg-action--solid cg-action--primary cg-action--md" data-component="button" type="button">
    <span class="cg-action__label">下一頁</span>
  </button>
</div>
```

## 可用方法

| 方法 |
|---|
| `ButtonGroup::new()` |
| `.push(action: impl Component)` |
| `.push_html(html: Html)` |
| `.orientation(orientation: &str)` |
| `.attached(attached: bool)` |
| `.label(label: impl Into<String>)` |

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
