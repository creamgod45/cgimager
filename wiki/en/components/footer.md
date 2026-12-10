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

## Methods

| Method |
|---|
| `Footer::new()` |
| `.push(column: impl Component)` |
| `.push_action(action: impl Component)` |
| `.copyright(copyright: impl Into<Content>)` |
| `.variant(variant: &str)` |
| `.bordered(bordered: bool)` |

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
