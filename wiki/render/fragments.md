# 向伺服器要片段

## 伺服器端：註冊片段函式

PHP 用 `CanRenderCallSafely` trait 標出可被呼叫的 Controller。Rust 沒有類別查表，改成**用名稱註冊函式**：註冊表就是白名單，沒註冊的名稱回 422。

```rust
use cg_component::escape;
use cg_component::runtime::render::{RenderInput, RenderMethod};
use laravel::view::Html;

pub const NAME: &str = "orders.results";

pub async fn render(input: RenderInput) -> laravel::Result<Html> {
    // params 是不可信輸入：明挑需要的鍵，自己驗
    let mode = match input.param("mode") {
        Some("detail") => "detail",
        _ => "results",
    };
    let page: u64 = input.param("page").and_then(|p| p.parse().ok()).filter(|p| *p >= 1).unwrap_or(1);

    Ok(Html::raw(format!(
        r#"<p data-mode="{}">第 {page} 頁</p>"#,
        escape(mode)
    )))
}
```

```rust
// src/cg/mod.rs
pub fn register() {
    cg_component::runtime::render::register(orders::NAME, orders::render);
}
```

`RenderInput`：

| 欄位 | 型別 | 內容 |
|---|---|---|
| `method` | `RenderMethod` | `Components` / `Toast` / `Page` / `Isolated` |
| `params` | `BTreeMap<String, String>` | `data-param-*` 的值；`null` 的會被丟掉 |
| `target` | `Option<String>` | `data-render-target` |
| `url` | `Option<String>` | 發出請求時瀏覽器所在的頁面 |

`input.param("key")` 回 `Option<&str>`。

::: warning params 一律只收字串
伺服器端只保證每個 param 是字串、長度 ≤ 2048；`target` ≤ 128、`url` ≤ 2048、`fingerprint` ≤ 64。業務規則（型別、範圍）由你在片段函式裡驗。
:::

::: danger 片段函式看不到使用者
`RenderInput` 沒有 request、session 或登入者。任何拿到頁面的人都能用 render token 呼叫任何已註冊的片段、帶任何 params。所以：

- **不要**在片段裡輸出依使用者而定的私人資料，也不要用 params 裡的 id 直接查別人的資料。
- 依使用者決定的內容交給 Linker（它有 `context.user`）：回 `data`、`dom.repeat`，或先做完權限檢查再回不含私人資料的 `render.fragment`。
:::

### 輸出 HTML

`Html::raw` 不會再跳脫。三種安全的組法：

```rust
// 1. format! + escape：每個插值都 escape
Html::raw(format!("<p>{}</p>", escape(&name)))

// 2. 用元件：元件會跳脫文字
Badge::new(name).color(Color::Info).render()

// 3. 用 MiniJinja 樣板渲染成字串（樣板預設跳脫）
```

## 前端：四種觸發方式

### 1. 點擊觸發：`render_trigger`

```rust
let attrs = runtime::render_trigger(
    "orders.results",
    RenderMethod::Components,
    Some("#detail"),
    &[("mode", "detail"), ("id", &order.id.to_string())],
);
let link = Button::new(order.title.as_str()).attributes(attrs).render();
```

產出 `data-cg-event="renderBlade"`、`data-render-name`、`data-render-method`、`data-render-target` 與 `data-param-*`。參數名稱跟 PHP 一樣轉成 kebab-case（`pageSize` → `data-param-page-size`），瀏覽器送出時再轉回 camelCase；**空字串的參數不輸出**。

想保留無 JS 的導頁，把屬性加在 `<a href="…">` 上（樣板裡寫 `<a href="/orders/3"{{ attrs }}>`），runtime 會攔下點擊改走片段渲染。

### 2. 載入後自動渲染：`render_auto`

```rust
let attrs = runtime::render_auto("clock", RenderMethod::Components, &[("pageSize", "10")]);
```

```html
<div id="clock"{{ clock_attrs }}>載入中…</div>
```

容器**一定要有 `id`**，片段會渲染進它自己。適合內容很重、不一定會被看到（tab、摺疊區塊）或需要載入骨架的情況。

### 3. 伺服器就地渲染

PHP 的 `@renderInline`。Rust 沒有專用 API：在 handler 裡直接呼叫產生 HTML 的那支函式，用 `with_html` 放進頁面。把「產生 HTML」與「片段函式」拆成兩支，兩邊就共用同一份輸出：

