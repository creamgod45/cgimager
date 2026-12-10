# 錯誤處理

**寫一次，全站生效。** 這是這套設計省下最多程式碼的地方。前端的處理在 `linker.js` 的 `handleFailure`，跟 PHP 版同一份。

## 失敗形狀

```json
{ "ok": false, "kind": "validation", "message": "有欄位需要修正。", "errors": { "email": ["已被使用"] }, "data": {}, "pipeline": [] }
```

| kind | HTTP | 什麼時候 | 前端自動做什麼 |
|---|---|---|---|
| `validation` | 200 | `LinkerResponse::validation`，或 `call` 回 422 錯誤 | errors 畫到對應欄位旁 |
| `policy` | 200 / 401 / 403 / 404 | 未登入（401）、簽章不符或換了使用者（403）、未註冊的元件（404）、未公開的方法、referer 不符、`call` 回 401/403 | toast（顯示 `message`） |
| `service` | 200 | 鎖等不到、`not_found()`、`call` 回 404 | toast（顯示 `message`） |
| `expired` | 409 | instance 不存在、逾期或不屬於這個使用者；網址過期 | warning toast，請使用者重新整理 |
| `conflict` | 409 | `rev` 不符，回應帶伺服器上的 `rev`；`call` 回 409 | warning toast |
| `fatal` | 200 | `call` 回其他錯誤 | **固定文字** toast「系統發生錯誤，已記錄。」+ 錯誤回報 |
| `network` | — | **只在前端產生**：fetch 失敗、502/503/504 | 固定文字 toast + 全站離線提示 |

請求格式不對（例如 `method` 不合法、`rev` 不是整數）回 422，格式跟 Laravel 一樣（`message` + `errors`）。

還有兩個不是 Linker 自己回的狀態，前端一樣會翻譯：

| HTTP | 來源 | 前端當成 |
|---|---|---|
| 419 | CSRF token 過期（Laravel 的 web 中介層） | `expired`「頁面驗證已過期，請重新整理後再試。」 |
| 429 | 節流：Linker 端點每分鐘 120 次（`runtime::routes` 裡的 `Throttle::per_minute(120)`） | `service`「操作過於頻繁，請稍後再試。」 |

模組端一行都不用寫。

## `call` 回 `Err` 會變成什麼

`call` 回的 `laravel::Error` 依 HTTP 狀態翻譯：

| 錯誤的狀態 | kind | 常見來源 |
|---|---|---|
| 401 | `policy`「請先登入。」 | `laravel::abort!(401)` |
| 403 | `policy` | `user.authorize(...)` 不通過、`abort!(403)` |
| 404 | `service`「找不到這筆資料。」 | `Model::find_or_fail`、`.or_abort(404)` |
| 409 | `conflict` | `abort!(409)`、自訂錯誤 `#[status(409)]` |
| 422 | `validation`（沒有 `errors`） | `abort!(422)` |
| 其他 | `fatal` | 資料庫錯誤、`laravel::Error::msg`、`?` 冒上來的任何東西 |

`fatal` 會印到 stderr（`linker: …`）。`APP_DEBUG=true` 時錯誤訊息放進回應的 `message`，但瀏覽器一樣只顯示固定文字 —— 細節在 DevTools 的回應裡看。

::: tip 需要欄位錯誤就回 `validation(...)`
`abort!(422)` 沒有 `errors`，前端畫不出欄位錯誤。驗證失敗請回 `LinkerResponse::validation([("field", "訊息")])`。
:::

## 欄位錯誤

`paintFieldErrors`：

- 只在**觸發元素最近的 `<form>`** 裡找欄位，用 `name` 對應 `errors` 的 key。觸發元素不在 form 裡，欄位錯誤不會畫（但呼叫一樣算失敗）。
- 每次呼叫都先清掉舊的 `[data-linker-error]` 與 `aria-invalid`，所以是「最後回來的贏」。
- 訊息用 `textContent` 寫入 `<span class="form-input-error" data-linker-error="欄位">`，插在欄位後面；欄位加上 `aria-invalid="true"`。

錯的欄位在隱藏的步驟裡？用 `catch` 把畫面帶回去：

```rust
LinkerResponse::validation([("subject", "主旨必填。")])
    .catch(Action::state_set("wizard", "step", 1))
```

## 斷線與伺服器不在

| 情況 | kind / reason | 使用者看到 | 回報 |
|---|---|---|---|
| fetch 失敗（斷網、DNS） | `network` / `offline` | toast + 全站離線提示 | 不送 |
| 502/503/504 且不是 Linker JSON | `network` / `unavailable` | toast | 不送 |
| 500 或無法解析 | `fatal` | toast | 送 |

五條規則：

1. **fatal 與 network 的訊息是固定文字**（`resources/js/cg-lang.json` 的 `linker` 群組），伺服器例外訊息不會出現在畫面上。policy / service / expired / conflict 顯示回應裡的 `message`，所以那些訊息要寫給使用者看。
2. **輸入留在畫面上，不寫持久儲存。** 失敗不跑 `then`，所以 `form.reset` 不會發生。
3. **寫入不自動重送。** 斷線那次可能已經寫進去，重送會變兩筆。只有明確標記的讀取會在恢復連線時重抓：

   ```html
   <button data-linker-call="show" data-linker-args='{"page":2}' data-linker-refresh-on-reconnect>重新整理</button>
   ```

4. **不為了重送去換 token。** 419 照舊當 `expired`。
5. **離線提示** 由 `linker/connectivity.js` 處理，文字在翻譯檔。

## 對照：傳統寫法 vs Linker

```js
// 傳統：每個模組都要寫一次
const res = await fetch('/api/customers', { method: 'POST', body });
if (res.status === 422) { paintErrors((await res.json()).errors); }
else if (res.status === 403) { toast('沒有權限'); }
else if (res.status === 409) { toast('請重新整理'); }
else if (!res.ok) { showErrorCard(); }
else { reloadList(); }
```

```jinja
{# Linker：這樣就好 #}
{{ cg_button("建立", type="submit", attrs={"data-linker-call": "create", "data-linker-args": "form"}) }}
```
