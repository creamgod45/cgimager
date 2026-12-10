# Cluster

多個 Page 共用一組導覽，並顯示作用中的頁面。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 頁面結構 | `cg_cluster` | `cg_component::Cluster` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#cluster{rust}

## 樣板用法

```jinja
{{ cg_cluster(label="後台", pages=[{"title": "使用者"}, {"title": "設定"}], active="使用者") }}
```

函式簽名：

```text
cg_cluster(label=, pages=[{title, slug, url, schemas}], active=, slug=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<section class="cg-cluster" data-cluster="後台">
  <header class="cg-cluster__header">
    <h2 class="cg-cluster__title">後台</h2>
  </header>
  <nav class="cg-cluster__navigation" aria-label="後台">
    <a href="#使用者" aria-current="page" class="is-active" data-page-link="使用者">使用者</a>
    <a href="#設定" data-page-link="設定">設定</a>
  </nav>
  <div class="cg-cluster__page" data-active-page="使用者">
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
      </div>
    </main>
  </div>
</section>
```

## 可用方法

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

### Page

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

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
