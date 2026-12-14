# Accordion

以原生 `<details>` 實作的折疊面板。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 資料呈現 | `cg_accordion` | `cg_component::Accordion` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#accordion{rust}

## 樣板用法

```jinja
{{ cg_accordion(items=[{"key": "q1", "label": "如何退貨？", "content": "七天內可退貨。", "open": true}, {"key": "q2", "label": "運費怎麼算？", "content": "滿千免運。"}]) }}
```

函式簽名：

```text
cg_accordion(items=[], single=, label=, group_name=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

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

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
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

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
|---|
| `Accordion::new()` |
| `.items(items: impl IntoIterator<Item = AccordionItem>)` |
| `.push(item: AccordionItem)` |
| `.single(single: bool)` |
| `.label(label: impl Into<String>)` |
| `.group_name(name: impl Into<String>)` |

### AccordionItem

| 方法 |
|---|
| `AccordionItem::new(key: impl Into<String>, label: impl Into<Content>, content: impl Into<Content>)` |
| `.icon(icon: impl Into<IconInput>)` |
| `.open(open: bool)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
