# Footer

頁面頁尾。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 頁面結構 | `cg_footer` | `cg_component::Footer` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#footer{rust}

## 樣板用法

```jinja
{{ cg_footer(copyright="© 2026 Example") }}
```

函式簽名：

```text
cg_footer(copyright=, variant=, bordered=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<footer class="cg-footer cg-footer--default cg-footer--bordered" data-component="footer">
  <div class="cg-footer__bottom">
    <div class="cg-footer__copyright">© 2026 Example</div>
  </div>
</footer>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `columns` | `.cg-footer__columns` （上方範例沒有輸出這一層） |
| `actions` | `.cg-footer__actions` （上方範例沒有輸出這一層） |
| `bottom` | `<div class="cg-footer__bottom">` |
| `copyright` | `<div class="cg-footer__copyright">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#footer-slots{rust}

```jinja
{{ cg_footer(copyright="© 2026 Example", slots={"bottom": "p-4", "copyright": "text-sm text-gray-500"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
|---|
| `Footer::new()` |
| `.push(column: impl Component)` |
| `.push_action(action: impl Component)` |
| `.copyright(copyright: impl Into<Content>)` |
| `.variant(variant: &str)` |
| `.bordered(bordered: bool)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
