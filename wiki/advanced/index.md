# 進階篇幅

基礎概念熟了之後，這幾篇處理真實模組會遇到的問題。

| 主題 | 解決什麼 |
|---|---|
| [表格列與 dom.repeat](./table-repeat) | 列表只送資料不送 HTML；頁面放一列隱藏模板，Linker 用內建動作 `dom.repeat` 複製出重複結構 |
| [動作監聽與觸發](./triggers) | 什麼事件觸發呼叫、debounce、一個元素多組觸發、確認、重連重抓、監聽 `cg:*` 事件 |
| [Action 控管](./actions) | 動作表是能力清單：Rust 與 JS 兩張表、三道檢查、新增自訂動作、審查 |
| [時序執行方式](./timing) | 呼叫排隊、rev 與鎖、狀態先於 pipeline、then/catch/always、渲染後的重新掃描順序 |
| [測試](./testing) | 元件 parity 測試、runtime 協定測試、Linker 元件的整合測試、記憶體 SQLite |
| [跟 PHP 專案同步](./sync) | 同步腳本搬了什麼、什麼時候要跑、跑完怎麼驗 |
| [常用指令](./commands) | `laravel` CLI、cargo、npm、wiki，以及取代 `linker:list` 的 grep 稽核 |
| [Rust API 字典](./api) | `cg_component` 與 `cg_component::runtime` 的公開型別、函式、常數 |

附錄：[屬性速查表](./reference)。

::: info PHP 版有、這裡沒有的篇章
PHP wiki 的「Table 資料表」與「圖表（amCharts）」對應 [Table](/components/table) 與 [Chart](/components/chart) 兩頁。
:::
