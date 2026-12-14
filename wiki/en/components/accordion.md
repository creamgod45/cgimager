# Accordion

Collapsible panels built on native `<details>`.

| Category | Template function | Rust |
|---|---|---|
| Data | `cg_accordion` | `cg_component::Accordion` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#accordion{rust}

## Template usage

```jinja
{{ cg_accordion(items=[{"key": "q1", "label": "如何退貨？", "content": "七天內可退貨。", "open": true}, {"key": "q2", "label": "運費怎麼算？", "content": "滿千免運。"}]) }}
```

Signature:

```text
cg_accordion(items=[], single=, label=, group_name=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-accordion" data-component="accordion">
  <details class="cg-accordion__item" id="cg-accordion-b93267f89d6f-q1" data-accordion-item="q1" open>
    <summary class="cg-accordion__summary" id="cg-accordion-b93267f89d6f-q1-summary" aria-controls="cg-accordion-b93267f89d6f-q1-content">
      <span class="cg-accordion__label">
        <span>如何退貨？</span>
      </span>
      <span class="cg-accordion__indicator" aria-hidden="true">⌄</span>
    </summary>
    <div class="cg-accordion__content" id="cg-accordion-b93267f89d6f-q1-content" role="region" aria-labelledby="cg-accordion-b93267f89d6f-q1-summary">七天內可退貨。</div>
  </details>
  <details class="cg-accordion__item" id="cg-accordion-b93267f89d6f-q2" data-accordion-item="q2">
    <summary class="cg-accordion__summary" id="cg-accordion-b93267f89d6f-q2-summary" aria-controls="cg-accordion-b93267f89d6f-q2-content">
      <span class="cg-accordion__label">
        <span>運費怎麼算？</span>
      </span>
      <span class="cg-accordion__indicator" aria-hidden="true">⌄</span>
    </summary>
    <div class="cg-accordion__content" id="cg-accordion-b93267f89d6f-q2-content" role="region" aria-labelledby="cg-accordion-b93267f89d6f-q2-summary">滿千免運。</div>
  </details>
</div>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `item` | `<details class="cg-accordion__item">` |
| `summary` | `<summary class="cg-accordion__summary">` |
| `label` | `<span class="cg-accordion__label">` |
| `indicator` | `<span class="cg-accordion__indicator">` |
| `content` | `<div class="cg-accordion__content">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#accordion-slots{rust}

```jinja
{{ cg_accordion(items=[{"key": "q1", "label": "如何退貨？", "content": "七天內可退貨。", "open": true}, {"key": "q2", "label": "運費怎麼算？", "content": "滿千免運。"}], slots={"item": "p-4", "summary": "text-sm text-gray-500"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## Methods

| Method |
|---|
| `Accordion::new()` |
| `.items(items: impl IntoIterator<Item = AccordionItem>)` |
| `.push(item: AccordionItem)` |
| `.single(single: bool)` |
| `.label(label: impl Into<String>)` |
| `.group_name(name: impl Into<String>)` |

### AccordionItem

| Method |
|---|
| `AccordionItem::new(key: impl Into<String>, label: impl Into<Content>, content: impl Into<Content>)` |
| `.icon(icon: impl Into<IconInput>)` |
| `.open(open: bool)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
