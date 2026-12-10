# 教學：可搜尋的客戶列表

做一個列表頁：打字即搜尋、顯示筆數、可刪除，只能看到與刪除自己的客戶。

最終成品是 **一個 model、一個 Linker 元件、一個 handler、一個模板**，沒有 JS。

## 1. 規劃：誰做什麼

| 需求 | 交給 |
|---|---|
| 搜尋關鍵字 | Linker 記在伺服器狀態（Stateful） |
| 筆數 | Linker 回 `data` → `data-state-text` |
| 列表 | Linker 回 `dom.repeat`，只送 JSON；首屏資料嵌在頁面裡 |
| 搜尋框的字在重畫後保留 | 客戶端 state（`data-state-bind`） |
| 刪除 | Linker 方法 + policy + `data-linker-confirm-danger` |

::: info 為什麼列表不用片段渲染
PHP 版這裡用 `render.fragment` 請 Controller 重畫列表。Rust 的片段函式**拿不到登入的使用者**（`RenderInput` 只有 `method`、`params`、`target`、`url`），沒辦法只列出「自己的」客戶。Linker 有 `context.user`，所以由它查資料、用 `dom.repeat` 送出去最自然。列表結構每列都一樣，也正是 `dom.repeat` 的強項。
:::

## 2. Migration 與 model

```bash
laravel make:migration create_customers_table
```

```rust
// database/migrations/2026_12_02_000000_create_customers_table.rs
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("customers", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("email");
            table.timestamps();

            table.index(["user_id", "name"]);
        })
        .await
}
```

model 與 policy 放同一個檔案：

```rust
// src/models/customer.rs
use laravel::auth::policy;
use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Customer {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub email: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct CustomerPolicy;

#[policy]
impl CustomerPolicy {
    pub fn delete(user: &User, customer: &Customer) -> bool {
        user.id == customer.user_id
    }
}
```

`src/models/mod.rs` 加上 `mod customer;` 與 `pub use customer::{Customer, CustomerPolicy};`，再跑 `laravel migrate`。

## 3. Linker 元件

```rust
// src/cg/customer.rs
use cg_component::runtime::linker::{Action, Args, LinkerComponent, LinkerContext, LinkerResponse};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::models::{Customer, CustomerPolicy, User};

#[derive(Default, Serialize, Deserialize)]
pub struct CustomerList {
    keyword: String,
}

impl LinkerComponent for CustomerList {
    const ALIAS: &'static str = "customerList";
    const METHODS: &'static [&'static str] = &["search", "delete"];
    const ALLOWS_REFERER_URLS: &'static [&'static str] = &["/customers"];

    async fn call(&mut self, context: &LinkerContext, method: &str, args: Args) -> laravel::Result<LinkerResponse> {
        let user = current_user(context).await?;

        match method {
            "search" => {
                let keyword = args.get("keyword").and_then(Value::as_str).unwrap_or_default().trim();
                if keyword.chars().count() > 64 {
                    return Ok(LinkerResponse::validation([("keyword", "關鍵字最多 64 個字。")]));
                }
                self.keyword = keyword.to_owned();
            }
            "delete" => {
                let Some(id) = args.get("id").and_then(Value::as_i64) else {
                    return Ok(LinkerResponse::validation([("id", "缺少客戶編號。")]));
                };
                let customer = Customer::find_or_fail(id).await?;
                user.authorize(CustomerPolicy::delete, &customer).await?;
                customer.delete().await?;
            }
            _ => unreachable!("METHODS lists every method"),
        }

        let rows = rows(&user, &self.keyword).await?;
        let response = LinkerResponse::ok()
            .data("matchCount", rows.len())
            .then(Action::new("dom.repeat", json!({ "ref": "customers", "items": rows })).map_err(laravel::Error::msg)?);

        Ok(if method == "delete" {
            response.then(Action::toast("success", "已刪除"))
        } else {
            response
        })
    }
}

/// 種子與 dom.repeat 共用，兩邊的資料形狀一定一樣。
pub async fn rows(user: &User, keyword: &str) -> laravel::Result<Vec<Value>> {
    let mut query = Customer::query().filter(Customer::user_id.eq(user.id));
    if !keyword.is_empty() {
        query = query.filter(Customer::name.contains(keyword));
    }
    let customers = query.order_by(Customer::id.desc()).limit(50).get().await?;

    Ok(customers
        .into_iter()
        .map(|c| json!({ "id": c.id, "name": c.name, "email": c.email }))
        .collect())
}

async fn current_user(context: &LinkerContext) -> laravel::Result<User> {
    let id: i64 = context.user.parse()?;
    User::find_or_fail(id).await
}
```

