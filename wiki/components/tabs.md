# Tabs

頁籤切換。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 資料呈現 | `cg_tabs` | `cg_component::Tabs` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#tabs{rust}

## 樣板用法

```jinja
{{ cg_tabs(tabs=[{"key": "overview", "label": "概覽", "content": "概覽內容"}, {"key": "settings", "label": "設定", "content": "設定內容"}], active="overview") }}
```

函式簽名：

```text
cg_tabs(tabs=[], active=, orientation=, activation=, label=, state_key=, scope=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-tabs cg-tabs--horizontal" data-render-blade-object="tabs-c99a233e1014" data-render-allow="state:read state:write" id="cg-tabs-tabs-c99a233e1014" data-component="tabs" data-tabs="activeTab" data-tabs-active="overview" data-tabs-activation="automatic">
  <div class="cg-tabs__list" role="tablist" aria-label="頁籤" aria-orientation="horizontal">
    <button type="button" class="cg-tabs__tab is-active" id="cg-tabs-tabs-c99a233e1014-tab-overview" role="tab" data-tab-value="overview" aria-controls="cg-tabs-tabs-c99a233e1014-panel-overview" aria-selected="true" tabindex="0">
      <span>概覽</span>
    </button>
    <button type="button" class="cg-tabs__tab" id="cg-tabs-tabs-c99a233e1014-tab-settings" role="tab" data-tab-value="settings" aria-controls="cg-tabs-tabs-c99a233e1014-panel-settings" aria-selected="false" tabindex="-1">
      <span>設定</span>
    </button>
  </div>
  <div class="cg-tabs__panels">
    <section class="cg-tabs__panel" id="cg-tabs-tabs-c99a233e1014-panel-overview" role="tabpanel" data-tab-panel="overview" aria-labelledby="cg-tabs-tabs-c99a233e1014-tab-overview" tabindex="0">概覽內容</section>
    <section class="cg-tabs__panel" id="cg-tabs-tabs-c99a233e1014-panel-settings" role="tabpanel" data-tab-panel="settings" aria-labelledby="cg-tabs-tabs-c99a233e1014-tab-settings" tabindex="0" hidden>設定內容</section>
  </div>
</div>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `list` | `<div class="cg-tabs__list">` |
| `tab` | `<button class="cg-tabs__tab">` |
| `panels` | `<div class="cg-tabs__panels">` |
| `panel` | `<section class="cg-tabs__panel">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#tabs-slots{rust}

```jinja
{{ cg_tabs(tabs=[{"key": "overview", "label": "概覽", "content": "概覽內容"}, {"key": "settings", "label": "設定", "content": "設定內容"}], active="overview", slots={"list": "gap-3", "tab": "p-4"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
|---|
| `Tabs::new()` |
| `.tabs(tabs: impl IntoIterator<Item = Tab>)` |
| `.push(tab: Tab)` |
| `.active(key: impl Into<String>)` |
| `.orientation(orientation: &str)` |
| `.activation(activation: &str)` |
| `.label(label: impl Into<String>)` |
| `.state_key(key: impl Into<String>)` |
| `.scope(scope: impl Into<String>)` |

### Tab

| 方法 |
|---|
| `Tab::new(key: impl Into<String>, label: impl Into<Content>, content: impl Into<Content>)` |
| `.icon(icon: impl Into<IconInput>)` |
| `.disabled(disabled: bool)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
