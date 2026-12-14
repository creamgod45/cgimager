# Schema

把元件分組：`entries`、`actions` 或 `form`（含 CSRF 與方法偽裝）。`push` 一次可以放多個元件：tuple 放不同型別，陣列或 `Vec` 放同型別。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 頁面結構 | `cg_schema` | `cg_component::Schema` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#schema{rust}

## 樣板用法

```jinja
{{ cg_schema(kind="form", method="PUT", action="/users/1", csrf="token", items=[cg_text_input("name", label="姓名"), cg_button("儲存", type="submit")]) }}
```

函式簽名：

```text
cg_schema(kind="entries", items=[], method=, action=, csrf=, multipart=, novalidate=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 用 call 區塊放內容

要放很多個元件時，可以把內容直接寫在 `{% call %}…{% endcall %}` 區塊裡，輸出跟用參數傳入相同。

```jinja
{% call cg_schema(kind="form", action="/orders") %}
    {{ cg_text_input("number", label="訂單編號") }}
    {{ cg_button("送出", type="submit") }}
{% endcall %}
```

這個元件沒有具名 slot，區塊內容全部放進主要內容。

規則與注意事項見[樣板函式與屬性](./templates#用-call-區塊放內容)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<form class="cg-schema cg-schema--form" method="POST" action="/users/1">
  <input type="hidden" name="_token" value="token" autocomplete="off">
  <input type="hidden" name="_method" value="PUT">
  <div class="cg-field" data-field="name">
    <label class="cg-field__label" for="cg-field-name">姓名</label>
    <input class="cg-field__control cg-text-input" type="text" id="cg-field-name" name="name" data-component="text-input">
  </div>
  <div class="cg-field" data-field="email">
    <label class="cg-field__label" for="cg-field-email">Email</label>
    <input class="cg-field__control cg-text-input" type="email" id="cg-field-email" name="email" data-component="text-input">
  </div>
  <div class="cg-field" data-field="role">
    <label class="cg-field__label" for="cg-field-role">角色</label>
    <select class="cg-field__control cg-select" id="cg-field-role" name="role" data-component="select">
      <option value="admin">管理員</option>
      <option value="user">一般使用者</option>
    </select>
  </div>
  <button class="cg-action cg-button cg-action--solid cg-action--primary cg-action--md" data-component="button" type="submit">
    <span class="cg-action__label">儲存</span>
  </button>
</form>
```

## 調整內層樣式

這個元件只有一層，用 `class`（樣板用 `attrs={"class": …}`）加 Tailwind class 即可。

## 可用方法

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