注意：

- `context.user` 是登入者的 id（文字）。要用 policy 就載入 `User`。
- `delete` 的 `id` 是使用者可改的輸入：`find_or_fail` 找不到回 404 → 前端收到 `service`「找不到這筆資料。」；`authorize` 不通過回 403 → `policy`。**錯誤直接 `?` 往上丟**，`call` 會依 HTTP 狀態翻成前端認得的 kind。
- 只查 `user_id = 登入者` 的資料，列表本身就不會出現別人的客戶。
- 刪除後用伺服器記住的 `keyword` 重查，前端不必再送一次。
- `Customer::name.contains(..)` 會自動跳脫 `%` 與 `_`，使用者輸入不會變成萬用字元。
- `ALLOWS_REFERER_URLS` 限制只能從 `/customers` 發出（縮小暴露面，不是授權）。

註冊：`src/cg/mod.rs` 加上 `pub mod customer;`、`pub use customer::CustomerList;`，並在 `register()` 裡 `linker::register::<CustomerList>()`。

## 4. 頁面 handler

```rust
// src/http/handlers/customers.rs
use cg_component::runtime::{self, Allow, linker};
use laravel::prelude::*;
use laravel::view::{Html, View};

use crate::cg::{CustomerList, customer};
use crate::models::User;

pub async fn index(user: Authenticated<User>) -> laravel::Result<View> {
    let mount = linker::mount::<CustomerList, User>(&user, linker::Args::new()).await?;
    let panel = runtime::render_object("customerPanel", &[Allow::StateRead, Allow::StateWrite]);
    let rows = customer::rows(&user, "").await?;

    Ok(view("customers.index", data! { total => rows.len() })
        .with_html("panel_attrs", Html::raw(mount.html() + &panel.render(&[])))
        .with_html("seed", Html::raw(seed("customers", &rows))))
}

/// `<script type="application/json" data-linker-ref-seed>`：關不掉標籤的 JSON。
fn seed(name: &str, items: &impl serde::Serialize) -> String {
    let json = serde_json::to_string(items)
        .unwrap_or_else(|_| "null".into())
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026");

    format!(
        r#"<script type="application/json" data-linker-ref-seed="{}">{json}</script>"#,
        cg_component::escape(name)
    )
}
```

`src/routes/web.rs` 加上 `route.get("/customers", customers::index);`。

- **種子**是 PHP `@linkerRefSeed` 的手寫版：首屏資料嵌在頁面裡，瀏覽器在 boot 時套用一次，不用多一趟往返。`<`、`>`、`&` 轉成 `\u003c` 這類跳脫，資料裡的 `</script>` 才關不掉標籤。
- render 物件給 `StateRead`（`data-state-text`）與 `StateWrite`（`data-state-bind`、`data-state-init`，以及 Linker 寫 `data`）。這裡不需要 `Render`，因為沒有片段渲染。

## 5. 模板

