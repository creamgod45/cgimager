# Breadcrumbs

麵包屑路徑。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 導覽 | `cg_breadcrumbs` | `cg_component::Breadcrumbs` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#breadcrumbs{rust}

## 樣板用法

```jinja
{{ cg_breadcrumbs(items=[{"key": "home", "label": "首頁", "url": "/"}, {"key": "orders", "label": "訂單", "current": true}]) }}
```

函式簽名：

```text
cg_breadcrumbs(items=[], label=, separator=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<nav class="cg-breadcrumbs" data-component="breadcrumbs" aria-label="麵包屑導覽">
  <ol class="cg-breadcrumbs__list">
    <li class="cg-breadcrumbs__item">
      <a class="cg-breadcrumbs__link" href="/">
        <span>首頁</span>
      </a>
    </li>
    <li class="cg-breadcrumbs__item">
      <span class="cg-breadcrumbs__separator" aria-hidden="true">/</span>
      <span class="cg-breadcrumbs__current" aria-current="page">
        <span>訂單</span>
      </span>
    </li>
  </ol>
</nav>
```

## 可用方法

| 方法 |
|---|
| `Breadcrumbs::new()` |
| `.items(items: impl IntoIterator<Item = BreadcrumbItem>)` |
| `.push(item: BreadcrumbItem)` |
| `.label(label: impl Into<String>)` |
| `.separator(separator: impl Into<Content>)` |

### BreadcrumbItem

| 方法 |
|---|
| `BreadcrumbItem::new(key: impl Into<String>, label: impl Into<Content>)` |
| `.url(url: impl Into<String>)` |
| `.icon(icon: impl Into<IconInput>)` |
| `.current(current: bool)` |

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
