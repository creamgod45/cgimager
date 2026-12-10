# 第一個片段渲染區塊

目標：一個可展開的區塊，按「重新整理」整段換掉 HTML，展開狀態依然保留。全程不寫 JS。

PHP 版叫 renderBlade：Controller 用 `CanRenderCallSafely` trait 變成可呼叫。Rust 沒有類別查表，改成**用名稱註冊函式**，註冊表就是白名單。

## 1. 片段函式

`src/cg/hello.rs`：

```rust
use cg_component::escape;
use cg_component::runtime::render::RenderInput;
use laravel::view::Html;

pub const NAME: &str = "hello";

/// 片段的 HTML。頁面第一次渲染與之後的重畫共用同一支。
pub fn markup(rendered_at: &str) -> String {
    format!(
        r#"<p>伺服器渲染時間：{}</p>
<button type="button" data-state-toggle="open">展開 / 收合</button>
<div data-state-show="open">這段的展開狀態住在客戶端 state，不在 DOM 裡。</div>"#,
        escape(rendered_at)
    )
}

pub async fn render(_input: RenderInput) -> laravel::Result<Html> {
    Ok(Html::raw(markup(&now())))
}

pub fn now() -> String {
    laravel::now().strftime("%H:%M:%S").to_string()
}
```

- 回傳 `laravel::Result<Html>`。`Html::raw` 不會再跳脫，所以**插進去的每個值都要自己 `escape`**（或用元件組 HTML，元件會跳脫）。
- `RenderInput` 有 `method`、`params`、`target`、`url`，這支用不到。

## 2. 註冊

`src/cg/mod.rs`：

```rust
pub mod hello;   // handler 第一次渲染要用 markup，所以公開

pub fn register() {
    // …既有的
    cg_component::runtime::render::register(hello::NAME, hello::render);
}
```

沒註冊的名稱，`POST /{prefix}/render` 一律回 422 —— 跟 PHP「沒用 trait 的 Controller 一律拒絕」同一個道理。

## 3. 頁面 handler

`src/http/handlers/hello.rs`：

```rust
use cg_component::runtime::render::RenderMethod;
use cg_component::runtime::{self, Allow};
use cg_component::{Button, Component};
use laravel::prelude::*;
use laravel::view::{Html, View};

use crate::cg::hello;

pub async fn show() -> View {
    let object = runtime::render_object("helloBox", &[Allow::Render, Allow::StateRead, Allow::StateWrite]);
    let refresh = Button::new("重新整理")
        .attributes(runtime::render_trigger(hello::NAME, RenderMethod::Components, Some("#hello-box"), &[]))
        .render();

    view("hello", data! {})
        .with_html("object_attrs", Html::raw(object.render(&[])))
        .with_html("first", Html::raw(hello::markup(&hello::now())))
        .with_html("refresh", refresh)
}
```

`src/routes/web.rs` 加上 `route.get("/hello", hello::show);`。

- `render_object` 宣告這塊可以 `Render`、讀寫 state，名稱 `helloBox` 是命名空間。
- `render_trigger` 產出 `data-cg-event="renderBlade"`、`data-render-name`、`data-render-method`、`data-render-target`，用 `.attributes(...)` 加到按鈕上。
- 第一次渲染直接呼叫 `markup`，省一趟往返（PHP 的 `@renderInline`）。

## 4. 模板

`resources/views/hello.html`：

```html
{% extends "layouts/site.html" %}

{% block content %}
<section{{ object_attrs }} data-state-init="open=false">
    <div id="hello-box">{{ first }}</div>
    {{ refresh }}
</section>
{% endblock %}
```

`data-state-init` 只在 key 不存在時寫入，重畫不會蓋掉使用者的操作。

## 5. 試試看

1. 按「展開」→ 內容出現。
2. 按「重新整理」→ 時間變了（HTML 被整段換掉），內容**仍然展開**。
3. Console 貼上：

```js
document.addEventListener('cg:state', e => console.log(e.detail.key, '→', e.detail.value));
```

每次切換都會印出 `helloBox:open → true/false`。

4. 同一秒內連按兩次「重新整理」：第二個回應是 `{"unchanged": true, …}`，沒有 `html`，DOM 不動。

## 為什麼會這樣

```
點「展開」        → state helloBox:open = true → data-state-show 顯示
點「重新整理」    → POST /{prefix}/render { name: "hello", method: "components", target: "#hello-box", key, fingerprint }
伺服器            → 消耗一次性 render token → 呼叫 hello::render → 回 { html, key: 新 token, fingerprint }
瀏覽器            → 換掉 #hello-box 的 innerHTML → 重新掃描綁定
新的 data-state-show → 讀 helloBox:open → true → 依然顯示
```

狀態沒有跟著請求去伺服器，也不需要。完整流程見[片段渲染概觀](/render/)。

下一步：[實作教學](/tutorials/)，或深入[片段渲染](/render/)。
