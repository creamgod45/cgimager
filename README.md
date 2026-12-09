# cg-component starter for Laravel for Rust

[Laravel for Rust](https://laravel.com/rust/docs)（beta）的空白專案，已接好 cg-component 元件框架的 Rust 版。

cg-component 原本是 PHP（Laravel 13 + Blade）的元件框架，設計原則是：伺服器端渲染 HTML、狀態都放在 GET 查詢字串、沒有 JavaScript 也能用。Laravel for Rust 不能跑 Blade（它的樣板是 MiniJinja），所以這裡的元件改成 **Rust struct 自己輸出 HTML**，輸出的結構跟 PHP 版一致，因此 **CSS 與 JavaScript runtime 都原封不動共用**。PHP 版的互動功能（片段渲染 `renderBlade` / `renderAuto` / `renderObject` 與 Linker）也已移植：瀏覽器端用同一份 JS，伺服器端由 `cg_component::runtime` 回應同樣的 JSON。

完整文件（中文／English）：<https://creamgod45.github.io/CGWebFrameworkRust-starter/>，原始檔在 `wiki/`（VitePress），推到 `main` 時由 `.github/workflows/wiki-pages.yml` 自動部署。本機預覽：`cd wiki && npm install && npm run dev`。

## 需求

- Rust 1.99 以上
- Node.js 22.18+ 或 24.11+
- Laravel CLI：`curl -fsSL https://laravel.com/install.sh | sh`
  （如果 PATH 上已經有 Composer 版的 `laravel` 指令，安裝後用 `laravel --version` 確認開頭是 `Laravel CLI`；需要兩個並存時，可以把 `~/.laravel/bin/laravel` 改名，例如 `laravel-rust`）

## 開始使用

```bash
cp .env.example .env
```

```bash
laravel key:generate
```

```bash
npm install
```

```bash
laravel migrate
```

```bash
laravel dev
```

打開 <http://localhost:8000/components> 會看到元件範例頁，<http://localhost:8000/runtime> 是片段渲染與 Linker 的範例（Linker 需要登入；`APP_DEBUG=true` 時頁面上有「用示範帳號登入」）。`/` 是伺服器端渲染的歡迎頁（`resources/views/welcome.html`），專案不含 React／Inertia。

資料庫預設是 SQLite（`storage/app/database.sqlite`，第一次連線時自動建立）。要改用 PostgreSQL，把 `Cargo.toml` 的 `database-sqlite` feature 換成 `database-postgres`，再改 `.env` 的 `DB_CONNECTION`、`DATABASE_URL` 和 `src/config/database.rs`。

## 專案結構（cg-component 相關的部分）

| 位置 | 用途 |
| --- | --- |
| `crates/cg-component/` | 元件 crate：`Badge`、`Button`、`Icon`，以及樣板函式 |
| `crates/cg-component/tests/php_parity.rs` | 與 PHP 版 snapshot 比對 HTML 結構的測試 |
| `crates/cg-component/tests/fixtures/php/` | 從 PHP 專案複製來的 snapshot（`tests/Snapshots/ComponentShowcase`） |
| `resources/css/cg-component.css` | 從 PHP 專案產生的元件 CSS，**不要手改** |
| `resources/css/site.css` | 伺服器端渲染頁面的 Tailwind 入口（載入 cg-component.css） |
| `resources/views/layouts/site.html` | 伺服器端渲染頁面的版型 |
| `crates/cg-component/src/runtime/` | 片段渲染與 Linker 的伺服器端（端點、render token、Linker 元件、動作表） |
| `resources/js/cg/` | 從 PHP 專案同步的 JavaScript runtime，**不要手改** |
| `resources/js/cg-lang.json` | runtime 用到的翻譯（從 PHP `lang/` 匯出），**不要手改** |
| `resources/js/site.js` | 伺服器端渲染頁面的 JS 入口：載入翻譯後呼叫 runtime 的 `boot()` |
| `src/cg/` | 本專案的片段（`clock`）與 Linker 元件（`Counter`、`Greeter`），在 `register()` 註冊 |
| `scripts/sync-php-assets.py` | 從 PHP 專案同步 CSS、JS、翻譯與 snapshot |
| `src/app.rs` | 註冊樣板函式、片段與 Linker 元件，web 中介層加上 `share_head` |

## 使用元件

### 在 Rust 裡建構

```rust
use cg_component::{Badge, Button, ButtonType, Color, Component};
use laravel::prelude::*;
use laravel::view::View;

pub async fn show() -> View {
    let status = Badge::new("已付款").color(Color::Success).icon("check").render();
    let save = Button::new("儲存").icon("check").button_type(ButtonType::Submit).render();

    view("orders.show", ()).with_html("status", status).with_html("save", save)
}
```

`render()` 回傳 Laravel 的 `Html`，用 `View::with_html` 傳進樣板才不會被跳脫，也可以直接當成回應回傳。選項（顏色、尺寸、樣式）是 enum，打錯在編譯期就會發現。PHP 版會丟例外的規則（例如 icon-only 按鈕沒有 icon），Rust 版會 panic；樣板函式則回傳樣板錯誤。

### 在樣板裡呼叫

```jinja
{{ cg_badge("Draft", color="warning", icon="warning") }}
{{ cg_button("下一步", variant="outline", icon="chevron-right", icon_position="after") }}
{{ cg_button("關閉", variant="ghost", color="neutral", size="sm", icon="x", icon_only=true) }}
{{ cg_button("送出", type="submit", name="action", value="save", attrs={"class": "w-full", "data-x": 1}) }}
{{ cg_icon("info", size="lg", label="說明") }}
```

文字一律會跳脫；只有標成 safe 的值（`|safe`、`caller()`）會當成 HTML。不認得的參數會直接報錯，不會被默默忽略。

| 函式 | 參數 |
| --- | --- |
| `cg_badge(label, …)` | `color`、`size`、`icon`、`rounded`、`attrs` |
| `cg_button(label, …)` | `color`、`size`、`variant`、`icon`、`icon_position`、`icon_only`（`true` 或無障礙標籤文字）、`disabled`、`type`、`name`、`value`、`attrs` |
| `cg_icon(name, …)` | `size`、`label`、`attrs` |

`attrs` 的規則跟 PHP 的 `attributes()` 一樣：`class` 接字串或陣列，附加在元件自己的 class 後面；`true` 輸出成 `name=""`，`false` 和 `none` 不輸出。

### 組合管理介面（Schema／Page／Cluster）

不用寫 HTML 或前端，只用後端物件拼接，做法類似 Filament：`Schema`（`entries`／`actions`／`form`）放元件，`Page` 放多個 Schema，`Cluster` 放多個 `Page`，自動產生導覽並顯示作用中的頁面。

```rust
use cg_component::{Badge, Button, ButtonType, Cluster, Component, Page, Schema, TextInput};

let admin = Cluster::new("後台")
    .page(Page::new("使用者").schemas([
        Schema::entries().push(Badge::new("3 位使用者")),
        Schema::form().action("/users").csrf(Some(&token)).push((
            TextInput::new("name", "姓名"),
            TextInput::new("email", "Email").input_type("email"),
            Button::new("儲存").button_type(ButtonType::Submit),
        )),
    ]))
    .page(Page::new("設定"))
    .active_page("使用者");

view("admin", ()).with_html("admin", admin.render())
```

- 容器（`Schema`、`Stack`、`Card`、`Modal`…）的 `push` 直接收元件，不用加 `&`。
- 一次放多個：不同型別用 tuple `(a, b, c)`，同型別用陣列或 `Vec`，也可以放 `Option`（`None` 不輸出）。
- 欄位標籤直接給字串：`TextInput::new("name", "姓名")`；不要標籤時給 `None`。
- 驗證失敗導回時，欄位會自己顯示錯誤並填回舊值（跟 PHP 的 `Field` 一樣），不用手動 `.error()` / `.value()`；見 wiki〈驗證錯誤與舊值〉。`/components` 範例頁有 Rust 與樣板兩種寫法的表單。

樣板裡也可以用 `cg_schema(kind=, items=)`、`cg_page(title=, schemas=)`、`cg_cluster(label=, pages=, active=)`（皆為具名參數）。

### 檔案上傳（FileDrop）

`FileDrop` 是分塊、可續傳的拖放上傳區，跟 PHP 版的前端與端點規格相同。檔案一選好就分塊上傳，完成後 id 寫進隱藏欄位隨表單送出：

```rust
Schema::form().action("/posts").csrf(Some(&token)).push((
    TextInput::new("title", "標題"),
    FileDrop::new("attachments").multiple(5).grid().accept(["image/*", ".pdf"]).max_size("20MB"),
))
```

樣板寫法是 `{{ cg_file_drop("attachments", multiple=5, layout="grid") }}`。

- 上傳端點 `/file-drop/*` 由 `cg_component::runtime::routes::<User>` 一起註冊，需要登入。
- 完成的檔案存進 `FILEDROP_DISK`（預設 `public`），並記在 `file` 資料表（`StoredFile`）。第一次使用前要先跑 `laravel migrate`。
- `filedrop:prune` 會每小時清掉中斷上傳留下的暫存檔。
- 使用者管理自己檔案的頁面：`laravel make:file-drop Files` 產生 handler 與樣板（starter 的 `/files` 就是這樣產生的），或在任何 `Schema` 放 `FileLibrary::for_user(&user).await?`。
- 表單送來的檔案 id 用 `StoredFile::owned(&ids, &user)` 載入，只會拿到使用者自己的檔案。

## 片段渲染與 Linker

PHP 版的 JavaScript runtime 照搬到 `resources/js/cg/`，伺服器端由 `cg_component::runtime` 實作同樣的協定：

- **端點**：`POST /{前綴}/render`、`/{前綴}/render/token`、`/{前綴}/linker`、`/{前綴}/linker/stateless/{alias}/call`。前綴跟 PHP 一樣由 `APP_KEY` 以 HMAC-SHA256 衍生，每個站不同。`src/routes/web.rs` 用 `cg_component::runtime::routes::<User>(route)` 註冊。
- **版型**：`<html{{ cg_html_attrs() }}>` 與 `<head>` 裡的 `{{ cg_head() }}` 輸出 CSRF、render token 與端點的 meta 標籤。它們的值由 web 中介層 `cg_component::runtime::share_head` 準備。

### 片段渲染（`renderBlade` / `renderAuto`）

PHP 用 controller 類別名稱當白名單；Rust 改成用名稱註冊，**註冊表就是白名單**：

```rust
use cg_component::runtime::render::{self, RenderInput};
use laravel::view::Html;

render::register("clock", |input: RenderInput| async move {
    let label = input.param("label").unwrap_or("伺服器時間");
    Ok(Html::raw(format!("<p>{label}</p>")))
});
```

屬性用 `runtime::render_auto(name, method, params)`（載入後自動渲染）、`runtime::render_trigger(name, method, target, params)`（點擊時渲染）、`runtime::render_object(name, &[Allow::…])`（狀態與渲染權限的容器）產生，回傳 `Attributes`，可以直接 `.attributes(...)` 加到元件上。render token 一次性、每個 session 保留 16 個；`components` 方法回傳指紋，內容沒變時回 `unchanged`。

### Linker

元件實作 `LinkerComponent`。PHP 的 `#[Computable]` 改成 `METHODS` 清單，參數驗證在 `call` 裡自己做，回傳 `LinkerResponse`：

```rust
use cg_component::runtime::linker::{Action, Args, LinkerComponent, LinkerContext, LinkerResponse};

#[derive(Default, Serialize, Deserialize)]
pub struct Counter { count: i64 }

impl LinkerComponent for Counter {
    const ALIAS: &'static str = "counter";
    const METHODS: &'static [&'static str] = &["increment"];

    async fn call(&mut self, _: &LinkerContext, _method: &str, _args: Args) -> laravel::Result<LinkerResponse> {
        self.count += 1;
        Ok(LinkerResponse::ok().data("count", self.count).then(Action::toast("success", "+1")))
    }
}
```

- 啟動時 `linker::register::<Counter>()`；在 handler 裡 `linker::mount::<Counter, User>(&user, params).await?` 取得掛載點屬性（`mount.html()`）。
- **Stateful**（預設）：狀態存在 cache（`linker:{user}:{uuid}`，閒置 30 分鐘、最長 8 小時），每次呼叫鎖住 instance、比對 `rev`，不符回 409 conflict。
- **Stateless**（`const MODE: LinkerMode = LinkerMode::Stateless`）：不存狀態，頁面拿的是有時效的簽章網址，每次回應附上續期的網址。
- `data` 寫進客戶端狀態（`data-state-text` 等），`pipeline` 是動作表裡的具名動作（`Action::toast`、`Action::render_fragment`、`Action::state_set`…），參數依 PHP `LinkerAction` 的規格檢查。
- 失敗類型與 HTTP 狀態跟 PHP 相同：validation／policy／service／fatal 回 200，expired／conflict 回 409；訊息用 PHP `lang/zh_TW/linker.php` 的字串。
- 觸發元素要放在掛載點**裡面**（`data-linker-call` 只綁子孫元素）。`data-linker-args="form"` 放在送出鈕上，不要放在 `<form>` 本身。

## 跟 PHP 專案同步

PHP 專案是 HTML 與 CSS 的唯一來源。PHP 那邊改了樣式或 snapshot 之後：

```bash
python3 scripts/sync-php-assets.py /path/to/CGWebFramework
```

腳本用跟 PHP `ComponentPackageBuilder` 相同的切法，從 PHP 的 `resources/css/app.css` 產生 `resources/css/cg-component.css`（元件區段原文照抄），從 `components.js` 與 `runtime.js` 追 import 把 JS runtime 複製到 `resources/js/cg/`（`linker/actions.js` 只留內建動作），把 runtime 用到的翻譯匯出成 `resources/js/cg-lang.json`（需要 `php` 指令），並把 snapshot 複製到測試 fixtures。它也會檢查 CSS 的 sha256 跟 snapshot manifest 是否一致。同步完跑一次 `cargo test --workspace`，就知道 Rust 元件的輸出有沒有跟上。

## 移植一個新元件

1. 讀 PHP 版的 `app/Component/<Name>/<Name>.php`（選項與驗證）和 `<Name>View.blade.php`（HTML 結構）。
2. 在 `crates/cg-component/src/` 新增 `<name>.rs`：寫 builder struct 並 `impl Component`（`write_html`）。根節點的 class 用 `Attributes::render(&[...預設 class])` 輸出，順序跟 PHP 的 `attributesHtml()` 一樣。
3. 在 `lib.rs` 匯出，在 `jinja.rs` 加上 `cg_<name>` 樣板函式。
4. 在 `tests/php_parity.rs` 加一個測試：從 snapshot 取出同一個元件，跟 Rust 的輸出比對。比對會忽略 Blade 的縮排空白和屬性順序，其他（標籤、屬性、class、文字）都要一致。

## 已知限制

- Linker 沒有 PHP 的 `#[Validate]`、`#[RequiresAuth]` 等屬性：驗證與授權寫在 `call` 裡。`allowsRefererUrls` 只支援路徑樣式（`/orders/*`），不支援路由名稱。
- 片段渲染沒有 PHP 的分頁 rebase 與 HTML 壓縮；指紋用 SHA-256（PHP 是 xxh128，瀏覽器只比對字串，不影響）。
- 只有 `src/cg/` 註冊的片段與 Linker 元件可以呼叫；PHP 版其他業務事件（`resources/js/Events/*` 的登入、上傳等）沒有搬。
- Laravel for Rust 還在 beta，API 可能會變。

## 指令

- 測試：`cargo test --workspace`
- Lint：`cargo clippy --workspace --all-targets -- -D warnings`
- 格式化：`cargo fmt --all`
- 前端檢查：`npm run check`、`npm run types:check`
- 建置前端：`npm run build`

## 授權

MIT。Laravel for Rust 本身同樣以 [MIT license](https://opensource.org/licenses/MIT) 授權。
