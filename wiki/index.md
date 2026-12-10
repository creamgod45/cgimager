---
layout: home

hero:
  name: cg-component
  text: for Laravel Rust
  tagline: PHP cg-component 元件框架的 Rust 版本。伺服器端渲染 HTML，CSS 與 JavaScript runtime 跟 PHP 版原封不動共用；片段渲染與 Linker 的伺服器端用 Rust 回應同樣的 JSON。
  actions:
    - theme: brand
      text: 快速上手
      link: /quick-start/
    - theme: alt
      text: 這是什麼
      link: /intro/

features:
  - icon: 🚀
    title: 快速上手
    details: 五分鐘跑起來，寫出第一個 Linker 元件與第一個片段渲染區塊，再跟著兩篇實作教學做完整模組。
    link: /quick-start/
  - icon: 🧭
    title: 介紹
    details: 兩個主張：狀態不往返、不做 DOM diff。它解決什麼、刻意不做什麼，以及 Rust 版多了什麼。
    link: /intro/
  - icon: 🧠
    title: 學習概念
    details: 心智模型、render 物件、客戶端狀態、宣告式綁定、片段註冊表、LinkerComponent 與兩種模式。
    link: /guide/mental-model
  - icon: 🧱
    title: 元件
    details: 64 個元件由 Rust struct 自己輸出 HTML，結構與 PHP snapshot 對照；每個元件一頁，附用法、範例與輸出。
    link: /components/
  - icon: ⚖️
    title: 比較
    details: 與 PHP 版、Livewire、htmx / Hotwire、Inertia / SPA + API 的差異與各自適合的場景。
    link: /compare/
  - icon: 🛡️
    title: 安全實踐
    details: 信任邊界、Rust 端把關、XSS 防線、APP_KEY 與 cache 部署、code review 檢查表。
    link: /security/
  - icon: 🧩
    title: 進階篇幅
    details: dom.repeat、觸發與監聽、Action 控管、時序、測試、跟 PHP 同步、指令與 Rust API 字典。
    link: /advanced/
---

::: warning 實驗性
cg-component 本身還在動，Laravel for Rust 也還在 beta。這是一個樣板專案，不是發版的套件：API 可能會變，沒有向後相容承諾。
:::
