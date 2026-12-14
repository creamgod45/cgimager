# Link

A hyperlink styled like a button.

| Category | Template function | Rust |
|---|---|---|
| Actions | `cg_link` | `cg_component::Link` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#link{rust}

## Template usage

```jinja
{{ cg_link("說明文件", "/docs", new_tab=true) }}
```

Signature:

```text
cg_link(label, url, color=, size=, variant=, icon=, icon_position=, icon_only=, /// disabled=, target=, new_tab=, rel=, download=, opens=, closes=, toggles=, state_set=, linker_call=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<a class="cg-action cg-link cg-action--solid cg-action--primary cg-action--md" data-component="link" href="/docs" target="_blank" rel="noopener noreferrer">
  <span class="cg-action__label">說明文件</span>
</a>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `label` | `<span class="cg-action__label">` |
| `icon` | `.cg-icon` (not in the example above) |

<<< @/../crates/cg-component/tests/wiki_examples.rs#link-slots{rust}

```jinja
{{ cg_link("說明文件", "/docs", new_tab=true, slots={"label": "text-lg font-semibold"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Opening windows and calling Linker

Link has the same interaction methods as [Button](./button#controlling-other-interactive-components) (PHP `HasActionInteraction`):

| Rust | Template keyword | Output |
|---|---|---|
| `.state_set(key, value)` | `state_set={key: value}` | `data-state-set="key=<JSON>"` |
| `.state_toggle(key)` | `toggles=key` | `data-state-toggle="key"` |
| `.opens_modal(key)` / `.closes_modal(key)` | `opens=key` / `closes=key` | `data-state-set="key=true/false"` |
| `.linker_call(LinkerCall or method name)` | `linker_call=...` | `data-linker-bind` |

```jinja
{{ cg_link("Details", "#order-tabs", state_set={"activeTab": "detail"}) }}
{{ cg_link("Edit", "#", opens="editOrder") }}
```

Writing state doesn't cancel the link's default action (same as PHP): the state changes and the browser still follows `href`. So keep `href` to an in-page anchor (`#order-tabs` scrolls to the tabs) or `#`, and don't write state on a link that navigates away. For a pure toggle, use a Button. `linker_call` defaults to `prevent: true`, so it doesn't follow `href`.

A disabled Link (`disabled=true`) renders a `<span>` and drops these interaction attributes.

## Methods

| Method |
|---|
| `Link::new(label: impl Into<Content>, url: impl Into<String>)` |
| `.color(color: Color)` |
| `.size(size: Size)` |
| `.variant(variant: Variant)` |
| `.icon(icon: impl Into<IconInput>)` |
| `.icon_position(position: IconPosition)` |
| `.icon_only(accessible_label: Option<&str>)` |
| `.disabled(disabled: bool)` |
| `.target(target: &str)` |
| `.new_tab(new_tab: bool)` |
| `.rel(relations: &str)` |
| `.download(filename: Option<&str>)` |
| `.state_set(key: &str, value: impl Into<serde_json::Value>)` |
| `.state_toggle(key: &str)` |
| `.opens_modal(key: &str)` |
| `.closes_modal(key: &str)` |
| `.linker_call(call: impl Into<LinkerCall>)` |
| `.linker_bind(bindings: impl IntoIterator<Item = impl Into<LinkerCall>>)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
