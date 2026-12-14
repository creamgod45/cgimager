# 屬性速查表

## Rust 產生屬性的函式

PHP 的 Blade directive 在 Rust 是 handler 裡呼叫的函式，回傳 `Attributes`（或字串），再用 `with_html` 傳進樣板、或 `.attributes(..)` 加到元件上。

| PHP | Rust | 作用 |
|---|---|---|
| `@renderObject('名稱', [...])` | `runtime::render_object("名稱", &[Allow::…])`；樣板 `{{ cg_render_object("名稱", [...]) }}` | 授權邊界 + 命名空間 |
| `@renderBlade(Controller::class, 'components', [...], '#target')` | `runtime::render_trigger("名稱", RenderMethod::Components, Some("#target"), &[...])` | 點擊觸發渲染 |
| `@renderAuto(Controller::class, 'components', [...])` | `runtime::render_auto("名稱", RenderMethod::Components, &[...])` | 載入後自動渲染（元素要有 `id`） |
| `@renderInline(Controller::class, [...])` | 直接呼叫你的片段函式，把 `Html` 放進樣板 | 伺服器就地渲染 |
| `@linker('alias')` | `linker::mount::<C, User>(&user, args).await?.html()` | Linker 掛載點 |
| `@linkerBind([...])` | `linker::bind(&json!([...]))`；元件 `.linker_bind([...])`；樣板 `{{ cg_linker_bind([...]) }}` | 一個元素多組 Linker 觸發 |
| `@linkerRefSeed('ref', $seed)` | 自己輸出 `<script type="application/json" data-linker-ref-seed="ref">`（[範例](./table-repeat#首屏資料與種子)） | `dom.repeat` 的初始資料 |
| `SiteEndpoints::headTags()` | `{{ cg_head() }}`（需要 `share_head` middleware） | CSRF、render token、端點 meta |
| `<html {!! … !!}>` | `<html{{ cg_html_attrs() }}>` | 端點 meta 名稱 |

## 客戶端狀態 `data-state-*`

| 屬性 | 權限 | 例 |
|---|---|---|
| `data-state-init` | write | `"open=false tab=list"` |
| `data-state-bind` | write | `"keyword"` |
| `data-state-set` | write | `"tab=chart"`（`Button::state_set`） |
| `data-state-toggle` | write | `"open"`（`Button::state_toggle`） |
| `data-state-text` | read | `"matchCount"` / `"@cartCount"` |
| `data-state-show` | read | `"open"` / `"!open"` |
| `data-state-class` | read | `"open:is-open"` |
| `data-state-is` | read | `"step=2"` |
| `data-state-is-class` | read | `"step=2:is-current; step>2:is-done"` |

權限對應 `Allow::StateRead`（read）與 `Allow::StateWrite`（write）。`@` 開頭是全域 key。

## 片段渲染 `data-render-*`

| 屬性 | 作用 |
|---|---|
| `data-render-blade-object` / `data-render-allow` | render 物件（`render_object` 產生） |
| `data-cg-event="renderBlade"` | 觸發（`render_trigger` 產生） |
| `data-render-auto` | 載入後自動渲染（`render_auto` 產生） |
| `data-render-name` | `render::register` 的名稱 |
| `data-render-method` | `components` / `isolated` / `toast` / `page` |
| `data-render-target` | 插入位置選擇器 |
| `data-param-*` | 送出的 params（名稱用 kebab-case，`runtime::kebab`） |

## Linker `data-linker-*`

| 屬性 | 作用 |
|---|---|
| `data-linker` / `-mode` / `-instance` / `-url` / `-min-delay` | 掛載點（`linker::mount` 產生，不要手寫） |
| `data-linker-call` | 方法名 |
| `data-linker-args` | `'{"id":3}'` / `form` / `keyword,tab` |
| `data-linker-value` | 元素自己的值併進這個 key |
| `data-linker-extra` | 固定值，最後併上 |
| `data-linker-on` | 觸發事件 |
| `data-linker-debounce` | 毫秒 |
| `data-linker-bind` | 多組觸發（`linker::bind`） |
| `data-linker-confirm` / `-danger` / `-title` / `-label` / `-target` | 二次確認 |
| `data-linker-refresh-on-reconnect` | 恢復連線時重抓 |
| `data-linker-ref-dom` / `-empty` / `-meta` / `-allow` / `-seed` | `dom.repeat` 參考結構 |

## PHP 屬性 → Rust

| PHP | Rust |
|---|---|
| `#[Computable]` | 方法名列進 `const METHODS` |
| `#[Computable(cache: true)]` | 自己用 cache，key 含 `context.user` |
| `#[Validate([...])]` | 在 `call` 裡讀 `args`、驗證、回 `LinkerResponse::validation([...])` |
| `#[RequiresAuth]` | runtime 一律要求登入 |
| `#[RequiresVerified]` | 自己檢查，回 `LinkerResponse::policy(messages::UNVERIFIED)` |
| `#[Authorize('ability', Model::class, arg: 'id')]` | `Model::find_or_fail(id).await?` + `user.authorize(Policy::ability, &model).await?` |
| `allowsRefererUrls()` | `const ALLOWS_REFERER_URLS: &[&str] = &["/orders/*"]` |
| `mode(): LinkerMode` | `const MODE: LinkerMode = LinkerMode::Stateless` |

## LinkerComponent

| API | 作用 |
|---|---|
| `const ALIAS` | 前端用的名字 |
| `const MODE` | `Stateful`（預設）/ `Stateless` |
| `const METHODS` | 公開的方法 |
| `const ALLOWS_REFERER_URLS` | 限制來源頁（路徑萬用字元） |
| `async fn mount(&mut self, &LinkerContext, &Args)` | 建立實例時（Stateless 不能有參數） |
| `fn booted(&mut self, &LinkerContext)` | 每次呼叫前 |
| `async fn call(&mut self, &LinkerContext, &str, Args)` | 分派方法 |
| struct 欄位 | 伺服器端狀態（Stateful 成功時寫回） |
| `LinkerResponse::ok().data(..)` | 成功 |
| `LinkerResponse::validation` / `policy` / `not_found` / `fail` | 失敗 |
| `.then()` / `.catch()` / `.always()` | pipeline |

## 事件

| 事件 | `detail` |
|---|---|
| `cg:state` | `{ key, value, previous }` |
| `cg:rendered` | `{ root, … }` |
| `cg:error` | 例外 |

## 指令

```bash
cargo test --workspace
python3 scripts/sync-php-assets.py ../CGWebFramework
cargo run -- linker:list --methods
cargo run -- component:lint
cargo run -- route:list
```
