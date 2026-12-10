# 安裝與啟動

底層是 [Laravel for Rust](https://laravel.com/rust/docs)（beta）。

## 需求

- Rust 1.99 以上
- Node.js 22.18+ 或 24.11+
- Laravel CLI：`curl -fsSL https://laravel.com/install.sh | sh`

::: tip 兩個 `laravel` 指令
如果 PATH 上已經有 Composer 版的 `laravel`，安裝後用 `laravel --version` 確認開頭是 `Laravel CLI`。需要兩個並存時，可以把 `~/.laravel/bin/laravel` 改名，例如 `laravel-rust`。沒裝 CLI 也行：所有 `laravel <指令>` 都可以換成 `cargo run -- <指令>`。
:::

## 本機開發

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

資料庫預設是 SQLite（`storage/app/database.sqlite`，第一次連線時自動建立）。要改用 PostgreSQL，把 `Cargo.toml` 的 `database-sqlite` feature 換成 `database-postgres`，再改 `.env` 的 `DB_CONNECTION`、`DATABASE_URL` 和 `src/config/database.rs`。

::: tip 前端沒反應？
通常是 Vite 沒在跑或沒 build。`laravel dev` 會一起啟動 Vite；單獨建置用 `npm run build`。runtime 在 `resources/js/site.js` 載入，沒載入就不會綁定任何 `data-*` 屬性。
:::

::: warning APP_KEY
片段渲染與 Linker 的 POST 路由放在由 `APP_KEY` 衍生的網站專屬前綴底下（`/{prefix}/render`、`/{prefix}/linker`…），演算法跟 PHP 版相同。同一網站的所有伺服器必須使用同一把 key，換 key 後要重新整理已開啟的頁面。見[部署與營運](/security/deployment)。
:::

## 先逛這幾頁

| 路由 | 看什麼 |
|---|---|
| `/components` | 元件從 Rust 建構（`Badge::new(..).render()`）與從樣板呼叫（`cg_badge(..)`）；兩個表單（Rust builder 與樣板各一）示範驗證失敗後欄位自動顯示錯誤、填回舊值 |
| `/runtime` | 片段渲染（自動載入、點擊重畫、toast）、Stateful 計數器、Stateless 打招呼、FileDrop 分塊上傳 |
| `/` | 歡迎頁（`resources/views/welcome.html`），不需要可以換掉 |

`/runtime` 的 Linker 與 FileDrop 需要登入。`APP_DEBUG=true` 時頁面上有「用示範帳號登入」，會建立 `demo@cg-component.test` 並登入（`src/http/handlers/runtime_demo.rs`）。

邊讀教學邊開著它，用 DevTools 看 Network 與 console：

- 載入時有一個 `POST /{prefix}/render`（`data-render-auto`）。
- 按「重新渲染」：同一秒內再按，回應是 `"unchanged": true`，沒有 `html`。
- 計數器每按一次，請求裡的 `rev` 加一。

## 專案結構

| 位置 | 用途 |
| --- | --- |
| `crates/cg-component/` | 元件 crate：65 個元件、`Schema`／`Page`／`Cluster`、FileDrop、樣板函式、`CgServiceProvider`、套件指令 |
| `crates/cg-component/database/migrations/` | 套件自帶的 migration（FileDrop 的 `file` 資料表），`laravel migrate` 會一起跑 |
| `crates/cg-component/src/runtime/` | 片段渲染與 Linker 的伺服器端（端點、render token、Linker 元件、動作表） |
| `crates/cg-component/tests/php_parity.rs` | 與 PHP snapshot 比對 HTML 結構 |
| `crates/cg-component/tests/fixtures/php/` | 從 PHP 專案複製來的 snapshot |
| `resources/css/cg-component.css` | 從 PHP 產生的元件 CSS，**不要手改** |
| `resources/css/site.css` | 伺服器端渲染頁面的 Tailwind 入口（載入 cg-component.css） |
| `resources/js/cg/` | 從 PHP 同步的 JavaScript runtime，**不要手改** |
| `resources/js/cg-lang.json` | runtime 用到的翻譯，**不要手改** |
| `resources/js/filedrop/`、`resources/css/filedrop.css` | 從 PHP 同步的 FileDrop 前端，**不要手改** |
| `resources/js/site.js` | 伺服器端渲染頁面的 JS 入口，呼叫 runtime 的 `boot()` |
| `resources/views/layouts/site.html` | 伺服器端渲染頁面的版型（`cg_html_attrs()`、`cg_head()`） |
| `src/cg/` | 本專案的片段與 Linker 元件，在 `register()` 註冊 |
| `src/app.rs` | 加入 `CgServiceProvider`（樣板函式、`share_head`／`share_form_state` 中介層、套件指令、migration）、呼叫 `cg::register()` |
| `src/routes/web.rs` | `cg_component::runtime::routes::<User>(route)` 註冊片段渲染、Linker 與 FileDrop 的端點 |
| `scripts/sync-php-assets.py` | 從 PHP 專案同步 CSS、JS、翻譯與 snapshot |
| `tests/runtime.rs` | 走 HTTP 檢查片段渲染與 Linker 的協定 |
| `tests/file_drop.rs` | 走 HTTP 檢查 FileDrop 的分塊上傳端點 |

## 測試與檢查

```bash
cargo test --workspace
```

```bash
cargo clippy --workspace --all-targets -- -D warnings
```

```bash
npm run check
```

::: warning 測試也需要 `.env`
`cargo test` 會讀 `.env`。沒有 `.env` 時資料庫設定會退回 PostgreSQL 而啟動失敗，所以先複製 `.env.example`。CI 用 `DATABASE_URL=sqlite::memory:`，避免平行測試搶同一個 SQLite 檔。
:::

更多指令見[指令與工具](/advanced/commands)，測試怎麼寫見[測試](/advanced/testing)。

## 這份 wiki 本身

wiki 是獨立的 VitePress 站，放在 `wiki/`，不影響主程式的 Vite 設定：

```bash
cd wiki && npm install && npm run dev
```

推到 `main` 時由 `.github/workflows/wiki-pages.yml` 部署到 GitHub Pages。

下一步：[第一個 Linker 元件](./first-component)。
