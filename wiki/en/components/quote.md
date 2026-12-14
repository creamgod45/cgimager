# Quote

A quotation with its source.

| Category | Template function | Rust |
|---|---|---|
| Content | `cg_quote` | `cg_component::Quote` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#quote{rust}

## Template usage

```jinja
{{ cg_quote("簡單就是終極的複雜。", author="某位設計師", source="設計筆記", source_url="/notes") }}
```

Signature:

```text
cg_quote(text, author=, source=, source_url=, align=, size=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<figure class="cg-quote cg-quote--start cg-quote--md" data-component="quote">
  <blockquote class="cg-quote__body">
    <span class="cg-quote__mark" aria-hidden="true">“</span>
    <div class="cg-quote__content">簡單就是終極的複雜。</div>
  </blockquote>
  <figcaption class="cg-quote__caption">
    <span class="cg-quote__author">某位設計師</span>
    <span aria-hidden="true">—</span>
    <cite class="cg-quote__source">
      <a href="/notes">設計筆記</a>
    </cite>
  </figcaption>
</figure>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `mark` | `<span class="cg-quote__mark">` |
| `body` | `<blockquote class="cg-quote__body">` |
| `content` | `<div class="cg-quote__content">` |
| `caption` | `<figcaption class="cg-quote__caption">` |
| `author` | `<span class="cg-quote__author">` |
| `source` | `<cite class="cg-quote__source">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#quote-slots{rust}

```jinja
{{ cg_quote("簡單就是終極的複雜。", author="某位設計師", source="設計筆記", source_url="/notes", slots={"mark": "size-5", "body": "p-4"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

| Method |
|---|
| `Quote::new(content: impl Into<Content>)` |
| `.author(author: impl Into<Content>)` |
| `.source(title: impl Into<Content>, url: Option<&str>)` |
| `.align(alignment: &str)` |
| `.size(size: &str)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
