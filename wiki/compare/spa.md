# vs SPA + API / Rust 前端框架

這是渲染位置完全不同的路：SPA 把 UI 交給客戶端框架（React / Vue / Svelte），Leptos、Dioxus、Yew 把 UI 寫成 Rust 再編成 WASM；本 runtime 把 UI 留在伺服器樣板。

## 傳統 SPA + API 要寫什麼

一個「儲存客戶」按鈕：

```
後端：路由 → handler → 驗證 → JSON 序列化
前端：API client → 呼叫 → 判斷狀態碼 → 422 畫欄位錯誤 → 403 提示 →
      409 提示重整 → 500 錯誤卡 → 成功後重抓列表 → loading 狀態
```

後半段每個模組都要重寫一次。本 runtime：

```rust
"create" => {
    let user = User::find_or_fail(context.user.parse::<i64>()?).await?;
    if !may_create_customer(&user) {
        return Ok(LinkerResponse::policy(messages::POLICY));
    }

    let name = text(&args, "name");
    if name.is_empty() || name.chars().count() > 80 {
        return Ok(LinkerResponse::validation([("name", "名稱必填，最多 80 字。")]));
    }
    create!(Customer { name: &name }).await?;

    Ok(LinkerResponse::ok()
        .then(Action::toast("success", "已建立"))
        .then(Action::render_fragment("#list", "customers", json!({}))))
}
```

```html
{{ cg_button("建立", attrs={"data-linker-call": "create", "data-linker-args": "form"}) }}
```

前端那一長串由 runtime 一次做完：欄位錯誤、權限提示、過期提示、重畫列表。

（`may_create_customer` 與 `text()` 是示意；授權與驗證的寫法見[存取控制](/linker/access-control)。）

## 比較

| | SPA + API | Leptos / Dioxus | 本 runtime |
|---|---|---|---|
| 路由 | 客戶端 + API 路由 | 共用 Rust 路由 | 伺服器；互動不需要新路由 |
| UI 語言 | TS / JS | Rust（編成 WASM） | MiniJinja 樣板 + Rust builder |
| 資料契約 | API schema（JSON） | server function 的型別 | `call` 裡的驗證 + `data` |
| 錯誤處理 | 自己做 | 自己做 | 固定 kind，前端一份 |
| 打包大小 | 框架 + 所有頁面元件 | WASM 檔（常見數百 KB） | 核心模組 + 用到的元件，按需載入 |
| 首次載入 | 要等 JS | SSR 後水合 | 伺服器 HTML，立即可用 |
| 高互動 UI（拖拉、畫布、即時編輯） | 擅長 | 擅長 | 不擅長 |
| 離線 / PWA | 擅長 | 可以 | 不做 |

## 混用

不必二選一。需要高互動的區塊（畫布、拖拉排序）可以是獨立的前端元件或 WASM island，其餘頁面照樣用 Linker：

- 前端元件要呼叫伺服器時，仍然可以打 Linker 端點，拿同一套錯誤形狀。
- PHP 版的圖表就是這樣做的：前端畫圖，資料走 Linker。Rust 版還沒移植圖表元件，但 runtime 的 JS 已經在（見[同步](/advanced/sync)）。

## 什麼時候選 SPA 或 Rust 前端框架

- 產品本身就是一個高互動應用。
- 需要離線、推播、本機資料。
- 前端與後端團隊分開，API 本來就要給多個客戶端（手機 App）用。
- 想在前後端共用 Rust 型別，而且願意承擔 WASM 的建置與體積 → Leptos / Dioxus。
