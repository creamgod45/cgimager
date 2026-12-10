# 心智模型

讀完這頁，你應該能回答：「這個值該放哪裡？這件事該叫誰做？」

## 三個角色，不重疊

```
瀏覽器                                          伺服器（Rust）
──────────────────────────────────────          ─────────────────────────────
模板屬性 data-linker-* / data-state-*
   │ 呼叫哪支方法 + 參數
   ▼
linker.js ───────── JSON ─────────────────────▶ LinkerComponent::call
   ▲                                                 │
   └──────────── data + pipeline ◀───────────────────┘
   │ data                     │ pipeline
   ▼                          ▼
state.js（客戶端記憶）        actions.js（具名動作表）
   │ data-state-* 自己上畫        │ render.fragment
   ▼                          ▼
DOM ◀── 插入後重新掃描 ── renderBlade.js ── 明挑的 params ──▶ render::register 的函式
                                         ◀──── HTML 片段 ────
```

| 系統 | 唯一職責 | 不做什麼 |
|---|---|---|
| **Linker** | 業務往返：呼叫進、`data` + `pipeline` 出 | 不回 HTML、不碰 DOM |
| **片段渲染** | HTML 運輸 | 不決定業務 |
| **state** | 客戶端記憶 + 宣告式上畫 | 不發請求 |

Linker 想換一塊 HTML，是回一個 `Action::render_fragment(...)` 請片段渲染去做 —— 它自己不產 HTML。

## 四句話

1. **狀態不住在 DOM 裡。** DOM 只是顯示器，換掉顯示器不影響內容。
2. **名稱就是命名空間。** 兩個 render 物件叫不同名字，狀態就完全隔離；同一份模板可以放兩次。
3. **宣告式只負責顯示與記錄。** 「算東西」讓伺服器回值，或寫自己的 JS 動作。
4. **狀態不出瀏覽器。** 要讓伺服器知道，自己挑值放進 `params` 或 Linker 參數，伺服器再驗一次。

## 兩種「狀態」，別搞混

| | 客戶端 state | Linker 伺服器狀態（Stateful） |
|---|---|---|
| 住在哪 | 分頁的 JS 記憶體 | 伺服器 cache（`linker:{user}:{uuid}`），前端只有 uuid |
| 長什麼樣 | key-value | 你的元件 struct，用 serde 存取 |
| 誰能改 | 使用者（DevTools 也行） | 只有 Rust |
| 適合放 | 分頁、展開、篩選、未存檔輸入 | 精靈走到第幾步、跨呼叫的業務暫存 |
| 不可以放 | 權限、金額、任何要被信任的東西 | 要撐過重新整理的資料（請寫 DB） |
| 撐過重新整理？ | 不會 | 不會 |

判斷法：**「使用者自己用 DevTools 把這個值改掉，最壞會怎樣？」** 答案是「畫面怪怪的」就放客戶端；答案是「他拿到不該有的東西」就放伺服器或 DB。

## 該叫誰？

| 我想要… | 用 |
|---|---|
| 切分頁、展開收合、顯示/隱藏 | `data-state-*`（不需要伺服器） |
| 重畫一塊 HTML | 片段渲染（`runtime::render_trigger` / `render_auto`，或 Linker 回 `Action::render_fragment`） |
| 存資料、驗證、查重、算金額 | `LinkerComponent::call` |
| 同樣結構的列表，只換資料 | Linker 回 `dom.repeat` |
| 依登入者決定的內容 | Linker（它有 `context.user`）；片段函式看不到使用者 |
| SEO、無 JS 可用 | 一般路由 + 表單 |

## 屬性是唯一入口

整個框架不在 `window` 上掛任何東西。頁面要做事，只能寫 HTML 屬性，而這些屬性在 Rust 裡產生：

- `runtime::render_object("名稱", &[Allow::…])` —— 這塊 DOM 被允許做什麼（`Render` / `StateRead` / `StateWrite`）
- `linker::mount::<C, User>(&user, params)` —— 這塊 DOM 屬於哪個 Linker 元件

**這兩個是兩件事，兩個都要包到。** 掛了 Linker 但用了 `data-state-text`，還是要 render 物件給 `StateRead`。範例專案的作法是把兩組屬性串在同一個元素上：

```rust
let attrs = mount.html()
    + &runtime::render_object("counter", &[Allow::Render, Allow::StateRead, Allow::StateWrite]).render(&[]);
```

## Rust 這邊的形狀

| 你寫的 | 放哪 | 註冊在 |
|---|---|---|
| 片段函式 `async fn(RenderInput) -> Result<Html>` | `src/cg/*.rs` | `src/cg/mod.rs` 的 `register()` |
| `LinkerComponent` struct | `src/cg/*.rs` | 同上 |
| 頁面 handler（掛載、組屬性、`view(...)`） | `src/http/handlers/` | `src/routes/web.rs` |
| 模板 | `resources/views/` | — |

`register()` 在 `src/app.rs` 的 `configure()` 開頭呼叫一次。**註冊表就是白名單**：沒註冊的片段名稱回 422，沒註冊的 Linker alias 回 404。

接下來可以先讀[片段渲染](/render/)，或直接跳到 [Linker](/linker/)。
