# Schema

Groups components as `entries`, `actions` or a `form` (with CSRF and method spoofing). `push` takes several at once: a tuple for mixed types, an array or `Vec` for one type.

| Category | Template function | Rust |
|---|---|---|
| Structure | `cg_schema` | `cg_component::Schema` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#schema{rust}

## Template usage

```jinja
{{ cg_schema(kind="form", method="PUT", action="/users/1", csrf="token", items=[cg_text_input("name", label="姓名"), cg_button("儲存", type="submit")]) }}
```

Signature:

```text
cg_schema(kind="entries", items=[], method=, action=, csrf=, multipart=, novalidate=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Content in a call block

With many components inside, write the content in a `{% call %}…{% endcall %}` block; the output is the same as passing it as a parameter.

```jinja
{% call cg_schema(kind="form", action="/orders") %}
    {{ cg_text_input("number", label="訂單編號") }}
    {{ cg_button("送出", type="submit") }}
{% endcall %}
```

This component has no named slots: the whole block becomes its main content.

Rules and caveats: [Template functions & attributes](./templates#content-in-a-call-block).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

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

## Styling inner layers

This component has a single layer: add Tailwind classes with `class` (`attrs={"class": …}` in templates).

## Methods

| Method |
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

| Method |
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

| Method |
|---|
| `Cluster::new(label: impl Into<String>)` |
| `.page(page: Page)` |
| `.pages(pages: impl IntoIterator<Item = Page>)` |
| `.slug(slug: impl Into<String>)` |
| `.active_page(slug: impl Into<String>)` |
| `.render_active_page(render: bool)` |
| `.find_page(slug: &str)` |
| `.get_slug()` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
