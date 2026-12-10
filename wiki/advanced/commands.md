# 常用指令

## 開發

```bash
cp .env.example .env
laravel key:generate
npm install
laravel migrate
laravel dev
```

`laravel` 是 Laravel for Rust 的 CLI。等價的寫法是直接跑應用程式的 binary：`cargo run -- <指令>`。

::: tip 跟 PHP 的 Laravel Installer 撞名
如果你的 `PATH` 裡 `laravel` 是 PHP 的 Laravel Installer（`laravel list` 只看到 `new`、`package`），可以把 Rust 的 CLI 裝成別的名稱（例如 `laravel-rust`），或改用 `cargo run -- <指令>`。套件指令印出的「下一步」會照你實際執行的名稱提示：用 `laravel-rust` 跑就寫 `laravel-rust …`，用 `cargo run --` 跑就寫 `cargo run -- …`。
:::

| 指令 | 作用 |
|---|---|
| `laravel dev` / `npm run dev` | 同時跑 server（改 Rust 自動重啟）、queue worker、Vite |
| `cargo run -- serve` | 只跑 server |
| `cargo run -- migrate` | 跑 migrations |
| `cargo run -- migrate:fresh` | 清空資料庫重跑 |
| `cargo run -- make:migration create_customers_table` | 產生 migration |
| `cargo run -- route:list` | 列出路由；片段渲染與 Linker 的四條在 `/{prefix}/…` 底下，FileDrop 的六條在 `/file-drop/…` |
| `cargo run -- cache:clear` | 清 cache —— **會清掉所有進行中的 Linker 實例** |
| `cargo run -- key:generate` | 產生 `APP_KEY` —— **端點前綴與所有簽章 URL 都會改變** |
| `cargo run -- list` | 全部指令 |

### cg-component 的指令

`CgServiceProvider` 註冊的套件指令：

| 指令 | 作用 |
|---|---|
| `linker:list` | 列出 Linker 元件、片段與動作，檢查 Rust 與 JS 的動作表一對一。`--methods` 列出每個元件公開的方法與允許的來源網址；`--health` 檢查設定、端點與 cache store；`--json` 輸出 JSON |
| `make:linker Order` | 產生 `src/cg/order.rs` 並在 `src/cg/mod.rs` 註冊。`--stateless`、`--methods=submit,cancel`、`--alias=order` |
| `make:linker-action app.spinner target:string on:bool?` | 同時在 Rust 登記動作規格、在 JS 產生 `registerLinkerAction`。`--dry-run` 只顯示計畫 |
| `component:list` | 列出元件目錄。`--category field`、`--search upload`、`--json` |
| `component:lint` | 檢查每個元件都有註冊、有樣板函式、有 `impl Component` |
| `make:component MetricCard` | 產生元件骨架並登記到目錄。`--type=component\|field\|action` |
| `make:file-drop Files` | 產生「我的檔案」頁：handler、樣板，並在 `src/http/handlers/mod.rs` 註冊。`--title`、`--dry-run` |
| `filedrop:prune` | 清掉 FileDrop 中斷上傳留下的暫存檔（每小時自動排程）。`--minutes=60` |

## 測試與檢查

```bash
cargo test --workspace
```

```bash
DB_CONNECTION=sqlite DATABASE_URL='sqlite::memory:' cargo test --workspace
```

```bash
cargo test -p cg-component --test php_parity
```

```bash
cargo clippy --workspace --all-targets
```

```bash
npm run build
```

```bash
npm run types:check
```

## 同步

```bash
python3 scripts/sync-php-assets.py /path/to/CGWebFramework
```

見[跟 PHP 專案同步](./sync)。

## 這份 wiki

```bash
cd wiki && npm install && npm run dev
```

```bash
cd wiki && npm run build
```

`build` 會檢查死連結；部署到子路徑時設 `WIKI_BASE=/路徑/`。

## 稽核

PR 碰到 Linker、片段或動作時跑一次：

```bash
cargo run -- linker:list --methods
```

- **攻擊面**：列出的每個元件與 `METHODS` 都是前端能呼叫的入口。PR 新增了方法 → 審查它有沒有授權與驗證（[檢查表](/security/checklist)）。來源網址欄位是 `ALLOWS_REFERER_URLS`，`不設限`代表任何頁面都能呼叫。
- **片段白名單**：`render::register` 註冊的名稱。
- **動作**：Rust 的 `BUILTIN_ACTIONS` 與自訂動作，對照 JS 的 `registerLinkerAction`。兩邊不一致時指令以非零狀態結束，並提示用 `make:linker-action` 補齊，所以可以直接放進 CI。

部署前加上健康檢查：

```bash
cargo run -- linker:list --health
```

以下兩項指令不會檢查，用 grep：

### 原樣輸出的 HTML

```bash
grep -rnE 'Html::raw|\|safe' src resources/views
```

每一處都要確認插進去的值不是使用者資料，或已經 `escape` 過。

### 除錯輸出

```bash
grep -rn "dbg!\|eprintln!\|println!" src
```
