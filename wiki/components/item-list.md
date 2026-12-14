# ItemList

結構化的項目清單，可帶說明、連結與圖示。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 資料呈現 | `cg_item_list` | `cg_component::ItemList` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#item-list{rust}

## 樣板用法

```jinja
{{ cg_item_list(items=[{"key": "a", "label": "第一項", "description": "說明文字"}, {"key": "b", "label": "第二項", "url": "/b"}]) }}
```

函式簽名：

```text
cg_item_list(items=[], ordered=, start=, spacing=, divided=, label=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<ul class="cg-item-list cg-item-list--md" data-component="item-list">
  <li class="cg-list-item" data-component="list-item" data-item="a">
    <span class="cg-list-item__content">
      <span class="cg-list-item__body">
        <span class="cg-list-item__label">第一項</span>
        <span class="cg-list-item__description">說明文字</span>
      </span>
    </span>
  </li>
  <li class="cg-list-item" data-component="list-item" data-item="b">
    <a class="cg-list-item__content" href="/b">
      <span class="cg-list-item__body">
        <span class="cg-list-item__label">第二項</span>
      </span>
    </a>
  </li>
</ul>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `item` | `<li class="cg-list-item">` |
| `item-icon` | `.cg-list-item__icon` （上方範例沒有輸出這一層） |
| `item-body` | `<span class="cg-list-item__body">` |
| `item-content` | `<span class="cg-list-item__content">` |
| `item-label` | `<span class="cg-list-item__label">` |
| `item-description` | `<span class="cg-list-item__description">` |
| `item-meta` | `.cg-list-item__meta` （上方範例沒有輸出這一層） |

<<< @/../crates/cg-component/tests/wiki_examples.rs#item-list-slots{rust}

```jinja
{{ cg_item_list(items=[{"key": "a", "label": "第一項", "description": "說明文字"}, {"key": "b", "label": "第二項", "url": "/b"}], slots={"item": "p-4", "item-body": "p-4"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
|---|
| `ItemList::new()` |
| `.items(items: impl IntoIterator<Item = ListItem>)` |
| `.push(item: ListItem)` |
| `.ordered(ordered: bool, start: u32)` |
| `.spacing(spacing: &str)` |
| `.divided(divided: bool)` |
| `.label(label: impl Into<String>)` |

### ListItem

| 方法 |
|---|
| `ListItem::new(key: impl Into<String>, label: impl Into<Content>)` |
| `.description(description: impl Into<Content>)` |
| `.meta(meta: impl Into<Content>)` |
| `.url(url: impl Into<String>)` |
| `.icon(icon: impl Into<IconInput>)` |
| `.current(current: bool)` |
| `.disabled(disabled: bool)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
