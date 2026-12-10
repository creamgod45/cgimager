# Action 控管

伺服器不送 JS，送的是 `{ "fn": "dom.scrollTo", "args": {...}, "on": "then" }`，瀏覽器查表執行。這張表就是**「伺服器最多能叫瀏覽器做什麼」的完整答案**，所以要像管權限一樣管它。

## 兩張表

| 一側 | 位置 | 內容 |
|---|---|---|
| Rust | `crates/cg-component/src/runtime/linker/response.rs` 的 `BUILTIN_ACTIONS` | 動作名 + 參數規格 |
| JS | `resources/js/cg/linker/actions.js`（同步自 PHP）+ 你自己用 `registerLinkerAction` 註冊的 | 動作名 + 實作 |

```rust
pub const BUILTIN_ACTIONS: &[(&str, &[(&str, &str)])] = &[
    ("dom.scrollTo", &[("target", "string")]),
    ("dom.class", &[("target", "string"), ("class", "string"), ("on", "bool?")]),
    ("state.set", &[("scope", "string"), ("key", "string"), ("value", "mixed")]),
    ("render.fragment", &[("target", "string"), ("name", "string"), ("params", "array?"), ("fresh", "bool?")]),
    ("ui.toast", &[("level", "string"), ("message", "string")]),
    // …
];
```

```js
// actions.js（示意）
register('dom.scrollTo', (args, context) => {
    within(context, args.target)?.scrollIntoView({ behavior: 'smooth', block: 'start' });
});
```

完整的內建清單與 Rust 捷徑見[回應與動作](/linker/actions#內建動作)。

::: tip PHP 的 ui.test
PHP 的 `actions.js` 在 `// make:linker-action` 標記之後有一個 `ui.test`，是 PHP 專案自己的示範動作。同步腳本只搬標記之前的內建動作，Rust 的 `BUILTIN_ACTIONS` 也沒有它，所以兩邊一對一（`linker:list` 會確認）。需要類似的動作時用 `make:linker-action` 自己加。
:::

## 三道檢查

```mermaid
flowchart LR
    A["BUILTIN_ACTIONS<br/>編譯時"] -->|"表是常數"| B["Action::new<br/>組回應當下"]
    B -->|"名稱格式、缺參數、<br/>多參數、型別不符 → Err"| C["瀏覽器執行當下"]
    C -->|"JS 沒有這支 → 警告<br/>並視為失敗，跳到 catch"| D[完成]
```

1. **型別**：參數型別只能是 `string` `int` `number` `bool` `array`（陣列或物件）`mixed`（加 `?` 代表可省略，`null` 視同省略）。
2. **組回應時**：`Action::new` 對內建名稱檢查參數，錯了回 `Err(String)`，在 `call` 裡 `.map_err(laravel::Error::msg)?` 變成 `fatal`。名稱必須符合 `^[a-z][a-z0-9]*\.[a-z][a-zA-Z0-9]*$`。捷徑（`Action::toast` 等）的參數由型別保證，不會失敗。
3. **執行時**：JS 沒有這支動作 → console 警告，pipeline 視為失敗，接下來只跑 `catch` / `always`。

::: tip 跟 PHP 不同的地方
PHP 的 `->call('ui.toats', …)` 在伺服器就丟例外。Rust 的 `Action::new` 對**不在內建表裡**的名稱一律放行（當成你在 JS 註冊的自訂動作），所以打錯字要到瀏覽器才發現。內建動作請盡量用捷徑。
:::

## 新增一支動作

Rust 版沒有 `make:linker-action`。新增**應用程式自己的**動作，不要改 `BUILTIN_ACTIONS` 與 `actions.js`（後者下次同步會被覆蓋）：

### 1. JS 實作

```js
// resources/js/site.js（或它 import 的檔案）
import { registerLinkerAction, within } from './cg/runtime.js';

registerLinkerAction('app.spinner', (args, context) => {
    const el = within(context, args.target);
    if (!el) throw new Error('app.spinner：找不到 ' + args.target);
    el.toggleAttribute('aria-busy', args.on ?? true);
});
```

### 2. Rust 呼叫

```rust
let spinner = Action::new("app.spinner", json!({ "target": "#report", "on": false }))
    .map_err(laravel::Error::msg)?;

Ok(LinkerResponse::ok().then(spinner))
```

### 3. 包成型別安全的函式（建議）

自訂動作沒有參數檢查，自己包一層讓呼叫端不會傳錯：

```rust
// src/cg/actions.rs
use cg_component::runtime::linker::Action;
use serde_json::json;

pub fn spinner(target: &str, on: bool) -> Action {
    Action::new("app.spinner", json!({ "target": target, "on": on })).expect("app.spinner arguments")
}
```

用 `app.` 之類的自己的前綴，跟內建的 `dom.` `form.` `state.` `render.` `ui.` 分開，一眼看得出哪些是應用程式加的。

## 設計一支好動作的規則

| 規則 | 理由 |
|---|---|
| **參數是資料，不是程式** | 不接受 JS 字串、HTML 字串、函式名。`target` 只當 selector 用 |
| **小而通用** | `dom.class` 比 `app.highlightInvoiceRow` 好；清單要小到一個人看得完 |
| **寫入 DOM 用 `textContent` / `setAttribute`** | 參數來自伺服器，但一律當資料處理 |
| **selector 用 `within(context, …)`** | 只在掛載點內找，不會碰到頁面別處 |
| **可能失敗就丟例外** | 丟例外 → pipeline 跳到 `catch`；靜默略過會讓除錯變難 |
| **非同步就回 Promise** | pipeline 會 `await`，下一步等它完成 |
| **不要新增 `eval` 類動作** | 一旦有了，整張表的意義就消失 |

## 動作能拿到什麼

動作函式簽章是 `(args, context)`：

| `context` | 內容 |
|---|---|
| `element` | 觸發這次呼叫的元素 |
| `host` | Linker 掛載點 |
| `callLinker(method, args)` | 在同一個掛載點上再呼叫一支方法（已持有佇列，直接執行） |

## 限制

- 一個 pipeline 最多 **20 步**，超過的只跑前 20 步並警告。
- 動作名不存在 = 失敗，不會猜。
- 動作 JS 是 bundle 內部程式碼，要改要重新 build —— 這正是「伺服器無法臨時新增能力」的保證。

## 審查

新增或修改動作的 PR，至少確認：

- [ ] JS 有 `registerLinkerAction`，Rust 有對應的包裝函式
- [ ] [動作稽核](./commands#稽核)通過：Rust 用到的每個名稱 JS 都有
- [ ] 參數裡沒有可以被當成程式碼執行的東西
- [ ] 寫入 DOM 的路徑不經過 `innerHTML`
- [ ] 真的無法用既有動作組合出來
