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

## 可用方法

| 方法 |
|---|
| `Quote::new(content: impl Into<Content>)` |
| `.author(author: impl Into<Content>)` |
| `.source(title: impl Into<Content>, url: Option<&str>)` |
| `.align(alignment: &str)` |
| `.size(size: &str)` |

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
