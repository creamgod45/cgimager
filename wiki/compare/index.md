# 比較其他框架

這套 runtime 不是要取代誰，而是對「伺服器驅動的互動」做了幾個不同的取捨。選型前先看這張表。

::: info 比較的立場
這裡描述的是各框架**常見的預設用法**。每個框架都有擴充或設定能改變行為，以各自的官方文件為準。
:::

## 一張表看完

| | 本 starter | Livewire | htmx | Hotwire（Turbo + Stimulus） | Leptos / Dioxus（Rust 全端） | SPA + JSON API |
|---|---|---|---|---|---|---|
| 渲染在哪 | 伺服器（MiniJinja + Rust builder） | 伺服器（Blade） | 伺服器 | 伺服器 | SSR + WASM 水合 | 客戶端 |
| 互動狀態放哪 | 業務狀態在伺服器 Cache（uuid）；UI 狀態在客戶端記憶體 | 每次請求帶 snapshot 往返 | 主要在 DOM | 主要在 DOM / Stimulus | WASM 裡的 signal | 客戶端 store |
| 更新方式 | 整段換 `innerHTML`，不 diff | morph（diff） | swap（可接 morph 擴充） | Frame / Stream 換段落，Turbo 8 起可 morph | 細粒度反應式 | 虛擬 DOM |
| 前端能叫什麼 | 只有 `METHODS` 列出的方法、註冊的片段名稱 | 元件的 public 方法 | 任意 URL | 任意 URL | server function | API 端點 |
| 伺服器能叫瀏覽器做什麼 | 具名動作表（無 eval） | `$this->js()` 等 | 回應標頭觸發事件 | Turbo Stream 動作 + Stimulus | 前端自己決定 | 前端自己決定 |
| 錯誤處理 | 固定 kind，前端一份 | 框架處理驗證，其餘自訂 | 自訂 | 自訂 | 自訂 | 每個模組自訂 |
| 要寫的前端 JS | 模組端零行 | 少 | 少 | Stimulus controller | 零（但要寫 Rust → WASM） | 整個 UI |
| 生態系 | 無（實驗性，從 PHP 專案移植） | 大 | 大 | 大 | 成長中 | 最大 |

## 什麼時候選這套

- 後台、管理介面、表單與精靈多的業務系統，後端想用 Rust。
- 你希望「前端最多能做什麼」有一份看得完的清單。
- 團隊不想維護第二套前端框架，也不想把 UI 編成 WASM。
- 已經有 PHP 版 CGWebFramework 的畫面，想在 Rust 服務裡重用同一套 HTML / CSS / JS。

## 什麼時候不要

- 需要成熟生態系、套件、社群答案 → Livewire / Hotwire / htmx。
- 高互動、離線、即時協作 → SPA，或 Leptos / Dioxus 這類 Rust 前端框架。
- 內容頁、SEO 為主 → 一般伺服器渲染就夠。

## 各別比較

- [vs PHP 版 CGWebFramework](./php) —— 同一套協定的另一個實作，差在哪裡。
- [vs Livewire](./livewire) —— 最接近的對手，差異在狀態往返與暴露面。
- [vs htmx / Hotwire](./htmx-hotwire) —— 同樣是 HTML over the wire，差異在狀態住哪、伺服器怎麼指揮瀏覽器。
- [vs SPA + API / Rust 前端框架](./spa) —— 渲染位置完全不同的路。
