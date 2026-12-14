# Quote

引言與出處。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 內容 | `cg_quote` | `cg_component::Quote` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#quote{rust}

## 樣板用法

```jinja
{{ cg_quote("簡單就是終極的複雜。", author="某位設計師", source="設計筆記", source_url="/notes") }}
```

函式簽名：

```text
cg_quote(text, author=, source=, source_url=, align=, size=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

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

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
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

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
|---|
| `Quote::new(content: impl Into<Content>)` |
| `.author(author: impl Into<Content>)` |
| `.source(title: impl Into<Content>, url: Option<&str>)` |
| `.align(alignment: &str)` |
| `.size(size: &str)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
