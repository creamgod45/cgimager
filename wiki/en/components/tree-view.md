# TreeView

A hierarchical tree.

| Category | Template function | Rust |
|---|---|---|
| Data | `cg_tree_view` | `cg_component::TreeView` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#tree-view{rust}

## Template usage

```jinja
{{ cg_tree_view(nodes=[{"key": "src", "label": "src", "expanded": true, "children": [{"key": "main", "label": "main.rs"}]}]) }}
```

Signature:

```text
cg_tree_view(nodes=[], label=, selection=, selected=, expanded=, scope=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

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

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `tree` | `<ul class="cg-tree">` |
| `group` | `<ul class="cg-tree__group">` |
| `item` | `<li class="cg-tree__item">` |
| `row` | `<div class="cg-tree__row">` |
| `toggle` | `<button class="cg-tree__toggle">` |
| `spacer` | `<span class="cg-tree__spacer">` |
| `label` | `<span class="cg-tree__label">` |
| `description` | `.cg-tree__description` (not in the example above) |

<<< @/../crates/cg-component/tests/wiki_examples.rs#tree-view-slots{rust}

```jinja
{{ cg_tree_view(nodes=[{"key": "src", "label": "src", "expanded": true, "children": [{"key": "main", "label": "main.rs"}]}], slots={"tree": "p-4", "group": "gap-3"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

| Method |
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

| Method |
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

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
