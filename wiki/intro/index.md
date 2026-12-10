# 這是什麼

cg-component 原本是蓋在 Laravel（PHP + Blade）上的實驗性元件框架。這個專案是它的 **Laravel for Rust** 版本：一個已經接好的空白專案，可以直接拿來開新應用。

它由三部分組成：

- **元件**：65 個元件（`Badge`、`Button`、表單欄位、`Table`、`Modal`、[FileDrop](/components/file-drop)…）都是 Rust struct，自己輸出 HTML。輸出結構跟 PHP 的 Blade view 一致，所以 **CSS 原封不動共用**。用 `Schema`、`Page`、`Cluster` 把它們組成管理介面，不必寫 HTML。
- **片段渲染**（PHP 的 renderBlade）：向伺服器要一段 HTML，整段放進畫面。
- **Linker**：從 HTML 屬性呼叫 Rust 方法，拿回資料與「具名動作」。

片段渲染與 Linker 的瀏覽器端是**從 PHP 專案同步過來的同一份 JavaScript**（`resources/js/cg/`），伺服器端由 `cg_component::runtime` 回應一模一樣的 JSON。兩者共用一個客戶端狀態存放區（**state**），所以「換掉一整塊 HTML」與「保住使用者操作到一半的狀態」不衝突。

這份 wiki 是使用教學：從「為什麼」開始，一路到能自己寫出一個完整模組。精確規格以原始碼為準（`crates/cg-component/src/`），PHP 版的設計文件在 PHP 專案的 `docs/`。

## 為什麼 Laravel for Rust 需要這樣做

Laravel for Rust 的樣板是 MiniJinja，**不能跑 Blade**。PHP 版的元件都是 Blade view，搬不過來。所以這裡的作法是：

| PHP 版 | Rust 版 |
| --- | --- |
| `app/Component/Badge/BadgeView.blade.php` | `crates/cg-component/src/badge.rs` 的 `write_html` |
| `@renderObject` / `@renderBlade` / `@renderAuto` | `runtime::render_object` / `render_trigger` / `render_auto` 回傳 `Attributes` |
| `@linker('alias')` | `linker::mount::<C, User>(&user, params)` 回傳掛載點屬性 |
| `CanRenderCallSafely` 的 Controller | `render::register("name", …)` 註冊的函式 |
| `#[Computable]` | `LinkerComponent::METHODS` |

HTML 結構由 `tests/php_parity.rs` 跟 PHP 的 snapshot 逐一比對，協定由 `tests/runtime.rs` 走 HTTP 檢查。

## 兩個主張

### 一、伺服器驅動的互動不需要把狀態往返

Livewire 每次請求都帶著整份 snapshot 來回並簽章。Linker 的作法是**狀態留在伺服器，前端只拿一個不透明的 uuid**。

| | Livewire | Linker |
|---|---|---|
| 狀態放哪 | 隨每次請求往返（snapshot + HMAC） | 只在伺服器 cache，前端拿 uuid + rev |
| 暴露面 | 所有 public 方法與屬性 | 只有 `METHODS` 列出的方法 |
| 回傳什麼 | HTML diff | 資料 + 具名動作 |
| 伺服器叫瀏覽器做事 | `$this->js('任意 JS')`，等同 eval | 具名動作表，沒有 eval，CSP 不需要 `unsafe-eval` |

失敗形狀被定死成六種（`validation` / `policy` / `expired` / `conflict` / `service` / `fatal`），前端只有一個 handler。

### 二、DOM diff 是可以不要的

不做 morph、不做 diff —— 直接換掉一整段 `innerHTML`。敢這樣做，是因為「使用者操作到一半的狀態」一開始就不放在 DOM 裡。

```
使用者展開了第 3 列 → 按下「重新整理列表」→ 整塊 HTML 被換掉 → 展開狀態…還在
```

還在的原因不是 diff 保住了它，而是**它從來就不在 DOM 裡**。`open` 這個值住在記憶體的 key-value 裡，新節點一綁上去就讀回舊值。

## 子系統一覽

| 子系統 | 位置 | 唯一職責 | 不做什麼 |
|---|---|---|---|
| **元件** | `crates/cg-component/src/*.rs` | 輸出跟 PHP 一致的 HTML | 不管互動 |
| **片段渲染** | `runtime/render.rs` + `renderBlade.js` | HTML 運輸 | 不決定業務 |
| **state** | `state.js` / `stateBind.js` | 客戶端記憶 + 宣告式上畫（`data-state-*`） | 不發請求 |
| **Linker** | `runtime/linker/` + `linker.js` | 業務往返：呼叫進，`data` + 具名動作出 | 不回 HTML、不碰 DOM |

JavaScript runtime **不掛 `window`**。頁面唯一的入口是 HTML 屬性，而屬性要先過 render 物件的允許清單 —— 「哪一塊 DOM 被允許做什麼」寫在 handler 與模板上，看一眼就知道。

## 三十秒看懂

伺服器：

```rust
#[derive(Default, Serialize, Deserialize)]
pub struct CustomerList {
    keyword: String,                                       // 狀態存伺服器
}

impl LinkerComponent for CustomerList {
    const ALIAS: &'static str = "customerList";
    const METHODS: &'static [&'static str] = &["search"];   // 前端可以呼叫（沒列就不存在）

    async fn call(&mut self, ctx: &LinkerContext, _: &str, args: Args) -> laravel::Result<LinkerResponse> {
        let keyword = args.get("keyword").and_then(Value::as_str).unwrap_or_default();
        if keyword.chars().count() > 64 {                  // 參數自己驗
            return Ok(LinkerResponse::validation([("keyword", "最多 64 個字。")]));
        }
        self.keyword = keyword.to_owned();
        let rows = rows(ctx, &self.keyword).await?;

        Ok(LinkerResponse::ok()
            .data("matchCount", rows.len())               // 寫進客戶端 state
            .then(Action::new("dom.repeat", json!({ "ref": "customers", "items": rows }))   // 叫瀏覽器做事
                .map_err(laravel::Error::msg)?))
    }
}
```

模板：

```html
<div{{ panel_attrs }}>   <!-- data-linker="customerList" + render 物件的允許清單 -->
    <input type="search" name="keyword" data-linker-call="search" data-linker-on="input"
           data-linker-debounce="400" data-linker-args="keyword" data-state-bind="keyword">

    <p>符合 <span data-state-text="matchCount">0</span> 筆</p>
    …
</div>
```

沒有新路由、沒有手寫的 fetch、沒有前端程式碼。完整版見[可搜尋的客戶列表](/tutorials/searchable-list)。

設計上刻意不做的事，見[已知的取捨](./tradeoffs)；跟 PHP 版不一樣的地方，見 [vs PHP 版](/compare/php)。

下一步：[快速上手](/quick-start/)。