```rust
pub fn markup(page: u64) -> String { /* … */ }

pub async fn render(input: RenderInput) -> laravel::Result<Html> {
    Ok(Html::raw(markup(parse_page(&input))))
}

// handler
view("orders", data! {}).with_html("results", Html::raw(orders::markup(1)))
```

### 4. 從 Linker 回 `render.fragment`

```rust
Ok(LinkerResponse::ok().then(Action::render_fragment(
    "#results",
    "orders.results",
    json!({ "mode": "results", "page": "2" }),
)))
```

業務在 Linker，重畫交給片段渲染。瀏覽器用 `FormData` 轉送 `params`，每個值都會被 `String(...)` 成字串（`null` 變成空字串），所以片段端收到的一律是字串；Rust 這邊直接給字串最不會意外。見[回應與動作](/linker/actions)。

所有觸發都要在允許 `render` 的 render 物件裡。

## 插入方式（`RenderMethod`）

| `RenderMethod` | 屬性值 | 行為 |
|---|---|---|
| `Components` | `components` | 換掉 target 的 `innerHTML`（預設），支援指紋 |
| `Isolated` | `isolated` | 放進 shadow DOM，樣式隔離 |
| `Toast` | `toast` | 每次長出一個新節點（通知） |
| `Page` | `page` | 換掉整個 body 並推 history；`document` 沒換，所以客戶端狀態保留 |

## 片段指紋：內容沒變就不送 HTML

`components` 模式下，伺服器回一個 `fingerprint`（HTML 的 SHA-256 前 16 bytes，hex）。瀏覽器下次對同一個注入點、同樣的 `target|name|method|params` 請求時帶回去，HTML 沒變就只回 `{ "unchanged": true }` —— 省位元組，也省一次 DOM 覆蓋（焦點與捲動不會掉）。

- 不省伺服器的渲染：要先算出 HTML 才知道有沒有變。
- 換了篩選條件（params 不同）瀏覽器就不帶舊指紋，一定拿到新 HTML。
- 要強制重新跑 `data-state-init`（表單重設、精靈重開），`render.fragment` 帶 `fresh: true`；直接呼叫 `renderBlade` 帶 `force: true`。Rust 的 `Action::render_fragment` 沒有 `fresh` 參數，用 `Action::new("render.fragment", json!({ "target": …, "name": …, "fresh": true }))`。
- `fresh` **不會清狀態**。要回到空白表單，先 `state.clear` 再 `fresh`。
- PHP 用 xxh128、Rust 用 SHA-256；瀏覽器只比對字串，沒有差別。

::: tip 含 Linker 掛載點的片段永遠不會 unchanged
`linker::mount` 每次都產生新的 instance uuid。掛載點應該放在**不會被重畫的外層**，重畫的是內層。
:::

## render token

每次請求要帶一個一次性的 `key`：

- `share_head` 在每個 GET 頁面發一個，放在 `<meta name="render-token">`。
- 每個 session 保留最近 16 個（`render::POOL`），用過的再送一次回 419。
- 每次回應（含 `unchanged`）都附上新的 `key`，瀏覽器換上。
- 上一頁回來（bfcache）的頁面手上是用過的 token，runtime 會先打 `POST /{prefix}/render/token`（每分鐘 60 次）換新的再渲染。

## 協定

請求是 multipart：`name`、`method`、`target`、`url`、`params[key]`、`fingerprint`、`key`。回應：

```json
{"method": "components", "name": "clock", "target": "#clock",
 "key": "<下一個 token>", "fingerprint": "…", "html": "…"}
```

| 狀態 | 什麼時候 |
|---|---|
| 200 | 成功；`unchanged` 時沒有 `html` |
| 404 | 前綴不對 |
| 419 | render token 不在 session 的池裡（用過或偽造） |
| 422 | 欄位不合法、名稱沒註冊；格式跟 Laravel 一樣（`message` + `errors`） |
| 500 | 片段函式回 `Err` |

## 事件

| 事件 | `detail` |
|---|---|
| `cg:rendered` | 伺服器回傳欄位 + `{ root }`（不含狀態）；`unchanged` 時 `detail.unchanged` 為 `true` |
| `cg:state` | `{ key, value, previous }` |
| `cg:error` | 渲染或訂閱者的例外 |
