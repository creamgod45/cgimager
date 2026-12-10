# 第一個 Linker 元件

目標：一個兩步驟的開單畫面。第一步填主旨，伺服器驗證後記住、跳到第二步。

## 步驟一：寫元件

::: tip 用指令產生
`laravel make:linker Ticket --methods=next` 會產生 `src/cg/ticket.rs` 的骨架，並自動寫進 `src/cg/mod.rs` 的 `register()`（等於幫你做完步驟二）。下面手寫一次，看清楚每個部分。
:::

`src/cg/ticket.rs`：

```rust
use cg_component::runtime::linker::{Action, Args, LinkerComponent, LinkerContext, LinkerResponse};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Default, Serialize, Deserialize)]
pub struct Ticket {
    step: u8,          // 伺服器端狀態，前端看不到也改不到
    subject: String,
}

impl LinkerComponent for Ticket {
    const ALIAS: &'static str = "ticket";
    const METHODS: &'static [&'static str] = &["saveStep1"];

    async fn mount(&mut self, _: &LinkerContext, _: &Args) -> laravel::Result<()> {
        self.step = 1;
        Ok(())
    }

    async fn call(&mut self, _: &LinkerContext, _method: &str, args: Args) -> laravel::Result<LinkerResponse> {
        let subject = args.get("subject").and_then(Value::as_str).unwrap_or_default().trim();
        if subject.is_empty() || subject.chars().count() > 120 {
            return Ok(LinkerResponse::validation([("subject", "主旨必填，最多 120 字。")]));
        }

        self.subject = subject.to_owned();
        self.step = 2;

        Ok(LinkerResponse::ok()
            .data("step", self.step)
            .then(Action::scroll_to("#step-2")))
    }
}
```

重點：

- **struct 就是狀態。** Stateful 模式下，每次呼叫前用 serde 從 cache 還原、呼叫成功後存回去。欄位要 `Serialize + Deserialize + Default`。
- **`METHODS`** —— 沒列的方法對前端不存在，呼叫會回 policy「不支援的操作。」。名稱要符合 `^[a-zA-Z][a-zA-Z0-9]*$`。
- **參數自己驗。** `args` 是瀏覽器送來的 JSON 物件（`serde_json::Map`）。驗證失敗回 `LinkerResponse::validation`，前端會把訊息畫到同名欄位旁。
- **`.data(key, value)`** —— 寫進客戶端 state，模板用 `data-state-*` 讀。
- **`.then(Action::…)`** —— 接一個瀏覽器動作。

## 步驟二：註冊

`src/cg/mod.rs`：

```rust
mod ticket;

pub use ticket::Ticket;

pub fn register() {
    // …既有的
    cg_component::runtime::linker::register::<Ticket>();
}
```

前端送的是 **alias**（`ticket`），不是型別名。alias 要符合 `^[a-z][a-zA-Z0-9]*$`，不合法時 `register` 直接 panic —— 啟動就會發現。

**不做自動掃描是刻意的。** 這份 `register()` 就是「前端能呼叫哪些元件」的完整答案；掃目錄的話，放一個檔案進去就等於開一扇門，而那件事不會出現在 diff 的顯眼處。

## 步驟三：handler 掛載

`src/http/handlers/tickets.rs`：

```rust
use cg_component::runtime::{self, Allow, linker};
use laravel::prelude::*;
use laravel::view::{Html, View};

use crate::cg::Ticket;
use crate::models::User;

pub async fn create(user: Authenticated<User>) -> laravel::Result<View> {
    let mount = linker::mount::<Ticket, User>(&user, linker::Args::new()).await?;
    let object = runtime::render_object("ticketWizard", &[Allow::StateRead, Allow::StateWrite]);

    Ok(view("tickets.create", data! {}).with_html("wizard_attrs", Html::raw(mount.html() + &object.render(&[]))))
}
```

`src/routes/web.rs` 加上 `route.get("/tickets/create", tickets::create);`。

- `linker::mount` 建立實例（跑 `mount()`、存進 cache），回傳 `data-linker`、`data-linker-instance`、`data-linker-rev`、`data-linker-min-delay` 屬性。
- Linker 端點需要登入，掛載也是：handler 用 `Authenticated<User>` 取得使用者。
- `render_object` 給 `StateRead`（`data-state-is` 讀 `step`）與 `StateWrite`（`data-state-init` 寫初值）。

## 步驟四：模板

`resources/views/tickets/create.html`：

```html
{% extends "layouts/site.html" %}

{% block content %}
<div{{ wizard_attrs }} data-state-init="step=1">
    <form>
        <input name="subject">
        {{ cg_button("下一步", type="submit", attrs={"data-linker-call": "saveStep1", "data-linker-args": "form"}) }}
    </form>

    <div id="step-2" data-state-is="step=2">
        第二步…
    </div>
</div>
{% endblock %}
```

- `data-linker-args="form"` 收最近的 `<form>` 全部欄位。放在**送出鈕**上，不要放在 `<form>` 本身（理由見[模板屬性](/linker/attributes#收整張表單)）。
- 驗證失敗時，錯誤訊息自動畫到 `subject` 欄位旁 —— 你不用寫。
- Linker 回的 `data.step` 寫進 `ticketWizard:step`（命名空間是 render 物件的名稱），`data-state-is="step=2"` 自己切換。

完成。沒有新的 API 路由、沒有手寫 fetch、沒有前端程式碼。

## 生命週期

```
頁面 handler：linker::mount
  → C::default() → mount() → 存進 cache（linker:{user}:{uuid}）→ 輸出 uuid + rev=0
使用者觸發 data-linker-call
  → POST /{prefix}/linker { component, instance, rev, method, args }
  → 登入？（否 → 401 policy）
  → 鎖住實例（等 3 秒，搶不到 → service「操作忙碌中」）
  → 讀出 state（不存在、逾期、別人的 → 409 expired）
  → rev 相符？（否 → 409 conflict，帶伺服器上的 rev）
  → booted() → referer → METHODS → call()
  → 成功：寫回 state、rev + 1；驗證失敗：只續期
  → 回 { ok, data, pipeline, instance, rev }
```

- 同一個實例的呼叫會被鎖住依序執行，帶舊 rev 的請求回 `conflict`。
- 閒置 30 分鐘或活滿 8 小時就 `expired`，請使用者重新整理。
- 重新整理會建立**全新**實例 —— 未落 DB 的 state 消失。要續填請寫 DB 草稿列。

下一步：[第一個片段渲染區塊](./render)，再到[心智模型](/guide/mental-model)。完整的三步驟版本見[多步驟精靈](/tutorials/wizard)。