```html
{% extends "layouts/site.html" %}

{% block title %}客戶{% endblock %}

{% block content %}
<main class="mx-auto grid max-w-3xl gap-4 px-6 py-12"{{ panel_attrs }} data-state-init="keyword=">
    <input type="search" name="keyword" placeholder="搜尋客戶"
           data-state-bind="keyword"
           data-linker-call="search"
           data-linker-on="input"
           data-linker-debounce="400"
           data-linker-args="keyword">

    <p>符合 <span data-state-text="matchCount">{{ total }}</span> 筆</p>

    <table>
        <tbody>
            <tr class="hidden" data-linker-ref-dom="customers">
                <td>%name%</td>
                <td>%email%</td>
                <td>
                    <button type="button"
                            data-linker-call="delete"
                            data-linker-args='{"id": %id%}'
                            data-linker-confirm="刪除後無法復原"
                            data-linker-confirm-danger>刪除</button>
                </td>
            </tr>
            <tr data-linker-ref-empty="customers"{% if total > 0 %} class="hidden"{% endif %}>
                <td colspan="3">沒有符合的客戶</td>
            </tr>
        </tbody>
    </table>

    {{ seed }}
</main>
{% endblock %}
```

- 掛載點與 render 物件在**最外層**，所有 `data-linker-*` 與 `data-linker-ref-*` 都在它裡面。
- 隱藏的參考列（`data-linker-ref-dom`）永遠不顯示；`dom.repeat` 複製它、把 `%name%` 這類佔位符用 `textContent` 填好。客戶名稱裡有 `<b>` 也只是文字。
- 空狀態列依伺服器算好的 `total` 先加 `hidden`，避免閃一下。
- 複製出來的列裡的 `data-linker-call="delete"` 會在貼上後自動綁定（`cg:rendered` 之後重新掃描）。

參考列與佔位符的完整規則見 [dom.repeat](/advanced/table-repeat)。

## 6. 驗證

打開頁面與 DevTools：

1. 打字 → Network 只有一個 `linker` 請求（debounce 400ms），回應裡有 `dom.repeat` 與 `matchCount`。
2. 刪除 → 確認框要按兩次 → toast → 列表與筆數更新。
3. 對別人的客戶 id 呼叫 `delete` → 回 `{"ok": false, "kind": "policy"}`。

把這些寫成測試（`tests/customers.rs`）：

```rust
#[laravel::test]
async fn customers_can_only_delete_their_own(app: Application) -> laravel::Result<()> {
    let owner = create!(User { name: "A", email: "a@x.test", password: "password" }).await?;
    let other = create!(User { name: "B", email: "b@x.test", password: "password" }).await?;
    let mine = create!(Customer { user_id: owner.id, name: "Acme", email: "a@acme.test" }).await?;
    let theirs = create!(Customer { user_id: other.id, name: "Other", email: "o@x.test" }).await?;

    let page = app.get("/customers").acting_as(&owner).await;
    let instance = attribute(&page.text(), r#"data-linker="customerList""#, "data-linker-instance");
    let call = |rev: u64, method: &str, args: serde_json::Value| {
        json!({ "component": "customerList", "instance": instance, "rev": rev, "method": method, "args": args })
    };

    app.post(endpoints::linker_url()).acting_as(&owner).json(call(0, "delete", json!({ "id": theirs.id }))).await
        .assert_json(json!({ "ok": false, "kind": "policy" }));

    app.post(endpoints::linker_url()).acting_as(&owner).json(call(0, "delete", json!({ "id": mine.id }))).await
        .assert_json(json!({ "ok": true, "data": { "matchCount": 0 }, "rev": 1 }));

    Ok(())
}
```

`attribute` 是 `tests/runtime.rs` 裡那支從 HTML 取屬性值的小函式，複製過來即可。

## 7. 變體：用片段渲染

如果列表不分使用者（例如公開的商品目錄），或每列結構差很多，可以改回 PHP 版的作法：註冊一個片段 `customers.results`，Linker 回 `Action::render_fragment("#results", "customers.results", json!({ "keyword": keyword }))`。片段函式要自己驗 `params`，而且不能假設呼叫者是誰。見[向伺服器要片段](/render/fragments)。
