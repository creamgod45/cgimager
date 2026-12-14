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

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `list` | `<ul class="cg-navigation__list">` |
| `item` | `<li class="cg-navigation__item">` |
| `link` | `<a class="cg-navigation__link">` |
| `branch` | `.cg-navigation__branch` （上方範例沒有輸出這一層） |
| `summary` | `.cg-navigation__summary` （上方範例沒有輸出這一層） |
| `indicator` | `.cg-navigation__indicator` （上方範例沒有輸出這一層） |
| `text` | `<span class="cg-navigation__text">` |
| `label` | `<span class="cg-navigation__label">` |
| `description` | `.cg-navigation__description` （上方範例沒有輸出這一層） |
| `badge` | `.cg-navigation__badge` （上方範例沒有輸出這一層） |

<<< @/../crates/cg-component/tests/wiki_examples.rs#navigation-slots{rust}

```jinja
{{ cg_navigation(items=[{"key": "home", "label": "首頁", "url": "/", "current": true}, {"key": "settings", "label": "設定", "url": "/settings"}], slots={"list": "gap-3", "item": "p-4"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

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

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
