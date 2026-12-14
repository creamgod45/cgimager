# RichTextEditor

A rich text editor.

| Category | Template function | Rust |
|---|---|---|
| Form Fields | `cg_rich_text_editor` | `cg_component::RichTextEditor` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#rich-text-editor{rust}

## Template usage

```jinja
{{ cg_rich_text_editor("body", label="內容", placeholder="輸入內容", height="md") }}
```

Signature:

```text
cg_rich_text_editor(name, label=, value=, placeholder=, height=, max_length=, tools=, ...)
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-field" data-field="body" data-rich-text-editor data-rich-text-readonly="false" data-rich-text-server-invalid="false">
  <label class="cg-field__label" for="cg-field-body">內容</label>
  <div class="cg-rich-text-editor cg-rich-text-editor--md">
    <div class="cg-rich-text-editor__toolbar" role="toolbar" aria-label="文字格式">
      <button type="button" class="cg-rich-text-editor__tool" data-rich-text-command="bold" aria-label="粗體" title="粗體">粗體</button>
      <button type="button" class="cg-rich-text-editor__tool" data-rich-text-command="italic" aria-label="斜體" title="斜體">斜體</button>
      <button type="button" class="cg-rich-text-editor__tool" data-rich-text-command="underline" aria-label="底線" title="底線">底線</button>
      <button type="button" class="cg-rich-text-editor__tool" data-rich-text-command="insertUnorderedList" aria-label="項目符號" title="項目符號">項目符號</button>
      <button type="button" class="cg-rich-text-editor__tool" data-rich-text-command="insertOrderedList" aria-label="編號清單" title="編號清單">編號清單</button>
    </div>
    <div class="cg-rich-text-editor__content" id="cg-field-body" role="textbox" contenteditable="true" tabindex="0" aria-multiline="true" data-placeholder="輸入內容" data-component="rich-text-editor" data-rich-text-content>
    </div>
    <textarea class="cg-visually-hidden" name="body" tabindex="-1" aria-hidden="true" data-rich-text-value>
    </textarea>
  </div>
</div>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `field` | `<div class="cg-field">` |
| `label` | `<label class="cg-field__label">` |
| `required` | `.cg-field__required` (not in the example above) |
| `help` | `.cg-field__help` (not in the example above) |
| `error` | `.cg-field__error` (not in the example above) |
| `toolbar` | `<div class="cg-rich-text-editor__toolbar">` |
| `tool` | `<button class="cg-rich-text-editor__tool">` |
| `content` | `<div class="cg-rich-text-editor__content">` |
| `count` | `.cg-rich-text-editor__count` (not in the example above) |

<<< @/../crates/cg-component/tests/wiki_examples.rs#rich-text-editor-slots{rust}

```jinja
{{ cg_rich_text_editor("body", label="內容", placeholder="輸入內容", height="md", slots={"field": "mb-6", "label": "text-lg font-semibold"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Validation errors & old input

Back on this page after a failed validation, the field shows its first error from the session on its own (an explicit `.error()` wins), and most fields refill the submitted value. With several forms on a page, use `.error_bag("name")`. See [Validation errors & old input](./form-errors).

## Methods

| Method |
|---|
| `RichTextEditor::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.value(value: impl Into<Content>)` |
| `.placeholder(placeholder: impl Into<String>)` |
| `.height(height: &str)` |
| `.max_length(max: u32)` |
| `.tools(tools: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
