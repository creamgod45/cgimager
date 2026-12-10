# Navigation

可巢狀的主導覽選單。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 導覽 | `cg_navigation` | `cg_component::Navigation` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#navigation{rust}

## 樣板用法

```jinja
{{ cg_navigation(items=[{"key": "home", "label": "首頁", "url": "/", "current": true}, {"key": "settings", "label": "設定", "url": "/settings"}]) }}
```

函式簽名：

```text
cg_navigation(items=[], label=, orientation=, single=, group_name=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<nav class="cg-navigation cg-navigation--vertical" data-component="navigation" aria-label="主要導覽">
  <ul class="cg-navigation__list" data-navigation-level="1">
    <li class="cg-navigation__item is-current" data-navigation-item="home">
      <a class="cg-navigation__link" href="/" aria-current="page">
        <span class="cg-navigation__text">
          <span class="cg-navigation__label">首頁</span>
        </span>
      </a>
    </li>
    <li class="cg-navigation__item" data-navigation-item="settings">
      <a class="cg-navigation__link" href="/settings">
        <span class="cg-navigation__text">
          <span class="cg-navigation__label">設定</span>
        </span>
      </a>
    </li>
  </ul>
</nav>
```

## 可用方法

| 方法 |
|---|
| `Navigation::new()` |
| `.items(items: impl IntoIterator<Item = NavigationItem>)` |
| `.push(item: NavigationItem)` |
| `.label(label: impl Into<String>)` |
| `.orientation(orientation: &str)` |
| `.single(single: bool)` |
| `.group_name(name: impl Into<String>)` |

### NavigationItem

| 方法 |
|---|
| `NavigationItem::new(key: impl Into<String>, label: impl Into<Content>)` |
| `.url(url: impl Into<String>)` |
| `.description(description: impl Into<String>)` |
| `.badge(badge: impl Into<Content>)` |
| `.icon(icon: impl Into<IconInput>)` |
| `.push(child: Self)` |
| `.children(children: impl IntoIterator<Item = Self>)` |
| `.current(current: bool)` |
| `.disabled(disabled: bool)` |
| `.expanded(expanded: bool)` |

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
