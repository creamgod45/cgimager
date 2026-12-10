# 片段渲染概觀

把一段 HTML 交給伺服器重畫，畫面上「使用者操作到一半的狀態」不會消失。PHP 版叫 **renderBlade**；瀏覽器端是同一份 `renderBlade.js`，伺服器端由 `cg_component::runtime::render` 實作同樣的協定。

## 問題長什麼樣

片段渲染的作法是：跟伺服器要一段 HTML，然後**整段換掉**某個容器的 `innerHTML`。

好處是頁面邏輯留在伺服器，前端不用寫重複的樣板。壞處只有一個，但很痛：

```
使用者展開了第 3 列 → 按下「重新整理列表」→ 整塊 HTML 被換掉 → 展開狀態消失
```

因為「哪幾列被展開」過去記在 DOM 上（一個 class、一個 `hidden`、一個 JS 變數）。DOM 被換掉，記憶就跟著沒了。

**這套東西的解法：狀態一開始就不要放在 DOM 裡。**

## 三個角色

| 角色 | 檔案 | 一句話 |
|---|---|---|
| **物件** | `resources/js/cg/renderObject.js` | 一段 DOM 的授權邊界，名稱同時是狀態的命名空間 |
| **狀態** | `resources/js/cg/state.js` | 純記憶體 key-value，只活在這個分頁的這一次載入 |
| **綁定** | `resources/js/cg/stateBind.js` | 把 `data-state-*` 接到狀態上，值變了自動改 DOM |

渲染本身在 `resources/js/cg/renderBlade.js`。全部**不掛 `window`**，也都是從 PHP 專案同步過來的，**不要手改**。

Rust 這邊對應的是：

| 角色 | Rust |
|---|---|
| 物件的屬性 | `runtime::render_object(name, &[Allow::…])` |
| 觸發的屬性 | `runtime::render_trigger(...)`、`runtime::render_auto(...)` |
| 可被呼叫的片段 | `render::register(name, async fn(RenderInput) -> Result<Html>)` |
| 端點 | `POST /{prefix}/render`、`POST /{prefix}/render/token` |
| render token | `share_head` 中介層發、`render::consume` 用掉 |

## 接線（樣板專案已經做好）

```rust
// src/routes/web.rs
cg_component::runtime::routes::<User>(route);

// src/app.rs，web 中介層（session 啟動之後）
web.append(cg_component::runtime::share_head);

// src/app.rs，樣板函式
.with_views(|views, _| { cg_component::register(views); })
```

```html
<!-- resources/views/layouts/site.html -->
<html lang="zh-Hant"{{ cg_html_attrs() }}>
<head>
    {{ cg_head() }}
    {{ vite("resources/js/site.js") }}
</head>
```

- `share_head` 在每個 GET 頁面請求發一個 render token，並把 CSRF、render token、端點三個 meta 標籤分享給樣板。
- `cg_head()` 輸出那三個 meta；`cg_html_attrs()` 輸出 ` data-cg-endpoints="m-…"`，告訴 JS 去讀哪個 meta。
- `site.js` 呼叫 runtime 的 `boot()`：綁 CGEvent、綁 `data-state-*`、綁元件、換新 token 後渲染 `data-render-auto`。

自己的版型也要有這三樣，否則 console 會說「端點設定缺失」。

## 五分鐘上手

### 1. 宣告一個物件

沒有這一步，底下所有屬性都會被拒絕（console 會說原因）。

```rust
let object = runtime::render_object("demoBox", &[Allow::StateRead, Allow::StateWrite]);
// → data-render-blade-object="demoBox" data-render-allow="state:read state:write"
```

- `"demoBox"` 是**名稱**，也是狀態的命名空間。
- 第二個參數是**允許清單**：`Render`、`StateRead`、`StateWrite`。

### 2. 放一個會記住的開關

```html
<section{{ object_attrs }} data-state-init="open=false">
    <button type="button" data-state-toggle="open">切換</button>
    <div data-state-show="open">這一段的顯示與否被記住了</div>
</section>
```

到這裡**沒有寫任何 JS**，也還沒碰到伺服器。按下按鈕 → `demoBox:open` 翻面 → 訂閱它的 `data-state-show` 改 `hidden`。

### 3. 讓它撐過重新渲染

```rust
render::register("demoBox", |_input| async { Ok(Html::raw(render_box())) });

let object = runtime::render_object("demoBox", &[Allow::Render, Allow::StateRead, Allow::StateWrite]);
let refresh = Button::new("重新向伺服器要這一塊")
    .attributes(runtime::render_trigger("demoBox", RenderMethod::Components, Some("#demo-box"), &[]))
    .render();
```

```html
<section id="demo-box"{{ object_attrs }}>
    <button type="button" data-state-toggle="open">切換</button>
    <div data-state-show="open">這一段的顯示與否被記住了</div>
    {{ refresh }}
</section>
```

整段 HTML 被換掉 → 新的 `data-state-show` 一綁上去就讀到 `open` 還是 `true` → 展開狀態自動回來。

允許清單多了 `Render`：觸發渲染是另一個動作，要另外給。片段函式怎麼寫見[向伺服器要片段](./fragments)。

## 一次點擊的流程

```
使用者點按鈕
  → permit(按鈕, "render")：往上找最近的 data-render-blade-object，允許清單有 render 嗎？
  → renderBlade({ name, method, target, params })
  → POST /{prefix}/render（multipart：name、method、target、url、params[…]、fingerprint、key）
      狀態沒有跟去
  → 伺服器：前綴對嗎 → 驗證欄位 → 消耗 render token（用過的回 419）→ 找註冊的函式（沒有回 422）
           → 呼叫 → components 模式算指紋 → 回 { html, key: 新 token, fingerprint }
  → 瀏覽器：換掉 target 的 innerHTML → 跑 inline script → CGEvent.bind() → bindState() → renderBladeAuto()
  → 新節點讀回舊值
```

重點在最後兩步：**插入新內容之後一定會重新掃描綁定**，所以「換掉 HTML」跟「保留狀態」不衝突。

## 繼續讀

- [物件與允許清單](./objects)
- [客戶端狀態](./state)
- [宣告式綁定](./bindings)
- [向伺服器要片段](./fragments)
- [情境食譜](./recipes)
- [疑難排解](./troubleshooting)
