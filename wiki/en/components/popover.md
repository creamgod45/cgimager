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
cg_popover(trigger, body, id=, title=, label=, placement=, align=, width=, offset=, open=, dismissible=, close_label=, state_key=, scope=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-floating-root cg-popover-root" data-render-blade-object="popover-55559dbe4398" data-render-allow="state:read state:write" data-component="popover" data-floating="popover" data-floating-placement="bottom" data-floating-align="start" data-floating-offset="8" data-floating-state="open" data-floating-open="false">
  <button class="cg-action cg-button cg-action--solid cg-action--primary cg-action--md" data-component="button" type="button" data-floating-trigger="" aria-haspopup="dialog" aria-controls="cg-popover-zPOa2N5PVg" aria-expanded="false">
    <span class="cg-action__label">說明</span>
  </button>
  <div class="cg-popover cg-popover--md" id="cg-popover-zPOa2N5PVg" role="dialog" data-floating-panel tabindex="-1" aria-labelledby="cg-popover-zPOa2N5PVg-title" hidden>
    <div class="cg-popover__header">
      <div class="cg-popover__title" id="cg-popover-zPOa2N5PVg-title">提示</div>
      <button type="button" class="cg-popover__close" data-floating-close aria-label="關閉浮動內容">×</button>
    </div>
    <div class="cg-popover__content">這是說明內容</div>
  </div>
</div>
```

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

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
