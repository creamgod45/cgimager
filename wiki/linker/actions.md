# 回應與動作

伺服器不送 JS，送的是「呼叫哪一支具名動作」。

## LinkerResponse

```rust
use cg_component::runtime::linker::{Action, FailureKind, LinkerResponse, messages};

// 成功：data 寫進客戶端 state
LinkerResponse::ok().data("matchCount", 12);

// 失敗
LinkerResponse::validation([("email", "已被使用")]);
LinkerResponse::policy("沒有權限。");
LinkerResponse::not_found();
LinkerResponse::fail(FailureKind::Service).message("庫存服務暫時無法使用");
```

| 建構 | kind | 預設訊息 |
|---|---|---|
| `ok()` | 成功 | — |
| `validation(errors)` | `validation` | 有欄位需要修正。 |
| `policy(message)` | `policy` | （你給的） |
| `not_found()` | `service` | 找不到這筆資料。 |
| `fail(FailureKind::Service)` | `service` | 操作忙碌中，請稍後再試。 |
| `fail(FailureKind::Expired / Conflict)` | 通常由框架回 | — |
| `.message(text)` | 換掉預設訊息 | — |
| `.data(key, value)` | 加一個 key 到 `data`，值用 serde 序列化 | — |

預設訊息在 `messages` 模組，是 PHP `lang/zh_TW/linker.php` 的字串（`messages::POLICY`、`messages::EXPIRED`…）。

也可以直接回 `Err`：`call` 回的錯誤會依 HTTP 狀態翻成 kind，見[錯誤處理](./errors)。

## Pipeline

```rust
Ok(LinkerResponse::ok()
    .then(Action::toast("success", "已儲存"))
    .then(Action::state_clear("customerForm"))
    .then(Action::render_fragment("#list", "customers.results", json!({ "mode": "results" })))
    .catch(Action::focus("#name"))
    .always(Action::state_set("ui", "busy", false)))
```

| 寫法 | 什麼時候跑 |
|---|---|
| `.then(action)` | 呼叫成功，而且前面的步驟沒失敗 |
| `.catch(action)` | 呼叫失敗，或前面某一步丟例外 |
| `.always(action)` | 都跑 |

PHP 的 `->call()` 等於 Rust 的 `.then()`。

**整通呼叫失敗時 pipeline 一樣會跑**，只是只剩 `catch` 與 `always`。多步驟表單一次送出時很有用 —— 錯的欄位可能在一個隱藏的步驟裡：

```rust
LinkerResponse::validation([("body", "內容必填。")])
    .catch(Action::state_set("ticketQuick", "step", 2))
```

失敗時 `data` **不會**寫進客戶端狀態，只有 pipeline 會跑。

## 內建動作

| 動作 | 參數（`?` 選填） | Rust 捷徑 | 作用 |
|---|---|---|---|
| `dom.scrollTo` | `target` | `Action::scroll_to(target)` | 捲動到元素 |
| `dom.class` | `target`, `class`, `on?` | `Action::class(target, class, on)` | 切換 class |
| `dom.repeat` | `items`, `ref?`, `mode?` | `Action::new("dom.repeat", …)` | 用參考列渲染列表，見 [dom.repeat](/advanced/table-repeat) |
| `form.focus` | `target` | `Action::focus(target)` | 聚焦欄位 |
| `form.reset` | `target?` | `Action::reset(target)` | 重設表單（預設掛載點裡的第一個 `form`） |
| `state.set` | `scope`, `key`, `value` | `Action::state_set(scope, key, value)` | 寫客戶端狀態 |
| `state.clear` | `scope` | `Action::state_clear(scope)` | 清一個命名空間 |
| `render.fragment` | `target`, `name`, `params?`, `fresh?` | `Action::render_fragment(target, name, params)` | 請片段渲染重畫一塊 |
| `render.page` | `name`, `params?`, `url?` | `Action::render_page(name, params, url)` | 換整頁 |
| `ui.toast` | `level`, `message` | `Action::toast(level, message)` | 通知；`level` 是 `error` / `warning` / 其他（成功樣式） |
| `ui.confirm` | `message`, `title?`, `label?`, `target?`, `level?`, `destructive?` | `Action::confirm(message)` | 確認框；回 `Promise<boolean>`，pipeline 會等 |

注意：

- `dom.*` 與 `form.*` 的 `target` 選擇器**只在掛載點裡找**（`within(context, selector)`）。伺服器不能操作掛載點外面的節點。

**這份清單就是「伺服器最多能叫瀏覽器做什麼」的完整答案。** JS 實作在 `resources/js/cg/linker/actions.js`，參數規格在 `crates/cg-component/src/runtime/linker/response.rs` 的 `BUILTIN_ACTIONS`。

## 參數在組回應時就檢查

`Action::new(name, args)` 回 `Result<Action, String>`：

- 名稱要符合 `scope.name`（`^[a-z][a-z0-9]*\.[a-z][a-zA-Z0-9]*$`）。
- 內建動作：缺必填參數、多了不認得的參數、型別不符（`string` / `int` / `number` / `bool` / `array` / `mixed`）都回 `Err`。
- 捷徑（`Action::toast` 等）參數由型別保證，不會失敗。

```rust
Action::new("ui.toats", json!({}))                       // Err：名稱合法，但…
Action::new("render.fragment", json!({ "target": "#x" })) // Err：缺少參數 name
Action::new("render.fragment", json!({ "target": "#x", "name": "list", "fresh": true }))  // Ok
```

`ui.toats` 這種不在內建表裡的名稱會被當成**自訂動作**放行（Rust 不知道你在 JS 註冊了什麼），到瀏覽器才因為沒註冊而失敗、跳到 `catch`。內建動作請盡量用捷徑。

在 `call` 裡用 `?` 轉成 `laravel::Error`：

```rust
let repeat = Action::new("dom.repeat", json!({ "ref": "rows", "items": rows })).map_err(laravel::Error::msg)?;
```

## 自訂動作

```rust
Action::new("app.highlight", json!({ "target": "#row-3" }))
```

並在 JavaScript 端註冊（`resources/js/site.js` 或它 import 的檔案）：

```js
import { registerLinkerAction, within } from './cg/runtime.js';

registerLinkerAction('app.highlight', (args, context) => {
    within(context, args.target)?.classList.add('is-highlighted');
});
```

規則與審查見 [Action 控管](/advanced/actions)。

## 回應的 JSON

```json
{"ok": true, "data": {"count": 1}, "pipeline": [{"fn": "ui.toast", "args": {"level": "success", "message": "+1"}, "on": "then"}],
 "instance": "…", "rev": 1}

{"ok": false, "kind": "validation", "message": "有欄位需要修正。", "errors": {"name": ["請輸入名字。"]},
 "data": {}, "pipeline": []}
```

Stateful 回應多帶 `instance` 與 `rev`，Stateless 成功或驗證失敗時多帶續期後的 `url`。
