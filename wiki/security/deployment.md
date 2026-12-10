# 部署與營運

## APP_KEY 與端點前綴

片段渲染與 Linker 的 POST 路由共用一個由 `APP_KEY` 衍生的網站專屬前綴（`/{prefix}/render`、`/{prefix}/linker`…）：

```text
prefix    = hex(HMAC-SHA256(APP_KEY, "cg:endpoint-prefix:v1"))[..16]
meta 名稱 = "m-" + hex(HMAC-SHA256(APP_KEY, "cg:endpoint-meta:v1"))[..16]
```

- 同一網站的所有伺服器**必須使用同一把 key**，否則 A 機器發出的頁面打到 B 機器會 404。
- 換 key 後：前綴、session、簽章 URL 全部失效；已開啟的頁面要重新整理。
- 跟 PHP 版用同一把 key 會得到同一個前綴（同一網域混部時要注意路由衝突）。
- 前綴不是秘密，只是讓每個網站的端點位置不同、不好通用掃描。

`endpoints::prefix()` 回傳目前的前綴，`endpoints::meta_name()` 回傳 meta 名稱，`endpoints::derive(purpose, key)` 是底層函式。`APP_KEY` 空白時前綴是 16 個 `0` —— 正式環境一定要設 key。

## Linker 的儲存

Stateful 實例與鎖都用 Laravel for Rust 的 **預設 cache store**（`.env` 的 `CACHE_STORE`，starter 預設 `database`）。

| 項目 | 值 | 說明 |
|---|---|---|
| 實例 key | `linker:{user}:{uuid}` | 存序列化後的 struct、rev、期限 |
| 鎖 key | `linker:dispatch:{user}:{instance}` | 同一實例的呼叫排隊 |
| 閒置期限 | 30 分鐘（`store::IDLE`） | 每次呼叫滑動延長 |
| 續期間隔 | 90 秒（`store::RENEW_INTERVAL`） | 太頻繁的呼叫不重寫期限 |
| 最長壽命 | 8 小時（`store::MAX_LIFETIME`） | 從 mount 起算，絕對上限 |
| 鎖租期 | 60 秒 | 要大於單次呼叫的最長執行時間 |
| 等鎖 | 3 秒 | 逾時回 `service`（「操作忙碌中」） |

這些是常數，不是設定。要改就改 `crates/cg-component/src/runtime/linker/store.rs` 與 `mod.rs`。

- 多台機器：cache store 要共用（Redis 或同一個資料庫），`file` / `memory` 不行。
- 清 cache 會清掉所有進行中的流程，使用者下一次操作得到 `expired`。
- 部署改了 Linker struct 的欄位：舊實例反序列化失敗 → `expired`。用 `#[serde(default)]` 讓新欄位可以讀舊資料，就能平順升級。

::: warning 不要為了「續填」調長期限
伺服器實例撐不過重新整理（uuid 隨 DOM 丟掉）。要續填請寫 DB 草稿列。
:::

## Session 與渲染 token

渲染 token 存在 session（key `cg_render_before`，最多 16 個）。所以：

- session driver 要能跨機器共用（starter 預設 `database`）。
- session 過期 → token 失效 → 片段請求 419，瀏覽器 console 會看到錯誤；使用者要重新整理頁面。

## 正式環境

- `APP_DEBUG=false`：關掉 Linker `fatal` 回應裡的錯誤內容與錯誤頁細節。
- HTTPS 由前方代理處理時，確認 Laravel for Rust 的 trusted proxy 設定，否則簽章 URL 的 scheme 會不一致（Stateless 呼叫會 403）。
- 前端資產要 `npm run build`，`resources/js/cg/` 與 `cg-component.css` 已經在 Vite 入口裡。
- `/up` 是 starter 內建的健康檢查路由。

## FileDrop 上傳

- 反向代理與伺服器的請求大小上限只要容得下一個分塊（預設 1MB，`chunk("2MB")` 之類可調），不必開到整個檔案的大小。
- 完成的檔案寫進 `FILEDROP_DISK`（預設 `public`，網址是 `/storage/…`）；上傳中的分塊在 `FILEDROP_TEMP_PATH`。多機部署時暫存位置要在同一台機器上可寫，或讓同一個上傳黏在同一台。
- 正式環境要跑排程（`schedule:run` / `schedule:work`），`filedrop:prune` 才會每小時清掉中斷上傳留下的暫存檔。
- `FILEDROP_CAPACITY` 是同時處理的分塊數上限，超過時前端會稍候再送。

## 健康檢查與 CI

```bash
cargo run -- linker:list --health
```

檢查設定、端點與 cache store，並確認 Rust 與 JS 的動作表一對一；有問題時以非零狀態結束。要連外部 cache（例如 Redis）時加 `--allow-network-cache`。

```bash
cargo test --workspace
```

- `tests/runtime.rs` 走過完整的協定：meta 標籤、token 一次性、前綴、Stateful 狀態與 rev、別人的實例、未登入、Stateless 簽章續期。
- `crates/cg-component/tests/php_parity.rs` 確認元件輸出跟 PHP snapshot 一致。
- `tests/file_drop.rs` 走過 FileDrop 的上傳、位移不同步、票證、大小上限與刪除權限。
- 其他稽核見[常用指令](/advanced/commands#稽核)。

CI 裡跑測試用記憶體 SQLite 就夠了：

```bash
DB_CONNECTION=sqlite DATABASE_URL='sqlite::memory:' cargo test --workspace
```
