# 信任邊界

安全實踐的第一步是分清楚：**哪些東西你能信，哪些不能。** 這套 runtime 把邊界畫在很明確的位置。

```mermaid
flowchart LR
    subgraph 不可信["不可信（使用者可任意改）"]
        DOM["HTML 屬性<br/>data-linker-* / data-state-*<br/>render 物件允許清單"]
        ST[("客戶端 state")]
        ARGS["Linker args<br/>片段 params"]
        REF["Referer"]
    end

    subgraph 可信["可信（只有 Rust 程式能改）"]
        REG["linker::register 別名表"]
        COMP["METHODS 方法清單"]
        ATTR["call 裡的登入 / 授權 / 驗證"]
        INST[("Stateful 實例 state")]
        ACT["動作表"]
        WL["render::register 片段名稱"]
    end

    DOM --> ARGS
    ST --> ARGS
    ARGS -->|"每一層都重驗"| ATTR
    ATTR --> COMP
    COMP <--> INST

    style 不可信 fill:#fee2e2,stroke:#b91c1c
    style 可信 fill:#dcfce7,stroke:#15803d
```

## 四條原則

### 1. 前端送來的一律是使用者輸入

`data-linker-args`、`data-linker-extra`、`data-param-*`、表單欄位、客戶端 state —— 使用者都能在 DevTools 改。伺服器端：

- Linker 的 `args` 是**整包** JSON map，沒有 PHP 版「未宣告即拒絕」的保護；`call` 只讀自己需要的鍵，每個都要驗型別與範圍。
- 片段的 `params` 只保證是字串、長度 ≤ 2048，業務規則要在片段函式裡自己驗。
- `extra` 裡的 id 一樣要載入 model 再 `user.authorize(...)`。

### 2. 能被呼叫的東西是一份清單，不是一個目錄

| 清單 | 位置 | 為什麼是手動 |
|---|---|---|
| Linker 元件 | `src/cg/mod.rs` 的 `linker::register::<C>()` | 寫一個 struct 不該等於開一扇門 |
| 可呼叫的方法 | 每個元件的 `METHODS` | `grep -rn "const METHODS" src` 就是攻擊面 |
| 瀏覽器動作 | `BUILTIN_ACTIONS` + `resources/js/cg/linker/actions.js` | 伺服器最多能叫瀏覽器做的事 |
| 片段 | `render::register("名稱", …)` | 名稱即白名單 |

### 3. 業務狀態不出伺服器

Stateful 模式下，元件 struct 的欄位序列化後存在伺服器 Cache，前端只有 uuid 與 rev。前端看得到的 `step` 只是 `.data("step", …)` 回傳的**顯示值**，改它不會影響伺服器判斷。

客戶端 state 只放「被改掉最多畫面怪怪的」東西。判斷法：

> 使用者自己用 DevTools 把這個值改掉，最壞會怎樣？

### 4. 伺服器不送程式碼

- Linker 回的是具名動作，不是 JS 字串，沒有 eval 路徑，CSP 不需要 `unsafe-eval`。
- `Action::new` 只接受動作表上的名稱與參數，名稱或參數不對直接回 `Err`。
- 錯誤訊息是固定文字（`messages` 模組），伺服器例外、SQL、路徑不會出現在畫面上（`APP_DEBUG=true` 時例外 —— 見[部署](./deployment)）。

## 「開發期邊界」與「資安機制」的區別

| 東西 | 是資安機制嗎 | 它的價值 |
|---|---|---|
| render 物件允許清單（`Allow::*`） | ❌ | 樣板即真相、擋手滑 |
| `ALLOWS_REFERER_URLS` | ❌（縮小暴露面） | 擋別的網站嵌你的端點 |
| Stateless signed URL | ❌（完整性 + 期限） | 證明 capability 沒被竄改、沒過期 |
| 渲染 token | ❌（重放保護） | 一個 token 只能用一次，擋重送 |
| 登入（runtime 強制）與 `user.authorize` / policy | ✅ | 真正的把關 |
| `call` 裡的參數驗證 | ✅ | 參數形狀 |
| CSRF（Laravel for Rust 的 `web` 群組） | ✅ | 跨站請求 |

接下來：[伺服器端把關](./server) → [前端與 XSS](./client) → [部署與營運](./deployment) → [審查檢查表](./checklist)。
