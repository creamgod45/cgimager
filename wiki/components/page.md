# Page

有標題的頁面，由多個 Schema 組成；`schemas([...])` 一次放多個。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 頁面結構 | `cg_page` | `cg_component::Page` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#page{rust}

## 樣板用法

```jinja
{{ cg_page(title="使用者", schemas=[cg_schema(items=[cg_badge("3 位使用者")])]) }}
```

函式簽名：

```text
cg_page(title=, schemas=[], slug=, url=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<main class="cg-page" data-page="使用者">
  <header class="cg-page__header">
    <h1 class="cg-page__title">使用者</h1>
  </header>
  <div class="cg-page__schemas">
    <div class="cg-schema cg-schema--entries" data-schema="entries">
      <span class="cg-badge cg-badge--neutral cg-badge--md cg-badge--rounded" data-component="badge">
        <span class="cg-badge__label">3 位使用者</span>
      </span>
    </div>
    <div class="cg-schema cg-schema--actions" role="group" data-schema="actions">
      <button class="cg-action cg-button cg-action--solid cg-action--primary cg-action--md" data-component="button" type="button">
        <span class="cg-action__label">新增</span>
      </button>
      <button class="cg-action cg-button cg-action--solid cg-action--primary cg-action--md" data-component="button" type="button">
        <span class="cg-action__label">匯出</span>
      </button>
    </div>
  </div>
</main>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `header` | `<header class="cg-page__header">` |
| `title` | `<h1 class="cg-page__title">` |
| `schemas` | `<div class="cg-page__schemas">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#page-slots{rust}

```jinja
{{ cg_page(title="使用者", schemas=[cg_schema(items=[cg_badge("3 位使用者")])], slots={"header": "p-4", "title": "text-lg font-semibold"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
|---|
| `Page::new(title: impl Into<String>)` |
| `.schema(schema: Schema)` |
| `.schemas(schemas: impl IntoIterator<Item = Schema>)` |
| `.schema_html(html: Html)` |
| `.slug(slug: impl Into<String>)` |
| `.url(url: impl Into<String>)` |
| `.title()` |
| `.get_slug()` |

### Schema

| 方法 |
|---|
| `Schema::entries()` |
| `Schema::actions()` |
| `Schema::form()` |
| `.push(component: impl Component)` |
| `.push_html(html: Html)` |
| `.method(method: &str)` |
| `.action(action: &str)` |
| `.csrf(token: Option<&str>)` |
| `.multipart(multipart: bool)` |
| `.novalidate(novalidate: bool)` |

### Cluster

| 方法 |
|---|
| `Cluster::new(label: impl Into<String>)` |
| `.page(page: Page)` |
| `.pages(pages: impl IntoIterator<Item = Page>)` |
| `.slug(slug: impl Into<String>)` |
| `.active_page(slug: impl Into<String>)` |
| `.render_active_page(render: bool)` |
| `.find_page(slug: &str)` |
| `.get_slug()` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
