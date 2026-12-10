# 測試

三層測試，各管一件事：

| 測試 | 位置 | 證明什麼 |
|---|---|---|
| PHP parity | `crates/cg-component/tests/php_parity.rs` | Rust 元件輸出的 HTML 跟 PHP snapshot 一樣 |
| 樣板函式 | `crates/cg-component/tests/templates.rs` | `cg_*` 函式跟 builder 輸出一樣、跳脫、錯誤訊息 |
| runtime 協定 | `tests/runtime.rs` | 端點、token、Linker 狀態與 rev 跟 PHP 版的 JS 對得上 |

再加上 crate 內的單元測試（`runtime/mod.rs`、`linker/mod.rs` 裡的 `#[cfg(test)]`）。全部一起跑：

```bash
cargo test --workspace
```

需要資料庫的測試（`tests/`）在 CI 用記憶體 SQLite 最省事：

```bash
DB_CONNECTION=sqlite DATABASE_URL='sqlite::memory:' cargo test --workspace
```

## PHP parity

```rust
#[test]
fn an_icon_button_matches_the_php_fields_snapshot() {
    let rust = Button::new("儲存設定").icon("check").render();

    assert_same_structure(&php_component("fields", "button", "儲存設定"), rust.as_str());
}
```

- `php_component(page, component, label)`：從 `tests/fixtures/php/<page>.html` 找出 `data-component="<component>"`、文字含 `label` 的元素。
- `assert_same_structure`：用 `scraper` 解析兩邊，比對元素樹 —— **忽略縮排空白與屬性順序**，標籤、屬性名與值、class 字串、文字都要一樣。
- `the_comparison_catches_differences`：確認比對真的抓得到差異（例如少一個 class）。不要刪。
- `the_fixtures_are_the_snapshots_the_manifest_describes`：fixtures 跟 `manifest.json` 的 sha256 一致，防止有人手改 snapshot。

fixtures 由[同步腳本](./sync)從 PHP 的 `tests/Snapshots/ComponentShowcase` 複製，**不要手改**。PHP 那邊的 HTML 改了 → 重新同步 → parity 測試失敗 → 改 Rust builder。

目前涵蓋：Badge（overview 的各種組合、catalog 的預設）、Button（fields 的 icon 按鈕、interactions 的 state 按鈕與 icon-only 按鈕）。Icon 透過 Badge 與 Button 間接涵蓋。

## 樣板函式

```rust
use laravel::view::minijinja::Environment;

fn render(template: &str) -> String {
    let mut environment = Environment::new();
    environment.set_auto_escape_callback(|_| laravel::view::minijinja::AutoEscape::Html);
    cg_component::jinja::add_functions(&mut environment);

    environment.render_str(template, ()).expect("template renders")
}

#[test]
fn template_labels_are_escaped_unless_marked_safe() {
    assert!(render(r#"{{ cg_badge("<b>x</b>") }}"#).contains("&lt;b&gt;x&lt;/b&gt;"));
}
```

新增樣板函式時至少測：跟 builder 輸出一樣、不認得的參數報錯、選項值錯誤的訊息。

## runtime 協定

`tests/runtime.rs` 用 Laravel for Rust 的測試工具打真的路由：

```rust
use app::models::User;
use cg_component::runtime::endpoints;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_stateful_linker_keeps_its_state_and_revision(app: Application) -> laravel::Result<()> {
    let user = create!(User { name: "Taylor", email: "taylor@laravel.com", password: "password" }).await?;
    let page = app.get("/runtime").acting_as(&user).await;
    let instance = attribute(&page.text(), r#"data-linker="counter""#, "data-linker-instance");

    app.post(endpoints::linker_url())
        .acting_as(&user)
        .json(json!({ "component": "counter", "instance": instance, "rev": 0, "method": "increment", "args": {} }))
        .await
        .assert_ok()
        .assert_json(json!({ "ok": true, "data": { "count": 1 }, "instance": instance, "rev": 1 }));

    Ok(())
}
```

