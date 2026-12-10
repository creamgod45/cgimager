# File

A file download card.

| Category | Template function | Rust |
|---|---|---|
| Content | `cg_file` | `cg_component::File` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#file{rust}

## Template usage

```jinja
{{ cg_file("報價單.pdf", "/files/quote.pdf", size_bytes=204800, mime_type="application/pdf") }}
```

Signature:

```text
cg_file(name, url, description=, size_bytes=, mime_type=, modified_at=, icon=, download=, new_tab=, variant=, disabled=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<article class="cg-file cg-file--default" data-component="file">
  <a class="cg-file__content" href="/files/quote.pdf" target="_self">
    <span class="cg-file__icon">
      <svg class="cg-icon cg-icon--lg" data-component="icon" data-icon="file" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" focusable="false" aria-hidden="true">
        <path d="M6 2h8l4 4v16H6z" />
        <path d="M14 2v5h5" />
      </svg>
    </span>
    <span class="cg-file__body">
      <span class="cg-file__name">報價單.pdf</span>
      <span class="cg-file__metadata">
        <span>PDF</span>
        <span>200 KB</span>
        <span>application/pdf</span>
      </span>
    </span>
    <span class="cg-file__download" aria-hidden="true">
      <svg class="cg-icon cg-icon--sm" data-component="icon" data-icon="download" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" focusable="false" aria-hidden="true">
        <path d="M12 3v12" />
        <path d="m7 10 5 5 5-5" />
        <path d="M5 21h14" />
      </svg>
    </span>
  </a>
</article>
```

## Methods

| Method |
|---|
| `File::new(name: impl Into<Content>, url: impl Into<String>)` |
| `.description(description: impl Into<Content>)` |
| `.size_bytes(bytes: u64)` |
| `.mime_type(mime: impl Into<String>)` |
| `.modified_at(formatted: impl Into<String>)` |
| `.icon(icon: impl Into<IconInput>)` |
| `.download(filename: Option<&str>)` |
| `.new_tab(new_tab: bool)` |
| `.variant(variant: &str)` |
| `.disabled(disabled: bool)` |

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
