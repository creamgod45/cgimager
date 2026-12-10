# 審查檢查表

Pull request 碰到 Linker、片段渲染或樣板屬性時，逐項打勾。

## Linker 元件

- [ ] 新元件有在 `src/cg/mod.rs` 用 `linker::register::<C>()` 註冊，別名不與既有的重複
- [ ] `METHODS` 只列真的要給前端呼叫的方法；`match` 的其他分支是 `unreachable!`
- [ ] 每個方法都載入使用者並檢查權限（`user.authorize(...)` 或自己的 helper），不依賴頁面路由的 middleware
- [ ] 每個方法只讀需要的 `args` 鍵，驗型別、長度、範圍；數字同時接受字串（FormData）與數字
- [ ] 收 id 的方法用 `find_or_fail` 載入，再對那筆資料授權
- [ ] 金額、權限、流程步驟由伺服器計算或讀 `self` 的欄位，不採信前端
- [ ] 多步資料庫寫入用 transaction；Stateless 的寫入有 unique / idempotency
- [ ] 自己加的快取 key 含 `context.user`
- [ ] 狀態 struct 新增欄位時有 `#[serde(default)]`，舊實例讀得回來
- [ ] 沒有留下 `eprintln!` / `dbg!` 輸出敏感資料

## 動作

- [ ] 新動作在 Rust（`BUILTIN_ACTIONS` 或 `Action::new` 的檢查）與 JS（`registerLinkerAction`）兩邊都有
- [ ] 動作不執行任意字串（不接受 JS、HTML、selector 以外的程式片段）
- [ ] [動作稽核](/advanced/commands#稽核)通過

## 片段渲染

- [ ] 片段名稱用 `render::register` 註冊，函式明挑 `params` 並驗證
- [ ] 片段不畫依使用者而不同的內容（片段函式看不到使用者）
- [ ] 自己組 HTML 時每個插值都經過 `escape`，沒有對使用者資料用 `Html::raw` / `|safe`
- [ ] 片段沒有含使用者資料的 inline `<script>`
- [ ] 送出的 params 是明挑的，不是整包 state

## 樣板

- [ ] 用到 `data-state-*` / 片段渲染的區塊都在 render 物件（`runtime::render_object`）裡
- [ ] 允許清單是最小權限（唯讀區塊不給 `Allow::StateWrite`）
- [ ] Linker 掛載點在不會被重畫的外層
- [ ] 刪除等不可逆動作有 `data-linker-confirm-danger`
- [ ] `dom.repeat` 的 `data-linker-ref-allow` 只開 `data-*` / `aria-*` 純文字屬性
- [ ] 種子 JSON 有跳脫 `<` `>` `&`

## 客戶端 state

- [ ] 沒有密碼、token、金額、權限、`File`
- [ ] 存檔成功路徑有 `Action::state_clear`
- [ ] 手寫 `subscribe()` 有收 `off()`

## 表單與上傳

- [ ] 收 FileDrop 送出的檔案 id 時，用 `StoredFile::owned(&ids, &user)` 載入，不直接相信前端給的 id
- [ ] `FileDrop::on(..)` 的 JS 運算式是自己寫的字串，沒有拼進使用者資料
- [ ] `accept` 與 `max_size` 只是給瀏覽器的提示：收到檔案 id 後，依 `StoredFile` 的 `mime_type` 與 `size` 在伺服器端再檢查一次

## 測試

- [ ] 新的 Linker 方法有測試涵蓋：成功、驗證失敗、沒權限
- [ ] 新元件或改了 HTML 的元件，`php_parity` 有對應的測試
- [ ] `cargo test --workspace` 通過

## 部署

- [ ] 多機共用同一把 `APP_KEY`、同一個 cache store、同一個 session store
- [ ] 正式環境 `APP_DEBUG=false`
