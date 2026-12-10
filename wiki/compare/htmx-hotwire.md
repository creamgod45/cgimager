# vs htmx / Hotwire

htmx 與 Hotwire（Turbo + Stimulus）都是「HTML over the wire」：伺服器回 HTML，前端換進去。片段渲染也是這一派，而且跟 htmx 一樣**不挑後端語言** —— 這正是同一套 JS 能從 PHP 搬到 Rust 的原因。差異在三個地方。

## 1. 使用者操作到一半的狀態住哪

| | htmx / Turbo | 本 runtime |
|---|---|---|
| 展開、分頁、未存檔輸入 | 通常在 DOM 上（class、`hidden`、欄位值） | 客戶端 state（`data-state-*`） |
| 換掉 HTML 之後 | 靠 morph 或保留區塊把狀態留住，否則消失 | 新節點綁上去就讀回舊值 |

這是片段渲染敢「不做 diff、整段換」的原因：要保留的東西本來就不在被換掉的 DOM 裡。

## 2. 伺服器怎麼指揮瀏覽器

| | htmx | Turbo Streams | Linker |
|---|---|---|---|
| 形式 | 回應標頭觸發事件、`hx-swap-oob` | `<turbo-stream action="…">` | pipeline 裡的具名動作 |
| 動作範圍 | 換段落 + 自訂事件 | append / replace / remove… + 自訂 action | 動作表上註冊的那幾支 |
| 業務資料 | 包在 HTML 裡 | 包在 HTML 裡 | `data` 寫進 state，`data-state-*` 自己上畫 |

Linker 把「資料」和「HTML」分開：只是要更新一個數字時不必送一段 HTML。

## 3. 誰能被呼叫

| | htmx / Turbo | 本 runtime |
|---|---|---|
| 端點 | 任意 URL，屬性寫什麼就打什麼 | 片段：只有 `render::register` 過的名稱；Linker：只有註冊的別名 + `METHODS` |
| 端點位置 | 你自己定 | 一個由 `APP_KEY` 衍生的前綴底下，路由固定四條 |
| 前端屬性的權限 | 無 | render 物件的允許清單（開發期邊界） |

## 對照：搜尋框

htmx 風格（Rust 後端自己寫一個回 HTML 的路由）：

```html
<input name="q" hx-get="/customers/search" hx-trigger="input changed delay:400ms" hx-target="#results">
<div id="results">…</div>
```

本 runtime：

```html
<main{{ panel_attrs }} data-state-init="keyword=">
    <input name="keyword"
           data-state-bind="keyword"
           data-linker-call="search"
           data-linker-on="input"
           data-linker-debounce="400"
           data-linker-args="keyword">
    <p>符合 <span data-state-text="matchCount">{{ total }}</span> 筆</p>
    <table>…<tr class="hidden" data-linker-ref-dom="customers">…</tr>…</table>
</main>
```

多了什麼：只能呼叫列出的方法、伺服器驗參數與授權（`user.authorize`）、固定的錯誤處理、筆數不必放進 HTML、列表用 `dom.repeat` 不經過 HTML 解析器、搜尋框的字在重畫後保留。完整版見[可搜尋清單教學](/tutorials/searchable-list)。

代價：概念比較多（render 物件、state、Linker 三個角色），而 htmx 一個屬性就能開始。

## 什麼時候選 htmx / Hotwire

- 想要最小的概念量、最大的生態系。
- 頁面互動簡單，DOM 上的狀態不怕被換掉。
- 不需要跟 PHP 版 CGWebFramework 共用畫面。

Rust 生態裡 htmx 搭 axum / Askama 是很成熟的組合；如果你不需要 Linker 的狀態模型與動作表，那條路更簡單。
