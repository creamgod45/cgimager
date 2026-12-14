# Tabs

Tabbed content.

| Category | Template function | Rust |
|---|---|---|
| Data | `cg_tabs` | `cg_component::Tabs` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#tabs{rust}

## Template usage

```jinja
{{ cg_tabs(tabs=[{"key": "overview", "label": "概覽", "content": "概覽內容"}, {"key": "settings", "label": "設定", "content": "設定內容"}], active="overview") }}
```

Signature:

```text
cg_tabs(tabs=[], active=, orientation=, activation=, label=, state_key=, scope=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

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

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `list` | `<div class="cg-tabs__list">` |
| `tab` | `<button class="cg-tabs__tab">` |
| `panels` | `<div class="cg-tabs__panels">` |
| `panel` | `<section class="cg-tabs__panel">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#tabs-slots{rust}

```jinja
{{ cg_tabs(tabs=[{"key": "overview", "label": "概覽", "content": "概覽內容"}, {"key": "settings", "label": "設定", "content": "設定內容"}], active="overview", slots={"list": "gap-3", "tab": "p-4"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

| Method |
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

| Method |
|---|
| `Tab::new(key: impl Into<String>, label: impl Into<Content>, content: impl Into<Content>)` |
| `.icon(icon: impl Into<IconInput>)` |
| `.disabled(disabled: bool)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
