# Footer

A page footer.

| Category | Template function | Rust |
|---|---|---|
| Structure | `cg_footer` | `cg_component::Footer` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#footer{rust}

## Template usage

```jinja
{{ cg_footer(copyright="© 2026 Example") }}
```

Signature:

```text
cg_footer(copyright=, variant=, bordered=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<footer class="cg-footer cg-footer--default cg-footer--bordered" data-component="footer">
  <div class="cg-footer__bottom">
    <div class="cg-footer__copyright">© 2026 Example</div>
  </div>
</footer>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `columns` | `.cg-footer__columns` (not in the example above) |
| `actions` | `.cg-footer__actions` (not in the example above) |
| `bottom` | `<div class="cg-footer__bottom">` |
| `copyright` | `<div class="cg-footer__copyright">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#footer-slots{rust}

```jinja
{{ cg_footer(copyright="© 2026 Example", slots={"bottom": "p-4", "copyright": "text-sm text-gray-500"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

| Method |
|---|
| `Footer::new()` |
| `.push(column: impl Component)` |
| `.push_action(action: impl Component)` |
| `.copyright(copyright: impl Into<Content>)` |
| `.variant(variant: &str)` |
| `.bordered(bordered: bool)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