- `#[laravel::test]` 給你一個測試用的 `Application`（含跑過 migrations 的資料庫），可以直接 `create!` 資料。
- `attribute(html, marker, name)` 是檔案裡的小 helper：找到含 `marker` 的第一個標籤，取出 `name="…"` 的值。從頁面拿 instance uuid 就靠它。
- `endpoints::linker_url()`、`render_url()`、`render_token_url()` 給你正確的帶前綴路徑。
- 渲染端點要 token：`.with_session(json!({ "cg_render_before": ["first"] }))` 先放一個進 session，再用 `"key": "first"` 送出。

已涵蓋：meta 標籤、token 一次性與換發、請求驗證、token 端點、別的前綴 404、Stateful 狀態與 rev（含 conflict、驗證失敗不推進 rev、未公開的方法）、別人的實例回 `expired`、未登入與欄位格式、Stateless 簽章 URL 續期。

## 測你自己的 Linker 元件

照 `tests/runtime.rs` 的樣子，為每個元件寫一個整合測試。最少涵蓋三條路：

```rust
#[laravel::test]
async fn customer_list(app: Application) -> laravel::Result<()> {
    let owner = user("a@x.test").await?;
    let other = user("b@x.test").await?;
    let mine = create!(Customer { user_id: owner.id, name: "Acme <b>", email: "a@acme.test" }).await?;
    let theirs = create!(Customer { user_id: other.id, name: "Other", email: "o@x.test" }).await?;

    let page = app.get("/customers").acting_as(&owner).await;
    page.assert_ok()
        .assert_see_html(r#"data-linker-ref-seed="customers">[{"id":"#)
        .assert_dont_see_html("Acme <b>");                     // 種子有跳脫
    let instance = attribute(&page.text(), r#"data-linker="customerList""#, "data-linker-instance");
    let call = |rev: u64, method: &str, args: serde_json::Value| {
        json!({ "component": "customerList", "instance": instance, "rev": rev, "method": method, "args": args })
    };

    // 成功
    app.post(endpoints::linker_url()).acting_as(&owner).json(call(0, "search", json!({ "keyword": "acme" }))).await
        .assert_json(json!({ "ok": true, "data": { "matchCount": 1 }, "rev": 1 }));

    // 沒權限：別人的資料
    app.post(endpoints::linker_url()).acting_as(&owner).json(call(1, "delete", json!({ "id": theirs.id }))).await
        .assert_json(json!({ "ok": false, "kind": "policy" }));

    // 驗證失敗不推進 rev
    app.post(endpoints::linker_url()).acting_as(&owner).json(call(1, "delete", json!({}))).await
        .assert_json(json!({ "ok": false, "kind": "validation", "rev": 1 }));

    let _ = mine;
    Ok(())
}
```

這段取自[可搜尋清單教學](/tutorials/searchable-list)驗證時用的測試。`assert_json` 只比對你給的欄位（部分比對），不用寫出整個回應。

### 測流程 guard

精靈這類流程，至少測「跳步驟」會被擋：

```rust
post(call(0, "submit", json!({}))).await.assert_json(json!({ "ok": false, "kind": "policy" }));
```

### 測 pipeline

```rust
.assert_json(json!({
    "pipeline": [{ "fn": "ui.toast", "args": { "level": "info", "message": "已歸零" }, "on": "then" }],
}));
```

## 測片段

片段函式是普通的 async 函式，可以直接呼叫：

```rust
#[laravel::test]
async fn the_orders_fragment_ignores_unknown_modes(_app: Application) -> laravel::Result<()> {
    let mut params = std::collections::BTreeMap::new();
    params.insert("mode".to_owned(), "<script>".to_owned());

    let input = RenderInput { method: RenderMethod::Components, params, target: None, url: None };
    let html = orders::render(input).await?;
    assert!(!html.as_str().contains("<script>"));
    Ok(())
}
```


## 瀏覽器端

JS 是 PHP 專案的原檔，測試在 PHP 專案（Vitest）裡。這個 repo 只負責「伺服器回的形狀跟 PHP 一樣」，由上面的協定測試保證。要手動確認，開 `/runtime` 範例頁，DevTools 的 Network 看 `linker` 與 `render` 請求。
