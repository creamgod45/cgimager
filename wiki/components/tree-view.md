# TreeView

階層樹狀清單。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 資料呈現 | `cg_tree_view` | `cg_component::TreeView` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#tree-view{rust}

## 樣板用法

```jinja
{{ cg_tree_view(nodes=[{"key": "src", "label": "src", "expanded": true, "children": [{"key": "main", "label": "main.rs"}]}]) }}
```

函式簽名：

```text
cg_tree_view(nodes=[], label=, selection=, selected=, expanded=, scope=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-tree-shell" data-render-blade-object="tree-34f0c8d39db7" data-render-allow="state:read state:write" id="cg-tree-tree-34f0c8d39db7" data-component="tree-view" data-tree data-tree-selection="single" data-tree-selected="null" data-tree-expanded="[&quot;src&quot;]" data-tree-selection-key="selected" data-tree-expanded-key="expanded">
  <ul class="cg-tree" role="tree" aria-label="樹狀導覽">
    <li class="cg-tree__item" id="cg-tree-tree-34f0c8d39db7-item-src" role="treeitem" data-tree-item="src" aria-level="1" aria-posinset="1" aria-setsize="1" tabindex="0" aria-expanded="true" aria-selected="false">
      <div class="cg-tree__row" data-tree-row>
        <button type="button" class="cg-tree__toggle" data-tree-toggle tabindex="-1" aria-label="切換 src">
          <span aria-hidden="true">›</span>
        </button>
        <span class="cg-tree__label">src</span>
      </div>
      <ul class="cg-tree__group" role="group" data-tree-group>
        <li class="cg-tree__item" id="cg-tree-tree-34f0c8d39db7-item-main" role="treeitem" data-tree-item="main" aria-level="2" aria-posinset="1" aria-setsize="1" tabindex="-1" aria-selected="false">
          <div class="cg-tree__row" data-tree-row>
            <span class="cg-tree__spacer" aria-hidden="true">
            </span>
            <span class="cg-tree__label">main.rs</span>
          </div>
        </li>
      </ul>
    </li>
  </ul>
</div>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `tree` | `<ul class="cg-tree">` |
| `group` | `<ul class="cg-tree__group">` |
| `item` | `<li class="cg-tree__item">` |
| `row` | `<div class="cg-tree__row">` |
| `toggle` | `<button class="cg-tree__toggle">` |
| `spacer` | `<span class="cg-tree__spacer">` |
| `label` | `<span class="cg-tree__label">` |
| `description` | `.cg-tree__description` （上方範例沒有輸出這一層） |

<<< @/../crates/cg-component/tests/wiki_examples.rs#tree-view-slots{rust}

```jinja
{{ cg_tree_view(nodes=[{"key": "src", "label": "src", "expanded": true, "children": [{"key": "main", "label": "main.rs"}]}], slots={"tree": "p-4", "group": "gap-3"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
|---|
| `TreeView::new()` |
| `.nodes(nodes: impl IntoIterator<Item = TreeNode>)` |
| `.push(node: TreeNode)` |
| `.label(label: impl Into<String>)` |
| `.selection(mode: &str)` |
| `.selected(keys: impl IntoIterator<Item = impl Into<String>>)` |
| `.expanded(keys: impl IntoIterator<Item = impl Into<String>>)` |
| `.state_keys(selection: impl Into<String>, expanded: impl Into<String>)` |
| `.scope(scope: impl Into<String>)` |

### TreeNode

| 方法 |
|---|
| `TreeNode::new(key: impl Into<String>, label: impl Into<Content>)` |
| `.description(description: impl Into<String>)` |
| `.icon(icon: impl Into<IconInput>)` |
| `.url(url: impl Into<String>)` |
| `.disabled(disabled: bool)` |
| `.selected(selected: bool)` |
| `.expanded(expanded: bool)` |
| `.push(child: Self)` |
| `.children(children: impl IntoIterator<Item = Self>)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
