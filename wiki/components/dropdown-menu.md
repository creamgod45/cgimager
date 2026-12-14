# DropdownMenu

以原生 `<details>` 實作的下拉選單，沒有 JavaScript 也能開合。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 動作 | `cg_dropdown_menu` | `cg_component::DropdownMenu` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#dropdown-menu{rust}

## 樣板用法

```jinja
{{ cg_dropdown_menu("更多", items=[cg_link("編輯", "/orders/1/edit"), cg_link("刪除", "/orders/1/delete")]) }}
```

函式簽名：

```text
cg_dropdown_menu(label, items=[], color=, size=, variant=, icon=, icon_position=, /// disabled=, placement=, width=, open=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<details class="cg-dropdown cg-dropdown--start cg-dropdown--md" data-component="dropdown-menu">
  <summary class="cg-action cg-dropdown-trigger cg-action--outline cg-action--neutral cg-action--md">
    <span class="cg-action__label">更多</span>
    <svg class="cg-icon cg-icon--sm" data-component="icon" data-icon="chevron-down" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" focusable="false" aria-hidden="true">
      <path d="m6 9 6 6 6-6" />
    </svg>
  </summary>
  <div class="cg-dropdown__panel">
    <div class="cg-dropdown__item">
      <a class="cg-action cg-link cg-action--solid cg-action--primary cg-action--md" data-component="link" href="/orders/1/edit" target="_self">
        <span class="cg-action__label">編輯</span>
      </a>
    </div>
    <div class="cg-dropdown__item">
      <a class="cg-action cg-link cg-action--solid cg-action--primary cg-action--md" data-component="link" href="/orders/1/delete" target="_self">
        <span class="cg-action__label">刪除</span>
      </a>
    </div>
  </div>
</details>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `trigger` | `<summary class="cg-dropdown-trigger">` |
| `panel` | `<div class="cg-dropdown__panel">` |
| `item` | `<div class="cg-dropdown__item">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#dropdown-menu-slots{rust}

```jinja
{{ cg_dropdown_menu("更多", items=[cg_link("編輯", "/orders/1/edit"), cg_link("刪除", "/orders/1/delete")], slots={"trigger": "p-4", "panel": "p-4"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
|---|
| `DropdownMenu::new(label: impl Into<Content>)` |
| `.push(action: impl Component)` |
| `.push_html(html: Html)` |
| `.color(color: Color)` |
| `.size(size: Size)` |
| `.variant(variant: Variant)` |
| `.icon(icon: impl Into<IconInput>)` |
| `.without_icon()` |
| `.icon_position(position: IconPosition)` |
| `.disabled(disabled: bool)` |
| `.placement(placement: &str)` |
| `.width(width: &str)` |
| `.open(open: bool)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
