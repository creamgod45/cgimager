# Linker 概觀

用 Rust 寫互動。前端不寫業務邏輯，也不寫錯誤處理。

## 問題

一個「儲存客戶」的按鈕，傳統寫法要動幾個地方？

```
路由 → handler → 驗證 struct → JSON 回應
  ↓
前端：組請求、送出、判斷 HTTP 狀態、422 拆 errors 畫到欄位、
      403 顯示沒權限、409 提示重整、500 顯示錯誤卡、成功後重載列表
```

後面那七件事**每個模組都要重寫一次**，而且每個人寫得都不太一樣。真正的業務只有「存一筆客戶」。

Linker 把這一層收掉：**Rust 寫業務，前端只有一個統一的收信人（`linker.js`）。**

## 一次呼叫長什麼樣

```
模板屬性 data-linker-call="search" + args
  → linker.js：組參數、debounce、確認、排隊
  → POST /{prefix}/linker { component, instance, rev, method, args }
  → Rust：登入 → 鎖 → 讀實例 → rev → booted() → referer → METHODS → call()
  → LinkerResponse → { ok, data, pipeline, instance, rev }
  → linker.js：data 寫進客戶端 state（data-state-* 自己上畫）
               依序執行 pipeline（render.fragment、ui.toast…）
```

## 一個元件

```rust
use cg_component::runtime::linker::{Action, Args, LinkerComponent, LinkerContext, LinkerResponse};
use serde::{Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize)]
pub struct Counter {
    count: i64,
}

impl LinkerComponent for Counter {
    const ALIAS: &'static str = "counter";
    const METHODS: &'static [&'static str] = &["increment"];

    async fn call(&mut self, _: &LinkerContext, _method: &str, _args: Args) -> laravel::Result<LinkerResponse> {
        self.count += 1;
        Ok(LinkerResponse::ok().data("count", self.count).then(Action::toast("success", "+1")))
    }
}
```

| 項目 | 說明 |
| --- | --- |
| `ALIAS` | `data-linker` 的值與註冊表的 key，`^[a-z][a-zA-Z0-9]*$`，最多 64 字 |
| `METHODS` | 瀏覽器可以呼叫的方法（PHP 的 `#[Computable]`），`^[a-zA-Z][a-zA-Z0-9]*$`；不在清單的回 policy「不支援的操作。」 |
| `MODE` | `LinkerMode::Stateful`（預設）或 `LinkerMode::Stateless`，見 [Stateful 與 Stateless](./modes) |
| `ALLOWS_REFERER_URLS` | 允許發出請求的頁面路徑（`/orders/*`）；空的代表不限制，見[存取控制](./access-control) |
| `mount(&mut self, ctx, params)` | Stateful 掛載時用頁面參數初始化 |
| `booted(&mut self, ctx)` | 每次呼叫前、狀態還原之後執行 |
| `call(&mut self, ctx, method, args)` | 處理方法。驗證與授權寫在這裡 |

struct 本身就是狀態：要 `Serialize + Deserialize + Default + Send + Sync + 'static`。

`LinkerContext`：

| 欄位 | 內容 |
|---|---|
| `user` | 登入者的 id（文字） |
| `alias` | 元件的 alias |
| `instance` | Stateful 的 uuid；Stateless 與掛載時是 `None` |
| `referer` | 瀏覽器送的 `Referer` |

## 註冊與掛載

```rust
// src/cg/mod.rs 的 register()，啟動時跑一次
cg_component::runtime::linker::register::<Counter>();
```

```rust
// 頁面 handler
use cg_component::runtime::{self, Allow, linker};

let mount = linker::mount::<Counter, User>(&user, linker::Args::new()).await?;
let attrs = mount.html()
    + &runtime::render_object("counter", &[Allow::Render, Allow::StateRead, Allow::StateWrite]).render(&[]);

view("page", data! {}).with_html("counter_attrs", laravel::view::Html::raw(attrs))
```

```html
<div{{ counter_attrs }} data-state-init="count=0">
    目前：<output data-state-text="count">0</output>
    <button type="button" data-linker-call="increment">+1</button>
</div>
```

- `mount` 需要使用者：Linker 端點一律要登入，handler 用 `Authenticated<User>` 或 `Auth<User>`。
- 元件沒註冊就 `mount` 會回錯誤；alias 或方法名不合法時 `register` 直接 panic。
- `data` 要寫進客戶端狀態，觸發元素最近的 render 物件必須有 `StateWrite`（上面的 `render_object`）。

## 它保證什麼

| 保證 | 怎麼做到 |
|---|---|
| 前端只能呼叫你允許的方法 | 只有 `METHODS` 列出的方法存在；元件要手動註冊 |
| 前端改不到伺服器狀態 | Stateful 狀態留在 cache，前端只有 uuid + rev |
| 只有登入者能呼叫 | 端點沒有使用者回 401；實例綁在使用者上，別人的 uuid 回 expired |
| 伺服器不能叫瀏覽器跑任意 JS | 只有具名動作表，沒有 eval |
| 錯誤處理只寫一次 | 失敗形狀固定，`linker.js` 統一處理 |
| 參數經過驗證 | **你在 `call` 裡驗**。Rust 沒有 `#[Validate]`，這一條要靠自己 |

## 為什麼不是 Livewire

| | Livewire | Linker |
|---|---|---|
| 狀態 | 隨每次請求往返（snapshot + HMAC） | **只在伺服器**，前端拿 uuid |
| 暴露面 | 所有 public 方法與屬性 | **只有 `METHODS`** |
| 回傳 | HTML diff | 資料 + 具名動作 |
| 伺服器叫瀏覽器 | `$this->js()`（等同 eval） | 具名動作表 |

代價：Stateful 模式下伺服器要存狀態（cache，閒置 30 分鐘），水平擴充要共用 cache store。

## 什麼**不**該走 Linker

| 情況 | 用什麼 |
|---|---|
| 檔案**位元組** | 一般的 multipart 路由（完成後的 file id 可以走 Linker） |
| 要回一大塊 HTML | 片段渲染（Linker 回 `render.fragment` 請它做） |
| 純前端的顯示切換 | `data-state-toggle` |
| 匿名使用者的互動 | 片段渲染或一般路由（Linker 一律要登入） |
| 需要 SEO 或無 JS 可用 | 一般路由 + 表單 |

**漸進增強**：送出鈕保留 `type="submit"`、`<form action>` 也留著。沒有 JS 走原路由，有 JS 時 Linker 接手。

下一步：[模板屬性](./attributes)。實際動手做一個元件見[第一個 Linker 元件](/quick-start/first-component)。
