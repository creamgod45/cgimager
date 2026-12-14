# Popover

Floating content positioned next to its trigger.

| Category | Template function | Rust |
|---|---|---|
| Overlays | `cg_popover` | `cg_component::Popover` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#popover{rust}

## Template usage

```jinja
{{ cg_popover(cg_button("說明"), "這是說明內容", title="提示") }}
```

Signature:

```text
cg_popover(trigger, body?, id=, title=, label=, placement=, align=, width=, offset=, open=, dismissible=, close_label=, state_key=, scope=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Content in a call block

With many components inside, write the content in a `{% call %}…{% endcall %}` block; the output is the same as passing it as a parameter.

```jinja
{% call cg_popover(cg_button("說明"), title="運費") %}
    <p>滿 NT$1,000 免運，離島另計。</p>
{% endcall %}
```

This component has no named slots: the whole block becomes its main content.

Rules and caveats: [Template functions & attributes](./templates#content-in-a-call-block).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-floating-root cg-popover-root" data-render-blade-object="popover-bbdf66a73b05" data-render-allow="state:read state:write" data-component="popover" data-floating="popover" data-floating-placement="bottom" data-floating-align="start" data-floating-offset="8" data-floating-state="open" data-floating-open="false">
  <button class="cg-action cg-button cg-action--solid cg-action--primary cg-action--md" data-component="button" type="button" data-floating-trigger="" aria-haspopup="dialog" aria-controls="cg-popover-X6V708fDuJ" aria-expanded="false">
    <span class="cg-action__label">說明</span>
  </button>
  <div class="cg-popover cg-popover--md" id="cg-popover-X6V708fDuJ" role="dialog" data-floating-panel tabindex="-1" aria-labelledby="cg-popover-X6V708fDuJ-title" hidden>
    <div class="cg-popover__header">
      <div class="cg-popover__title" id="cg-popover-X6V708fDuJ-title">提示</div>
      <button type="button" class="cg-popover__close" data-floating-close aria-label="關閉浮動內容">×</button>
    </div>
    <div class="cg-popover__content">這是說明內容</div>
  </div>
</div>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `panel` | `<div class="cg-popover">` |
| `header` | `<div class="cg-popover__header">` |
| `title` | `<div class="cg-popover__title">` |
| `close` | `<button class="cg-popover__close">` |
| `content` | `<div class="cg-popover__content">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#popover-slots{rust}

```jinja
{{ cg_popover(cg_button("說明"), "這是說明內容", title="提示", slots={"panel": "p-4", "header": "p-4"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

| Method |
|---|
| `Popover::new(trigger: impl Component, content: impl Into<Content>)` |
| `Popover::with_trigger_html(trigger: Html, content: impl Into<Content>)` |
| `.id(id: impl Into<String>)` |
| `.push(component: impl Component)` |
| `.title(title: impl Into<Content>)` |
| `.label(label: impl Into<String>)` |
| `.placement(placement: &str, align: &str)` |
| `.width(width: &str)` |
| `.offset(pixels: u8)` |
| `.open(open: bool)` |
| `.dismissible(dismissible: bool, close_label: Option<&str>)` |
| `.state_key(key: impl Into<String>)` |
| `.scope(scope: impl Into<String>)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
